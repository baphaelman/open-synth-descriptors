//! The REAPER bank file (`.reabank`): its importer and its exporter. The rules are those of the
//! REAPER User Guide 6.81 (§ 13.47 and § 13.39), which it cites and does not copy: a text file
//! where a `Bank MSB LSB name` line opens a bank and each line after it, until the next bank, is
//! a program, its number then its name; `//` opens a comment. The fate of each line is in
//! docs/reabank.md.

use crate::importer::check_source;
use crate::losses::{lose_all_but, segment, typed, Became};
use crate::{credit_to_carry, Contract, Fault, FaultKind, Loss, Translated};
use osd::{Device, Resolved, Source};
use serde_json::{json, Map, Value};

pub(crate) const CONTRACT: Contract = Contract {
    name: "reabank",
    media_type: "text/plain",
    extension: "reabank",
    import,
    export,
    import_into: None,
};

const SCHEMA_URL: &str = "https://w3id.org/osd/0.7/device.schema.json";

/// The name of the device the import writes: a bank file names none.
const DEVICE_NAME: &str = "REAPER bank device";

/// The highest Program Change number.
const LAST_PC: i64 = 127;

fn invalid(place: impl Into<String>, rule: impl Into<String>) -> Fault {
    Fault { kind: FaultKind::InvalidFile, place: place.into(), rule: rule.into() }
}

fn loss(losses: &mut Vec<Loss>, place: impl Into<String>, reason: impl Into<String>) {
    losses.push(Loss { place: place.into(), reason: reason.into() });
}

/// The first word of `text` and what follows it, without the spaces between them.
fn first_word(text: &str) -> (&str, &str) {
    let text = text.trim_start();
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    (&text[..end], text[end..].trim_start())
}

/// A whole number from 0 to 127.
fn seven_bits(word: &str) -> Option<i64> {
    word.parse::<i64>().ok().filter(|v| (0..=LAST_PC).contains(v))
}

/// The name the export writes for the program at `place` of a bank, and the one the import
/// reads as no name of its own: the bank's name and the number the device shows.
fn program_name(bank: &str, number: i64) -> String {
    format!("{bank} {number}")
}

// ---- import -----------------------------------------------------------------------------

/// A bank as the file gives it: the line that opens it, its select, its name and its programs
/// (line, number, name).
struct Opened<'a> {
    line: usize,
    msb: i64,
    lsb: i64,
    name: &'a str,
    programs: Vec<(usize, i64, &'a str)>,
}

fn import(text: &str, source: &Source) -> Result<Translated<Device>, Fault> {
    check_source(source)?;
    let mut imported = device_of(text)?;
    imported.value.sources = Some(vec![source.clone()]);
    Ok(imported)
}

/// The device a file gives, without a source.
fn device_of(text: &str) -> Result<Translated<Device>, Fault> {
    let mut losses = Vec::new();
    let opened = read(text.strip_prefix('\u{feff}').unwrap_or(text), &mut losses)?;
    let mut banks = Vec::new();
    for (n, bank) in opened.iter().enumerate() {
        if let Some(b) = bank_of(n + 1, bank, &mut losses) {
            banks.push(b);
        }
    }
    let mut doc = Map::new();
    doc.insert("$schema".into(), json!(SCHEMA_URL));
    doc.insert("device".into(), json!({"name": DEVICE_NAME, "osc_prefix": "/reaper-bank-device"}));
    if !banks.is_empty() {
        doc.insert("programs".into(), json!({"banks": banks}));
    }
    let read = osd::read(&Value::Object(doc).to_string(), osd::Kind::Device)
        .map_err(|f| invalid("line 1", format!("the file does not make a device descriptor: {} at {}", f.rule, f.pointer)))?;
    let osd::Descriptor::Device(device) = read else {
        return Err(invalid("line 1", "the import does not make a device"));
    };
    Ok(Translated { value: *device, lost: losses })
}

