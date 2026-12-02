//! A reading of a control of 0.7 may write the pieces it certifies, `ways` and `values`, and the
//! place of the document it reads, `locator` (proposal 0027, `spec/0.7.md` 5.3.6): what the schema
//! and the reader admit and refuse, what a reader gives and writes back, and what the ways of a
//! reading do not do.

use crate::common;

use osd::{Descriptor, FaultKind, Kind, Version, WarningKind};
use serde_json::{json, Value};

const D07: &str = "https://w3id.org/osd/0.7/device.schema.json";
const D06: &str = "https://w3id.org/osd/0.6/device.schema.json";

/// The pointer of the one reading of the control built by `cc` and of the parameter built by `params`.
const R: &str = "/cc_params/entries/0/readings/0";
const PR: &str = "/params/entries/0/readings/0";

fn cc_way(number: u8) -> Value {
    json!({"ctrlType": "cc", "ctrlIndex": [number]})
}

fn nrpn_way() -> Value {
    json!({"ctrlType": "nrpn", "ctrlIndex": [1, 32], "value_bits": 14})
}

fn sources() -> Value {
    json!([{"id": "bench", "type": "hardware-verified", "title": "Tests on a unit"},
           {"id": "manual", "type": "vendor-doc", "title": "Owner's manual"}])
}

fn cc_doc(entry: Value) -> Value {
    json!({"$schema": D07, "device": {"name": "T", "osc_prefix": "/t"},
        "contexts": {"mode": {"values": [{"id": "poly"}, {"id": "mono"}]}},
        "sources": sources(), "cc_params": {"entries": [entry]}})
}

fn params_doc(entry: Value) -> Value {
    json!({"$schema": D07, "device": {"name": "T", "osc_prefix": "/t"}, "sources": sources(),
        "params": {"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7", "entries": [entry]}})
}

/// A control whose one way is CC 74, with this one reading beside `firmware`.
fn cc(members: Value) -> Value {
    cc_doc(json!({"osc": "/a", "ways": [cc_way(74)], "readings": [reading(members)]}))
}

/// A parameter reached by SysEx, with this one reading.
fn params(members: Value) -> Value {
    params_doc(json!({"osc": "/a", "ways": [{"ctrlType": "sysex", "id": 5}], "readings": [reading(members)]}))
}

fn reading(members: Value) -> Value {
    let mut r = json!({"firmware": "1.0", "source": "bench"});
    for (k, v) in members.as_object().unwrap() {
        match v {
            Value::Null => {
                r.as_object_mut().unwrap().remove(k);
            }
            v => r[k.as_str()] = v.clone(),
        }
    }
    r
}

fn read(doc: &Value) -> Descriptor {
    osd::read(&doc.to_string(), Kind::Device).unwrap_or_else(|f| panic!("{f}\n{doc}"))
}

fn device(doc: &Value) -> osd::Device {
    match read(doc) {
        Descriptor::Device(d) => *d,
        _ => panic!("a device"),
    }
}

fn written(d: &Descriptor) -> Value {
    serde_json::from_str(&osd::write(d)).unwrap()
}

fn fault(doc: &Value) -> (FaultKind, String) {
    let f = osd::read(&doc.to_string(), Kind::Device).expect_err(&format!("refused: {doc}"));
    (f.kind, f.pointer)
}

fn schema_errors(doc: &Value) -> Vec<(String, String)> {
    common::Schemas::load("0.7").errors(Kind::Device, doc)
}

/// Accepted by the schema and by the reader, and written back as written.
#[track_caller]
fn admitted(doc: Value) {
    let d = read(&doc);
    assert_eq!(written(&d), doc);
    let errors = schema_errors(&doc);
    assert!(errors.is_empty(), "the schema refuses {doc}: {errors:?}");
}

/// Refused by the schema and by the reader, as `kind` at `pointer`.
#[track_caller]
fn refused(doc: Value, kind: FaultKind, pointer: &str) {
    assert_eq!(fault(&doc), (kind, pointer.to_string()), "{doc}");
    assert!(!schema_errors(&doc).is_empty(), "the schema admits {doc}");
}

