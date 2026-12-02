//! A control whose `cc_lsb` is its `cc` (0.4 to 0.6) names one message, the CC of that number:
//! toward 0.7 it is the same control as with the `cc` alone, its way of 7 bits, and the repeated
//! `cc_lsb` is kept in the note `_incomplete` (`spec/0.7.md` 5.3.3). A reading of an older version
//! gives it that way too and writes its fields back as they were.

// @lit spec/0.7.md

use crate::common::{self, reference_0_6};

use osd::{Descriptor, Fault, FaultKind, Kind, Version};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const ALL: [Version; 3] = [Version::V0_4, Version::V0_5, Version::V0_6];
const FLAT: [Version; 2] = [Version::V0_4, Version::V0_5];

/// `body` as a device of `version`; a 0.4 text states no `$schema`.
fn of_version(version: Version, mut body: Value) -> Value {
    if body.get("device").is_none() {
        body["device"] = json!({"name": "T", "osc_prefix": "/t"});
    }
    if version != Version::V0_4 {
        body["$schema"] = json!(format!("https://w3id.org/osd/{}/device.schema.json", version.name()));
    }
    body
}

fn controls(version: Version, entries: Vec<Value>) -> Value {
    of_version(version, json!({"cc_params": {"channel": 0, "entries": entries}}))
}

fn with(mut base: Value, more: &Value) -> Value {
    for (k, v) in more.as_object().unwrap() {
        base[k.as_str()] = v.clone();
    }
    base
}

fn to_0_7(doc: &Value) -> Result<String, Fault> {
    osd::convert_to(&doc.to_string(), Kind::Device, Version::V0_7)
}

/// The 0.7 document of `doc`, checked to read as 0.7, to validate against the 0.7 schema, to
/// convert to itself and to be written back as it is.
#[track_caller]
fn converted(doc: &Value) -> Value {
    let out = to_0_7(doc).unwrap_or_else(|f| panic!("{f}\n{doc}"));
    let value: Value = serde_json::from_str(&out).unwrap();
    let read = osd::read_as(&out, Kind::Device, Version::V0_7).unwrap_or_else(|f| panic!("{f}\n{out}"));
    assert_eq!(common::Schemas::load("0.7").check(Kind::Device, &value), None, "{out}");
    assert_eq!(osd::convert_to(&out, Kind::Device, Version::V0_7).as_deref(), Ok(out.as_str()), "converting the result changes it");
    assert_eq!(serde_json::from_str::<Value>(&osd::write(&read)).unwrap(), value, "the writing changes it");
    value
}

#[track_caller]
fn converted_entry(version: Version, entry: &Value) -> Value {
    converted(&controls(version, vec![entry.clone()]))["cc_params"]["entries"][0].clone()
}

fn cc(n: u8) -> Value {
    json!({"ctrlType": "cc", "ctrlIndex": [n]})
}

fn nrpn(msb: u8, lsb: u8) -> Value {
    json!({"ctrlType": "nrpn", "ctrlIndex": [msb, lsb], "value_bits": 14})
}

/// A control `/a` of the CC `n` whose `cc_lsb` is `n` too, with the fields of `more`.
fn equal(n: u8, more: &Value) -> Value {
    with(json!({"osc": "/a", "cc": n, "cc_lsb": n}), more)
}

fn read(doc: &Value) -> Descriptor {
    osd::read(&doc.to_string(), Kind::Device).unwrap_or_else(|f| panic!("{f}\n{doc}"))
}

fn entries_of(d: &Descriptor) -> &[osd::CcEntry] {
    match d {
        Descriptor::Device(d) => &d.cc_params.as_ref().unwrap().entries,
        _ => panic!("a device"),
    }
}

// ---- the way and the note

#[test]
fn a_cc_lsb_equal_to_its_cc_converts_to_a_cc_way_of_one_number_and_a_note_from_each_version() {
    for version in ALL {
        for n in [0, 32, 127] {
            let want = json!({"osc": "/a", "ways": [cc(n)], "_incomplete": [{"cc_lsb": n}]});
            assert_eq!(converted_entry(version, &equal(n, &json!({}))), want, "{} CC {n}", version.name());
        }
    }
}

