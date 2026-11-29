//! The devices the Electra One export writes: one per channel and per value of the context
//! `device` of the ways written, each message designating its own, and what a re-import does not
//! give back named in the losses (osd-formats/docs/CADRE.md R8).

use crate::common::electra::*;
use crate::common::fields::named;
use osd_formats::{export, Format, Loss};
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// A device of 0.7 of these controls, with these contexts when not null.
fn device_of(contexts: Value, table_channel: Option<u8>, entries: Vec<Value>) -> osd::Resolved {
    let mut doc = json!({
        "$schema": "https://w3id.org/osd/0.7/device.schema.json",
        "sources": [{"type": "community-re", "url": "https://example.org/d", "license": "CC0-1.0"}],
        "device": {"name": "Trundler", "osc_prefix": "/trundler"},
        "cc_params": {"entries": entries},
    });
    if !contexts.is_null() {
        doc["contexts"] = contexts;
    }
    if let Some(c) = table_channel {
        doc["cc_params"]["channel"] = json!(c);
    }
    crate::common::resolved(crate::common::device_from(&doc.to_string()))
}

/// A control titled `name` on the CC `cc`, with these keys of the entry and of its way.
fn entry(name: &str, cc: u64, of_entry: Value, of_way: Value) -> Value {
    let mut way = json!({"ctrlType": "cc", "ctrlIndex": [cc], "value_bits": 7});
    way.as_object_mut().unwrap().extend(of_way.as_object().cloned().unwrap_or_default());
    let mut e = json!({"osc": format!("/{}", name.to_lowercase()), "title": name, "ways": [way]});
    e.as_object_mut().unwrap().extend(of_entry.as_object().cloned().unwrap_or_default());
    e
}

fn dimension(ids: &[&str]) -> Value {
    json!({"values": ids.iter().map(|id| json!({"id": id})).collect::<Vec<_>>()})
}

fn exported(d: &osd::Resolved) -> (Value, Vec<Loss>) {
    let out = export(d, Format::ElectraOne).expect("exports");
    (serde_json::from_str(&out.value).unwrap(), out.lost)
}

/// The device of the preset the message of the control named `name` designates.
fn device_named(preset: &Value, name: &str) -> Value {
    let control = preset["controls"].as_array().unwrap().iter().find(|c| c["name"] == name).unwrap_or_else(|| panic!("{name}: {preset}"));
    let id = &control["values"][0]["message"]["deviceId"];
    preset["devices"].as_array().unwrap().iter().find(|d| d["id"] == *id).unwrap_or_else(|| panic!("no device {id}: {preset}")).clone()
}

/// The devices written: their ids are distinct and each is 1 to 32.
fn ids(preset: &Value) -> BTreeSet<u64> {
    let devices = preset["devices"].as_array().unwrap();
    let ids: BTreeSet<u64> = devices.iter().map(|d| d["id"].as_u64().unwrap()).collect();
    assert_eq!(ids.len(), devices.len(), "{preset}");
    assert!(ids.iter().all(|i| (1..=32).contains(i)), "{preset}");
    ids
}

// ---- the channel written ----------------------------------------------------------------

#[test]
fn a_way_is_written_on_the_channel_of_its_entry_else_its_table_else_its_context_value_else_1() {
    let contexts = json!({"part": {"values": [{"id": "a"}, {"id": "b", "channel": 6}, {"id": "c"}]}});
    let entries = vec![
        entry("Own", 1, json!({"channel": 4}), json!({"in": {"part": "b"}})),
        entry("Context", 2, json!({}), json!({"in": {"part": "b"}})),
        entry("Several", 3, json!({}), json!({"in": {"part": ["b", "c"]}})),
        entry("Unpinned", 4, json!({}), json!({"in": {"part": "a"}})),
        entry("Bare", 5, json!({}), json!({})),
    ];
    let (preset, _) = exported(&device_of(contexts.clone(), None, entries.clone()));
    let channel = |p: &Value, name: &str| device_named(p, name)["channel"].as_u64().unwrap();
    let written: Vec<u64> = ["Own", "Context", "Several", "Unpinned", "Bare"].iter().map(|n| channel(&preset, n)).collect();
    assert_eq!(written, [5, 7, 1, 1, 1]);
    assert_eq!(ids(&preset).len(), 3, "one device per channel: {preset}");
    let (preset, _) = exported(&device_of(contexts, Some(2), entries));
    let written: Vec<u64> = ["Own", "Context", "Bare"].iter().map(|n| channel(&preset, n)).collect();
    assert_eq!(written, [5, 3, 3]);
}

