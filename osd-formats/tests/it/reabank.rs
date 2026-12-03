//! The REAPER bank file (`.reabank`, docs/reabank.md): a `Bank MSB LSB name` line opens a bank,
//! each line after it is a program, its number then its name, and `//` opens a comment. The
//! import gives the banks of `programs`, the export writes them back, and the import of the file
//! exported gives the same names.

use crate::common::{device_from, resolved, source};
use osd_formats::{export, import, FaultKind, Format, Loss};
use serde_json::{json, Value};

/// A file with two banks, a comment and programs named by the file.
const FILE: &str = "// The Trundler, its factory and user banks\n\
Bank 0 0 Factory\n\
0 Strings\n\
1 Brass\n\
\n\
Bank 1 5 User\n\
0 User 1\n\
1 User 2\n\
2 User 3\n";

/// The JSON of a device as `osd` writes it.
fn json_of(d: &osd::Device) -> Value {
    serde_json::from_str(&osd::write(&osd::Descriptor::Device(Box::new(d.clone())))).unwrap()
}

/// A device of 0.7 holding the block `programs` given, with a source.
fn device(programs: Value) -> osd::Resolved {
    let doc = json!({
        "$schema": "https://w3id.org/osd/0.7/device.schema.json",
        "sources": [{"type": "community-re", "url": "https://example.org/d", "author": "Dee", "license": "CC-BY-4.0"}],
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
        "programs": programs,
    });
    resolved(device_from(&doc.to_string()))
}

/// The lines of a file that are no comment.
fn body(text: &str) -> Vec<&str> {
    text.lines().filter(|l| !l.starts_with("//")).collect()
}

fn places(lost: &[Loss]) -> Vec<&str> {
    lost.iter().map(|l| l.place.as_str()).collect()
}

fn reason_at<'a>(lost: &'a [Loss], place: &str) -> &'a str {
    lost.iter().find(|l| l.place == place).map(|l| l.reason.as_str()).unwrap_or_else(|| panic!("no loss at {place}: {lost:?}"))
}

#[test]
fn the_format_is_named_reabank_and_writes_plain_text_under_its_extension() {
    assert_eq!(Format::Reabank.name(), "reabank");
    assert_eq!(Format::Reabank.media_type(), "text/plain");
    assert_eq!(Format::Reabank.extension(), "reabank");
    assert!(!Format::Reabank.imports_into());
}

#[test]
fn each_bank_line_becomes_a_bank_of_programs_with_its_select_its_size_and_its_first_program_change() {
    let t = import(FILE, Format::Reabank, &source()).expect("imports");
    assert_eq!(
        json_of(&t.value)["programs"],
        json!({"banks": [
            {"name": "Factory", "msb": 0, "lsb": 0, "size": 2, "first_pc": 0},
            {"name": "User", "msb": 1, "lsb": 5, "size": 3, "first_pc": 0},
        ]})
    );
    assert_eq!(t.value.device.name, "REAPER bank device");
    assert_eq!(t.value.sources, Some(vec![source()]));
}

#[test]
fn the_import_names_the_comment_and_each_name_of_a_program_the_descriptor_cannot_hold() {
    let t = import(FILE, Format::Reabank, &source()).expect("imports");
    // The User programs bear the names the descriptor gives them: no loss.
    assert_eq!(places(&t.lost), ["line 1", "line 3", "line 4"]);
    assert!(t.lost[0].reason.contains("comment"), "{:?}", t.lost[0]);
    assert!(t.lost[1].reason.contains("does not name its programs"), "{:?}", t.lost[1]);
}

#[test]
fn the_export_writes_a_bank_line_and_a_line_per_program_after_the_credit_in_comments() {
    let d = device(json!({"banks": [
        {"name": "Factory", "msb": 0, "lsb": 0, "size": 2, "first_pc": 0},
        {"name": "User", "msb": 1, "lsb": 5, "size": 3, "first_pc": 10, "first_number": 101},
    ]}));
    let t = export(&d, Format::Reabank).expect("exports");
    assert_eq!(body(&t.value), ["Bank 0 0 Factory", "0 Factory 1", "1 Factory 2", "Bank 1 5 User", "10 User 101", "11 User 102", "12 User 103"]);
    let credit: Vec<&str> = t.value.lines().filter(|l| l.starts_with("// ")).collect();
    assert_eq!(credit, ["// Dee, https://example.org/d, CC-BY-4.0 (community-re)"]);
    assert_eq!(reason_at(&t.lost, "/sources"), "a bank file has no field for a credit or a licence: it goes in a comment of the file");
    assert!(places(&t.lost).contains(&"/programs/banks/1/first_number"), "{:?}", t.lost);
    assert!(!places(&t.lost).iter().any(|p| p.starts_with("/programs/banks/0")), "{:?}", t.lost);
}