/// Refused by the reader alone: the schema admits it.
#[track_caller]
fn refused_by_the_reader_alone(doc: Value, kind: FaultKind, pointer: &str) {
    assert_eq!(fault(&doc), (kind, pointer.to_string()), "{doc}");
    let errors = schema_errors(&doc);
    assert!(errors.is_empty(), "the schema refuses {doc}: {errors:?}");
}

// ---- what is admitted ----

#[test]
fn a_reading_of_a_control_may_write_ways_named_values_and_a_locator() {
    admitted(cc(json!({"locator": {"page": "42"}, "ways": [cc_way(74), nrpn_way()],
        "values": [{"value": 0, "title": "Sine"}, {"value": 127, "title": "User"}]})));
    admitted(cc(json!({"title": "Wave", "range": [0, 9], "ways": [cc_way(70)]})));
    admitted(cc(json!({"ways": [{"ctrlType": "cc", "ctrlIndex": [74], "in": {"mode": ["poly", "mono"]}, "slice": [0, 63]}]})));
}

#[test]
fn a_reading_of_a_parameter_may_write_sysex_ways_values_and_a_locator() {
    admitted(params(json!({"ways": [{"ctrlType": "sysex", "id": 5}, {"ctrlType": "sysex", "p": 1, "value_bits": 14}],
        "values": [{"value": 99999, "title": "Any, the scale is not known"}], "locator": {"section": "4.2"}})));
}

#[test]
fn a_locator_holds_a_page_or_a_section_beside_any_note() {
    admitted(cc(json!({"locator": {"page": "42", "_seen": "twice"}})));
    admitted(cc(json!({"locator": {"section": "MIDI implementation", "_a": {"b": [1]}}})));
    admitted(cc(json!({"locator": {"page": "appendix B2"}})));
    admitted(cc(json!({"locator": {"page": "12-14"}})));
}

#[test]
fn a_reading_that_writes_no_piece_stays_admitted_with_its_locator() {
    admitted(cc(json!({"locator": {"page": "3"}})));
}

#[test]
fn the_ways_of_a_reading_claim_no_message_so_one_may_repeat_another_entry_another_reading_or_itself() {
    let mut doc = cc_doc(json!({"osc": "/a", "ways": [cc_way(74)], "readings": [
        reading(json!({"ways": [cc_way(75)]}))]}));
    doc["cc_params"]["entries"].as_array_mut().unwrap().push(json!({"osc": "/b", "ways": [cc_way(75)]}));
    admitted(doc);
    admitted(cc_doc(json!({"osc": "/a", "ways": [cc_way(74)], "readings": [
        reading(json!({"ways": [cc_way(80)]})), reading(json!({"firmware": "2.0", "ways": [cc_way(80)]}))]})));
    admitted(cc(json!({"ways": [cc_way(80), cc_way(80)]})));
}

#[test]
fn a_control_without_a_way_whose_reading_has_one_stays_partial_with_its_warning_and_its_reference_scale() {
    let doc = cc_doc(json!({"osc": "/a", "ways": [], "readings": [reading(json!({"ways": [nrpn_way()]}))]}));
    admitted(doc.clone());
    let d = read(&doc);
    let warned: Vec<(String, WarningKind)> = osd::warnings(&d).into_iter().map(|w| (w.pointer, w.kind)).collect();
    assert_eq!(warned, [("/cc_params/entries/0".to_string(), WarningKind::PartialControl)]);
    let Descriptor::Device(device) = &d else { panic!("a device") };
    let entry = &device.cc_params.as_ref().unwrap().entries[0];
    assert!(entry.ways().is_empty());
    assert_eq!(entry.reference_scale(), [0, 127]);
}