#[test]
fn a_decimal_id_of_the_context_device_is_the_id_of_the_device_written() {
    let contexts = json!({"device": dimension(&["7", "32"])});
    let entries = vec![entry("A", 1, json!({}), json!({"in": {"device": "7"}})), entry("B", 1, json!({}), json!({"in": {"device": ["32"]}}))];
    let (preset, _) = exported(&device_of(contexts, None, entries));
    assert_eq!(device_named(&preset, "A")["id"], 7);
    assert_eq!(device_named(&preset, "B")["id"], 32);
    assert_eq!(ids(&preset).len(), 2, "{preset}");
}

#[test]
fn an_id_that_is_no_device_id_or_is_taken_by_another_channel_gets_a_free_one_and_is_named() {
    let contexts = json!({"device": dimension(&["lead", "0", "33", "5"])});
    let of = |id: &str| json!({"in": {"device": id}});
    let entries = vec![
        entry("A", 1, json!({}), of("5")),
        entry("B", 2, json!({"channel": 1}), of("5")),
        entry("C", 3, json!({}), of("lead")),
        entry("D", 4, json!({}), of("0")),
        entry("E", 5, json!({}), of("33")),
    ];
    let (preset, lost) = exported(&device_of(contexts, None, entries));
    assert_eq!(ids(&preset).len(), 5, "{preset}");
    assert_eq!(device_named(&preset, "A")["id"], 5);
    assert_ne!(device_named(&preset, "B")["id"], 5);
    assert_eq!(device_named(&preset, "B")["channel"], 2);
    for n in 1..5 {
        assert!(named(&lost, &format!("/cc_params/entries/{n}/ways/0/in")), "entry {n}: {lost:?}");
    }
}

#[test]
fn an_in_of_several_ids_or_of_another_dimension_makes_no_device_and_is_named() {
    let contexts = json!({"device": dimension(&["1", "2"]), "mode": dimension(&["a", "b"])});
    let entries = vec![
        entry("Both", 1, json!({}), json!({"in": {"device": ["1", "2"]}})),
        entry("A", 2, json!({}), json!({"in": {"mode": "a"}})),
        entry("B", 2, json!({}), json!({"in": {"mode": "b"}})),
        entry("Bare", 3, json!({}), json!({})),
    ];
    let (preset, lost) = exported(&device_of(contexts, None, entries));
    assert_eq!(ids(&preset).len(), 1, "{preset}");
    for n in 0..3 {
        assert!(named(&lost, &format!("/cc_params/entries/{n}/ways/0/in")), "entry {n}: {lost:?}");
    }
}

#[test]
fn what_a_re_import_does_not_give_back_of_a_slice_a_context_or_a_channel_is_named() {
    let contexts = json!({"device": {"values": [{"id": "1", "channel": 3}]}});
    let entries = vec![
        entry("A", 1, json!({}), json!({"in": {"device": "1"}, "slice": [0, 10]})),
        entry("B", 2, json!({}), json!({"slice": [0, 10], "range": [0, 20]})),
    ];
    let (preset, lost) = exported(&device_of(contexts, None, entries));
    assert_eq!(device_named(&preset, "A")["channel"], 4);
    for at in ["/cc_params/entries/0/ways/0/slice", "/cc_params/entries/1/ways/0/slice", "/contexts/device/values/0/channel"] {
        assert!(named(&lost, at), "{at}: {lost:?}");
    }
    for at in ["/cc_params/entries/0/channel", "/cc_params/entries/1/channel"] {
        assert!(lost.iter().any(|l| l.place == at && !l.reason.is_empty()), "the channel added at {at}: {lost:?}");
    }
}

