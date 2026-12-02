//! The pencilresearch/midi CSV (`template.csv`): its importer and its exporter. The fate of
//! each column is written in docs/midi-csv.md.

use crate::csv;
use crate::losses::{Became, Control};
use crate::importer::{adopt_identity, blank_device, check_new_id, check_source, read_back, slug, unique, used_addresses, way_claims, Claim};
use crate::{lose_what_no_export_carries, Contract, Fault, FaultKind, Loss, Translated};
use osd::{CcEntry, CcParams, Device, Polarity, Resolved, Source, Way};

use std::collections::{BTreeMap, BTreeSet};

pub(crate) const CONTRACT: Contract = Contract {
    name: "midi-csv",
    media_type: "text/csv",
    extension: "csv",
    import,
    export,
    import_into: Some(import_into),
};

/// The header of `template.csv`, in order.
const HEADER: [&str; 18] = [
    "manufacturer",
    "device",
    "section",
    "parameter_name",
    "parameter_description",
    "cc_msb",
    "cc_lsb",
    "cc_min_value",
    "cc_max_value",
    "cc_default_value",
    "nrpn_msb",
    "nrpn_lsb",
    "nrpn_min_value",
    "nrpn_max_value",
    "nrpn_default_value",
    "orientation",
    "notes",
    "usage",
];

const MANUFACTURER: usize = 0;
const DEVICE: usize = 1;
const SECTION: usize = 2;
const NAME: usize = 3;
const DESCRIPTION: usize = 4;
const CC_MSB: usize = 5;
const CC_LSB: usize = 6;
const CC_MIN: usize = 7;
const CC_MAX: usize = 8;
const CC_DEFAULT: usize = 9;
const NRPN_MSB: usize = 10;
const NRPN_LSB: usize = 11;
const NRPN_MIN: usize = 12;
const NRPN_MAX: usize = 13;
const NRPN_DEFAULT: usize = 14;
const ORIENTATION: usize = 15;
const NOTES: usize = 16;
const USAGE: usize = 17;

/// The cell of a text column, `None` when it is empty: no field is written for an empty cell.
fn non_empty(cell: &str) -> Option<String> {
    Some(cell.to_string()).filter(|c| !c.is_empty())
}

fn fault(kind: FaultKind, place: impl Into<String>, rule: impl Into<String>) -> Fault {
    Fault { kind, place: place.into(), rule: rule.into() }
}

fn invalid(place: impl Into<String>, rule: impl Into<String>) -> Fault {
    fault(FaultKind::InvalidFile, place, rule)
}

fn cell_place(line: usize, column: usize) -> String {
    format!("line {line}, column {}", HEADER[column])
}

// ---- import -----------------------------------------------------------------------------

/// A number of a cell, `None` when the cell is empty.
fn number(cells: &[String], line: usize, column: usize) -> Result<Option<i64>, Fault> {
    let text = cells[column].trim();
    if text.is_empty() {
        return Ok(None);
    }
    text.parse::<i64>().map(Some).map_err(|_| invalid(cell_place(line, column), format!("{text:?} is not a whole number")))
}

/// A CC or NRPN number of a cell: 0 to 127.
fn midi_number(cells: &[String], line: usize, column: usize) -> Result<Option<u8>, Fault> {
    match number(cells, line, column)? {
        Some(n) if !(0..=127).contains(&n) => Err(invalid(cell_place(line, column), format!("{n} is outside 0 to 127"))),
        n => Ok(n.map(|n| n as u8)),
    }
}

/// Whether the default of the NRPN cell, alone beside a CC, makes the NRPN the first way: the
/// ranges differ, or the row gives none and the default is above 127. The importer orders the ways
/// by it, and the exporter chooses the column of a default by it.
fn nrpn_default_comes_first(cc_range: Option<[i64; 2]>, nrpn_range: Option<[i64; 2]>, default: i64) -> bool {
    cc_range != nrpn_range || (cc_range.is_none() && default > 127)
}

/// A minimum and a maximum, refused when the minimum is above the maximum.
fn bounds(cells: &[String], line: usize, min: usize, max: usize) -> Result<(Option<i64>, Option<i64>), Fault> {
    let (lo, hi) = (number(cells, line, min)?, number(cells, line, max)?);
    match (lo, hi) {
        (Some(a), Some(b)) if a > b => Err(invalid(cell_place(line, min), format!("the minimum {a} is above the maximum {b}"))),
        _ => Ok((lo, hi)),
    }
}

fn lost(losses: &mut Vec<(usize, Loss)>, line: usize, column: usize, reason: &str) {
    losses.push((column, Loss { place: cell_place(line, column), reason: reason.to_string() }));
}

/// The losses of a row left with no way: the row itself, so that each of its cells is named, then
/// the cells that say why.
fn drop_row(losses: &mut Vec<Loss>, line: usize, mut cells: Vec<(usize, Loss)>) {
    losses.push(Loss { place: format!("line {line}"), reason: "the row is left with no way: it is no control, and none of its cells is carried".to_string() });
    cells.sort_by_key(|(column, _)| *column);
    losses.extend(cells.into_iter().map(|(_, l)| l));
}

fn import(text: &str, source: &Source) -> Result<Translated<Device>, Fault> {
    check_source(source)?;
    read_back(device_of(text, source)?.0)
}

