//! A `midi_of` file of 0.7 declares the `midi_in` its device sends beyond its target's (9.3, 23.9,
//! 23.37 and 23.39 of `spec/0.7.md`): the resolved list is the target's types in their order, then
//! those of the file that the target lacks, in theirs.
//
// @lit spec/0.7.md spec/proposals/** schemas/0.7/device.schema.json conformance/0.7/** conformance/optional.json

use crate::common;

use osd::{Descriptor, FaultKind, Kind, Resolved, Version};
use serde_json::{json, Value};
use std::collections::BTreeMap;

type Catalogue = BTreeMap<String, String>;

const CC_04: &str = "/cc/{num} {value} {channel}";
const NOTE_ON_04: &str = "/note/on {note} {velocity} {channel}";

fn address(version: &str, kind: &str) -> String {
    format!("https://w3id.org/osd/{version}/{kind}.schema.json")
}

/// A device of `version`, with `midi_in` when given.
fn device(version: &str, midi_in: Option<Value>) -> Value {
    let mut doc = json!({"$schema": address(version, "device"), "device": {"name": "Synth", "osc_prefix": "/synth"}});
    if let Some(m) = midi_in {
        doc["midi_in"] = m;
    }
    doc
}

fn follows(version: &str, midi_in: Option<Value>, target: &str) -> Value {
    let mut doc = device(version, midi_in);
    doc["midi_of"] = json!(target);
    doc
}

fn catalogue(files: &[(&str, Value)]) -> Catalogue {
    files.iter().map(|(id, v)| (id.to_string(), v.to_string())).collect()
}

fn midi_in_of(r: &Resolved) -> Value {
    let text = osd::write(&Descriptor::Device(Box::new(r.device.clone())));
    serde_json::from_str::<Value>(&text).unwrap()["midi_in"].clone()
}

fn resolved_midi_in(files: &Catalogue) -> Value {
    midi_in_of(&osd::resolve("acme/a", files).unwrap_or_else(|f| panic!("{f}")))
}

/// The `midi_in` of a 0.7 file holding `own` over a 0.7 target holding `target`.
fn joined(target: Option<Value>, own: Option<Value>) -> Value {
    resolved_midi_in(&catalogue(&[("acme/a", follows("0.7", own, "acme/b")), ("acme/b", device("0.7", target))]))
}

fn refused_in(got: Result<Resolved, osd::Fault>, file: &str) {
    let f = got.expect_err("refused");
    assert_eq!((f.kind, f.file.as_deref(), f.pointer.as_str()), (FaultKind::UnknownField, Some(file), "/midi_in"), "{f}");
}

// ---- the join ----

#[test]
fn a_midi_of_file_of_0_7_adds_its_types_after_those_of_its_target() {
    assert_eq!(joined(Some(json!(["note_on", "cc"])), Some(json!(["pitchbend"]))), json!(["note_on", "cc", "pitchbend"]));
}

#[test]
fn the_targets_order_is_kept_then_the_files_new_types_in_their_order_none_twice() {
    let got = joined(Some(json!(["pitchbend", "cc", "note_on"])), Some(json!(["program_change", "cc", "aftertouch", "pitchbend", "note_off"])));
    assert_eq!(got, json!(["pitchbend", "cc", "note_on", "program_change", "aftertouch", "note_off"]));
}

#[test]
fn a_file_that_repeats_only_types_of_its_target_leaves_the_targets_list() {
    assert_eq!(joined(Some(json!(["cc", "note_on"])), Some(json!(["note_on", "cc"]))), json!(["cc", "note_on"]));
}

#[test]
fn a_target_without_midi_in_gives_the_files_one() {
    assert_eq!(joined(None, Some(json!(["program_change", "cc"]))), json!(["program_change", "cc"]));
    assert_eq!(joined(None, Some(json!([]))), json!([]));
}

#[test]
fn an_empty_target_list_is_filled_with_the_files_types() {
    assert_eq!(joined(Some(json!([])), Some(json!(["cc", "note_on"]))), json!(["cc", "note_on"]));
}

#[test]
fn an_empty_midi_in_of_a_midi_of_file_adds_and_removes_nothing() {
    assert_eq!(joined(Some(json!(["cc", "note_on"])), Some(json!([]))), json!(["cc", "note_on"]));
}

#[test]
fn a_midi_of_file_without_midi_in_keeps_its_targets() {
    assert_eq!(joined(Some(json!(["cc", "note_on"])), None), json!(["cc", "note_on"]));
    assert_eq!(joined(None, None), Value::Null);
}

