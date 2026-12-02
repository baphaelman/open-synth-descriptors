//! An export names each field it does not write, and only those (osd-formats/docs/CADRE.md R4,
//! osd-formats/docs/CADRE.md R8): the `range` of a control of 0.4 to 0.6 that no way takes is
//! named at its pointer, and in the conversion to 0.7 by the note that holds it; the MIDI 2.0
//! controller list names nothing of a flat field it writes, and names the width of a value it does
//! not give back.

use crate::common::fields::{lost_once, not_lost, under};
use crate::common::midnam::device_with;
use crate::common::{device_from, parse, resolved, HEADER};
use osd_formats::{export, import, Format, Loss, Translated};
use serde_json::{json, Value};

/// The exports judged, on the source and on its conversion.
const EXPORTS: [Format; 5] = [Format::MidiCsv, Format::Midnam, Format::Deluge, Format::Midi2Controllers, Format::OscQuery];

/// The text of a device of `version`, with one source and these controls.
fn text(version: &str, entries: &[Value]) -> String {
    let mut doc = json!({
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
        "_sources": [{"type": "community-re", "url": "https://example.org/x", "license": "CC0-1.0"}],
        "cc_params": {"entries": entries},
    });
    if version != "0.4" {
        doc["$schema"] = json!(format!("https://w3id.org/osd/{version}/device.schema.json"));
    }
    doc.to_string()
}

fn of(version: &str, entries: &[Value]) -> osd::Resolved {
    resolved(device_from(&text(version, entries)))
}

fn conversion(version: &str, entries: &[Value]) -> osd::Resolved {
    let out = osd::convert_to(&text(version, entries), osd::Kind::Device, osd::Version::V0_7).unwrap_or_else(|f| panic!("{f}"));
    resolved(device_from(&out))
}

fn exported(d: &osd::Resolved, format: Format) -> Translated<String> {
    export(d, format).unwrap_or_else(|f| panic!("{format:?}: {f}"))
}

/// A first control that loses nothing of its range, so the one judged is not the first.
fn first() -> Value {
    json!({"osc": "/first", "cc": 1})
}

fn at(field: &str) -> String {
    format!("/cc_params/entries/1/{field}")
}

#[track_caller]
fn exactly_once(lost: &[Loss], place: &str, context: &str) {
    let found = lost.iter().filter(|l| under(&l.place, place)).collect::<Vec<_>>();
    assert!(found.len() == 1 && found[0].place == place && !found[0].reason.is_empty(), "{context}: one loss at {place}: {found:?}\nlosses: {lost:?}");
}

#[track_caller]
fn absent(lost: &[Loss], place: &str, context: &str) {
    assert!(!lost.iter().any(|l| under(&l.place, place)), "{context}: no loss at {place}: {lost:?}");
}

/// `source`: the places each export names once on the source, all of them under the control;
/// `note`: the note of the conversion that holds them, which no export names on the source.
#[track_caller]
fn assert_unsaid_fields_named(entry: Value, source: &[&str], note: &str) {
    let entries = [first(), entry.clone()];
    for format in EXPORTS {
        let lost = exported(&of("0.6", &entries), format).lost;
        let context = format!("0.6 {format:?} {entry}");
        for field in source {
            exactly_once(&lost, &at(field), &context);
        }
        absent(&lost, &at(note), &context);
    }
    for format in EXPORTS {
        let lost = exported(&conversion("0.6", &entries), format).lost;
        let context = format!("0.6 converted, {format:?} {entry}");
        exactly_once(&lost, &at(note), &context);
        for field in source {
            absent(&lost, &at(field), &context);
        }
    }
}

#[test]
fn a_range_beside_an_also_with_no_flat_message_is_named_by_each_export() {
    assert_unsaid_fields_named(json!({"osc": "/a", "range": [0, 99], "also": [{"cc": 7}]}), &["range"], "_range");
}

#[test]
fn the_range_and_width_of_a_flat_incomplete_message_are_named_by_each_export() {
    let entry = json!({"osc": "/a", "nrpn_msb": 1, "value_bits": 14, "range": [0, 99], "also": [{"cc": 7}]});
    assert_unsaid_fields_named(entry, &["nrpn_msb", "value_bits", "range"], "_incomplete");
}