#[test]
fn a_control_that_would_need_a_33rd_device_is_not_written_and_is_named() {
    let names: Vec<String> = (1..=33).map(|n| n.to_string()).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let entries = (1..=33u64).map(|n| entry(&format!("C{n}"), n, json!({}), json!({"in": {"device": n.to_string()}}))).collect();
    let (preset, lost) = exported(&device_of(json!({"device": dimension(&names)}), None, entries));
    assert_eq!(ids(&preset).len(), 32);
    assert_eq!(preset["controls"].as_array().unwrap().len(), 32, "{lost:?}");
    assert!(lost.iter().any(|l| l.place == "/cc_params/entries/32" && !l.reason.is_empty()), "{lost:?}");
}

#[test]
fn the_notes_of_a_context_value_give_the_name_and_the_port_of_the_device_written() {
    let contexts = json!({"device": {"values": [{"id": "2", "_name": "Lead", "_port": 2}, {"id": "3", "_name": "Bass", "_port": 1}]}});
    let entries = vec![entry("A", 1, json!({}), json!({"in": {"device": "2"}})), entry("B", 1, json!({}), json!({"in": {"device": "3"}}))];
    let (preset, _) = exported(&device_of(contexts, None, entries));
    let of = |name: &str| {
        let d = device_named(&preset, name);
        (d["id"].clone(), d["name"].clone(), d["port"].clone())
    };
    assert_eq!(of("A"), (json!(2), json!("Lead"), json!(2)));
    assert_eq!(of("B"), (json!(3), json!("Bass"), json!(1)));
}

// ---- the round trip ---------------------------------------------------------------------

/// The channel, the `in.device` and the slice of each control, by title.
fn placed(d: &Value) -> Vec<(String, Value, Vec<String>, Value)> {
    let mut out: Vec<_> = entries_of(d)
        .iter()
        .map(|e| (e["title"].as_str().unwrap().to_string(), e["channel"].clone(), in_device(&e["ways"][0]), e["ways"][0]["slice"].clone()))
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

#[test]
fn an_imported_preset_exported_and_imported_again_keeps_channels_devices_and_slices() {
    let p = tiled(
        vec![preset_device(4, 1, 1), preset_device(9, 1, 2), preset_device(2, 8, 1)],
        vec![
            fader("Low", 4, ranged(60, 0, 63)),
            fader("High", 4, ranged(60, 64, 127)),
            fader("Same", 9, tile_message("cc7", 60)),
            fader("Far", 2, tile_message("cc7", 60)),
        ],
    );
    let t = osd_formats::import(&p.to_string(), Format::ElectraOne, &source()).expect("imports");
    let first = json_of(&t.value);
    let (preset, _) = exported(&crate::common::resolved(t.value));
    let written = ids(&preset);
    assert!(written.len() == 3 && written.contains(&4) && written.contains(&9), "{preset}");
    assert_eq!(device_named(&preset, "Same")["name"], "Device 9");
    assert_eq!(device_named(&preset, "Same")["port"], 2);
    assert_eq!(device_named(&preset, "Far")["channel"], 8);
    let (again, _) = imported(&preset);
    assert_eq!(placed(&again), placed(&first), "{preset}");
    assert_eq!(device_contexts(&again).keys().collect::<Vec<_>>(), device_contexts(&first).keys().collect::<Vec<_>>());
    assert_eq!(device_contexts(&again), device_contexts(&first));
}