/// The device a file gives, before the reader of `osd` judges it, and the row each of its controls
/// is read from.
fn device_of(text: &str, source: &Source) -> Result<(Translated<Device>, Vec<usize>), Fault> {
    let (mut identity, mut used) = ((String::new(), String::new()), BTreeSet::new());
    let Rows { entries, from, losses } = read(text, &mut identity, &mut used, &[], None)?;
    let (vendor, name) = identity;
    let mut device = blank_device(name, Some(vendor).filter(|v| !v.is_empty()), source);
    device.cc_params = Some(CcParams { channel: None, entries, remarks: Default::default() });
    Ok((Translated { value: device, lost: losses }, from))
}

/// Adds the controls of `text` to `base`, which keeps its identity and its other blocks; a base
/// before 0.7 is first converted to 0.7, its blocks as the converter gives them.
fn import_into(base: Device, text: &str, source: &Source) -> Result<Translated<Device>, Fault> {
    check_source(source)?;
    // The entries added carry `title`, a field from 0.7: they join a base of 0.7.
    let mut base = crate::base::in_0_7(base)?;
    check_new_id(&base, source)?;
    let mut identity = (base.device.vendor.clone().unwrap_or_default(), base.device.name.clone());
    let mut used = used_addresses(&base);
    let channel = base.cc_params.as_ref().and_then(|c| c.channel);
    let held = ways_of_base(&base);
    let Rows { entries, losses, .. } = read(text, &mut identity, &mut used, &held, channel)?;
    adopt_identity(&mut base, identity);
    base.cc_params.get_or_insert_with(|| CcParams { channel: None, entries: Vec::new(), remarks: Default::default() }).entries.extend(entries);
    base.sources.get_or_insert_with(Vec::new).push(source.clone());
    read_back(Translated { value: base, lost: losses })
}

/// A way of the base `import_into` adds to: its pointer and the messages it claims.
struct Held {
    pointer: String,
    claims: Vec<Claim>,
    way: Way,
}

/// The ways of the controls of a device, those of their possible meanings after their own, which
/// already claim their messages.
fn ways_of_base(base: &Device) -> Vec<Held> {
    let Some(c) = &base.cc_params else { return Vec::new() };
    let mut out = Vec::new();
    for (n, e) in c.entries.iter().enumerate() {
        let channel = e.channel.or(c.channel);
        let held = |at: String, ways: &[Way]| -> Vec<Held> {
            let ways = ways.iter().enumerate();
            ways.map(|(m, w)| Held { pointer: format!("{at}/{m}"), claims: way_claims(w, channel), way: w.clone() }).collect()
        };
        out.extend(held(format!("/cc_params/entries/{n}/ways"), &e.ways));
        for (i, meaning) in e.possible_meanings.iter().flatten().enumerate() {
            let at = format!("/cc_params/entries/{n}/possible_meanings/{i}/ways");
            out.extend(held(at, meaning.ways.as_deref().unwrap_or_default()));
        }
    }
    out
}

/// A message a row takes: its kind and its numbers.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Message {
    kind: &'static str,
    numbers: Vec<i64>,
}

impl Message {
    fn new(kind: &'static str, numbers: [Option<u8>; 2]) -> Self {
        Message { kind, numbers: numbers.into_iter().flatten().map(i64::from).collect() }
    }

    fn claims(&self, channel: Option<u8>) -> Vec<Claim> {
        way_claims(&Way { ctrl_type: self.kind.into(), ctrl_index: Some(self.numbers.clone()), ..Default::default() }, channel)
    }

    /// Whether a way carries this message: the same numbers on the same width. The CSV gives 7
    /// bits to a CC of one number, 14 to a pair and to an NRPN.
    fn is_that_of(&self, way: &Way) -> bool {
        let pair = self.kind == "cc" && self.numbers.len() == 2;
        let bits = if pair || self.kind == "nrpn" { 14 } else { 7 };
        let way_bits = if pair { 14 } else { way.value_bits.unwrap_or(7) };
        way.ctrl_type == self.kind && way.ctrl_index.as_ref() == Some(&self.numbers) && way_bits == bits
    }
}

/// The cells of a row that make its controls, as numbers.
struct Row<'a> {
    line: usize,
    cells: &'a [String],
    cc: Option<u8>,
    cc_lsb: Option<u8>,
    nrpn_msb: Option<u8>,
    nrpn_lsb: Option<u8>,
    cc_bounds: (Option<i64>, Option<i64>),
    nrpn_bounds: (Option<i64>, Option<i64>),
    cc_default: Option<i64>,
    nrpn_default: Option<i64>,
    /// The index of the first earlier row that shows the same value.
    repeats: Option<usize>,
}

impl Row<'_> {
    /// Whether every message number cell of the row is empty.
    fn has_no_message(&self) -> bool {
        [self.cc, self.cc_lsb, self.nrpn_msb, self.nrpn_lsb].iter().all(Option::is_none)
    }

    /// What two rows that show one value have in common: section, name, messages, bounds, defaults
    /// and orientation.
    fn value(&self) -> ([&str; 3], [Option<i64>; 10]) {
        let n = |n: Option<u8>| n.map(i64::from);
        (
            [&self.cells[SECTION], &self.cells[NAME], self.cells[ORIENTATION].trim()],
            [n(self.cc), n(self.cc_lsb), n(self.nrpn_msb), n(self.nrpn_lsb), self.cc_bounds.0, self.cc_bounds.1, self.nrpn_bounds.0, self.nrpn_bounds.1, self.cc_default, self.nrpn_default],
        )
    }

    /// The CC and the NRPN the row takes, each with the range its own bounds columns give.
    fn messages(&self) -> impl Iterator<Item = (Message, Option<[i64; 2]>)> {
        let own = |(lo, hi): (Option<i64>, Option<i64>)| Some([lo?, hi?]);
        let cc = self.cc.map(|_| (Message::new("cc", [self.cc, self.cc_lsb.filter(|_| self.cc_lsb != self.cc)]), own(self.cc_bounds)));
        let nrpn = (self.nrpn_msb.is_some() && self.nrpn_lsb.is_some()).then(|| (Message::new("nrpn", [self.nrpn_msb, self.nrpn_lsb]), own(self.nrpn_bounds)));
        cc.into_iter().chain(nrpn)
    }
}