#[test]
fn the_range_and_width_of_an_incomplete_element_of_also_are_named_by_each_export() {
    let entry = json!({"osc": "/a", "cc": 74, "also": [{"cc": 7}, {"nrpn_msb": 1, "value_bits": 14, "range": [0, 9]}]});
    assert_unsaid_fields_named(entry, &["also/1/nrpn_msb", "also/1/value_bits", "also/1/range"], "_incomplete");
}

/// Whether the file writes the bounds 3 and 99 for a control.
fn bounds_written(file: &str, format: Format) -> bool {
    match format {
        Format::MidiCsv => {
            let column = |name: &str| HEADER.iter().position(|h| *h == name).unwrap();
            parse(file).iter().skip(1).any(|r| r[column("cc_min_value")] == "3" && r[column("cc_max_value")] == "99")
        }
        Format::OscQuery => {
            let v: Value = serde_json::from_str(file).unwrap_or_else(|e| panic!("{e}: {file}"));
            crate::common::oscquery::node_at(&v, "/trundler/a").is_some_and(|n| n["RANGE"] == json!([{"MIN": 3, "MAX": 99}]))
        }
        Format::Midnam => file.contains("Min=\"3\"") && file.contains("Max=\"99\""),
        Format::Midi2Controllers => {
            let v: Value = serde_json::from_str(file).unwrap_or_else(|e| panic!("{e}: {file}"));
            v["ChCtrlList"].as_array().into_iter().flatten().any(|e| e["title"] == "/a" && e.get("minMax").is_some())
        }
        _ => false,
    }
}

#[test]
fn the_range_of_a_control_with_no_way_is_written_or_named_by_each_export() {
    let entries = [first(), json!({"osc": "/a", "nrpn_msb": 1, "value_bits": 14, "range": [3, 99]})];
    for (version, d, formats) in [("0.6", of("0.6", &entries), &EXPORTS[..]), ("converted", conversion("0.6", &entries), &EXPORTS[..])] {
        for &format in formats {
            let out = exported(&d, format);
            let named = out.lost.iter().any(|l| under(&at("range"), &l.place));
            assert!(named || bounds_written(&out.value, format), "{version} {format:?}: {:?}\n{}", out.lost, out.value);
        }
    }
}

#[test]
fn a_range_that_a_way_takes_and_the_file_writes_is_named_by_no_export() {
    let entries = [first(), json!({"osc": "/a", "cc": 74, "range": [3, 99]})];
    for format in [Format::MidiCsv, Format::Midnam, Format::Midi2Controllers, Format::OscQuery] {
        for (version, d) in [("0.6", of("0.6", &entries)), ("converted", conversion("0.6", &entries))] {
            let lost = exported(&d, format).lost;
            let context = format!("{version} {format:?}");
            absent(&lost, &at("range"), &context);
            absent(&lost, &at("ways/0/range"), &context);
        }
    }
}

#[test]
fn the_deluge_names_the_range_of_the_way_it_writes_on_a_converted_device() {
    let entries = [first(), json!({"osc": "/a", "cc": 74, "range": [3, 99]})];
    let lost = exported(&conversion("0.6", &entries), Format::Deluge).lost;
    exactly_once(&lost, &at("ways/0/range"), "converted Deluge");
}

// ---- the MIDI 2.0 controller list of a device before 0.7

fn list_of(d: &osd::Resolved) -> (Value, Vec<Loss>) {
    let out = exported(d, Format::Midi2Controllers);
    (serde_json::from_str(&out.value).unwrap_or_else(|e| panic!("{e}: {}", out.value)), out.lost)
}

/// Controls with whole messages, each message its own, as `version` writes them.
fn whole_controls(version: &str) -> Vec<Value> {
    let sized = |mut e: Value| {
        if version == "0.6" {
            e["value_bits"] = json!(14);
        }
        e
    };
    let mut out = vec![
        json!({"osc": "/a", "cc": 74, "range": [3, 99]}),
        sized(json!({"osc": "/b", "nrpn_msb": 1, "nrpn_lsb": 2, "range": [0, 1000]})),
        json!({"osc": "/c", "cc": 10}),
    ];
    if version != "0.4" {
        out.push(json!({"osc": "/d", "cc": 11, "cc_lsb": 43}));
    }
    if version == "0.6" {
        out.push(sized(json!({"osc": "/e", "rpn_msb": 0, "rpn_lsb": 5})));
        out.push(json!({"osc": "/f", "cc": 12, "transmit": "absolute", "recognize": "both", "default": 4, "range": [0, 9]}));
        out.push(json!({"osc": "/g", "cc": 13, "also": [{"cc": 14, "range": [0, 5]}]}));
        out.push(json!({"osc": "/h", "also": [{"cc": 15, "range": [0, 5]}]}));
    }
    out
}