#[test]
fn the_import_of_the_file_exported_gives_the_same_names() {
    let first = import(FILE, Format::Reabank, &source()).expect("imports");
    let written = export(&resolved(first.value.clone()), Format::Reabank).expect("exports");
    let again = import(&written.value, Format::Reabank, &source()).expect("imports the export");
    assert_eq!(json_of(&again.value)["programs"], json_of(&first.value)["programs"]);
    let rewritten = export(&resolved(again.value), Format::Reabank).expect("exports again");
    assert_eq!(body(&rewritten.value), body(&written.value));
    // Only the comment of the credit is lost on the way back: every program has its name again.
    assert!(again.lost.iter().all(|l| l.reason.contains("comment")), "{:?}", again.lost);
}

#[test]
fn the_export_names_what_a_bank_line_and_its_programs_cannot_say() {
    let d = device(json!({"program_change": false, "notes": "n", "banks": [
        {"name": "A", "size": 2, "display": "A01-A02", "channel": 3, "writable": false},
        {"name": "B", "msb": 2, "size": 4, "first_pc": 126},
    ]}));
    let t = export(&d, Format::Reabank).expect("exports");
    assert_eq!(body(&t.value), ["Bank 0 0 A", "0 A 1", "1 A 2", "Bank 2 0 B", "126 B 1", "127 B 2"]);
    for place in [
        "/programs/program_change",
        "/programs/notes",
        "/programs/banks/0/msb",
        "/programs/banks/0/lsb",
        "/programs/banks/0/first_pc",
        "/programs/banks/0/display",
        "/programs/banks/0/channel",
        "/programs/banks/0/writable",
        "/programs/banks/1/lsb",
        "/programs/banks/1/size",
    ] {
        assert_eq!(places(&t.lost).iter().filter(|p| **p == place).count(), 1, "{place}: {:?}", t.lost);
    }
    assert!(reason_at(&t.lost, "/programs/banks/0/msb").contains("writes 0"));
    assert!(reason_at(&t.lost, "/programs/banks/1/size").contains("after 127"));
    assert!(!places(&t.lost).contains(&"/programs/banks/1/msb"), "{:?}", t.lost);
}

#[test]
fn the_export_names_every_block_but_the_banks_and_the_device_it_does_not_name() {
    let mut d = device(json!({"banks": [{"name": "A", "msb": 0, "lsb": 0, "size": 1, "first_pc": 0}]}));
    d.device.triggers = Some(osd::Triggers { entries: vec![], remarks: Default::default() });
    let t = export(&d, Format::Reabank).expect("exports");
    for place in ["/device/name", "/device/vendor", "/device/osc_prefix", "/triggers"] {
        assert!(places(&t.lost).contains(&place), "{place}: {:?}", t.lost);
    }
}

#[test]
fn a_device_without_sources_is_not_exported() {
    let mut d = device(json!({"banks": [{"name": "A", "size": 1}]}));
    d.device.sources = None;
    let f = export(&d, Format::Reabank).expect_err("refused");
    assert_eq!(f.kind, FaultKind::NoSources);
    assert_eq!(f.place, "/sources");
}

#[test]
fn a_bank_line_without_two_numbers_from_0_to_127_is_refused_at_its_line() {
    for line in ["Bank 0 A", "Bank 128 0 A", "Bank -1 0 A", "Bank"] {
        let f = import(&format!("// x\n{line}\n0 P\n"), Format::Reabank, &source()).expect_err(line);
        assert_eq!(f.kind, FaultKind::InvalidFile, "{line}");
        assert_eq!(f.place, "line 2", "{line}");
    }
}

#[test]
fn what_is_no_bank_and_no_program_of_a_bank_is_lost_at_its_line() {
    let text = "0 Orphan\nbank 3 4 Low\n128 Too far\nhello there\n0 A\n2 B\nBank 0 1\nBank 0 2 Empty\n";
    let t = import(text, Format::Reabank, &source()).expect("imports");
    // A Bank line is read whatever the case of its word; the bank with no program is not written.
    assert_eq!(
        json_of(&t.value)["programs"],
        json!({"banks": [{"name": "Low", "msb": 3, "lsb": 4, "size": 2, "first_pc": 0}]})
    );
    let reasons: Vec<(&str, &str)> = t.lost.iter().map(|l| (l.place.as_str(), l.reason.as_str())).collect();
    let at = |line: &str, word: &str| assert!(reasons.iter().any(|(p, r)| *p == line && r.contains(word)), "{line} {word}: {reasons:?}");
    at("line 1", "belongs to no bank");
    at("line 3", "from 0 to 127");
    at("line 4", "not read");
    at("line 6", "follow one another");
    at("line 7", "no name");
    at("line 7", "no program");
    at("line 8", "no program");
}

#[test]
fn a_file_with_windows_line_ends_and_a_byte_order_mark_reads_as_the_same_banks() {
    let windows = format!("\u{feff}{}", FILE.replace('\n', "\r\n"));
    let a = import(FILE, Format::Reabank, &source()).expect("imports");
    let b = import(&windows, Format::Reabank, &source()).expect("imports");
    assert_eq!(json_of(&b.value), json_of(&a.value));
    assert_eq!(b.lost, a.lost);
}

#[test]
fn a_file_without_a_bank_gives_a_device_without_programs() {
    let t = import("// nothing here\n", Format::Reabank, &source()).expect("imports");
    assert!(t.value.programs.is_none());
}
