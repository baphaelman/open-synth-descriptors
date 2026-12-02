//! The MIDNAM export names each field of a control, of the way it writes and of a bank that its
//! document does not carry, each at its pointer (docs/CADRE.md R8, docs/midnam.md).

use crate::common::fields::{lost_once, not_lost, page};
use crate::common::midnam::{device_with, exported, lost_at};
use crate::common::{device_from, resolved};
use osd_formats::Loss;
use serde_json::{json, Value};

/// A device of 0.7 with these blocks, and what they need beside them: the vocabulary of a role and
/// the context a way may name.
fn device_of(blocks: Value) -> osd::Resolved {
    let mut doc = json!({
        "$schema": "https://w3id.org/osd/0.7/device.schema.json",
        "sources": [{"type": "community-re", "url": "https://example.org/d", "author": "Dee", "license": "CC-BY-4.0"}],
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
        "role_vocabulary": "1",
        "contexts": {"part": {"values": [{"id": "a"}]}},
    });
    doc.as_object_mut().unwrap().extend(blocks.as_object().expect("an object of blocks").clone());
    read(doc)
}

/// The device read, declaring the `lua` a transform requires.
fn read(mut doc: Value) -> osd::Resolved {
    if doc.to_string().contains("\"transform") {
        doc["capabilities"] = json!(["lua"]);
    }
    resolved(device_from(&doc.to_string()))
}

fn controls(entries: Value) -> osd::Resolved {
    device_of(json!({"cc_params": {"entries": entries}}))
}

fn each_lost_once(lost: &[Loss], at: &str, fields: &[&str]) {
    for field in fields {
        lost_once(lost, &format!("{at}/{field}"));
    }
}

fn none_lost(lost: &[Loss], at: &str, fields: &[&str]) {
    for field in fields {
        not_lost(lost, &format!("{at}/{field}"));
    }
}

/// The places under a pointer, sorted.
fn places_under(lost: &[Loss], at: &str) -> Vec<String> {
    let start = format!("{at}/");
    let mut out: Vec<String> = lost.iter().filter(|l| l.place == at || l.place.starts_with(&start)).map(|l| l.place.clone()).collect();
    out.sort();
    out
}

// ---- an entry of cc_params ------------------------------------------------------------------

/// The fields of an entry with a way that the document does not carry, the notes as pointer segments.
const LOST_OF_AN_ENTRY: [&str; 15] = [
    "description", "value_description", "notes", "scale", "priority", "step_count", "polarity", "channel", "section", "readings", "expects",
    "transform", "role", "_zz", "_a~1b~0c",
];

/// An entry of one written way that fills every field an entry with a way may hold.
fn full_entry(osc: &str, ways: Value) -> Value {
    json!({"osc": osc, "title": "Cutoff", "description": "Opens", "value_description": "0 closed", "notes": "n", "scale": [0, 127],
        "default": 64, "priority": 1, "step_count": 8, "values": [{"value": 0, "title": "Off"}, {"value": 127, "title": "On"}],
        "polarity": "bipolar", "channel": 2, "section": "Filter", "readings": [{"firmware": "1.0"}], "expects": "switch",
        "transform": "x * 2", "role": {"parts": [{"part": "filter"}], "setting": "cutoff"},
        "ways": ways, "_zz": "n", "_a/b~c": "n"})
}

#[test]
fn each_field_of_a_control_but_its_address_title_ways_values_and_default_is_lost_at_its_pointer() {
    let d = controls(json!([
        full_entry("/filter/cutoff", json!([{"ctrlType": "cc", "ctrlIndex": [74]}])),
        {"osc": "/plain", "title": "Plain", "default": 1, "values": [{"value": 1, "title": "One"}], "ways": [{"ctrlType": "cc", "ctrlIndex": [75]}]},
        full_entry("/filter/other", json!([{"ctrlType": "nrpn", "ctrlIndex": [1, 2], "value_bits": 14}])),
    ]));
    let lost = exported(&d).1;
    for n in [0, 2] {
        let at = format!("/cc_params/entries/{n}");
        each_lost_once(&lost, &at, &LOST_OF_AN_ENTRY);
        none_lost(&lost, &at, &["osc", "title", "ways", "values", "default"]);
        assert!(lost_at(&lost, &at).is_empty(), "the entry is written: {lost:?}");
    }
    assert_eq!(places_under(&lost, "/cc_params/entries/1"), Vec::<String>::new(), "{lost:?}");
}