#[test]
fn the_controller_list_of_a_device_before_0_7_is_that_of_its_conversion() {
    for version in ["0.4", "0.5", "0.6"] {
        let entries = whole_controls(version);
        let (source, _) = list_of(&of(version, &entries));
        let (converted, _) = list_of(&conversion(version, &entries));
        assert_eq!(converted["ChCtrlList"].as_array().map(Vec::len), Some(entries.len()), "{version}: {converted}");
        assert_eq!(source, converted, "{version}");
    }
}

#[test]
fn the_controller_list_writes_the_directions_of_a_control_of_0_6() {
    let entries = [json!({"osc": "/a", "cc": 12, "transmit": "absolute", "recognize": "both"})];
    let (v, lost) = list_of(&of("0.6", &entries));
    assert_eq!(v["ChCtrlList"][0]["transmit"], "absolute", "{v}");
    assert_eq!(v["ChCtrlList"][0]["recognize"], "both", "{v}");
    for place in ["transmit", "recognize", "ways/0/transmit", "ways/0/recognize"] {
        not_lost(&lost, &format!("/cc_params/entries/0/{place}"));
    }
}

#[test]
fn the_controller_list_names_no_flat_message_field_it_writes() {
    for version in ["0.4", "0.5", "0.6"] {
        let entries = whole_controls(version);
        let (_, lost) = list_of(&of(version, &entries));
        for (n, e) in entries.iter().enumerate() {
            for key in e.as_object().unwrap().keys().filter(|k| *k != "osc") {
                // The width of a value is judged by what the list gives back of it, and an element
                // of `also` after a first way is a way not written.
                if key != "value_bits" {
                    not_lost(&lost, &format!("/cc_params/entries/{n}/{key}"));
                }
            }
        }
    }
}

#[test]
fn the_controller_list_names_the_ways_it_does_not_write_at_the_typed_pointer() {
    let two_kinds = [json!({"osc": "/a", "cc": 74, "nrpn_msb": 1, "nrpn_lsb": 2, "range": [0, 99]})];
    let (v, lost) = list_of(&of("0.5", &two_kinds));
    assert_eq!(v["ChCtrlList"][0]["ctrlIndex"], json!([74]), "{v}");
    lost_once(&lost, "/cc_params/entries/0/ways/1");
    for key in ["cc", "nrpn_msb", "nrpn_lsb", "range"] {
        not_lost(&lost, &format!("/cc_params/entries/0/{key}"));
    }

    let also = [json!({"osc": "/a", "cc": 74, "also": [{"cc": 7}]})];
    let (_, lost) = list_of(&of("0.6", &also));
    lost_once(&lost, "/cc_params/entries/0/ways/1");
    not_lost(&lost, "/cc_params/entries/0/also");
}

#[test]
fn the_controller_list_names_the_lsb_range_of_the_way_it_writes_at_the_typed_pointer() {
    let entries = [json!({"osc": "/a", "nrpn_msb": 1, "nrpn_lsb": 2, "nrpn_lsb_range": [0, 7]})];
    let (_, lost) = list_of(&of("0.5", &entries));
    lost_once(&lost, "/cc_params/entries/0/ways/0/nrpn_lsb_range");
    not_lost(&lost, "/cc_params/entries/0/nrpn_lsb_range");
}

#[test]
fn the_controller_list_names_an_incomplete_message_at_its_flat_pointer_and_not_the_whole_cc() {
    let entries = [json!({"osc": "/a", "cc": 74, "nrpn_msb": 1})];
    let (v, lost) = list_of(&of("0.5", &entries));
    assert_eq!(v["ChCtrlList"][0]["ctrlIndex"], json!([74]), "{v}");
    lost_once(&lost, "/cc_params/entries/0/nrpn_msb");
    not_lost(&lost, "/cc_params/entries/0/cc");
}

#[test]
fn the_controller_list_names_the_directions_of_a_control_with_no_way() {
    let entries = [json!({"osc": "/a", "nrpn_msb": 1, "value_bits": 14, "transmit": "absolute", "recognize": "none"})];
    let (_, lost) = list_of(&of("0.6", &entries));
    for key in ["transmit", "recognize"] {
        let place = format!("/cc_params/entries/0/{key}");
        assert_eq!(lost.iter().filter(|l| l.place == place).count(), 1, "{place}: {lost:?}");
    }
}