#[test]
fn a_wider_way_in_a_reading_changes_neither_the_reference_scale_nor_the_ways_of_the_entry() {
    let doc = cc(json!({"ways": [nrpn_way()]}));
    let entry = device(&doc).cc_params.unwrap().entries.remove(0);
    assert_eq!(entry.reference_scale(), [0, 127]);
    assert_eq!(entry.ways().len(), 1);
    assert_eq!(entry.ways()[0].ctrl_type, "cc");
    // A named value of the reading is judged on that scale, not on the way of the reading.
    refused_by_the_reader_alone(
        cc(json!({"ways": [nrpn_way()], "values": [{"value": 200, "title": "Wide"}]})),
        FaultKind::BadValue,
        &format!("{R}/values/0/value"),
    );
}

// ---- the faults of the ways ----

#[test]
fn ways_that_are_empty_or_no_list_are_a_bad_value_at_the_ways() {
    for bad in [json!([]), json!({}), json!("cc")] {
        refused(cc(json!({"ways": bad})), FaultKind::BadValue, &format!("{R}/ways"));
        refused(params(json!({"ways": bad})), FaultKind::BadValue, &format!("{PR}/ways"));
    }
}

/// The fault of a way in a reading stands where the same fault stands in a way of the entry, and
/// the schema judges it the same.
#[track_caller]
fn faulty_way_refused_as_in_an_entry(table: &str, way: Value) {
    let (entry_doc, reading_doc, entry_at, reading_at) = if table == "cc_params" {
        (cc_doc(json!({"osc": "/a", "ways": [way]})), cc(json!({"ways": [way]})), "/cc_params/entries/0/ways/0", format!("{R}/ways/0"))
    } else {
        (params_doc(json!({"osc": "/a", "ways": [way]})), params(json!({"ways": [way]})), "/params/entries/0/ways/0", format!("{PR}/ways/0"))
    };
    let (kind, pointer) = fault(&entry_doc);
    assert!(pointer.starts_with(entry_at), "{pointer}");
    let expected = pointer.replacen(entry_at, &reading_at, 1);
    assert_eq!(fault(&reading_doc), (kind, expected), "{reading_doc}");
    assert_eq!(schema_errors(&reading_doc).is_empty(), schema_errors(&entry_doc).is_empty(), "{reading_doc}");
}

#[test]
fn a_way_of_a_wrong_form_in_a_reading_is_refused_as_in_a_way_of_the_entry() {
    for way in [
        json!("cc"),
        json!({"ctrlType": "sysex", "ctrlIndex": [1]}),
        json!({"ctrlType": "morse", "ctrlIndex": [1]}),
        json!({"ctrlType": "cc", "ctrlIndex": [74], "speed": 1}),
        json!({"ctrlType": "cc"}),
        json!({"ctrlType": "cc", "ctrlIndex": [200]}),
        json!({"ctrlType": "chPress", "ctrlIndex": [1]}),
        json!({"ctrlType": "nrpn", "ctrlIndex": [1, 2]}),
        json!({"ctrlType": "nrpn", "ctrlIndex": [1, 2], "value_bits": 9}),
        json!({"ctrlType": "cc", "ctrlIndex": [74], "id": 3}),
    ] {
        faulty_way_refused_as_in_an_entry("cc_params", way);
    }
}

#[test]
fn a_way_of_a_wrong_form_in_a_reading_of_a_parameter_is_refused_as_in_a_way_of_the_parameter() {
    for way in [
        json!(7),
        json!({"ctrlType": "cc", "ctrlIndex": [74]}),
        json!({"ctrlType": "sysex"}),
        json!({"ctrlType": "sysex", "ctrlIndex": [1]}),
        json!({"ctrlType": "sysex", "id": 1, "p": 900}),
        json!({"ctrlType": "sysex", "id": 1, "in": {"mode": "poly"}}),
        json!({"ctrlType": "sysex", "id": 1, "slice": [0, 1]}),
    ] {
        faulty_way_refused_as_in_an_entry("params", way);
    }
}