#[test]
fn the_priority_step_count_and_scale_of_a_control_are_each_lost_even_given_alone_and_when_the_scale_converts_the_values() {
    for (field, value) in [("priority", json!(5)), ("step_count", json!(2)), ("scale", json!([0, 10])), ("readings", json!([{"firmware": "2.0"}]))] {
        let mut entry = json!({"osc": "/a", "default": 5, "values": [{"value": 10, "title": "Top"}], "ways": [{"ctrlType": "cc", "ctrlIndex": [1], "range": [0, 100]}]});
        entry[field] = value;
        let lost = exported(&controls(json!([entry]))).1;
        assert_eq!(places_under(&lost, "/cc_params"), [format!("/cc_params/entries/0/{field}")], "{lost:?}");
        assert!(!lost_at(&lost, &format!("/cc_params/entries/0/{field}"))[0].reason.is_empty());
    }
}

#[test]
fn a_control_none_of_whose_ways_is_written_is_lost_whole_and_field_by_field() {
    let wayless = json!({"osc": "/bank", "title": "Bank", "ways": [], "scale": [0, 7], "range": [0, 3], "default": 1, "priority": 2, "step_count": 4,
        "values": [{"value": 1, "title": "One"}], "transmit": "absolute", "recognize": "none", "nrpn_lsb_range": [0, 15], "section": "Last",
        "_zz": "n", "_a/b~c": "n"});
    let unwritable = json!({"osc": "/touch", "title": "Touch", "priority": 3, "step_count": 4, "scale": [0, 127], "ways": [{"ctrlType": "chPress", "transmit": "absolute", "_zz": "n"}]});
    let lost = exported(&controls(json!([wayless, unwritable]))).1;
    for at in ["/cc_params/entries/0", "/cc_params/entries/1"] {
        let whole = lost_at(&lost, at);
        assert!(whole.len() == 1 && !whole[0].reason.is_empty(), "{at}: {lost:?}");
        none_lost(&lost, at, &["osc", "title", "values", "default"]);
    }
    each_lost_once(&lost, "/cc_params/entries/0", &["scale", "range", "priority", "step_count", "transmit", "recognize", "nrpn_lsb_range", "section", "_zz", "_a~1b~0c"]);
    each_lost_once(&lost, "/cc_params/entries/1", &["scale", "priority", "step_count"]);
    // A way not written is named whole, with no loss per field.
    lost_once(&lost, "/cc_params/entries/1/ways/0");
}

// ---- the way written ------------------------------------------------------------------------

#[test]
fn each_field_of_the_written_way_but_its_type_number_range_and_width_is_lost_at_its_pointer() {
    let cc = json!({"ctrlType": "cc", "ctrlIndex": [74], "range": [0, 100], "value_bits": 7, "transmit": "absolute", "recognize": "none",
        "in": {"part": "a"}, "slice": [0, 50], "_zz": "n", "_a/b~c": "n"});
    let nrpn = json!({"ctrlType": "nrpn", "ctrlIndex": [1, 2], "value_bits": 14, "range": [0, 100], "nrpn_lsb_range": [0, 15], "transmit": "both", "recognize": "relative"});
    let lost = exported(&controls(json!([{"osc": "/a", "ways": [cc]}, {"osc": "/b", "ways": [nrpn]}]))).1;
    each_lost_once(&lost, "/cc_params/entries/0/ways/0", &["transmit", "recognize", "in", "slice", "_zz", "_a~1b~0c"]);
    each_lost_once(&lost, "/cc_params/entries/1/ways/0", &["nrpn_lsb_range", "transmit", "recognize"]);
    for n in [0, 1] {
        let at = format!("/cc_params/entries/{n}/ways/0");
        none_lost(&lost, &at, &["ctrlType", "ctrlIndex", "range", "value_bits"]);
        assert!(lost_at(&lost, &at).is_empty(), "the way is written: {lost:?}");
    }
}