/// The banks of the file, each with its programs; what is no bank and no program is lost at its
/// line.
fn read<'a>(text: &'a str, losses: &mut Vec<Loss>) -> Result<Vec<Opened<'a>>, Fault> {
    let mut banks: Vec<Opened> = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let content = raw.trim();
        if content.is_empty() {
            continue;
        }
        if let Some(comment) = content.strip_prefix("//") {
            if !comment.trim().is_empty() {
                loss(losses, format!("line {line}"), "a comment is a note for the reader of the file: the descriptor has no place for it, and the source given to the import is the credit");
            }
            continue;
        }
        let (word, rest) = first_word(content);
        if word.eq_ignore_ascii_case("bank") {
            let (msb, rest) = first_word(rest);
            let (lsb, name) = first_word(rest);
            let (Some(msb), Some(lsb)) = (seven_bits(msb), seven_bits(lsb)) else {
                return Err(invalid(format!("line {line}"), "a Bank line gives the MSB and the LSB of the Bank Select, each a whole number from 0 to 127, then the name of the bank"));
            };
            banks.push(Opened { line, msb, lsb, name, programs: Vec::new() });
            continue;
        }
        match word.parse::<i64>() {
            Ok(number) if (0..=LAST_PC).contains(&number) => match banks.last_mut() {
                Some(bank) => bank.programs.push((line, number, rest)),
                None => loss(losses, format!("line {line}"), "a program before the first Bank line belongs to no bank"),
            },
            Ok(_) => loss(losses, format!("line {line}"), "a program is numbered by its Program Change, from 0 to 127: this number is not one"),
            Err(_) => loss(losses, format!("line {line}"), "the line is no comment, no Bank line and no program: it is not read"),
        }
    }
    Ok(banks)
}

/// The bank of the descriptor that `bank`, the `n`th of the file, gives; none when it holds no
/// program.
fn bank_of(n: usize, bank: &Opened, losses: &mut Vec<Loss>) -> Option<Value> {
    let at = format!("line {}", bank.line);
    let name = if bank.name.is_empty() {
        loss(losses, &at, format!("the bank has no name: \"Bank {n}\" is written, the descriptor needs one"));
        format!("Bank {n}")
    } else {
        bank.name.to_string()
    };
    let Some(&(_, first_pc, _)) = bank.programs.first() else {
        loss(losses, &at, "a bank with no program: the descriptor's bank holds at least one program");
        return None;
    };
    for (place, &(line, number, program)) in bank.programs.iter().enumerate() {
        let place = place as i64;
        if number != first_pc + place {
            loss(losses, format!("line {line}"), "the programs of a bank follow one another from the first: this one does not");
        }
        if program != program_name(&name, 1 + place) {
            loss(losses, format!("line {line}"), "the descriptor does not name its programs: a program is named by its bank and its number");
        }
    }
    Some(json!({"name": name, "msb": bank.msb, "lsb": bank.lsb, "size": bank.programs.len(), "first_pc": first_pc}))
}

// ---- export -----------------------------------------------------------------------------

/// Why the credit, of `sources` and of `midi_of_sources`, is lost as a field.
const NO_CREDIT_FIELD: &str = "a bank file has no field for a credit or a licence: it goes in a comment of the file";

/// Why a block other than the banks is lost.
const BANKS_ONLY: &str = "a bank file holds the banks of programs only";

/// One line of text: a line break becomes a space.
fn one_line(text: &str) -> String {
    text.replace(['\r', '\n'], " ")
}

