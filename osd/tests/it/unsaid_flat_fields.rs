//! `CcEntry::fields_no_way_says`: of an entry read from a text of 0.4 to 0.6, the flat `range`
//! and the `value_bits` of a message not fully known that no way takes are said, at their place in
//! the entry, beside the numbers of that message; a `range` that a way takes, or that an entry with
//! no way keeps, is not.

use osd::{Descriptor, Kind};
use serde_json::{json, Value};

const ALL: [&str; 3] = ["0.4", "0.5", "0.6"];

fn unsaid(version: &str, entry: &Value) -> Vec<String> {
    let mut doc = json!({
        "device": {"name": "T", "osc_prefix": "/t"},
        "cc_params": {"channel": 0, "entries": [entry]},
    });
    if version != "0.4" {
        doc["$schema"] = json!(format!("https://w3id.org/osd/{version}/device.schema.json"));
    }
    match osd::read(&doc.to_string(), Kind::Device) {
        Ok(Descriptor::Device(d)) => d.cc_params.as_ref().unwrap().entries[0].fields_no_way_says(),
        other => panic!("{version} {entry}: {other:?}"),
    }
}

/// The places said, each as often as it is said, whatever their order.
#[track_caller]
fn assert_says(version: &str, entry: Value, places: &[&str]) {
    let mut said = unsaid(version, &entry);
    said.sort();
    let mut want: Vec<String> = places.iter().map(|p| p.to_string()).collect();
    want.sort();
    assert_eq!(said, want, "{version} {entry}");
}

#[test]
fn the_range_beside_an_also_with_no_flat_message_is_said() {
    assert_says("0.6", json!({"osc": "/a", "range": [0, 99], "also": [{"cc": 7}]}), &["range"]);
    assert_says("0.6", json!({"osc": "/a", "range": [0, 99], "also": [{"cc": 7, "range": [0, 9]}, {"cc": 8}]}), &["range"]);
}

#[test]
fn the_range_and_width_of_a_flat_incomplete_message_beside_an_also_way_are_said_with_its_number() {
    for number in ["nrpn_msb", "nrpn_lsb", "rpn_msb", "rpn_lsb"] {
        let entry = json!({"osc": "/a", number: 1, "value_bits": 14, "range": [0, 99], "also": [{"cc": 7}]});
        assert_says("0.6", entry, &[number, "value_bits", "range"]);
    }
    assert_says("0.6", json!({"osc": "/a", "cc_lsb": 38, "range": [0, 99], "also": [{"cc": 7}]}), &["cc_lsb", "range"]);
}

#[test]
fn the_range_and_width_of_an_incomplete_element_of_also_are_said_at_its_place() {
    let element = json!({"nrpn_msb": 1, "value_bits": 14, "range": [0, 9]});
    assert_says(
        "0.6",
        json!({"osc": "/a", "cc": 74, "also": [element]}),
        &["also/0/nrpn_msb", "also/0/value_bits", "also/0/range"],
    );
    assert_says(
        "0.6",
        json!({"osc": "/a", "cc": 74, "range": [0, 99], "also": [{"cc": 7}, element]}),
        &["also/1/nrpn_msb", "also/1/value_bits", "also/1/range"],
    );
}

#[test]
fn the_width_of_the_incomplete_message_of_a_control_with_no_way_is_said_and_its_kept_range_is_not() {
    assert_says("0.6", json!({"osc": "/a", "nrpn_msb": 1, "value_bits": 14, "range": [0, 99]}), &["nrpn_msb", "value_bits"]);
}

#[test]
fn the_range_of_an_incomplete_element_of_also_is_said_when_the_control_has_no_way() {
    let entry = json!({"osc": "/a", "range": [0, 99], "also": [{"rpn_lsb": 2, "value_bits": 7, "range": [0, 9]}]});
    assert_says("0.6", entry, &["also/0/rpn_lsb", "also/0/value_bits", "also/0/range"]);
}

#[test]
fn a_range_that_a_way_takes_is_not_said() {
    for version in ALL {
        assert_says(version, json!({"osc": "/a", "cc": 74, "range": [0, 99]}), &[]);
        assert_says(version, json!({"osc": "/a", "nrpn_msb": 1, "nrpn_lsb": 2, "range": [0, 99]}).with_width(version), &[]);
    }
    // Before 0.6 an entry may give a whole CC beside half an NRPN: the CC takes the range.
    for version in ["0.4", "0.5"] {
        assert_says(version, json!({"osc": "/a", "cc": 74, "nrpn_msb": 1, "range": [0, 99]}), &["nrpn_msb"]);
    }
    assert_says("0.6", json!({"osc": "/a", "cc": 74, "range": [0, 99], "also": [{"cc": 7, "range": [0, 9]}]}), &[]);
}

#[test]
fn a_range_that_a_control_with_no_way_keeps_is_not_said() {
    for version in ALL {
        assert_says(version, json!({"osc": "/a", "range": [0, 99]}), &[]);
        // 0.6 says the width of an NRPN, which no way takes here.
        let said: &[&str] = if version == "0.6" { &["nrpn_msb", "value_bits"] } else { &["nrpn_msb"] };
        assert_says(version, json!({"osc": "/a", "nrpn_msb": 1, "range": [0, 99]}).with_width(version), said);
        assert_says(version, json!({"osc": "/a", "cc_lsb": 38, "range": [0, 99]}), &["cc_lsb"]);
    }
}

#[test]
fn a_control_of_0_7_says_no_flat_field() {
    let doc = json!({
        "$schema": "https://w3id.org/osd/0.7/device.schema.json",
        "device": {"name": "T", "osc_prefix": "/t"},
        "cc_params": {"entries": [{"osc": "/a", "ways": [], "range": [0, 99], "_range": [0, 9]}]},
    });
    match osd::read(&doc.to_string(), Kind::Device) {
        Ok(Descriptor::Device(d)) => assert_eq!(d.cc_params.unwrap().entries[0].fields_no_way_says(), Vec::<String>::new()),
        other => panic!("{other:?}"),
    }
}

/// An NRPN of 0.6 says its width; the versions before have no such field.
trait Width {
    fn with_width(self, version: &str) -> Value;
}

impl Width for Value {
    fn with_width(mut self, version: &str) -> Value {
        if version == "0.6" {
            self["value_bits"] = json!(14);
        }
        self
    }
}
