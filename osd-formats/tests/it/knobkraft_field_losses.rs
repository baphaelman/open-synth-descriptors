//! The KnobKraft export names each control, parameter and command it does not write, and each
//! field of their blocks, at its pointer (docs/CADRE.md R8, docs/knobkraft.md).

use crate::common::fields::page;
use crate::common::knobkraft::{device, exported, places, LEFT_TO_HAND};
use serde_json::{json, Value};

/// The places of the losses of the device but those of the functions left to hand, sorted, each
/// loss with a reason.
fn places_beside_the_functions(blocks: Value) -> Vec<String> {
    let lost = exported(&device(blocks)).1;
    assert!(lost.iter().all(|l| !l.reason.is_empty()), "{lost:?}");
    assert_eq!(places(&lost).iter().filter(|p| **p == "/sound_transfers").count(), LEFT_TO_HAND.len(), "{lost:?}");
    let mut out: Vec<String> = lost.into_iter().map(|l| l.place).filter(|p| p != "/sound_transfers").collect();
    out.sort();
    out
}

fn control(osc: &str, number: u8) -> Value {
    json!({"osc": osc, "title": "A", "ways": [{"ctrlType": "cc", "ctrlIndex": [number]}]})
}

fn parameter(osc: &str, id: u8) -> Value {
    json!({"osc": osc, "ways": [{"ctrlType": "sysex", "id": id}]})
}

fn params(entries: Value) -> Value {
    json!({"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7", "entries": entries})
}

fn sorted(places: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = places.iter().map(|p| p.to_string()).collect();
    out.sort();
    out
}

#[test]
fn each_control_of_cc_params_is_lost_at_its_index() {
    let blocks = json!({"cc_params": {"entries": [control("/a", 1), control("/b", 2), {"osc": "/c", "ways": []}]}});
    assert_eq!(places_beside_the_functions(blocks), sorted(&["/cc_params/entries/0", "/cc_params/entries/1", "/cc_params/entries/2"]));
}

#[test]
fn each_parameter_is_lost_at_its_index_and_each_field_of_the_block_at_its_name() {
    let blocks = json!({"params": params(json!([parameter("/p", 1), parameter("/q", 2)]))});
    assert_eq!(
        places_beside_the_functions(blocks),
        sorted(&["/params/entries/0", "/params/entries/1", "/params/get_frame", "/params/set_frame", "/params/value_type"])
    );
}

#[test]
fn each_command_is_lost_at_its_index() {
    let blocks = json!({"commands": [{"osc": "/dump", "frame": [240, 247]}, {"osc": "/reset", "frame": [240, 1, 247]}]});
    assert_eq!(places_beside_the_functions(blocks), sorted(&["/commands/0", "/commands/1"]));
}

#[test]
fn the_channel_and_the_notes_of_the_blocks_are_lost_at_their_names_escaped() {
    let mut p = params(json!([parameter("/p", 1)]));
    p["_zz"] = json!("n");
    p["_a/b~c"] = json!("n");
    let blocks = json!({"cc_params": {"channel": 3, "_zz": "n", "_a/b~c": "n", "entries": [control("/a", 1)]}, "params": p});
    assert_eq!(
        places_beside_the_functions(blocks),
        sorted(&[
            "/cc_params/channel", "/cc_params/_zz", "/cc_params/_a~1b~0c", "/cc_params/entries/0",
            "/params/get_frame", "/params/set_frame", "/params/value_type", "/params/_zz", "/params/_a~1b~0c", "/params/entries/0",
        ])
    );
}

#[test]
fn the_readings_stay_lost_beside_the_entry_that_holds_them() {
    let mut a = control("/a", 1);
    a["readings"] = json!([{"firmware": "1.0"}]);
    let mut p = parameter("/p", 1);
    p["readings"] = json!([{"firmware": "1.0"}]);
    let blocks = json!({"cc_params": {"entries": [a]}, "params": params(json!([p]))});
    assert_eq!(
        places_beside_the_functions(blocks),
        sorted(&[
            "/cc_params/entries/0", "/cc_params/entries/0/readings", "/params/entries/0", "/params/entries/0/readings",
            "/params/get_frame", "/params/set_frame", "/params/value_type",
        ])
    );
}

#[test]
fn a_device_without_cc_params_params_nor_commands_loses_only_the_functions_left_to_hand() {
    assert_eq!(places_beside_the_functions(json!({})), Vec::<String>::new());
}

#[test]
fn the_page_says_the_export_loses_each_control_parameter_and_command() {
    let text = page("knobkraft");
    let section = text.split_once("\n## What the export writes\n").expect("the section").1;
    let section = section.split("\n## ").next().unwrap();
    for place in ["/cc_params/entries/N", "/params/entries/N", "/commands/N"] {
        assert!(section.contains(&format!("`{place}`")), "« What the export writes » does not name `{place}`");
    }
}