#[test]
fn on_a_chain_the_union_is_made_at_each_link() {
    let files = catalogue(&[
        ("acme/a", follows("0.7", Some(json!(["program_change", "note_on", "aftertouch"])), "acme/b")),
        ("acme/b", follows("0.7", Some(json!(["pitchbend", "cc"])), "acme/c")),
        ("acme/c", device("0.7", Some(json!(["cc", "note_on"])))),
    ]);
    assert_eq!(resolved_midi_in(&files), json!(["cc", "note_on", "pitchbend", "program_change", "aftertouch"]));
}

#[test]
fn a_link_without_midi_in_passes_the_union_on() {
    let files = catalogue(&[
        ("acme/a", follows("0.7", Some(json!(["pitchbend"])), "acme/b")),
        ("acme/b", follows("0.7", None, "acme/c")),
        ("acme/c", follows("0.7", Some(json!(["cc"])), "acme/d")),
        ("acme/d", device("0.7", None)),
    ]);
    assert_eq!(resolved_midi_in(&files), json!(["cc", "pitchbend"]));
}

#[test]
fn the_midi_in_of_a_0_7_file_joins_the_list_of_a_0_5_or_0_6_target() {
    for version in ["0.5", "0.6"] {
        let files = catalogue(&[
            ("acme/a", follows("0.7", Some(json!(["note_off", "cc"])), "acme/b")),
            ("acme/b", device(version, Some(json!(["cc", "note_on"])))),
        ]);
        assert_eq!(resolved_midi_in(&files), json!(["cc", "note_on", "note_off"]), "target of {version}");
    }
}

#[test]
fn the_midi_in_of_a_0_7_file_joins_the_types_of_the_addresses_of_a_0_4_target() {
    let target = json!({"device": {"name": "Synth", "osc_prefix": "/synth"}, "midi_in": {"note_on": NOTE_ON_04, "cc": CC_04}});
    let files = catalogue(&[("acme/a", follows("0.7", Some(json!(["pitchbend", "cc"])), "acme/b")), ("acme/b", target)]);
    assert_eq!(resolved_midi_in(&files), json!(["note_on", "cc", "pitchbend"]));
}

#[test]
fn the_midi_in_of_a_0_7_middle_link_joins_an_older_end_of_chain_under_a_0_7_file() {
    let files = catalogue(&[
        ("acme/a", follows("0.7", Some(json!(["pitchbend"])), "acme/b")),
        ("acme/b", follows("0.7", Some(json!(["note_off"])), "acme/c")),
        ("acme/c", device("0.6", Some(json!(["cc"])))),
    ]);
    assert_eq!(resolved_midi_in(&files), json!(["cc", "note_off", "pitchbend"]));
}

#[test]
fn a_midi_of_file_of_0_7_with_a_type_twice_is_refused_in_its_own_file() {
    let files = catalogue(&[("acme/a", follows("0.7", Some(json!(["cc", "cc"])), "acme/b")), ("acme/b", device("0.7", None))]);
    let f = osd::resolve("acme/a", &files).expect_err("refused");
    assert_eq!((f.kind, f.file.as_deref(), f.pointer.as_str()), (FaultKind::BadValue, Some("acme/a"), "/midi_in"), "{f}");
}

// ---- older files ----

#[test]
fn a_midi_of_file_before_0_7_with_midi_in_is_refused_whatever_its_target() {
    for (own, midi_in) in [("0.5", json!(["cc"])), ("0.6", json!(["cc"])), ("0.6", json!([]))] {
        for target in ["0.5", "0.6", "0.7"] {
            if own == "0.6" || target != "0.7" {
                let files = catalogue(&[
                    ("acme/a", follows(own, Some(midi_in.clone()), "acme/b")),
                    ("acme/b", device(target, Some(json!(["note_on"])))),
                ]);
                refused_in(osd::resolve("acme/a", &files), "acme/a");
            }
        }
    }
}

#[test]
fn a_0_6_file_with_midi_in_under_a_0_7_file_of_the_chain_is_refused_in_its_own_file() {
    for top in [None, Some(json!(["pitchbend"]))] {
        let files = catalogue(&[
            ("acme/a", follows("0.7", top, "acme/b")),
            ("acme/b", follows("0.6", Some(json!(["cc"])), "acme/c")),
            ("acme/c", device("0.7", None)),
        ]);
        refused_in(osd::resolve("acme/a", &files), "acme/b");
    }
}