#[test]
fn the_written_way_is_the_one_whose_fields_are_lost_and_each_other_way_is_lost_whole() {
    let ways = json!([
        {"ctrlType": "chPress", "transmit": "absolute", "_zz": "n"},
        {"ctrlType": "cc", "ctrlIndex": [74], "recognize": "both", "_zz": "n"},
        {"ctrlType": "cc", "ctrlIndex": [75], "transmit": "none", "recognize": "none", "_zz": "n"},
    ]);
    let lost = exported(&controls(json!([{"osc": "/a", "ways": ways}]))).1;
    assert_eq!(
        places_under(&lost, "/cc_params/entries/0"),
        ["/cc_params/entries/0/ways/0", "/cc_params/entries/0/ways/1/_zz", "/cc_params/entries/0/ways/1/recognize", "/cc_params/entries/0/ways/2"],
        "{lost:?}"
    );
    assert!(lost.iter().all(|l| !l.reason.is_empty()), "{lost:?}");
}

#[test]
fn the_conditional_losses_of_the_number_width_and_range_of_the_written_way_remain_once() {
    let pair = json!({"ctrlType": "cc", "ctrlIndex": [74, 10], "value_bits": 14});
    let narrow = json!({"ctrlType": "nrpn", "ctrlIndex": [1, 2], "value_bits": 7, "range": [100, 0]});
    let lost = exported(&controls(json!([{"osc": "/a", "ways": [pair]}, {"osc": "/b", "ways": [narrow]}]))).1;
    lost_once(&lost, "/cc_params/entries/0/ways/0/ctrlIndex");
    each_lost_once(&lost, "/cc_params/entries/1/ways/0", &["value_bits", "range"]);
    none_lost(&lost, "/cc_params/entries/0/ways/0", &["value_bits", "ctrlType"]);
    none_lost(&lost, "/cc_params/entries/1/ways/0", &["ctrlIndex", "ctrlType"]);
}

// ---- a bank ---------------------------------------------------------------------------------

fn banks(banks: Value) -> osd::Resolved {
    device_of(json!({"programs": {"banks": banks}}))
}

#[test]
fn the_writable_of_a_bank_is_lost_at_its_pointer_whether_true_or_false_and_only_when_given() {
    let lost = exported(&banks(json!([
        {"name": "A", "size": 2, "writable": true},
        {"name": "B", "size": 2},
        {"name": "C", "size": 2, "writable": false},
    ])))
    .1;
    assert_eq!(places_under(&lost, "/programs"), ["/programs/banks/0/writable", "/programs/banks/2/writable"], "{lost:?}");
    assert!(lost.iter().all(|l| !l.reason.is_empty()), "{lost:?}");
}

#[test]
fn each_field_of_a_bank_but_its_name_select_size_and_numbers_is_lost_at_its_pointer() {
    let full = json!({"name": "A", "msb": 1, "lsb": 2, "size": 4, "first_pc": 0, "first_number": 1, "display": "A01-A04", "channel": 3,
        "selects": "sound", "writable": false, "_zz": "n", "_a/b~c": "n"});
    let lost = exported(&banks(json!([full]))).1;
    each_lost_once(&lost, "/programs/banks/0", &["writable", "display", "channel", "selects", "_zz", "_a~1b~0c"]);
    none_lost(&lost, "/programs/banks/0", &["name", "msb", "lsb", "size", "first_pc", "first_number"]);
    assert!(lost_at(&lost, "/programs/banks/0").is_empty(), "{lost:?}");
}

#[test]
fn a_control_a_way_and_a_bank_of_the_carried_fields_alone_lose_nothing() {
    let d = device_with(json!({
        "cc_params": {"entries": [{"osc": "/a", "title": "A", "default": 1, "values": [{"value": 1, "title": "One"}],
            "ways": [{"ctrlType": "cc", "ctrlIndex": [1], "range": [0, 127], "value_bits": 7}]}]},
        "programs": {"banks": [{"name": "A", "msb": 1, "lsb": 2, "size": 4, "first_pc": 0, "first_number": 1}]},
    }));
    let lost = exported(&d).1;
    let places: Vec<&str> = lost.iter().map(|l| l.place.as_str()).collect();
    assert_eq!(places, ["/device/osc_prefix"], "{lost:?}");
}

// ---- a device before 0.7 --------------------------------------------------------------------

/// A device of 0.6 with these controls.
fn before_0_7(entries: Value) -> osd::Resolved {
    let doc = json!({
        "$schema": "https://w3id.org/osd/0.6/device.schema.json",
        "_sources": [{"type": "community-re", "url": "https://example.org/d", "author": "Dee", "license": "CC0-1.0"}],
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
        "cc_params": {"entries": entries},
    });
    read(doc)
}

