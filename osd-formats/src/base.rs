//! A device before 0.7 said in 0.7 by the converter chain of `osd`: the base `import_into` joins a
//! file to, and the one form each export and its credit read.

use crate::losses::under;
use crate::{unsaid_field, Fault, FaultKind, Loss, Translated};
use osd::{Descriptor, Device, Kind, Resolved, Version};
use serde_json::{Map, Value};
use std::borrow::Cow;
use std::collections::HashSet;

/// `resolved` in the one form every export and its credit read: a device before 0.7 as its
/// conversion to 0.7 ([`in_0_7`]), one of 0.7, and one the chain refuses, as it is typed.
pub(crate) fn read_form(resolved: &Resolved) -> Cow<'_, Resolved> {
    if resolved.device.schema >= Some(Version::V0_7) {
        return Cow::Borrowed(resolved);
    }
    let Ok(device) = in_0_7(resolved.device.clone()) else { return Cow::Borrowed(resolved) };
    Cow::Owned(Resolved { device, files: resolved.files.clone(), capabilities: resolved.capabilities.clone(), inherited: resolved.inherited.clone() })
}

/// Writes `resolved`, read in [`read_form`], by `write`, the export of a format. The places of the
/// losses read in that form, but for what no way of a control of a converted device says, named at
/// its field of the device given ([`name_unsaid`]).
pub(crate) fn export(resolved: &Resolved, write: fn(&Resolved) -> Result<Translated<String>, Fault>) -> Result<Translated<String>, Fault> {
    let converted = match read_form(resolved) {
        Cow::Borrowed(given) => return write(given),
        Cow::Owned(converted) => converted,
    };
    let mut translated = write(&converted)?;
    name_unsaid(&resolved.device, &converted.device, &mut translated.lost);
    name_kept_at_given(&resolved.device, &converted.device, &mut translated.lost);
    name_removed(&resolved.device, &mut translated.lost);
    Ok(translated)
}

/// Moves each loss said at a field of a control of `converted` to the control of `given` that
/// carries that field, when one alone does: a field the conversion keeps is lost at its place in
/// the descriptor given, whatever rank the grouping of controls gives it.
fn name_kept_at_given(given: &Device, converted: &Device, lost: &mut Vec<Loss>) {
    let (before, after) = (entries(given), entries(converted));
    let ranks = ranks(&before, &after);
    for loss in lost.iter_mut() {
        let Some(rest) = loss.place.strip_prefix("/cc_params/entries/") else { continue };
        let Some((m, field)) = rest.split_once('/') else { continue };
        let Ok(m) = m.parse::<usize>() else { continue };
        let top = field.split('/').next().unwrap_or(field);
        let mut holders = before.iter().enumerate().filter(|(n, was)| ranks.get(*n) == Some(&Some(m)) && was.contains_key(top));
        if let (Some((n, _)), None) = (holders.next(), holders.next()) {
            loss.place = format!("/cc_params/entries/{n}/{field}");
        }
    }
    // A format that loses `/cc_params` whole names the reverse transform of a control the grouping
    // moved to another rank too, with the reason of the block: its pointer in the descriptor given
    // is then no pointer of the converted one.
    let Some(block) = lost.iter().find(|l| l.place == "/cc_params").map(|l| l.reason.clone()) else { return };
    for (n, _) in before.iter().enumerate().filter(|(n, was)| was.contains_key("transform_reverse") && ranks.get(*n) != Some(&Some(*n))) {
        let place = format!("/cc_params/entries/{n}/transform_reverse");
        if !lost.iter().any(|l| l.place == place) {
            lost.push(Loss { place, reason: block.clone() });
        }
    }
}

/// Names in `lost`, at its pointer in `given`, each field the chain of `osd` removes from a device
/// before 0.7 ([`osd::removed_by_convert`]) that `given` carries, once, even when the format loses a block holding it.
fn name_removed(given: &Device, lost: &mut Vec<Loss>) {
    let text = osd::write(&Descriptor::Device(Box::new(given.clone())));
    let Ok(pointers) = osd::removed_by_convert(&text, Kind::Device) else { return };
    for pointer in pointers {
        if lost.iter().any(|l| l.place == pointer) {
            continue;
        }
        lost.push(Loss { place: pointer, reason: "version 0.7 no longer carries this field: it is not written".to_string() });
    }
}

/// The field of the block of NRPN numbers a control before 0.7 may write beside its messages.
const BLOCK: &str = "nrpn_lsb_range";