#[test]
fn the_range_of_a_control_of_equal_numbers_is_on_its_way_and_not_in_the_note() {
    for version in ALL {
        for range in [json!([0, 127]), json!([3, 9]), json!([0, 16383])] {
            let mut way = cc(32);
            way["range"] = range.clone();
            let want = json!({"osc": "/a", "ways": [way], "_incomplete": [{"cc_lsb": 32}]});
            assert_eq!(converted_entry(version, &equal(32, &json!({"range": range}))), want, "{}", version.name());
        }
    }
}

#[test]
fn the_direction_of_a_control_of_equal_numbers_is_on_its_way() {
    let entry = equal(32, &json!({"range": [0, 3], "transmit": "none", "recognize": "absolute"}));
    let mut way = cc(32);
    way = with(way, &json!({"range": [0, 3], "transmit": "none", "recognize": "absolute"}));
    assert_eq!(converted_entry(Version::V0_6, &entry), json!({"osc": "/a", "ways": [way], "_incomplete": [{"cc_lsb": 32}]}));
}

#[test]
fn an_element_of_also_of_equal_numbers_gives_its_way_with_its_range_and_notes_and_a_note() {
    let entry = json!({"osc": "/a", "cc": 7, "also": [{"cc": 32, "cc_lsb": 32, "range": [0, 100], "_why": {"a": [1]}}]});
    let way = with(cc(32), &json!({"range": [0, 100], "_why": {"a": [1]}}));
    let want = json!({"osc": "/a", "ways": [cc(7), way], "_incomplete": [{"cc_lsb": 32}]});
    assert_eq!(converted_entry(Version::V0_6, &entry), want);
}

#[test]
fn the_note_keeps_the_order_of_the_flat_fields_then_of_also() {
    let entry = equal(32, &json!({"also": [
        {"nrpn_msb": 1, "value_bits": 14}, {"cc": 5, "cc_lsb": 5}, {"cc_lsb": 40, "range": [0, 50]}
    ]}));
    let want = json!({"osc": "/a", "ways": [cc(32), cc(5)], "_incomplete": [
        {"cc_lsb": 32}, {"nrpn_msb": 1, "value_bits": 14}, {"cc_lsb": 5}, {"cc_lsb": 40, "range": [0, 50]}
    ]});
    assert_eq!(converted_entry(Version::V0_6, &entry), want);
    let entry = json!({"osc": "/a", "cc_lsb": 40, "also": [{"cc": 5, "cc_lsb": 5}]});
    let want = json!({"osc": "/a", "ways": [cc(5)], "_incomplete": [{"cc_lsb": 40}, {"cc_lsb": 5}]});
    assert_eq!(converted_entry(Version::V0_6, &entry), want);
}

#[test]
fn a_control_that_mixes_a_cc_of_equal_numbers_with_an_nrpn_or_an_rpn_gives_the_cc_way_of_one_number() {
    for version in FLAT {
        for (kind, msb, lsb) in [("nrpn", "nrpn_msb", "nrpn_lsb"), ("rpn", "rpn_msb", "rpn_lsb")] {
            let entry = equal(32, &json!({msb: 1, lsb: 2, "range": [0, 9]}));
            let first = with(cc(32), &json!({"range": [0, 9]}));
            let second = json!({"ctrlType": kind, "ctrlIndex": [1, 2], "value_bits": 14, "range": [0, 9]});
            let want = json!({"osc": "/a", "ways": [first, second], "_incomplete": [{"cc_lsb": 32}]});
            assert_eq!(converted_entry(version, &entry), want, "{} {entry}", version.name());
        }
        let entry = equal(32, &json!({"nrpn_msb": 1, "range": [0, 9]}));
        let way = with(cc(32), &json!({"range": [0, 9]}));
        let want = json!({"osc": "/a", "ways": [way], "_incomplete": [{"cc_lsb": 32}, {"nrpn_msb": 1, "range": [0, 9]}]});
        assert_eq!(converted_entry(version, &entry), want, "{} {entry}", version.name());
    }
}