/// The rows of a file as numbers, each cell judged in the order of the file.
fn parse_rows(records: &[csv::Record]) -> Result<Vec<Row<'_>>, Fault> {
    let mut rows: Vec<Row> = Vec::new();
    for record in records {
        let (line, cells) = (record.line, &record.cells);
        if cells.len() != HEADER.len() {
            return Err(invalid(format!("line {line}"), format!("{} cells, the header has {}", cells.len(), HEADER.len())));
        }
        let row = Row {
            line,
            cells,
            cc: midi_number(cells, line, CC_MSB)?,
            cc_lsb: midi_number(cells, line, CC_LSB)?,
            nrpn_msb: midi_number(cells, line, NRPN_MSB)?,
            nrpn_lsb: midi_number(cells, line, NRPN_LSB)?,
            cc_bounds: bounds(cells, line, CC_MIN, CC_MAX)?,
            nrpn_bounds: bounds(cells, line, NRPN_MIN, NRPN_MAX)?,
            cc_default: number(cells, line, CC_DEFAULT)?,
            nrpn_default: number(cells, line, NRPN_DEFAULT)?,
            repeats: None,
        };
        if row.cc.is_none() && row.cc_lsb.is_some() {
            return Err(invalid(cell_place(line, CC_LSB), "a CC LSB without its CC"));
        }
        rows.push(row);
    }
    let mut first = BTreeMap::new();
    // A row without a message cell is a control of its own: it shows no value again.
    let repeats: Vec<Option<usize>> = rows.iter().enumerate().map(|(n, r)| Some(*first.entry(r.value()).or_insert(n)).filter(|&f| f != n && !r.has_no_message())).collect();
    for (row, repeats) in rows.iter_mut().zip(repeats) {
        row.repeats = repeats;
    }
    Ok(rows)
}

/// The messages that slices separate (spec/0.7.md, the one rule of claims): every row that takes
/// one gives it a range in its own bounds columns, every way of the base on it carries it with a
/// slice, those ranges and slices are pairwise disjoint, and no other message of the file takes one
/// of its CC numbers. Without the base, two rows at least take it. A row that shows a value again
/// does not count.
fn separated(rows: &[Row], base: &[Held], channel: Option<u8>) -> BTreeSet<Message> {
    let mut taking: BTreeMap<Message, Vec<Option<[i64; 2]>>> = BTreeMap::new();
    for (message, range) in rows.iter().filter(|r| r.repeats.is_none()).flat_map(Row::messages) {
        taking.entry(message).or_default().push(range);
    }
    let mut messages_on: BTreeMap<Claim, usize> = BTreeMap::new();
    for claim in taking.keys().flat_map(|m| m.claims(channel)) {
        *messages_on.entry(claim).or_default() += 1;
    }
    let judge = |message: &Message, ranges: &[Option<[i64; 2]>]| {
        let claims = message.claims(channel);
        if claims.iter().any(|c| messages_on[c] > 1) {
            return false;
        }
        let held: Vec<&Held> = base.iter().filter(|h| h.claims.iter().any(|c| claims.contains(c))).collect();
        if held.is_empty() && ranges.len() < 2 {
            return false;
        }
        let slices = held.iter().map(|h| h.way.slice.filter(|_| message.is_that_of(&h.way)));
        let Some(mut all) = slices.chain(ranges.iter().copied()).collect::<Option<Vec<_>>>() else { return false };
        all.sort_unstable();
        all.windows(2).all(|pair| pair[0][1] < pair[1][0])
    };
    taking.into_iter().filter(|(m, ranges)| judge(m, ranges)).map(|(m, _)| m).collect()
}

/// What holds a message a later way cannot take.
enum Holder<'a> {
    Line(usize),
    Base(&'a str),
}

impl Holder<'_> {
    fn reason(&self, kind: &str) -> String {
        let by = match self {
            Holder::Line(line) => format!("the control of line {line}"),
            Holder::Base(pointer) => format!("the way {pointer} of the base"),
        };
        format!("the {kind} is already claimed by {by}: this way is left out")
    }
}

/// A row that shows again the value of the row of `first`, which is a control: each of its text and
/// identity cells that differs is lost.
fn lose_what_differs(losses: &mut Vec<Loss>, row: &Row, first: &Row) {
    for column in [MANUFACTURER, DEVICE, DESCRIPTION, NOTES, USAGE] {
        if row.cells[column] != first.cells[column] {
            let reason = format!("the row shows again the value of line {}: it is one control, which keeps the cells of that line", first.line);
            losses.push(Loss { place: cell_place(row.line, column), reason });
        }
    }
}

