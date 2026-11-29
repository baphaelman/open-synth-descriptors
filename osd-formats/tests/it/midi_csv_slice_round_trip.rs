//! A descriptor whose controls share a message by slices, exported to a pencilresearch/midi CSV
//! then imported (osd-formats/docs/CADRE.md R16): the slices equal to their ranges come back, and
//! the others are named.

use crate::common::fields::{held, trip, Trip};
use crate::common::{device_from, parse, resolved, HEADER};
use osd_formats::{export, Format};
use serde_json::{json, Value};

/// A device of the controls given as (title, ways), each at the address the import builds.
fn device(controls: &[(&str, Value)]) -> osd::Device {
    let list: Vec<Value> = controls
        .iter()
        .map(|(title, ways)| json!({"osc": format!("/filter/{}", title.to_lowercase()), "title": title, "section": "Filter", "ways": ways}))
        .collect();
    let doc = json!({
        "$schema": "https://w3id.org/osd/0.7/device.schema.json",
        "sources": [{"type": "vendor-doc", "url": "https://example.org/d", "license": "CC0-1.0"}],
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
        "cc_params": {"entries": list},
    });
    device_from(&doc.to_string())
}

fn cc(range: [i64; 2], slice: [i64; 2]) -> Value {
    json!({"ctrlType": "cc", "ctrlIndex": [5], "range": range, "slice": slice})
}

fn nrpn(range: [i64; 2], slice: [i64; 2]) -> Value {
    json!({"ctrlType": "nrpn", "ctrlIndex": [1, 2], "value_bits": 14, "range": range, "slice": slice})
}

/// Each way of each control comes back with its slice and range, and no loss names anything but the
/// credit of the sources.
#[track_caller]
fn comes_back_whole(t: &Trip) {
    assert_eq!(t.back.pointer("/cc_params/entries"), t.given.pointer("/cc_params/entries"), "losses: {:?}", t.lost);
    let places: Vec<&str> = t.lost.iter().map(|l| l.place.as_str()).collect();
    assert_eq!(places, ["/sources"]);
}

#[test]
fn controls_sharing_a_cc_by_slices_equal_to_their_ranges_come_back_with_them() {
    let d = device(&[("Low", json!([cc([0, 63], [0, 63])])), ("High", json!([cc([64, 127], [64, 127])]))]);
    comes_back_whole(&trip(Format::MidiCsv, d));
}

#[test]
fn controls_sharing_a_cc_and_an_nrpn_of_the_same_range_come_back_with_both_slices() {
    let d = device(&[
        ("Low", json!([cc([0, 63], [0, 63]), nrpn([0, 63], [0, 63])])),
        ("High", json!([cc([64, 127], [64, 127]), nrpn([64, 127], [64, 127])])),
    ]);
    comes_back_whole(&trip(Format::MidiCsv, d));
}

#[test]
fn the_export_writes_the_own_bounds_columns_of_each_way_that_holds_a_slice() {
    let d = device(&[
        ("Low", json!([cc([0, 63], [0, 63]), nrpn([0, 63], [0, 63])])),
        ("High", json!([cc([64, 127], [64, 127]), nrpn([64, 127], [64, 127])])),
    ]);
    let out = export(&resolved(d), Format::MidiCsv).unwrap();
    let records = parse(&out.value);
    let cells = |record: usize| -> Vec<&str> {
        ["cc_min_value", "cc_max_value", "nrpn_min_value", "nrpn_max_value"]
            .iter()
            .map(|c| records[record][HEADER.iter().position(|h| h == c).unwrap()].as_str())
            .collect()
    };
    assert_eq!(cells(1), ["0", "63", "0", "63"]);
    assert_eq!(cells(2), ["64", "127", "64", "127"]);
}

#[track_caller]
fn named_at(t: &Trip, pointer: &str) {
    assert_ne!(t.back.pointer(pointer), t.given.pointer(pointer), "{pointer} comes back");
    assert!(held(&t.lost, pointer), "{pointer} is not named: {:?}", t.lost);
}

#[test]
fn a_slice_on_a_message_no_other_control_shares_is_named_at_its_pointer() {
    for way in [cc([0, 63], [0, 63]), cc([0, 127], [0, 63])] {
        let t = trip(Format::MidiCsv, device(&[("Low", json!([way]))]));
        assert!(t.lost.iter().any(|l| l.place == "/cc_params/entries/0/ways/0/slice"), "{:?}", t.lost);
        named_at(&t, "/cc_params/entries/0/ways/0/slice");
    }
}

#[test]
fn a_slice_that_differs_from_its_range_is_named_and_the_slice_beside_it_comes_back() {
    let t = trip(Format::MidiCsv, device(&[("Low", json!([cc([0, 63], [0, 31])])), ("High", json!([cc([64, 127], [64, 127])]))]));
    assert!(t.lost.iter().any(|l| l.place == "/cc_params/entries/0/ways/0/slice"), "{:?}", t.lost);
    assert!(!held(&t.lost, "/cc_params/entries/1/ways/0/slice"), "{:?}", t.lost);
    assert_eq!(t.back.pointer("/cc_params/entries/1/ways/0/slice"), Some(&json!([64, 127])));
}

#[test]
fn slices_whose_ranges_meet_are_not_given_back_and_are_named() {
    let t = trip(Format::MidiCsv, device(&[("Low", json!([cc([0, 127], [0, 63])])), ("High", json!([cc([0, 127], [64, 127])]))]));
    assert!(t.lost.iter().any(|l| l.place == "/cc_params/entries/0/ways/0/slice"), "{:?}", t.lost);
    assert!(held(&t.lost, "/cc_params/entries/1/ways/0/slice"), "{:?}", t.lost);
}