#[test]
fn the_cases_of_the_table_of_faults_of_a_way_give_their_kind_at_their_place() {
    refused(cc(json!({"ways": [{"ctrlType": "sysex", "ctrlIndex": [1]}]})), FaultKind::BadValue, &format!("{R}/ways/0/ctrlType"));
    refused(
        params(json!({"ways": [{"ctrlType": "sysex", "id": 1, "in": {"mode": "poly"}}]})),
        FaultKind::UnknownField,
        &format!("{PR}/ways/0/in"),
    );
    refused(cc(json!({"ways": [{"ctrlType": "nrpn", "ctrlIndex": [1, 2]}]})), FaultKind::Missing, &format!("{R}/ways/0/value_bits"));
    refused(cc(json!({"ways": [cc_way(1), {"ctrlType": "cc"}]})), FaultKind::Missing, &format!("{R}/ways/1/ctrlIndex"));
}

#[test]
fn a_fault_of_a_way_only_the_reader_sees_is_seen_in_a_reading_by_the_reader_alone() {
    let way = |more: Value| {
        let mut w = cc_way(74);
        for (k, v) in more.as_object().unwrap() {
            w[k.as_str()] = v.clone();
        }
        cc(json!({"ways": [w]}))
    };
    refused_by_the_reader_alone(way(json!({"slice": [9, 1]})), FaultKind::BadValue, &format!("{R}/ways/0/slice"));
    for (in_, under) in [(json!({"layer": "a"}), "in/layer"), (json!({"mode": "duo"}), "in/mode"), (json!({"mode": ["poly", "duo"]}), "in/mode/1")] {
        refused_by_the_reader_alone(way(json!({"in": in_})), FaultKind::BadValue, &format!("{R}/ways/0/{under}"));
    }
}

#[test]
fn a_midi_of_file_without_contexts_read_alone_refuses_no_dimension_in_a_way_of_a_reading() {
    let mut doc = cc(json!({"ways": [{"ctrlType": "cc", "ctrlIndex": [74], "in": {"layer": "a"}}]}));
    doc.as_object_mut().unwrap().remove("contexts");
    doc["midi_of"] = json!("acme/b");
    admitted(doc);
}

// ---- the faults of the named values ----

#[test]
fn values_that_are_empty_or_no_list_are_a_bad_value_at_the_values() {
    for bad in [json!([]), json!({}), json!("a")] {
        refused(cc(json!({"values": bad})), FaultKind::BadValue, &format!("{R}/values"));
        refused(params(json!({"values": bad})), FaultKind::BadValue, &format!("{PR}/values"));
    }
}

#[test]
fn a_named_value_of_a_wrong_form_in_a_reading_is_refused_as_in_the_values_of_the_entry() {
    for value in [
        json!("Saw"),
        json!({"title": "Saw"}),
        json!({"value": 1}),
        json!({"value": "1", "title": "Saw"}),
        json!({"value": 1, "title": 2}),
        json!({"value": 1, "title": "Saw", "rank": 1}),
    ] {
        let entry = cc_doc(json!({"osc": "/a", "ways": [cc_way(74)], "values": [value]}));
        let in_reading = cc(json!({"values": [value]}));
        let (kind, pointer) = fault(&entry);
        let expected = pointer.replacen("/cc_params/entries/0/values", &format!("{R}/values"), 1);
        assert_eq!(fault(&in_reading), (kind, expected), "{in_reading}");
        assert_eq!(schema_errors(&in_reading).is_empty(), schema_errors(&entry).is_empty(), "{in_reading}");
    }
    refused(cc(json!({"values": [{"value": 0, "title": "A"}, {"value": 1}]})), FaultKind::Missing, &format!("{R}/values/1/title"));
}