/// The manufacturer and the device of a row: an empty cell names nothing, and the first name a
/// row gives is the descriptor's.
fn name_identity(identity: &mut (String, String), row: &Row, losses: &mut Vec<(usize, Loss)>) {
    for (column, known, reason) in [
        (MANUFACTURER, &mut identity.0, "the descriptor names one manufacturer: the first row's"),
        (DEVICE, &mut identity.1, "the descriptor names one device: the first row's"),
    ] {
        let given = &row.cells[column];
        if given.is_empty() {
            continue;
        }
        if known.is_empty() {
            known.clone_from(given);
        } else if known != given {
            lost(losses, row.line, column, reason);
        }
    }
}

fn polarity_of(row: &Row, losses: &mut Vec<(usize, Loss)>) -> Option<Polarity> {
    match row.cells[ORIENTATION].trim() {
        "" => None,
        "0-based" => Some(Polarity::Unipolar),
        "centered" => Some(Polarity::Bipolar),
        _ => {
            lost(losses, row.line, ORIENTATION, "OSD holds `0-based` and `centered`: this word is neither");
            None
        }
    }
}

/// The range of a pair of bounds columns: both are needed, a lone one is lost.
fn range_of(line: usize, (lo, hi): (Option<i64>, Option<i64>), min: usize, max: usize, losses: &mut Vec<(usize, Loss)>) -> Option<[i64; 2]> {
    match (lo, hi) {
        (Some(a), Some(b)) => Some([a, b]),
        (Some(_), None) => {
            lost(losses, line, min, "a range needs both bounds: the maximum is empty");
            None
        }
        (None, Some(_)) => {
            lost(losses, line, max, "a range needs both bounds: the minimum is empty");
            None
        }
        (None, None) => None,
    }
}

/// The losses of a row in the order of its columns, added to those of the file.
fn lose_in_column_order(losses: &mut Vec<Loss>, mut row_losses: Vec<(usize, Loss)>) {
    row_losses.sort_by_key(|(column, _)| *column);
    losses.extend(row_losses.into_iter().map(|(_, l)| l));
}

/// The control of a row, with the ways, default and range its caller gives it: its texts, its
/// section, and an address no other control has, built from section and name, else `fallback`.
fn control_of(row: &Row, polarity: Option<Polarity>, fallback: String, used: &mut BTreeSet<String>) -> CcEntry {
    let cells = row.cells;
    let parts = [slug(&cells[SECTION]), slug(&cells[NAME])];
    let joined: Vec<&str> = parts.iter().map(String::as_str).filter(|s| !s.is_empty()).collect();
    let path = if joined.is_empty() { fallback } else { joined.join("/") };
    // The literal survives the addition of a field: `..Default::default()` closes it.
    #[allow(clippy::needless_update)]
    let entry = CcEntry {
        osc: unique(format!("/{path}"), used),
        title: non_empty(&cells[NAME]),
        description: non_empty(&cells[DESCRIPTION]),
        value_description: non_empty(&cells[USAGE]),
        notes: non_empty(&cells[NOTES]),
        scale: None,
        ways: Vec::new(),
        default: None,
        priority: None,
        step_count: None,
        values: None,
        polarity,
        channel: None,
        section: non_empty(&cells[SECTION]),
        expects: None,
        transform: None,
        transform_reverse: None,
        role: None,
        remarks: Default::default(),
        ..Default::default()
    };
    entry
}

/// The partial control of a row that names a parameter and no message (`ways: []`): one range on
/// the entry, from complete bounds, and one default, the CC cell's before the NRPN cell's.
fn partial_control(row: &Row, identity: &mut (String, String), used: &mut BTreeSet<String>, losses: &mut Vec<Loss>) -> CcEntry {
    let line = row.line;
    let mut row_losses = Vec::new();
    name_identity(identity, row, &mut row_losses);
    let polarity = polarity_of(row, &mut row_losses);
    let cc_range = range_of(line, row.cc_bounds, CC_MIN, CC_MAX, &mut row_losses);
    let nrpn_range = range_of(line, row.nrpn_bounds, NRPN_MIN, NRPN_MAX, &mut row_losses);
    let nrpn_default_alone = row.cc_default.is_none() && row.nrpn_default.is_some();
    // Of two ranges that differ, that of the family of the default is the entry's.
    let range = match (cc_range, nrpn_range) {
        (Some(c), Some(n)) if c != n => {
            let (kept, left) = if nrpn_default_alone { (n, [CC_MIN, CC_MAX]) } else { (c, [NRPN_MIN, NRPN_MAX]) };
            for column in left {
                lost(&mut row_losses, line, column, "a control without a message has one range, that of the family of its default: this one is left");
            }
            Some(kept)
        }
        _ => cc_range.or(nrpn_range),
    };
    if row.cc_default.is_some() && row.nrpn_default.is_some() {
        lost(&mut row_losses, line, NRPN_DEFAULT, "a control has one default: the CC's is taken, the NRPN's is left");
    }
    let column = if nrpn_default_alone { NRPN_DEFAULT } else { CC_DEFAULT };
    let mut default = row.cc_default.or(row.nrpn_default);
    if let (Some(v), Some([lo, hi])) = (default, range) {
        if v < lo || v > hi {
            lost(&mut row_losses, line, column, "the default is outside the range of its control");
            default = None;
        }
    }
    lose_in_column_order(losses, row_losses);
    let mut entry = control_of(row, polarity, "control".to_string(), used);
    (entry.range, entry.default) = (range, default);
    entry
}