#[test]
fn a_0_6_midi_of_file_converted_to_0_7_changes_only_its_schema_and_then_resolves_with_the_union() {
    let old = follows("0.6", Some(json!(["pitchbend", "cc"])), "acme/b");
    let text = osd::convert_to(&old.to_string(), Kind::Device, Version::V0_7).unwrap_or_else(|f| panic!("{f}"));
    let mut want = old.clone();
    want["$schema"] = json!(address("0.7", "device"));
    assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), want);

    let target = device("0.7", Some(json!(["cc"])));
    let mut files = catalogue(&[("acme/a", old), ("acme/b", target)]);
    refused_in(osd::resolve("acme/a", &files), "acme/a");
    files.insert("acme/a".into(), text);
    assert_eq!(resolved_midi_in(&files), json!(["cc", "pitchbend"]));
}

// ---- assemblies ----

fn firmware(kind: &str, midi: &str) -> Value {
    json!({"$schema": address("0.7", "firmware"), "name": "F", "version": "1.0", "kind": kind,
        "targets": [{"device": {"descriptor": "acme/synth", "vendor": "Acme", "model": "Synth"}, "midi": {"descriptor": midi}}]})
}

/// The assembly `acme/build`: the stock MIDI `stock`, then one module per MIDI file given.
fn assembly(stock: Value, modules: &[(&str, Value)]) -> Catalogue {
    let pins: Vec<Value> = modules.iter().map(|(n, _)| json!({"module": format!("acme/{n}"), "version": "1.0"})).collect();
    let build = json!({"$schema": address("0.7", "assembly"), "stock": {"firmware": "acme/stock", "version": "1.0"}, "modules": pins});
    let mut files = catalogue(&[("acme/build", build), ("acme/stock", firmware("firmware", "acme/synth")), ("acme/synth", stock)]);
    for (name, midi) in modules {
        files.insert(format!("acme/{name}"), firmware("module", &format!("acme/{name}-midi")).to_string());
        files.insert(format!("acme/{name}-midi"), midi.to_string());
    }
    files
}

fn module(version: &str, midi_in: Option<Value>) -> Value {
    follows(version, midi_in, "acme/synth")
}

fn assembled(files: &Catalogue) -> Value {
    midi_in_of(&osd::resolve_assembly("acme/build", None, files).unwrap_or_else(|f| panic!("{f}")))
}

#[test]
fn the_midi_in_of_each_module_joins_the_midi_accumulated_in_the_listed_order() {
    let first = ("a", module("0.7", Some(json!(["program_change", "note_on"]))));
    let second = ("b", module("0.7", Some(json!(["pitchbend", "program_change", "note_off"]))));
    let stock = || device("0.7", Some(json!(["cc", "note_on"])));
    assert_eq!(assembled(&assembly(stock(), &[first.clone(), second.clone()])), json!(["cc", "note_on", "program_change", "pitchbend", "note_off"]));
    assert_eq!(assembled(&assembly(stock(), &[second, first])), json!(["cc", "note_on", "pitchbend", "program_change", "note_off"]));
}

#[test]
fn a_module_without_midi_in_or_with_an_empty_one_keeps_the_midi_in_accumulated() {
    let modules = [("a", module("0.7", Some(json!(["pitchbend"])))), ("b", module("0.7", None)), ("c", module("0.7", Some(json!([]))))];
    assert_eq!(assembled(&assembly(device("0.7", Some(json!(["cc"]))), &modules)), json!(["cc", "pitchbend"]));
}

#[test]
fn a_module_gives_its_midi_in_to_a_stock_that_has_none_or_is_older() {
    let modules = [("a", module("0.7", Some(json!(["pitchbend", "cc"]))))];
    assert_eq!(assembled(&assembly(device("0.7", None), &modules)), json!(["pitchbend", "cc"]));
    assert_eq!(assembled(&assembly(device("0.6", Some(json!(["cc"]))), &modules)), json!(["cc", "pitchbend"]));
}

#[test]
fn a_0_6_module_midi_file_with_midi_in_is_refused_in_that_file() {
    let files = assembly(device("0.7", Some(json!(["cc"]))), &[("a", module("0.6", Some(json!(["pitchbend"]))))]);
    refused_in(osd::resolve_assembly("acme/build", None, &files), "acme/a-midi");
}

// ---- the text, the schema, the cases and the proposal ----