#[test]
fn the_note_of_a_cc_lsb_equal_to_its_cc_takes_the_first_free_key_and_the_text_keeps_its_own() {
    for version in ALL {
        let entry = equal(32, &json!({"_incomplete": "mine"}));
        let want = json!({"osc": "/a", "ways": [cc(32)], "_incomplete": "mine", "_incomplete_2": [{"cc_lsb": 32}]});
        assert_eq!(converted_entry(version, &entry), want, "{}", version.name());
        let entry = equal(32, &json!({"_incomplete": [1], "_incomplete_2": null, "_incomplete_4": 4}));
        let want = json!({"osc": "/a", "ways": [cc(32)], "_incomplete": [1], "_incomplete_2": null,
            "_incomplete_3": [{"cc_lsb": 32}], "_incomplete_4": 4});
        assert_eq!(converted_entry(version, &entry), want, "{}", version.name());
    }
}

#[test]
fn a_resolution_carried_to_0_7_gives_a_control_of_equal_numbers_as_the_conversion_does() {
    for version in ALL {
        let device = controls(version, vec![equal(32, &json!({}))]);
        let variant = of_version(Version::V0_7, json!({"device": {"name": "T", "osc_prefix": "/v"}, "midi_of": "acme/b"}));
        let files: BTreeMap<String, String> =
            [("acme/a", &variant), ("acme/b", &device)].into_iter().map(|(id, v)| (id.to_string(), v.to_string())).collect();
        let r = osd::resolve("acme/a", &files).unwrap_or_else(|f| panic!("{f}"));
        let out: Value = serde_json::from_str(&osd::write(&Descriptor::Device(Box::new(r.device)))).unwrap();
        let want = json!([{"osc": "/a", "ways": [cc(32)], "_incomplete": [{"cc_lsb": 32}]}]);
        assert_eq!(out["cc_params"]["entries"], want, "{}", version.name());
    }
}

// ---- the scale

#[test]
fn the_scale_counts_a_cc_of_equal_numbers_as_a_cc_of_7_bits() {
    let parameter = json!({"nrpn_msb": 1, "nrpn_lsb": 2, "value_bits": 14});
    for later in [parameter.clone(), json!({"cc": 1, "cc_lsb": 33})] {
        let out = converted_entry(Version::V0_6, &equal(32, &json!({"default": 5, "also": [later]})));
        assert_eq!(out["scale"], json!([0, 127]), "{out}");
    }
    let entry = with(json!({"osc": "/a", "default": 5, "also": [{"cc": 32, "cc_lsb": 32}]}), &parameter);
    let out = converted_entry(Version::V0_6, &entry);
    assert_eq!(out.get("scale"), None, "{out}");
    assert_eq!(out["ways"], json!([nrpn(1, 2), cc(32)]), "{out}");
}

// ---- the same control as with the cc alone

/// The conversion of `/a` with `cc` 32 and `more`, with a `cc_lsb` equal to it or without: the same
/// control, the note aside, or the same refusal.
#[track_caller]
fn same_as_the_cc_alone(version: Version, more: &Value) {
    let alone = controls(version, vec![with(json!({"osc": "/a", "cc": 32}), more)]);
    let pair = controls(version, vec![equal(32, more)]);
    match (to_0_7(&alone), to_0_7(&pair)) {
        (Ok(_), Ok(_)) => {
            let mut want = converted(&alone);
            want["cc_params"]["entries"][0]["_incomplete"] = json!([{"cc_lsb": 32}]);
            assert_eq!(converted(&pair), want, "{} {more}", version.name());
        }
        (Err(a), Err(p)) => assert_eq!((p.kind, &p.pointer), (a.kind, &a.pointer), "{} {more}: {p} / {a}", version.name()),
        (a, p) => panic!("{} {more}: the cc alone gives {a:?}, the equal numbers {p:?}", version.name()),
    }
}

