//! The pieces of a reading through a `midi_of` resolution (`spec/0.7.md` 5.3.6): the `in` of its
//! ways is judged against the contexts of the joined device and its named values against the
//! reference scale of the entry, and a reading discarded with its control is not judged.

use osd::{Descriptor, FaultKind};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const S07: &str = "https://w3id.org/osd/0.7/device.schema.json";

/// A device of 0.7 that holds the source `bench`.
fn file(extra: Value) -> Value {
    let mut doc = json!({"$schema": S07, "device": {"name": "T", "osc_prefix": "/t"},
        "sources": [{"id": "bench", "type": "hardware-verified", "title": "Bench"}]});
    for (k, v) in extra.as_object().unwrap() {
        doc[k.as_str()] = v.clone();
    }
    doc
}

fn control(osc: &str, number: u8, pieces: Value) -> Value {
    let mut r = json!({"firmware": "1", "source": "bench"});
    for (k, v) in pieces.as_object().unwrap() {
        r[k.as_str()] = v.clone();
    }
    json!({"osc": osc, "ways": [{"ctrlType": "cc", "ctrlIndex": [number]}], "readings": [r]})
}

fn catalogue(files: &[(&str, Value)]) -> BTreeMap<String, String> {
    files.iter().map(|(id, v)| (id.to_string(), v.to_string())).collect()
}

/// `acme/a`, whose controls are `own`, a `midi_of` of `acme/b`, which declares the dimension
/// `mode` and holds a control `/b`.
fn pair(own: Value) -> BTreeMap<String, String> {
    let mut a = file(json!({"cc_params": {"entries": [own]}}));
    a["midi_of"] = json!("acme/b");
    a.as_object_mut().unwrap().remove("sources");
    let b = file(json!({"contexts": {"mode": {"values": [{"id": "poly"}]}},
        "cc_params": {"entries": [control("/b", 2, json!({}))]}}));
    catalogue(&[("acme/a", a), ("acme/b", b)])
}

fn way_in(dimension: &str, value: &str) -> Value {
    json!({"ways": [{"ctrlType": "cc", "ctrlIndex": [1], "in": {dimension: value}}]})
}

#[test]
fn a_resolution_admits_a_way_of_a_reading_in_a_context_of_the_joined_device_and_carries_it() {
    let own = control("/a", 1, way_in("mode", "poly"));
    let r = osd::resolve("acme/a", &pair(own.clone())).unwrap_or_else(|f| panic!("{f}"));
    let doc: Value = serde_json::from_str(&osd::write(&Descriptor::Device(Box::new(r.device)))).unwrap();
    assert!(doc["cc_params"]["entries"].as_array().unwrap().contains(&own), "{doc}");
}

#[test]
fn a_resolution_judges_the_contexts_of_the_ways_of_a_kept_reading_like_those_of_the_entry() {
    for (dimension, value, under) in [("layer", "a", "in/layer"), ("mode", "duo", "in/mode")] {
        let own = control("/a", 1, way_in(dimension, value));
        let f = osd::resolve("acme/a", &pair(own)).expect_err("a context the joined device does not declare");
        assert_eq!(
            (f.kind, f.file.as_deref(), f.pointer.ends_with(&format!("/readings/0/ways/0/{under}"))),
            (FaultKind::BadValue, Some("acme/a"), true),
            "{f}"
        );
    }
}

#[test]
fn a_resolution_judges_a_named_value_of_a_kept_reading_against_the_scale_of_the_entry() {
    let own = control("/a", 1, json!({"values": [{"value": 200, "title": "Too high"}]}));
    let f = osd::resolve("acme/a", &pair(own)).expect_err("a value outside the scale");
    assert_eq!(f.kind, FaultKind::BadValue, "{f}");
    assert!(f.pointer.ends_with("/readings/0/values/0/value"), "{f}");
}

#[test]
fn a_reading_of_a_control_replaced_at_the_same_address_is_discarded_with_its_pieces() {
    // The middle link of the chain has no contexts of its own: its reading names a dimension no file
    // declares, and the file asked for replaces its control.
    let mut a = file(json!({"cc_params": {"entries": [{"osc": "/a", "ways": [{"ctrlType": "cc", "ctrlIndex": [9]}]}]}}));
    a["midi_of"] = json!("acme/b");
    a.as_object_mut().unwrap().remove("sources");
    let mut b = file(json!({"cc_params": {"entries": [control("/a", 1, way_in("layer", "a"))]}}));
    b["midi_of"] = json!("acme/c");
    b.as_object_mut().unwrap().remove("sources");
    let c = file(json!({"cc_params": {"entries": [control("/c", 3, json!({}))]}}));
    let r = osd::resolve("acme/a", &catalogue(&[("acme/a", a), ("acme/b", b), ("acme/c", c)])).unwrap_or_else(|f| panic!("{f}"));
    let text = osd::write(&Descriptor::Device(Box::new(r.device)));
    assert!(!text.contains("layer"), "{text}");
}