/// What the rows of a file give: their controls, the row (0 for the one under the header) each is
/// read from, and the cells lost.
struct Rows {
    entries: Vec<CcEntry>,
    from: Vec<usize>,
    losses: Vec<Loss>,
}

fn read(text: &str, identity: &mut (String, String), used: &mut BTreeSet<String>, base: &[Held], channel: Option<u8>) -> Result<Rows, Fault> {
    let records = csv::parse(text).map_err(|u| invalid(format!("line {}", u.0), "a quoted cell is not closed"))?;
    let Some(head) = records.first() else {
        return Err(invalid("line 1", "the file is empty: the header of the format is missing"));
    };
    if head.cells != HEADER {
        return Err(invalid("line 1", format!("the header is not the format's: {}", HEADER.join(","))));
    }

    let rows = parse_rows(&records[1..])?;
    let separated = separated(&rows, base, channel);
    let mut taken: BTreeMap<Claim, Holder> = BTreeMap::new();
    for held in base {
        for claim in &held.claims {
            taken.entry(*claim).or_insert(Holder::Base(&held.pointer));
        }
    }
    let (mut entries, mut from, mut losses) = (Vec::new(), Vec::new(), Vec::new());
    for (row, parsed) in rows.iter().enumerate() {
        // `from` is in the order of the rows: a row it holds is a control.
        if let Some(first) = parsed.repeats.filter(|first| from.binary_search(first).is_ok()) {
            lose_what_differs(&mut losses, parsed, &rows[first]);
            continue;
        }
        let &Row { line, cells, nrpn_msb, nrpn_lsb, cc_default, nrpn_default, .. } = parsed;
        let (mut cc, mut cc_lsb) = (parsed.cc, parsed.cc_lsb);
        let mut has_nrpn = nrpn_msb.is_some() || nrpn_lsb.is_some();
        if cc.is_none() && !has_nrpn {
            if cells[NAME].is_empty() {
                losses.push(Loss {
                    place: format!("line {line}"),
                    reason: "the row has neither a parameter name nor a CC or an NRPN: it is no control".to_string(),
                });
            } else {
                entries.push(partial_control(parsed, identity, used, &mut losses));
                from.push(row);
            }
            continue;
        }

        let mut row_losses = Vec::new();
        // A 14-bit pair is two distinct numbers: a CC LSB equal to its CC leaves one 7-bit CC.
        if cc.is_some() && cc_lsb == cc {
            lost(&mut row_losses, line, CC_LSB, "a 14-bit pair takes two distinct numbers: the CC is written alone, on 7 bits");
            cc_lsb = None;
        }
        // An NRPN is its MSB and its LSB: half of one is no message.
        if has_nrpn && (nrpn_msb.is_none() || nrpn_lsb.is_none()) {
            let column = if nrpn_msb.is_none() { NRPN_MSB } else { NRPN_LSB };
            lost(&mut row_losses, line, column, "an NRPN needs its MSB and its LSB: this way is left out");
            has_nrpn = false;
            if cc.is_none() {
                drop_row(&mut losses, line, row_losses);
                continue;
            }
        }
        // A message is claimed once, unless slices separate it: a way whose message an earlier
        // control or the base holds is left out. A way admitted on a separated message holds the
        // slice of its range.
        let (mut cc_slice, mut nrpn_slice, mut claimed) = (None, None, Vec::new());
        for (message, range) in parsed.messages() {
            let is_cc = message.kind == "cc";
            let claims = message.claims(channel);
            if separated.contains(&message) {
                *(if is_cc { &mut cc_slice } else { &mut nrpn_slice }) = range;
            } else if let Some(holder) = claims.iter().find_map(|c| taken.get(c)) {
                let (column, kind) = if is_cc { (CC_MSB, "CC") } else { (NRPN_MSB, "NRPN") };
                lost(&mut row_losses, line, column, &holder.reason(kind));
                if is_cc {
                    (cc, cc_lsb) = (None, None);
                } else {
                    has_nrpn = false;
                }
                continue;
            }
            claimed.extend(claims);
        }
        if cc.is_none() && !has_nrpn {
            drop_row(&mut losses, line, row_losses);
            continue;
        }
        for claim in claimed {
            taken.entry(claim).or_insert(Holder::Line(line));
        }
        name_identity(identity, parsed, &mut row_losses);
        let polarity = polarity_of(parsed, &mut row_losses);
        let cc_range = if cc.is_some() {
            range_of(line, parsed.cc_bounds, CC_MIN, CC_MAX, &mut row_losses)
        } else {
            for column in [CC_MIN, CC_MAX] {
                if !cells[column].trim().is_empty() {
                    lost(&mut row_losses, line, column, "the row has no CC for this range");
                }
            }
            None
        };
        let nrpn_range = if has_nrpn {
            range_of(line, parsed.nrpn_bounds, NRPN_MIN, NRPN_MAX, &mut row_losses)
        } else {
            for column in [NRPN_MIN, NRPN_MAX] {
                if !cells[column].trim().is_empty() {
                    lost(&mut row_losses, line, column, "the row has no NRPN for this range");
                }
            }
            None
        };
        // A row with a CC and an NRPN is one control with two ways; the one range a row gives
        // goes to both ways.
        let (cc_range, nrpn_range) = if cc.is_some() && has_nrpn { (cc_range.or(nrpn_range), nrpn_range.or(cc_range)) } else { (cc_range, nrpn_range) };
        // The CSV does not say the width of an NRPN value: the full 14 bits.
        let nrpn_way = has_nrpn.then(|| Way {
            ctrl_type: "nrpn".into(),
            ctrl_index: Some(vec![i64::from(nrpn_msb.unwrap_or_default()), i64::from(nrpn_lsb.unwrap_or_default())]),
            value_bits: Some(14),
            range: nrpn_range,
            slice: nrpn_slice,
            ..Default::default()
        });
        let cc_way = cc.map(|_| Way {
            ctrl_type: "cc".into(),
            ctrl_index: Some([cc, cc_lsb].into_iter().flatten().map(i64::from).collect()),
            value_bits: cc_lsb.map(|_| 14),
            range: cc_range,
            slice: cc_slice,
            ..Default::default()
        });
        // A default goes to the control of its address, when inside that control's scale: its
        // range, else the whole of what its message carries.
        let mut default_of = |default: Option<i64>, column: usize, way: Option<&Way>| {
            let value = default?;
            let Some(way) = way else {
                lost(&mut row_losses, line, column, "no control carries this default: the row has no such address");
                return None;
            };
            let [lo, hi] = way.scale();
            if value < lo || value > hi {
                let reason = match way.range {
                    Some(_) => "the default is outside the range of its control",
                    None => "the default is outside the scale of its control",
                };
                lost(&mut row_losses, line, column, reason);
                return None;
            }
            Some(value)
        };
        let cc_default = default_of(cc_default, CC_DEFAULT, cc_way.as_ref());
        let nrpn_default = default_of(nrpn_default, NRPN_DEFAULT, nrpn_way.as_ref());
        // One control has one default, in the space of its first way's range.
        // A lone default in the NRPN cell makes the NRPN the first way when the ranges differ, or
        // when there is none and the default does not fit 7 bits.
        let mut nrpn_first = false;
        let (cc_default, nrpn_default) = match (cc.is_some() && has_nrpn, cc_default, nrpn_default) {
            (true, None, Some(v)) if !nrpn_default_comes_first(cc_range, nrpn_range, v) => (Some(v), None),
            (true, None, Some(v)) => {
                nrpn_first = true;
                (None, Some(v))
            }
            (true, _, Some(_)) => {
                lost(&mut row_losses, line, NRPN_DEFAULT, "a control has one default, in the space of its first way: the NRPN's is left");
                (cc_default, None)
            }
            _ => (cc_default, nrpn_default),
        };
        lose_in_column_order(&mut losses, row_losses);

        // The CC is the first way, the NRPN the way after it; a row with an NRPN alone has it first.
        let mut ways: Vec<Way> = cc_way.into_iter().chain(nrpn_way).collect();
        if nrpn_first {
            ways.reverse();
        }
        let fallback = match cc {
            Some(n) => format!("cc-{n}"),
            None => format!("nrpn-{}-{}", nrpn_msb.map_or(String::new(), |n| n.to_string()), nrpn_lsb.map_or(String::new(), |n| n.to_string())),
        };
        let default = cc_default.or(nrpn_default);
        // The default is in the space of the first way's range: when another way is more precise,
        // that range is the scale the control is read in.
        let scale = default.and_then(|_| {
            let first = ways[0].scale();
            let rest = ways[1..].iter().map(|w| w.scale()[1]).max();
            rest.is_some_and(|r| r > first[1]).then_some(first)
        });
        let mut entry = control_of(parsed, polarity, fallback, used);
        (entry.scale, entry.ways, entry.default) = (scale, ways, default);
        entries.push(entry);
        from.push(row);
    }

    Ok(Rows { entries, from, losses })
}