#[test]
fn the_controller_list_names_each_note_of_the_way_it_writes_once_at_the_rank_of_that_way() {
    // The list has no `ctrlType` for the first way, so the written one is the second.
    let ways = json!([
        {"ctrlType": "note", "ctrlIndex": [60], "_zz": "n"},
        {"ctrlType": "cc", "ctrlIndex": [74], "_zz": "n"},
        {"ctrlType": "cc", "ctrlIndex": [75], "_zz": "n"},
    ]);
    let d = device_with(json!({"cc_params": {"entries": [{"osc": "/first", "ways": [{"ctrlType": "cc", "ctrlIndex": [1]}]}, {"osc": "/a", "ways": ways}]}}));
    let (v, lost) = list_of(&d);
    assert_eq!(v["ChCtrlList"][1]["ctrlIndex"], json!([74]), "{v}");
    exactly_once(&lost, &at("ways/1/_zz"), "written way");
    // A way not written is named whole, its notes with it.
    for m in [0, 2] {
        lost_once(&lost, &at(&format!("ways/{m}")));
    }
    absent(&lost, &at("_zz"), "the note is the way's, not the control's");
}

// ---- the width of a value in the controller list

/// The width an import of the list written reads back for its one control.
fn width_read_back(file: &str) -> Option<i64> {
    let back = import(file, Format::Midi2Controllers, &crate::common::midi2::source()).unwrap_or_else(|f| panic!("{f}\n{file}"));
    back.value.cc_params.as_ref().unwrap().entries[0].ways[0].value_bits
}

/// For a control of one message of 0.6, on the source and on its conversion: the loss of its width
/// is there exactly when the import of the file reads another one.
#[track_caller]
fn assert_width(entry: Value, lost_width: bool) {
    let entries = [entry.clone()];
    for (version, d) in [("0.6", of("0.6", &entries)), ("converted", conversion("0.6", &entries))] {
        let out = exported(&d, Format::Midi2Controllers);
        let context = format!("{version} {entry}\n{}", out.value);
        let given = entry["value_bits"].as_i64();
        assert_eq!(width_read_back(&out.value) != given, lost_width, "{context}");
        if lost_width {
            exactly_once(&out.lost, "/cc_params/entries/0/ways/0/value_bits", &context);
        } else {
            absent(&out.lost, "/cc_params/entries/0/ways/0/value_bits", &context);
        }
        absent(&out.lost, "/cc_params/entries/0/value_bits", &context);
    }
}

#[test]
fn the_controller_list_names_a_width_that_the_range_turns_into_another() {
    for kind in ["nrpn", "rpn"] {
        let numbers = |bits: i64, range: [i64; 2]| {
            let mut e = json!({"osc": "/a", "value_bits": bits, "range": range});
            e[format!("{kind}_msb")] = json!(1);
            e[format!("{kind}_lsb")] = json!(2);
            e
        };
        assert_width(numbers(14, [0, 100]), true);
        assert_width(numbers(14, [0, 127]), true);
        assert_width(numbers(7, [0, 200]), true);
    }
}

#[test]
fn the_controller_list_names_no_width_that_comes_back() {
    for kind in ["nrpn", "rpn"] {
        for (bits, range) in [(14, None), (14, Some([0, 128])), (14, Some([0, 16383])), (7, None), (7, Some([0, 100]))] {
            let mut e = json!({"osc": "/a", "value_bits": bits});
            e[format!("{kind}_msb")] = json!(1);
            e[format!("{kind}_lsb")] = json!(2);
            if let Some(r) = range {
                e["range"] = json!(r);
            }
            assert_width(e, false);
        }
    }
}

#[test]
fn the_controller_list_names_no_width_of_a_14_bit_control_change_that_comes_back() {
    // 0.6 writes no width on a Control Change pair: the way of its conversion says 14.
    let entries = [json!({"osc": "/a", "cc": 11, "cc_lsb": 43})];
    for (version, d) in [("0.6", of("0.6", &entries)), ("converted", conversion("0.6", &entries))] {
        let out = exported(&d, Format::Midi2Controllers);
        assert_eq!(width_read_back(&out.value), Some(14), "{version}: {}", out.value);
        absent(&out.lost, "/cc_params/entries/0/ways/0/value_bits", version);
    }
}