#[test]
fn a_named_value_of_a_reading_lies_in_the_reference_scale_of_the_entry_bounds_included() {
    let with = |scale: Value, value: i64| {
        cc_doc(json!({"osc": "/a", "scale": scale, "ways": [cc_way(74)], "readings": [
            reading(json!({"values": [{"value": value, "title": "X"}]}))]}))
    };
    admitted(with(json!([-64, 63]), -64));
    admitted(with(json!([-64, 63]), 63));
    admitted(with(json!([0, 255]), 255));
    for (scale, value) in [(json!([-64, 63]), 64), (json!([-64, 63]), -65), (json!([0, 127]), 200)] {
        refused_by_the_reader_alone(with(scale, value), FaultKind::BadValue, &format!("{R}/values/0/value"));
    }
    let params_entry = params_doc(json!({"osc": "/a", "scale": [0, 10], "ways": [{"ctrlType": "sysex", "id": 5}], "readings": [
        reading(json!({"values": [{"value": 0, "title": "A"}, {"value": 11, "title": "B"}]}))]}));
    refused_by_the_reader_alone(params_entry, FaultKind::BadValue, &format!("{PR}/values/1/value"));
}

// ---- the locator ----

#[test]
fn a_locator_that_is_no_object_or_holds_neither_or_both_places_is_a_bad_value_at_the_locator() {
    for bad in [json!("42"), json!(42), json!(["42"]), json!({}), json!({"_note": "x"}), json!({"page": "1", "section": "2"})] {
        refused(cc(json!({"locator": bad})), FaultKind::BadValue, &format!("{R}/locator"));
        refused(params(json!({"locator": bad})), FaultKind::BadValue, &format!("{PR}/locator"));
    }
}

#[test]
fn a_page_or_a_section_that_is_empty_or_no_text_is_a_bad_value_at_it() {
    for key in ["page", "section"] {
        for bad in [json!(""), json!(42), json!(["1"])] {
            refused(cc(json!({"locator": {key: bad}})), FaultKind::BadValue, &format!("{R}/locator/{key}"));
        }
    }
}

#[test]
fn a_key_a_locator_does_not_define_is_an_unknown_field_at_the_key() {
    refused(cc(json!({"locator": {"page": "1", "line": "3"}})), FaultKind::UnknownField, &format!("{R}/locator/line"));
}

#[test]
fn a_locator_without_a_source_is_missing_the_source() {
    refused(cc(json!({"locator": {"page": "1"}, "source": null})), FaultKind::Missing, &format!("{R}/source"));
    refused(params(json!({"locator": {"section": "1"}, "source": null})), FaultKind::Missing, &format!("{PR}/source"));
}

#[test]
fn a_locator_with_several_faults_is_refused_for_the_first_in_the_order_of_the_table() {
    let locator = |l: Value| cc(json!({"locator": l, "source": null}));
    // No object, before the missing source.
    assert_eq!(fault(&locator(json!("42"))), (FaultKind::BadValue, format!("{R}/locator")));
    // An unknown key, before neither or both, an empty place and the missing source.
    assert_eq!(fault(&locator(json!({"line": "3"}))), (FaultKind::UnknownField, format!("{R}/locator/line")));
    assert_eq!(fault(&locator(json!({"page": "", "line": "3"}))), (FaultKind::UnknownField, format!("{R}/locator/line")));
    // Neither or both, before an empty place.
    assert_eq!(fault(&locator(json!({}))), (FaultKind::BadValue, format!("{R}/locator")));
    assert_eq!(fault(&locator(json!({"page": "", "section": "x"}))), (FaultKind::BadValue, format!("{R}/locator")));
    // An empty place, before the missing source.
    assert_eq!(fault(&locator(json!({"page": ""}))), (FaultKind::BadValue, format!("{R}/locator/page")));
    assert_eq!(fault(&locator(json!({"section": 3}))), (FaultKind::BadValue, format!("{R}/locator/section")));
}

// ---- what takes none of these keys ----