// ---- export -----------------------------------------------------------------------------

fn put<T: ToString>(row: &mut [String], column: usize, value: Option<T>) {
    if let Some(v) = value {
        row[column] = v.to_string();
    }
}

fn gone(losses: &mut Vec<Loss>, place: String, reason: &str) {
    losses.push(Loss { place, reason: reason.to_string() });
}

/// Why the credit, of `sources` and of `midi_of_sources`, is lost.
const NO_CREDIT_PLACE: &str = "the CSV has no column for the credit or the licence of the sources";

/// Why the import of the CSV written does not give a field back, by its pointer; `added`: the
/// descriptor given does not hold it.
fn why_not_back(pointer: &str, added: bool) -> String {
    let field = pointer.rsplit('/').next().unwrap_or_default();
    let reason = match field {
        _ if pointer.starts_with("/device/name") || pointer.starts_with("/device/vendor") => "a row names the device and its manufacturer: the import reads none from a file without a row it takes",
        "osc_prefix" => "the CSV has no column for it: the import builds the prefix from the name of the device",
        "osc" => "the CSV has no column for an address: the import builds it from the section and the name",
        "title" if added => "the row needs a name: the export writes the address, which the import reads as the title",
        "value_bits" => "the CSV has no column for the width of a value: the import writes 14 bits for a 14-bit CC pair or an NRPN, none for a CC of one number",
        "range" if added => "the import adds this range, read from the bounds columns: one range of a row goes to both ways",
        "slice" if !added => "the import writes a slice only on a message that several controls share by disjoint ranges, and it is that range",
        "range" | "scale" | "default" => "the bounds and default columns do not give it back as it is",
        _ if added => "the import of the CSV adds it: the descriptor given does not hold it",
        _ if pointer.starts_with("/cc_params/entries/") && pointer.matches('/').count() == 3 => "no row of the file comes back as this control at this place",
        _ if pointer.starts_with("/cc_params") => "the CSV has no column for it",
        _ if pointer == "/midi_of_sources" => NO_CREDIT_PLACE,
        _ => "the CSV carries controls only",
    };
    reason.to_string()
}

