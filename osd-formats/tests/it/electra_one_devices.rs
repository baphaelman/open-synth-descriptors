//! The channel of each control is that of the device of its preset, and two devices on one
//! channel are told apart by the contexts of 0.7 (spec/0.7.md, "The contexts a message holds
//! in"), in both forms of preset.

use crate::common::electra::*;
use crate::common::fields::held;
use osd_formats::Loss;
use serde_json::{json, Value};

/// A preset of controls, one per `(name, deviceId of the message, CC)`, on these devices.
fn of_controls(devices: Vec<Value>, controls: &[(&str, u64, u64)]) -> Value {
    let controls = controls
        .iter()
        .enumerate()
        .map(|(n, (name, device, cc))| control(n as u64 + 1, name, None, json!({"type": "cc7", "deviceId": device, "parameterNumber": cc}), None))
        .collect();
    let mut p = preset(&[], controls);
    p["devices"] = Value::Array(devices);
    p
}

/// The same as a preset of tiles.
fn of_tiles(devices: Vec<Value>, controls: &[(&str, u64, u64)]) -> Value {
    tiled(devices, controls.iter().map(|(name, device, cc)| fader(name, *device, tile_message("cc7", *cc))).collect())
}

fn both_forms(devices: Vec<Value>, controls: &[(&str, u64, u64)]) -> [Value; 2] {
    [of_controls(devices.clone(), controls), of_tiles(devices, controls)]
}

fn channels(d: &Value) -> Vec<Value> {
    entries_of(d).iter().map(|e| e["channel"].clone()).collect()
}

/// Whether a loss under the first control or tile, or at the channel of a device, says that the
/// channel is missing.
fn names_the_channel(lost: &[Loss]) -> bool {
    lost.iter().any(|l| {
        let there = ["/controls/0", "/tiles/0", "/devices/0/channel"].iter().any(|p| l.place.starts_with(p));
        there && l.reason.contains("channel")
    })
}

// ---- the channel of a control -----------------------------------------------------------

#[test]
fn each_control_has_the_channel_of_its_device_less_one() {
    let devices = vec![preset_device(1, 1, 1), preset_device(2, 16, 1), preset_device(7, 5, 2)];
    for p in both_forms(devices, &[("A", 1, 10), ("B", 2, 11), ("C", 7, 12)]) {
        let (d, _) = imported(&p);
        assert_eq!(channels(&d), [json!(0), json!(15), json!(4)], "{p}");
    }
}

#[test]
fn the_device_of_a_message_wins_over_that_of_its_tile_or_control() {
    let devices = vec![preset_device(1, 2, 1), preset_device(2, 3, 1)];
    let mut message = tile_message("cc7", 1);
    message["deviceId"] = json!(2);
    let tiles = tiled(devices.clone(), vec![fader("Own", 1, message.clone())]);
    let mut c = control(1, "Own", None, message, None);
    c["deviceId"] = json!(1);
    let mut controls = preset(&[], vec![c]);
    controls["devices"] = Value::Array(devices);
    for p in [tiles, controls] {
        let (d, _) = imported(&p);
        assert_eq!(channels(&d), [json!(2)], "{p}");
    }
}

#[test]
fn a_message_without_a_device_takes_that_of_its_tile_or_control() {
    let devices = vec![preset_device(1, 2, 1), preset_device(2, 9, 1)];
    let tiles = tiled(devices.clone(), vec![fader("Own", 2, tile_message("cc7", 1))]);
    let mut c = control(1, "Own", None, tile_message("cc7", 1), None);
    c["deviceId"] = json!(2);
    let mut controls = preset(&[], vec![c]);
    controls["devices"] = Value::Array(devices);
    for p in [tiles, controls] {
        let (d, _) = imported(&p);
        assert_eq!(channels(&d), [json!(8)], "{p}");
    }
}

#[test]
fn a_control_that_designates_no_device_or_an_unknown_one_has_no_channel_and_the_loss_says_so() {
    let mut none = fader("None", 1, tile_message("cc7", 1));
    none.as_object_mut().unwrap().remove("deviceId");
    let unknown = fader("Unknown", 9, tile_message("cc7", 1));
    for t in [none, unknown] {
        let tiles = tiled(vec![preset_device(1, 1, 1)], vec![t.clone()]);
        let mut message = tile_message("cc7", 1);
        if let Some(id) = t.get("deviceId") {
            message["deviceId"] = id.clone();
        }
        let controls = preset(&[], vec![control(1, "C", None, message, None)]);
        for p in [tiles, controls] {
            let (d, lost) = imported(&p);
            assert_eq!(entries_of(&d).len(), 1, "{p}");
            assert!(entries_of(&d)[0].get("channel").is_none(), "{d}");
            assert!(names_the_channel(&lost), "{p}: {lost:?}");
        }
    }
}

#[test]
fn a_device_whose_channel_is_not_1_to_16_gives_no_channel_and_the_loss_says_so() {
    for channel in [json!(0), json!(17), json!("2"), Value::Null] {
        let mut device = preset_device(1, 1, 1);
        match &channel {
            Value::Null => drop(device.as_object_mut().unwrap().remove("channel")),
            other => device["channel"] = other.clone(),
        }
        for p in both_forms(vec![device.clone()], &[("A", 1, 10)]) {
            let (d, lost) = imported(&p);
            assert!(entries_of(&d)[0].get("channel").is_none(), "{channel}: {d}");
            assert!(names_the_channel(&lost), "{channel}: {lost:?}");
        }
    }
}