#[test]
fn a_reading_of_a_command_takes_neither_ways_values_nor_locator() {
    for (key, value) in [("ways", json!([cc_way(1)])), ("values", json!([{"value": 0, "title": "A"}])), ("locator", json!({"page": "1"}))] {
        let doc = json!({"$schema": D07, "device": {"name": "T", "osc_prefix": "/t"}, "sources": sources(),
            "commands": [{"osc": "/c", "frame": [240, 247], "readings": [reading(json!({key: value}))]}]});
        refused(doc, FaultKind::UnknownField, &format!("/commands/0/readings/0/{key}"));
    }
}

#[test]
fn a_descriptor_of_0_6_or_earlier_refuses_readings_that_carry_a_locator_ways_or_values() {
    for version in ["0.4", "0.5", "0.6"] {
        let schema = format!("https://w3id.org/osd/{version}/device.schema.json");
        for key in ["locator", "ways", "values"] {
            let value = match key {
                "locator" => json!({"page": "1"}),
                "ways" => json!([cc_way(1)]),
                _ => json!([{"value": 0, "title": "A"}]),
            };
            let doc = json!({"$schema": schema, "device": {"name": "T", "osc_prefix": "/t"},
                "cc_params": {"channel": 0, "entries": [{"osc": "/a", "cc": 74, "readings": [{"firmware": "1", key: value}]}]}});
            assert_eq!(fault(&doc), (FaultKind::UnknownField, "/cc_params/entries/0/readings".to_string()), "{version} {key}");
        }
    }
}

#[test]
fn the_converter_from_0_6_writes_none_of_the_keys_of_a_reading() {
    let d06 = json!({"$schema": D06, "device": {"name": "T", "osc_prefix": "/t"},
        "cc_params": {"channel": 0, "entries": [{"osc": "/a", "cc": 74, "range": [0, 127], "values": {"off": 0}}]},
        "params": {"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7", "entries": [{"osc": "/b", "id": 3}]}});
    let out = osd::convert_to(&d06.to_string(), Kind::Device, Version::V0_7).unwrap_or_else(|f| panic!("{f}"));
    for word in ["\"readings\"", "\"locator\""] {
        assert!(!out.contains(word), "{out}");
    }
}

// ---- controls with possible meanings ----

/// A control with two meanings, the first naming a value when `named`, and these readings.
fn grouped(named: bool, members: Value, readings: Vec<Value>) -> Value {
    let mut first = json!({"title": "A"});
    if named {
        first["values"] = json!([{"value": 1, "title": "Saw"}]);
    }
    let mut entry = json!({"osc": "/cc/100", "ways": [cc_way(100)], "possible_meanings": [first, {"title": "B"}], "readings": readings});
    for (k, v) in members.as_object().unwrap() {
        entry[k.as_str()] = v.clone();
    }
    cc_doc(entry)
}

fn values_of(v: i64) -> Value {
    reading(json!({"values": [{"value": v, "title": "Saw"}]}))
}

#[test]
fn a_reading_of_a_control_one_of_whose_meanings_has_values_carries_no_values() {
    refused(grouped(true, json!({}), vec![values_of(1)]), FaultKind::UnknownField, &format!("{R}/values"));
    refused(
        grouped(true, json!({}), vec![reading(json!({})), values_of(1), values_of(2)]),
        FaultKind::UnknownField,
        "/cc_params/entries/0/readings/1/values",
    );
}

#[test]
fn a_reading_of_a_control_whose_meanings_have_no_values_may_carry_values_and_ways() {
    admitted(grouped(false, json!({}), vec![values_of(1), reading(json!({"ways": [cc_way(100)]}))]));
    admitted(grouped(true, json!({}), vec![reading(json!({"ways": [cc_way(100)], "locator": {"page": "1"}}))]));
}

#[test]
fn the_faults_of_form_of_the_values_of_a_reading_come_before_the_meanings_taking_them_away() {
    assert_eq!(
        fault(&grouped(true, json!({}), vec![reading(json!({"values": []}))])),
        (FaultKind::BadValue, format!("{R}/values"))
    );
    assert_eq!(
        fault(&grouped(true, json!({}), vec![values_of(1), reading(json!({"values": [{"value": 1}]}))])),
        (FaultKind::Missing, "/cc_params/entries/0/readings/1/values/0/title".to_string())
    );
}