#[test]
fn a_control_of_equal_numbers_converts_as_the_same_control_with_its_cc_alone() {
    for version in ALL {
        for more in [json!({"_name": "Bank", "section": "S"}), json!({"range": [5, 60], "orientation": "centered"})] {
            same_as_the_cc_alone(version, &more);
        }
    }
    for more in [
        json!({"default": 5}),
        json!({"default": 127, "values": {"low": 0, "high": 127}, "step_count": 2}),
        json!({"default": 200}),
        json!({"default": -1}),
        json!({"values": {"high": 128}}),
        json!({"range": [0, 16383], "default": 200, "values": {"high": 16383}}),
        json!({"default": 200, "also": [{"nrpn_msb": 1, "nrpn_lsb": 2, "value_bits": 14}]}),
        json!({"default": 200, "also": [{"cc": 1, "cc_lsb": 33}]}),
        json!({"transmit": "none", "priority": 2}),
    ] {
        same_as_the_cc_alone(Version::V0_6, &more);
    }
}

#[test]
fn a_value_beyond_7_bits_that_no_way_holds_is_refused_as_beside_the_cc_alone_and_read_in_0_6() {
    for more in [json!({"default": 200}), json!({"default": -1}), json!({"values": {"high": 128}})] {
        let doc = controls(Version::V0_6, vec![equal(32, &more)]);
        let f = to_0_7(&doc).expect_err("the scale is not widened");
        let alone = to_0_7(&controls(Version::V0_6, vec![with(json!({"osc": "/a", "cc": 32}), &more)])).expect_err("the cc alone");
        assert_eq!((f.kind, &f.pointer), (FaultKind::NotConvertible, &alone.pointer), "{f}\n{doc}");
        read(&doc);
    }
}

#[test]
fn a_range_beyond_7_bits_stays_on_the_way_of_equal_numbers_with_its_default() {
    let out = converted_entry(Version::V0_6, &equal(32, &json!({"range": [0, 16383], "default": 200})));
    let way = with(cc(32), &json!({"range": [0, 16383]}));
    assert_eq!(out, json!({"osc": "/a", "ways": [way], "default": 200, "_incomplete": [{"cc_lsb": 32}]}));
}

#[test]
fn a_text_of_0_6_where_two_controls_claim_the_cc_of_equal_numbers_stays_refused() {
    for entries in [
        vec![equal(32, &json!({})), json!({"osc": "/b", "cc": 32})],
        vec![equal(32, &json!({})), with(equal(32, &json!({})), &json!({"osc": "/b"}))],
    ] {
        let doc = controls(Version::V0_6, entries);
        let f = osd::read(&doc.to_string(), Kind::Device).expect_err("claimed twice");
        assert_eq!((f.kind, f.pointer.as_str()), (FaultKind::BadValue, "/cc_params/entries/1"), "{f}");
        assert!(to_0_7(&doc).is_err(), "{doc}");
    }
}

#[test]
fn two_distinct_numbers_stay_one_cc_of_14_bits_without_a_note() {
    for version in ALL {
        for (msb, lsb) in [(31, 63), (29, 61)] {
            let entry = json!({"osc": "/a", "cc": msb, "cc_lsb": lsb});
            let way = json!({"ctrlType": "cc", "ctrlIndex": [msb, lsb], "value_bits": 14});
            assert_eq!(converted_entry(version, &entry), json!({"osc": "/a", "ways": [way]}), "{}", version.name());
            let d = read(&controls(version, vec![entry]));
            assert!(entries_of(&d)[0].fields_no_way_says().is_empty());
        }
    }
}

// ---- the reading of an older version

#[test]
fn a_reading_of_0_4_to_0_6_gives_equal_numbers_one_cc_way_of_7_bits_and_names_the_cc_lsb() {
    for version in ALL {
        let d = read(&controls(version, vec![equal(32, &json!({}))]));
        let e = &entries_of(&d)[0];
        let ways: Vec<_> = e.ways().iter().map(|w| (w.ctrl_type.clone(), w.ctrl_index.clone(), w.value_bits)).collect();
        assert_eq!(ways, [("cc".to_string(), Some(vec![32]), None)], "{}", version.name());
        assert_eq!(e.fields_no_way_says(), ["cc_lsb"], "{}", version.name());
    }
}