#[test]
fn a_sysex_command_has_no_channel() {
    let p = tiled(vec![preset_device(1, 5, 1)], vec![fader("Dump", 1, json!({"type": "sysex", "data": [67, 1]}))]);
    let (d, _) = imported(&p);
    assert!(commands_of(&d)[0].get("channel").is_none(), "{d}");
    assert!(d["cc_params"].get("channel").is_none(), "{d}");
}

#[test]
fn one_message_on_two_channels_gives_two_controls_without_context_slice_or_loss() {
    let devices = vec![preset_device(1, 1, 1), preset_device(2, 2, 1)];
    for p in both_forms(devices, &[("A", 1, 74), ("B", 2, 74)]) {
        let (d, lost) = imported(&p);
        assert_eq!(titles(&entries_of(&d)), ["A", "B"], "{p}");
        assert_eq!(channels(&d), [json!(0), json!(1)]);
        assert!(d.get("contexts").is_none(), "{d}");
        for e in entries_of(&d) {
            assert!(e["ways"][0].get("in").is_none() && e["ways"][0].get("slice").is_none(), "{d}");
        }
        assert!(lost.iter().all(|l| !l.place.ends_with("/message")), "{lost:?}");
    }
}

// ---- two devices on one channel ---------------------------------------------------------

#[test]
fn two_devices_on_one_channel_are_two_values_of_the_context_device_and_each_way_names_its_own() {
    let devices = vec![preset_device(1, 1, 1), preset_device(2, 1, 2), preset_device(3, 3, 1)];
    for p in both_forms(devices, &[("A", 1, 74), ("B", 2, 74), ("C", 3, 74), ("D", 2, 75)]) {
        let (d, lost) = imported(&p);
        assert_eq!(titles(&entries_of(&d)), ["A", "B", "C", "D"], "{p}");
        let contexts = device_contexts(&d);
        assert_eq!(contexts.keys().collect::<Vec<_>>(), ["1", "2"], "{d}");
        assert_eq!(contexts["1"], json!({"id": "1", "_name": "Device 1", "_port": 1}));
        assert_eq!(contexts["2"], json!({"id": "2", "_name": "Device 2", "_port": 2}));
        let named: Vec<Vec<String>> = entries_of(&d).iter().map(|e| in_device(&e["ways"][0])).collect();
        assert_eq!(named, [vec!["1".to_string()], vec!["2".into()], vec![], vec!["2".into()]]);
        assert!(entries_of(&d)[2]["ways"][0].get("in").is_none(), "{d}");
        assert_eq!(channels(&d), [json!(0), json!(0), json!(2), json!(0)]);
        // The port a note copies is not lost; that of a device no context holds is.
        assert!(!held(&lost, "/devices/0/port") && !held(&lost, "/devices/1/port"), "{lost:?}");
        assert!(!held(&lost, "/devices/0/name") && !held(&lost, "/devices/1/name"), "{lost:?}");
        assert!(held(&lost, "/devices/2/port"), "{lost:?}");
        assert!(lost.iter().all(|l| !l.place.ends_with("/message")), "{lost:?}");
    }
}

#[test]
fn devices_on_one_channel_are_told_apart_whatever_their_ports_and_their_ids() {
    let devices = vec![preset_device(12, 4, 1), preset_device(30, 4, 1), preset_device(5, 4, 1)];
    for p in both_forms(devices, &[("A", 12, 1), ("B", 30, 1), ("C", 5, 1)]) {
        let (d, _) = imported(&p);
        assert_eq!(device_contexts(&d).keys().collect::<Vec<_>>(), ["12", "30", "5"], "{d}");
        assert_eq!(entries_of(&d).len(), 3);
    }
}

#[test]
fn the_notes_of_a_context_value_copy_only_what_the_preset_gives() {
    let devices = vec![json!({"id": 1, "channel": 1}), json!({"id": 2, "channel": 1, "port": 2})];
    for p in both_forms(devices, &[("A", 1, 1), ("B", 2, 1)]) {
        let (d, _) = imported(&p);
        let contexts = device_contexts(&d);
        assert_eq!(contexts["1"], json!({"id": "1"}), "{d}");
        assert_eq!(contexts["2"], json!({"id": "2", "_port": 2}), "{d}");
    }
}

#[test]
fn a_preset_whose_written_controls_share_no_channel_has_no_contexts_and_names_each_port() {
    // The second device shares the channel of the first, and no control is written on it.
    let devices = vec![preset_device(1, 1, 1), preset_device(2, 1, 2), preset_device(3, 2, 1)];
    for p in both_forms(devices, &[("A", 1, 1), ("C", 3, 1)]) {
        let (d, lost) = imported(&p);
        assert!(d.get("contexts").is_none(), "{d}");
        assert!(entries_of(&d).iter().all(|e| e["ways"][0].get("in").is_none()), "{d}");
        for n in 0..3 {
            assert!(held(&lost, &format!("/devices/{n}/port")), "device {n}: {lost:?}");
        }
    }
}