fn export(resolved: &Resolved) -> Result<Translated<String>, Fault> {
    let d = &resolved.device;
    if d.sources.as_ref().is_none_or(|s| s.is_empty()) {
        return Err(Fault { kind: FaultKind::NoSources, place: "/sources".into(), rule: "a device without sources is not written: its credit and licence cannot be".into() });
    }
    // The form of 0.7, also for a device the chain of `osd` refuses.
    let doc: Value = typed(d);
    let mut losses = Vec::new();
    loss(&mut losses, "/sources", NO_CREDIT_FIELD);
    if let Some(top) = doc.as_object() {
        for key in top.keys().filter(|k| !["$schema", "device", "programs", "sources"].contains(&k.as_str())) {
            let reason = if key == "midi_of_sources" { NO_CREDIT_FIELD } else { BANKS_ONLY };
            loss(&mut losses, format!("/{}", segment(key)), reason);
        }
    }
    if let Some(info) = doc.get("device").and_then(Value::as_object) {
        for key in info.keys() {
            loss(&mut losses, format!("/device/{}", segment(key)), format!("a bank file names no device: the import names it \"{DEVICE_NAME}\""));
        }
    }
    if let Some(p) = &d.programs {
        if p.program_change == Some(Some(false)) {
            loss(&mut losses, "/programs/program_change", "a bank file recalls a program by its Program Change: the device's choice not to send one is not said");
        }
        lose_all_but(&doc, "/programs", &["banks"], "a bank file names banks and programs: nothing for how a recall is made", &mut losses);
    }

    let mut text = String::new();
    for line in credit_to_carry(resolved, &losses) {
        for part in line.lines() {
            text.push_str(&format!("// {part}\n"));
        }
    }
    let banks = d.programs.as_ref().map(|p| p.banks.iter().flatten().flatten().collect::<Vec<_>>()).unwrap_or_default();
    for (n, b) in banks.iter().enumerate() {
        let carried = ["name", "msb", "lsb", "size", "first_pc", "first_number"];
        lose_all_but(&doc, &format!("/programs/banks/{n}"), &carried, "a Bank line holds a Bank Select and a name, a program its Program Change and a name: nothing for it", &mut losses);
        let name = one_line(&b.name);
        text.push_str(&format!("Bank {} {} {name}\n", b.msb.unwrap_or(0), b.lsb.unwrap_or(0)));
        let first_pc = i64::from(b.first_pc.unwrap_or(0));
        let first_number = b.first_number.unwrap_or(1);
        for place in 0..b.size {
            let pc = first_pc + place;
            if pc > LAST_PC {
                break;
            }
            text.push_str(&format!("{pc} {}\n", program_name(&name, first_number + place)));
        }
    }

    // Every field the file read back does not give is named: each bank is a Bank line, in order.
    let back = device_of(&text).ok().map(|t| t.value);
    let as_written = crate::losses::name_what_does_not_come_back(d, back, &Became::default(), &mut losses, why_not_back);
    crate::losses::in_the_order_of(d, as_written, &mut losses);
    Ok(Translated { value: text, lost: losses })
}

/// Why a field the bank file read back does not give is lost.
fn why_not_back(pointer: &str, added: bool) -> String {
    let in_a_bank = pointer.starts_with("/programs/banks/");
    let reason = match pointer.rsplit('/').next().unwrap_or_default() {
        "msb" | "lsb" if in_a_bank && added => "a Bank line holds an MSB and an LSB: the export writes 0 for the one the bank does not have",
        "first_pc" if in_a_bank && added => "a bank file numbers each program by its Program Change: the export numbers from 0 the programs of a bank with no first_pc",
        "size" if in_a_bank => "a bank file numbers programs from 0 to 127: the programs after 127 are not written",
        "first_number" if in_a_bank => "a bank file numbers a program by its Program Change alone: the number the device shows is only in the names the export writes, which the import does not read",
        "name" if in_a_bank => "a bank file holds the name of a bank on one line, without the spaces around it, and the import names a bank with no name after its rank",
        _ if pointer == "/programs" || pointer == "/programs/banks" => "the descriptor has no bank with a program: the export writes no Bank line, and the import gives no bank",
        _ if added => "the import of the bank file adds it: the descriptor given does not hold it",
        _ => "a bank file has no place for it",
    };
    reason.to_string()
}