#[test]
fn a_cc_lsb_equal_to_its_cc_on_an_element_of_also_is_named_at_its_place() {
    let d = read(&controls(Version::V0_6, vec![equal(32, &json!({"also": [{"cc": 5}, {"cc": 9, "cc_lsb": 9}]}))]));
    let e = &entries_of(&d)[0];
    let ways: Vec<_> = e.ways().iter().map(|w| (w.ctrl_index.clone(), w.value_bits)).collect();
    assert_eq!(ways, [(Some(vec![32]), None), (Some(vec![5]), None), (Some(vec![9]), None)]);
    assert_eq!(e.fields_no_way_says(), ["cc_lsb", "also/1/cc_lsb"]);
}

#[test]
fn a_text_with_equal_numbers_is_written_back_in_its_version_as_given() {
    let mut texts: Vec<Value> = ALL.map(|v| controls(v, vec![equal(32, &json!({"range": [0, 127], "_incomplete": "mine"}))])).into();
    texts.extend(FLAT.map(|v| controls(v, vec![equal(32, &json!({"nrpn_msb": 1, "nrpn_lsb": 2}))])));
    texts.push(controls(Version::V0_6, vec![
        json!({"osc": "/a", "cc": 7, "also": [{"cc": 32, "cc_lsb": 32, "range": [0, 9], "_why": "x"}]}),
        json!({"osc": "/b", "also": [{"cc": 33, "cc_lsb": 33}]}),
    ]));
    for text in texts {
        let back: Value = serde_json::from_str(&osd::write(&read(&text))).unwrap();
        assert_eq!(back, text);
    }
}

// ---- the reference of the conversion, the text of the version and its case

#[test]
fn the_reference_of_the_conversion_finds_no_difference_on_equal_numbers() {
    for entry in [
        equal(32, &json!({"range": [0, 9], "_incomplete": "mine"})),
        equal(32, &json!({"default": 5, "also": [{"nrpn_msb": 1, "nrpn_lsb": 2, "value_bits": 14}]})),
        equal(32, &json!({"also": [{"nrpn_msb": 1, "value_bits": 14}, {"cc": 5, "cc_lsb": 5, "range": [0, 3], "_why": "x"}, {"cc_lsb": 40}]})),
        json!({"osc": "/a", "cc_lsb": 40, "also": [{"cc": 5, "cc_lsb": 5}]}),
    ] {
        let new = converted_entry(Version::V0_6, &entry);
        let old = entry.as_object().unwrap();
        let found = reference_0_6::entry("cc_params", "/cc_params/entries/0", old, old, new.as_object().unwrap());
        assert!(found.is_empty(), "{entry}: {found:?}");
    }
}

fn section(heading: &str) -> String {
    let spec = std::fs::read_to_string(common::repo().join("spec/0.7.md")).unwrap();
    let lines: Vec<&str> = spec.lines().skip_while(|l| !l.starts_with(heading)).skip(1).take_while(|l| !l.starts_with('#')).collect();
    assert!(!lines.is_empty(), "no section {heading}");
    lines.join("\n")
}

#[test]
fn the_section_on_ways_cites_the_case_of_a_cc_lsb_equal_to_its_cc() {
    let text = section("### 5.3.3 ");
    assert!(text.contains("`0.7/convert/cc-lsb-equal-to-cc-kept-as-note`"), "5.3.3 of spec/0.7.md does not cite the case");
}

#[test]
fn the_section_on_possible_meanings_no_longer_refuses_a_cc_lsb_equal_to_its_cc() {
    let text = section("### 5.3.9 ");
    assert!(!text.contains("claims one number twice"), "5.3.9 of spec/0.7.md still refuses it");
}