/// What each row came back as: the row of index `n` holds the control of that index, with the
/// ways `rows[n]`; `from` holds the row each control of `back` was read from.
fn became(rows: &[Vec<(usize, &str)>], back: &Device, from: &[usize]) -> Became {
    let controls = back.cc_params.iter().flat_map(|c| &c.entries).zip(from).enumerate();
    let controls = controls.map(|(k, (entry, &row))| {
        let at = |kind: &str| entry.ways.iter().position(|w| w.ctrl_type == kind);
        let ways = rows[row].iter().filter_map(|&(given, kind)| Some((given, at(kind)?))).collect();
        Control { given: row, back: k, ways }
    });
    Became { controls: controls.collect(), commands: Vec::new() }
}

fn export(resolved: &Resolved) -> Result<Translated<String>, Fault> {
    let d = &resolved.device;
    if d.sources.as_ref().is_none_or(|s| s.is_empty()) {
        return Err(fault(
            FaultKind::NoSources,
            "/sources",
            "a device without sources is not written: its credit and licence cannot be",
        ));
    }
    let mut losses = Vec::new();
    let mut out = csv::line(&HEADER);
    gone(&mut losses, "/sources".to_string(), NO_CREDIT_PLACE);
    if d.identity.as_ref().is_some_and(|i| i.manufacturer_id.is_some()) {
        gone(&mut losses, "/identity/manufacturerId".to_string(), "the CSV has no column for it");
    }
    // The losses of the order of the ways of a control: they say the order only, and join the list
    // after the comparison, so that none of them stands for a field the control loses.
    let mut reordered = Vec::new();
    // The ways each row holds, by control: the way given and its kind.
    let mut rows: Vec<Vec<(usize, &str)>> = Vec::new();

    if let Some(cc) = &d.cc_params {
        for (n, e) in cc.entries.iter().enumerate() {
            let at = |field: &str| format!("/cc_params/entries/{n}/{field}");
            lose_what_no_export_carries(e, n, &mut losses);
            let mut row = vec![String::new(); HEADER.len()];
            row[MANUFACTURER] = d.device.vendor.clone().unwrap_or_default();
            row[DEVICE] = d.device.name.clone();
            row[SECTION] = e.section.clone().unwrap_or_default();
            row[NAME] = e.title.clone().unwrap_or_else(|| e.osc.clone());
            row[DESCRIPTION] = e.description.clone().unwrap_or_default();
            row[NOTES] = e.notes.clone().unwrap_or_default();
            row[USAGE] = e.value_description.clone().unwrap_or_default();
            // The row holds the first way with a CC and the first way with an NRPN; any other way
            // is a loss at its pointer.
            let ways = &e.ways;
            let index = |w: &Way, n: usize| w.ctrl_index.as_ref().and_then(|i| i.get(n)).copied();
            let cc_at = ways.iter().position(|w| w.ctrl_type == "cc");
            let nrpn_at = ways.iter().position(|w| w.ctrl_type == "nrpn");
            for (m, w) in ways.iter().enumerate() {
                if Some(m) != cc_at && Some(m) != nrpn_at {
                    let reason = match w.ctrl_type.as_str() {
                        "cc" | "nrpn" => "the row holds one CC way and one NRPN way: this way has no column".to_string(),
                        kind => format!("the row holds a CC way and an NRPN way: a {kind} message has no column"),
                    };
                    gone(&mut losses, at(&format!("ways/{m}")), &reason);
                }
            }
            let (cc_way, nrpn_way) = (cc_at.map(|m| &ways[m]), nrpn_at.map(|m| &ways[m]));
            rows.push([(cc_at, "cc"), (nrpn_at, "nrpn")].into_iter().filter_map(|(m, kind)| Some((m?, kind))).collect());
            if let Some(w) = cc_way {
                put(&mut row, CC_MSB, index(w, 0));
                put(&mut row, CC_LSB, index(w, 1));
            }
            // Where the loss of the width of the NRPN way goes, once the bounds of the row are known.
            let width_loss_at = losses.len();
            if let Some(w) = nrpn_way {
                put(&mut row, NRPN_MSB, index(w, 0));
                put(&mut row, NRPN_LSB, index(w, 1));
            }
            put(&mut row, ORIENTATION, e.polarity.map(|o| if o == Polarity::Bipolar { "centered" } else { "0-based" }));
            // The ranges of the row. The import gives the one range of a row to both ways: when
            // one way alone has a range and the message of the other implies another scale, both
            // scales are written.
            // A control without a way has its range on the entry: its row writes it in the CC
            // columns.
            let entry_range = e.range.filter(|_| ways.is_empty());
            let (mut cc_range, mut nrpn_range) = (cc_way.and_then(|w| w.range).or(entry_range), nrpn_way.and_then(|w| w.range));
            if let (Some(c), Some(n)) = (cc_way, nrpn_way) {
                if c.range.is_some() != n.range.is_some() && c.scale() != n.scale() {
                    (cc_range, nrpn_range) = (Some(c.scale()), Some(n.scale()));
                }
            }
            // The CSV has no column for the order of the ways: the import puts the CC first, except
            // when a default in the NRPN column makes the NRPN first ([`nrpn_default_comes_first`]).
            let mut order_kept = false;
            if let Some(v) = e.default {
                // The default is in the reference scale of the control. It goes, as the way carries
                // it, to the column of the way whose scale is the reference one: the NRPN's when its
                // scale differs from the CC's, else the CC's (the import puts the CC first).
                let reference = e.reference_scale();
                let cc_scale = cc_way.map(Way::scale);
                // The way that gives the reference scale is the first way of that scale.
                let reference_at = ways.iter().position(|w| w.scale() == reference);
                // The import gives the one range of a row to both ways.
                let nrpn_column_keeps_order = nrpn_default_comes_first(cc_range.or(nrpn_range), nrpn_range.or(cc_range), v);
                let shared = cc_scale == Some(reference) && reference_at == nrpn_at && !nrpn_column_keeps_order;
                let (in_cc, in_nrpn) = (reference_at == cc_at || shared, reference_at == nrpn_at);
                if ways.is_empty() {
                    // The import reads the default of such a row on its range.
                    if entry_range.is_some_and(|r| r == reference) {
                        row[CC_DEFAULT] = v.to_string();
                    } else {
                        gone(&mut losses, at("default"), "the row of a control without a way gives a default on its range: this one has another scale, or no range");
                    }
                } else if in_cc && reference_at.is_some() {
                    row[CC_DEFAULT] = v.to_string();
                } else if in_nrpn && reference_at.is_some() {
                    row[NRPN_DEFAULT] = v.to_string();
                    // Alone on its row, an NRPN of 7 bits without a range gets no bounds, and
                    // the import reads it on 14 bits.
                    if cc_way.is_none() && nrpn_way.is_some_and(|w| w.value_bits != Some(14) && w.range.is_none()) {
                        gone(&mut losses, at("default"), "the CSV does not say the width of an NRPN value: the import reads this default on the scale 0..16383, not 0..127");
                    }
                    // A default up to 127 alone beside a CC, with no range on the row, would
                    // come back on the CC: the ranges the ways imply are written, which differ,
                    // so the import puts the NRPN first and the default keeps its scale.
                    if let (Some(c), Some(n)) = (cc_way, nrpn_way) {
                        if c.range.is_none() && n.range.is_none() && !nrpn_default_comes_first(None, None, v) {
                            (cc_range, nrpn_range) = (Some(c.scale()), Some(n.scale()));
                        }
                    }
                    if cc_way.is_some() {
                        order_kept = nrpn_at < cc_at;
                        if cc_at < nrpn_at {
                            gone(&mut reordered, format!("/cc_params/entries/{n}"), "the CSV does not say the order of the ways: the default in the NRPN column makes the import put the NRPN first");
                        }
                    }
                } else if cc_way.is_some() || nrpn_way.is_some() {
                    gone(&mut losses, at("default"), "the default is in the reference scale of a way that is neither the CC nor the NRPN written: no column carries it");
                } else {
                    gone(&mut losses, at("default"), "the entry has neither a CC nor an NRPN to give the default to");
                }
            }
            // The CSV does not say the width of an NRPN value: the import reads 14 bits. No range
            // is added for 7 bits: on a way of 14 bits, 0..127 would send the data LSB alone.
            if let Some(m) = nrpn_at.filter(|&m| ways[m].value_bits != Some(14)) {
                let mut reason = "the CSV has no column for the width of a value: the import reads this NRPN on 14 bits (data MSB and LSB)".to_string();
                // The import gives the one range of a row to both ways.
                if cc_range.is_none() && nrpn_range.is_none() {
                    reason.push_str(", and its scale becomes 0..16383");
                }
                losses.insert(width_loss_at, Loss { place: at(&format!("ways/{m}/value_bits")), reason });
            }
            // A range the two ways share is written once, in the CC columns, unless the NRPN way
            // holds a slice: the import reads a slice from the columns of its own message.
            let nrpn_sliced = nrpn_way.is_some_and(|w| w.slice.is_some());
            let nrpn_range = nrpn_range.filter(|r| nrpn_sliced || cc_range != Some(*r));
            for (range, min, max) in [(cc_range, CC_MIN, CC_MAX), (nrpn_range, NRPN_MIN, NRPN_MAX)] {
                if let Some([lo, hi]) = range {
                    row[min] = lo.to_string();
                    row[max] = hi.to_string();
                }
            }
            if let (Some(c), Some(r)) = (cc_at, nrpn_at) {
                if r < c && !order_kept {
                    gone(&mut reordered, format!("/cc_params/entries/{n}"), "the CSV does not say the order of the ways: the import puts the CC first");
                }
            }
            let cells: Vec<&str> = row.iter().map(String::as_str).collect();
            out.push_str(&csv::line(&cells));
        }
    }

    // Every field the CSV read back does not give is named.
    let back = device_of(&out, &Source::default()).ok();
    let became = back.as_ref().map_or_else(Became::default, |(t, lines)| became(&rows, &t.value, lines));
    let as_written = crate::losses::name_what_does_not_come_back(d, back.map(|(t, _)| t.value), &became, &mut losses, why_not_back);
    losses.append(&mut reordered);
    crate::losses::in_the_order_of(d, as_written, &mut losses);
    Ok(Translated { value: out, lost: losses })
}
