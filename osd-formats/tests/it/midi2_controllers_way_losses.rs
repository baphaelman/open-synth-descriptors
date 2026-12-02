//! The Property Exchange controller resources have no property for the contexts (`in`) or the slice of a
//! way: the export names each, at the way it writes, as lost, and names nothing for a way it does not write.

use crate::common::fields::page;
use crate::common::midi2::*;
use crate::common::midnam::lost_at;
use osd_formats::Loss;
use serde_json::{json, Value};

fn contexts() -> Value {
    json!({"part": {"values": [{"id": "a"}, {"id": "b"}]}})
}

fn with_ways(entries: Value) -> osd::Resolved {
    device(json!({"contexts": contexts(), "cc_params": {"entries": entries}}))
}

fn lost_once(lost: &[Loss], at: &str) {
    let found = lost_at(lost, at);
    assert_eq!(found.len(), 1, "{at}: {lost:?}");
    assert!(!found[0].reason.is_empty(), "{at}: {lost:?}");
}

fn not_lost(lost: &[Loss], at: &str) {
    assert!(lost_at(lost, at).is_empty(), "{at}: {lost:?}");
}

#[test]
fn the_in_of_the_written_way_is_named_lost_at_its_way() {
    let d = with_ways(json!([{"osc": "/a", "ways": [{"ctrlType": "cc", "ctrlIndex": [1], "in": {"part": "a"}}]}]));
    let (v, lost) = exported(&d);
    assert_eq!(list(&v).len(), 1);
    lost_once(&lost, "/cc_params/entries/0/ways/0/in");
    not_lost(&lost, "/cc_params/entries/0/ways/0/slice");
}

#[test]
fn the_slice_of_the_written_way_is_named_lost_at_its_way() {
    let d = with_ways(json!([{"osc": "/a", "ways": [{"ctrlType": "cc", "ctrlIndex": [1], "slice": [0, 10]}]}]));
    let (_, lost) = exported(&d);
    lost_once(&lost, "/cc_params/entries/0/ways/0/slice");
    not_lost(&lost, "/cc_params/entries/0/ways/0/in");
}

#[test]
fn a_way_with_both_names_each_and_a_way_with_neither_names_none() {
    let d = with_ways(json!([
        {"osc": "/a", "ways": [{"ctrlType": "cc", "ctrlIndex": [1], "in": {"part": ["a", "b"]}, "slice": [5, 9]}]},
        {"osc": "/b", "ways": [{"ctrlType": "nrpn", "ctrlIndex": [1, 2], "value_bits": 14}]},
        {"osc": "/c", "ways": [{"ctrlType": "cc", "ctrlIndex": [3], "in": {"part": "b"}}]},
    ]));
    let (_, lost) = exported(&d);
    lost_once(&lost, "/cc_params/entries/0/ways/0/in");
    lost_once(&lost, "/cc_params/entries/0/ways/0/slice");
    not_lost(&lost, "/cc_params/entries/1/ways/0/in");
    not_lost(&lost, "/cc_params/entries/1/ways/0/slice");
    lost_once(&lost, "/cc_params/entries/2/ways/0/in");
    not_lost(&lost, "/cc_params/entries/2/ways/0/slice");
}

#[test]
fn the_in_and_slice_are_named_at_the_index_of_the_way_written_not_of_the_first() {
    let d = with_ways(json!([{"osc": "/a", "ways": [
        {"ctrlType": "note", "ctrlIndex": [60], "in": {"part": "a"}, "slice": [0, 1]},
        {"ctrlType": "cc", "ctrlIndex": [7], "in": {"part": "b"}, "slice": [2, 3]},
    ]}]));
    let (v, lost) = exported(&d);
    assert_eq!(list(&v)[0]["ctrlIndex"], json!([7]));
    lost_once(&lost, "/cc_params/entries/0/ways/1/in");
    lost_once(&lost, "/cc_params/entries/0/ways/1/slice");
    not_lost(&lost, "/cc_params/entries/0/ways/0/in");
    not_lost(&lost, "/cc_params/entries/0/ways/0/slice");
    lost_once(&lost, "/cc_params/entries/0/ways/0");
}

#[test]
fn a_way_not_written_is_lost_whole_without_a_loss_at_its_in_or_slice() {
    let d = with_ways(json!([{"osc": "/a", "ways": [
        {"ctrlType": "cc", "ctrlIndex": [7]},
        {"ctrlType": "cc", "ctrlIndex": [8], "in": {"part": "a"}, "slice": [0, 10]},
    ]}]));
    let (_, lost) = exported(&d);
    lost_once(&lost, "/cc_params/entries/0/ways/1");
    not_lost(&lost, "/cc_params/entries/0/ways/1/in");
    not_lost(&lost, "/cc_params/entries/0/ways/1/slice");
    not_lost(&lost, "/cc_params/entries/0/ways/0/in");
    not_lost(&lost, "/cc_params/entries/0/ways/0/slice");
}

#[test]
fn a_device_before_0_7_after_conversion_names_nothing_at_in_or_slice() {
    let doc = json!({
        "$schema": "https://w3id.org/osd/0.6/device.schema.json",
        "_sources": [{"type": "community-re", "url": "https://example.org/d", "author": "Dee", "license": "CC0-1.0"}],
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
        "cc_params": {"entries": [{"osc": "/a", "cc": 74}]},
    });
    let d = crate::common::resolved(crate::common::device_from(&doc.to_string()));
    let (_, lost) = exported(&d);
    not_lost(&lost, "/cc_params/entries/0/ways/0/in");
    not_lost(&lost, "/cc_params/entries/0/ways/0/slice");
}

#[test]
fn the_page_documents_the_losses_at_the_in_and_the_slice_of_a_way() {
    let text = page("midi2-controllers");
    assert!(text.contains("/ways/M/in"), "the page does not name /ways/M/in");
    assert!(text.contains("/ways/M/slice"), "the page does not name /ways/M/slice");
}