/// Names in `lost`, the losses of the export of `converted`, each field no way of a control of
/// `given` says ([`osd::CcEntry::fields_no_way_says`]), at the rank of the control in `given`. Such
/// a control holds notes the conversion adds (`_incomplete`, `_range` for a range no way takes, and
/// `_nrpn_lsb_range` for a block no way takes): the fields take the place of their losses, or follow
/// the last loss of the control when the format names none. A format that loses `/cc_params` whole
/// names nothing more.
fn name_unsaid(given: &Device, converted: &Device, lost: &mut Vec<Loss>) {
    let Some(table) = &given.cc_params else { return };
    // A block no way takes beside whole messages is lost as the conversion says it.
    let unsaid: Vec<(usize, Vec<String>)> = table
        .entries
        .iter()
        .enumerate()
        .map(|(n, e)| (n, e.fields_no_way_says()))
        .filter(|(_, fields)| fields.iter().any(|f| f != BLOCK))
        .collect();
    if unsaid.is_empty() || lost.iter().any(|l| l.place == "/cc_params") {
        return;
    }
    let (before, after) = (entries(given), entries(converted));
    let ranks = ranks(&before, &after);
    // From the last control: a loss moved to a rank of `given` is never taken for that of a control
    // handled after it.
    for (n, mut fields) in unsaid.into_iter().rev() {
        let (Some(was), Some(&Some(m))) = (before.get(n), ranks.get(n)) else { continue };
        let Some(is) = after.get(m) else { continue };
        let entry = format!("/cc_params/entries/{m}");
        let added = |note: &str| -> Vec<String> { is.keys().filter(|k| k.starts_with(note) && !was.contains_key(*k)).map(|k| format!("{entry}/{k}")).collect() };
        let mut notes = added("_incomplete");
        if fields.iter().any(|f| f == "range") {
            notes.extend(added("_range"));
        }
        let mut blocks = added("_nrpn_lsb_range");
        if is.contains_key(BLOCK) {
            blocks.push(format!("{entry}/{BLOCK}"));
        }

        // The block keeps the reason the format gives, at its field of the control given.
        let mut named = false;
        for loss in lost.iter_mut().filter(|l| blocks.contains(&l.place)) {
            loss.place = format!("/cc_params/entries/{n}/{BLOCK}");
            named = true;
        }
        // A block the conversion put on a way, or lost with the whole control, is said there.
        if named || blocks.is_empty() || lost.iter().any(|l| l.place == entry) {
            fields.retain(|f| f != BLOCK);
        }

        let of_a_note = |l: &Loss| notes.iter().any(|note| under(&l.place, note));
        let at = lost.iter().position(of_a_note);
        lost.retain(|l| !of_a_note(l));
        let at = at.unwrap_or_else(|| after_the_control(lost, m));
        let repeats = was.get("cc").is_some_and(|cc| was.get("cc_lsb") == Some(cc));
        lost.splice(at..at, fields.iter().map(|field| match (field.as_str(), repeats) {
            ("cc_lsb", true) => Loss {
                place: format!("/cc_params/entries/{n}/cc_lsb"),
                reason: "the cc_lsb repeats the cc: the control is a plain CC and the repeat is not written".to_string(),
            },
            _ => unsaid_field(n, field),
        }));
    }
}

/// Where what follows the losses of the control `m` goes in `lost`: after its last loss, else before
/// the first loss of a later control, else at the end.
fn after_the_control(lost: &[Loss], m: usize) -> usize {
    let rank = |l: &Loss| l.place.strip_prefix("/cc_params/entries/").and_then(|rest| rest.split('/').next()?.parse::<usize>().ok());
    let last = lost.iter().rposition(|l| rank(l) == Some(m)).map(|at| at + 1);
    last.or_else(|| lost.iter().position(|l| rank(l).is_some_and(|k| k > m))).unwrap_or(lost.len())
}

/// The controls of `cc_params` as `osd` writes them.
fn entries(device: &Device) -> Vec<Map<String, Value>> {
    let text = osd::write(&Descriptor::Device(Box::new(device.clone())));
    let doc: Value = serde_json::from_str(&text).expect("a written device is JSON");
    let list = doc.pointer("/cc_params/entries").and_then(Value::as_array);
    list.into_iter().flatten().map(|e| e.as_object().cloned().unwrap_or_default()).collect()
}

/// For each control of `before`, its rank in `after`, its conversion: that of the control of its
/// address, or of the one that holds the address among its possible meanings, under the note `_osc`.
fn ranks(before: &[Map<String, Value>], after: &[Map<String, Value>]) -> Vec<Option<usize>> {
    // The places of `after` that hold an address, each taken once: (rank, meaning).
    let mut taken = HashSet::new();
    before
        .iter()
        .map(|was| {
            let address = was.get("osc");
            let mut places = after.iter().enumerate().flat_map(|(m, is)| match is.get("possible_meanings").and_then(Value::as_array) {
                Some(meanings) => meanings.iter().enumerate().filter(|(_, meaning)| meaning.get("_osc") == address).map(|(k, _)| (m, k)).collect(),
                None if is.get("osc") == address => vec![(m, 0)],
                None => Vec::new(),
            });
            places.find(|place| taken.insert(*place)).map(|(m, _)| m)
        })
        .collect()
}

/// `base` in 0.7. A base of an earlier version is written and converted by [`osd::convert_to`],
/// which judges the converted text by the reader; that text is read back to obtain the typed
/// [`Device`]. A base of 0.7 is read back too, and comes back as it is.
pub(crate) fn in_0_7(base: Device) -> Result<Device, Fault> {
    if base.schema >= Some(Version::V0_7) {
        let text = osd::write(&Descriptor::Device(Box::new(base.clone())));
        osd::read(&text, Kind::Device).map_err(|f| refused(f, "does not read in version 0.7"))?;
        return Ok(base);
    }
    let text = osd::write(&Descriptor::Device(Box::new(base)));
    let converted = osd::convert_to(&text, Kind::Device, Version::V0_7).map_err(not_convertible)?;
    match osd::read(&converted, Kind::Device).map_err(not_convertible)? {
        Descriptor::Device(d) => Ok(*d),
        _ => unreachable!("a text read as a device is a device"),
    }
}

fn not_convertible(f: osd::Fault) -> Fault {
    refused(f, "does not convert to version 0.7")
}

/// The refusal of `osd`, at the pointer it gives in the base given, saying what the base does
/// not do.
fn refused(f: osd::Fault, why: &str) -> Fault {
    Fault {
        kind: FaultKind::NotConvertible,
        place: f.pointer,
        rule: format!("the base descriptor {why}: {}", f.rule),
    }
}