fn text(path: &str) -> String {
    std::fs::read_to_string(common::repo().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The section of the text of 0.7 whose heading starts with `### <number> `.
fn section(number: &str) -> String {
    let spec = text("spec/0.7.md");
    let from = spec.find(&format!("\n### {number} ")).unwrap_or_else(|| panic!("no section {number}")) + 1;
    let body = &spec[from..];
    let to = body[4..].find("\n##").map_or(body.len(), |i| i + 4);
    body[..to].to_string()
}

const RESOLVE_CASES: [&str; 11] = [
    "midi-of-midi-in-union",
    "midi-of-midi-in-on-a-target-without-midi-in",
    "midi-of-midi-in-absent-keeps-the-target-one",
    "midi-of-midi-in-empty-adds-nothing",
    "midi-of-chain-midi-in-union-at-each-link",
    "midi-of-0-7-midi-in-on-0-6-target",
    "midi-of-0-7-midi-in-on-0-5-target",
    "midi-of-0-7-midi-in-on-0-4-target",
    "midi-of-chain-0-6-midi-in-under-a-0-7-file-refused",
    "midi-of-0-6-midi-in-converted-to-0-7",
    "assembly-modules-midi-in-union",
];

const CONVERT_CASE: &str = "0-6-midi-of-file-with-midi-in-changes-only-its-schema";

#[test]
fn the_text_of_0_7_names_each_case_of_the_midi_in_of_a_midi_of_file() {
    let rule = section("23.9");
    let all = [rule.clone(), section("23.37"), section("23.39")].concat();
    let cited = |s: &str| s.lines().filter(|l| l.starts_with("Cases:")).collect::<Vec<_>>().join(" ");
    for name in RESOLVE_CASES {
        let where_ = if name.starts_with("assembly-") { cited(&all) } else { cited(&rule) };
        assert!(where_.contains(&format!("`0.7/resolve/{name}`")), "no section names {name}: {where_}");
    }
    assert!(cited(&rule).contains(&format!("`0.7/convert/{CONVERT_CASE}`")), "23.9 does not name {CONVERT_CASE}");
}

#[test]
fn the_rule_of_a_midi_of_file_admits_midi_in_and_binds_every_resolving_reader() {
    let rule = section("23.9");
    assert!(rule.lines().any(|l| l.contains("0.7") && l.contains("MAY") && l.contains("`midi_in`")), "23.9 does not admit midi_in in 0.7:\n{rule}");
    assert!(rule.lines().any(|l| l.contains("MUST") && l.contains("`midi_in`")), "23.9 states no MUST on midi_in:\n{rule}");
    assert!(rule.contains("x-osd-extension"), "23.9 does not say the join holds whether or not the extension is read:\n{rule}");
}

#[test]
fn the_section_of_midi_in_sends_a_midi_of_file_to_the_rule_that_joins_it() {
    let said = section("9.3");
    assert!(said.contains("`midi_of`") && said.contains("23.9"), "9.3 does not say what the key writes in a midi_of file:\n{said}");
}

#[test]
fn the_schema_of_0_7_says_a_midi_of_file_adds_its_types_to_its_targets() {
    let schema: Value = serde_json::from_str(&text("schemas/0.7/device.schema.json")).unwrap();
    let said = schema["properties"]["midi_in"]["description"].as_str().unwrap();
    assert!(said.contains("midi_of") && said.to_lowercase().contains("add"), "{said}");
}

#[test]
fn none_of_the_cases_of_the_join_is_optional() {
    let optional = text("conformance/optional.json");
    for name in RESOLVE_CASES {
        assert!(common::repo().join("conformance/0.7/resolve").join(name).join("case.json").is_file(), "{name}");
        assert!(!optional.contains(&format!("0.7/resolve/{name}\"")), "{name} is listed as optional");
    }
}

#[test]
fn a_draft_proposal_carries_the_change_of_the_sections_9_3_and_23_9() {
    let drafts: Vec<String> = std::fs::read_dir(common::repo().join("spec/proposals"))
        .unwrap()
        .map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap())
        .filter(|t| ["`midi_in`", "`midi_of`", "9.3", "23.9"].iter().all(|w| t.split("## Why").next().unwrap().contains(w)))
        .collect();
    assert_eq!(drafts.len(), 1, "one proposal says in `What it changes` the change of 9.3 and 23.9 on `midi_in` and `midi_of`");
    let draft = &drafts[0];
    for heading in text("spec/proposals/TEMPLATE.md").lines().filter(|l| l.starts_with("## ")) {
        assert!(draft.lines().any(|l| l == heading), "the proposal lacks {heading}");
    }
    assert!(draft.contains("- State: `draft`"), "the proposal is not a draft");
    assert!(draft.contains("0.7"), "the proposal does not name the version it changes");
}