/// The flat fields of a text before 0.7 that say a message.
const FLAT: [&str; 9] = ["cc", "cc_lsb", "nrpn_msb", "nrpn_lsb", "rpn_msb", "rpn_lsb", "range", "value_bits", "also"];

#[test]
fn the_flat_fields_of_a_written_message_before_0_7_are_not_lost_and_its_direction_is_lost_at_the_written_way() {
    let d = before_0_7(json!([
        {"osc": "/a", "cc": 74, "range": [0, 100], "transmit": "absolute", "recognize": "none", "priority": 1, "step_count": 4,
            "transform_reverse": "x / 2", "_zz": "n"},
        {"osc": "/b", "cc": 1, "cc_lsb": 33},
        {"osc": "/c", "nrpn_msb": 1, "nrpn_lsb": 2, "value_bits": 14, "nrpn_lsb_range": [0, 15]},
        {"osc": "/d", "rpn_msb": 0, "rpn_lsb": 1, "value_bits": 14},
    ]));
    let lost = exported(&d).1;
    each_lost_once(&lost, "/cc_params/entries/0/ways/0", &["transmit", "recognize"]);
    each_lost_once(&lost, "/cc_params/entries/0", &["priority", "step_count", "_zz"]);
    // 0.7 keeps `transform_reverse`, which MIDNAM does not write: the export names it lost at the given device's pointer.
    lost_once(&lost, "/cc_params/entries/0/transform_reverse");
    none_lost(&lost, "/cc_params/entries/0", &["transmit", "recognize"]);
    lost_once(&lost, "/cc_params/entries/2/ways/0/nrpn_lsb_range");
    not_lost(&lost, "/cc_params/entries/2/nrpn_lsb_range");
    for n in 0..4 {
        none_lost(&lost, &format!("/cc_params/entries/{n}"), &FLAT);
    }
}

#[test]
fn the_direction_of_a_control_before_0_7_without_a_way_is_lost_at_the_entry() {
    let d = before_0_7(json!([{"osc": "/bank", "range": [0, 3], "transmit": "absolute", "recognize": "none"}]));
    let lost = exported(&d).1;
    assert_eq!(lost_at(&lost, "/cc_params/entries/0").len(), 1, "{lost:?}");
    each_lost_once(&lost, "/cc_params/entries/0", &["range", "transmit", "recognize"]);
}

#[test]
fn the_other_messages_of_a_control_before_0_7_are_lost_as_ways_and_the_incomplete_ones_at_their_flat_place_once() {
    let d = before_0_7(json!([
        {"osc": "/a", "cc": 74, "also": [{"nrpn_msb": 1, "nrpn_lsb": 8, "value_bits": 14}, {"nrpn_msb": 2, "value_bits": 14}]},
        {"osc": "/b", "nrpn_msb": 3, "value_bits": 14, "nrpn_lsb_range": [0, 15]},
    ]));
    let lost = exported(&d).1;
    lost_once(&lost, "/cc_params/entries/0/ways/1");
    lost_once(&lost, "/cc_params/entries/0/also/1/nrpn_msb");
    none_lost(&lost, "/cc_params/entries/0", &["cc", "also/0"]);
    lost_once(&lost, "/cc_params/entries/1/nrpn_msb");
    lost_once(&lost, "/cc_params/entries/1/nrpn_lsb_range");
    let mut places: Vec<&str> = lost.iter().map(|l| l.place.as_str()).collect();
    places.sort();
    let all = places.len();
    places.dedup();
    assert_eq!(places.len(), all, "a pointer is named twice: {lost:?}");
}

// ---- the page -------------------------------------------------------------------------------

#[test]
fn the_page_says_the_export_loses_the_fields_of_a_control_a_way_and_a_bank_it_does_not_carry() {
    let text = page("midnam");
    let section = text.split_once("\n## What the export writes\n").expect("the section").1;
    let section = section.split("\n## ").next().unwrap();
    for field in ["priority", "step_count", "scale", "readings", "transmit", "recognize", "writable"] {
        assert!(section.contains(&format!("`{field}`")), "« What the export writes » does not name `{field}`");
    }
}