#[test]
fn a_named_value_outside_the_scale_is_given_before_the_values_of_a_reading_of_a_meaning_taking_them() {
    assert_eq!(
        fault(&grouped(true, json!({}), vec![values_of(200)])),
        (FaultKind::BadValue, format!("{R}/values/0/value"))
    );
}

#[test]
fn a_title_in_any_reading_comes_before_values_in_a_reading() {
    assert_eq!(
        fault(&grouped(true, json!({}), vec![values_of(1), reading(json!({"title": "Release"}))])),
        (FaultKind::UnknownField, "/cc_params/entries/0/readings/1/title".to_string())
    );
}

#[test]
fn values_in_a_reading_come_before_values_on_the_entry() {
    assert_eq!(
        fault(&grouped(true, json!({"values": [{"value": 0, "title": "Off"}]}), vec![values_of(1)])),
        (FaultKind::UnknownField, format!("{R}/values"))
    );
}

// ---- what a reader gives ----

/// A control with its own ways and values, and two readings that differ from them, notes included.
fn rich() -> Value {
    cc_doc(json!({"osc": "/oscillator/wave", "title": "Wave",
        "ways": [cc_way(70), nrpn_way()],
        "values": [{"value": 0, "title": "Sine"}, {"value": 2, "title": "Pulse"}],
        "readings": [
            {"firmware": "1.1", "source": "bench", "locator": {"page": "42", "_p": "n"},
             "ways": [{"ctrlType": "cc", "ctrlIndex": [70], "_w": {"x": [1]}}],
             "values": [{"value": 2, "title": "Square", "_v": 1}]},
            {"firmware": "1.2", "source": "manual", "locator": {"section": "3.1"}, "title": "Wave"}
        ]}))
}

#[test]
fn a_reader_writes_back_the_pieces_and_the_locator_of_a_reading_key_for_key_notes_included() {
    let doc = rich();
    admitted(doc.clone());
    let text = serde_json::to_string(&written(&read(&doc))["cc_params"]["entries"][0]["readings"]).unwrap();
    assert_eq!(text, serde_json::to_string(&doc["cc_params"]["entries"][0]["readings"]).unwrap());
}

#[test]
fn a_reader_gives_the_ways_values_and_locator_of_a_reading_as_written_never_merged_with_those_of_the_entry() {
    let entry = device(&rich()).cc_params.unwrap().entries.remove(0);
    let list = entry.readings.as_ref().unwrap();
    let ways = list[0].ways.as_ref().expect("ways");
    assert_eq!(ways.len(), 1);
    assert_eq!((ways[0].ctrl_type.as_str(), ways[0].ctrl_index.as_deref()), ("cc", Some(&[70][..])));
    let values: Vec<(i64, &str)> = list[0].values.as_ref().expect("values").iter().map(|v| (v.value, v.title.as_str())).collect();
    assert_eq!(values, [(2, "Square")]);
    let locator = list[0].locator.as_ref().expect("a locator");
    assert_eq!((locator.page.as_deref(), locator.section.as_deref()), (Some("42"), None));
    let second = &list[1];
    assert!(second.ways.is_none() && second.values.is_none());
    let locator = second.locator.as_ref().expect("a locator");
    assert_eq!((locator.page.as_deref(), locator.section.as_deref()), (None, Some("3.1")));
}

#[test]
fn the_readings_of_a_firmware_are_chosen_by_the_same_rule_whatever_pieces_they_write() {
    let entry = device(&rich()).cc_params.unwrap().entries.remove(0);
    let firmwares = |asked: &str| entry.readings_for(asked).iter().map(|r| r.firmware.clone()).collect::<Vec<_>>();
    assert_eq!(firmwares("1.1"), ["1.1"]);
    assert_eq!(firmwares("1.2"), ["1.2"]);
    assert_eq!(firmwares("1.3"), ["1.1", "1.2"]);
}
