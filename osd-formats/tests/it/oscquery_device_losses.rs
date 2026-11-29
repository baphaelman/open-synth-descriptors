//! The OSCQuery export names in its losses every block of the device, every field of `device`,
//! of a command and of a source that its namespace does not carry, and credits `midi_of_sources`
//! in the DESCRIPTION of the device node (docs/CADRE.md R8, docs/CADRE.md R10, docs/oscquery.md).

use crate::common::fields::{highest_device_schema, lost_once, not_lost, page, under};
use crate::common::oscquery::exported;
use crate::common::{device_from, knobkraft, resolved};
use osd_formats::Loss;
use serde_json::{json, Value};

/// A software device of one source and these blocks; each key of `device` is laid over its
/// identity.
fn doc(blocks: Value) -> Value {
    let mut doc = json!({
        "$schema": "https://w3id.org/osd/0.7/device.schema.json",
        "role_vocabulary": "1",
        "sources": [{"type": "vendor-doc", "url": "https://example.org/d", "license": "CC0-1.0"}],
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
    });
    for (k, v) in blocks.as_object().expect("an object of blocks") {
        if k == "device" {
            doc["device"].as_object_mut().unwrap().extend(v.as_object().expect("an object").clone());
        } else {
            doc[k.as_str()] = v.clone();
        }
    }
    doc
}

fn export_of(doc: &Value) -> (Value, Vec<Loss>) {
    exported(&resolved(device_from(&doc.to_string())))
}

fn losses(blocks: Value) -> Vec<Loss> {
    export_of(&doc(blocks)).1
}

// ---- the blocks of the device ---------------------------------------------------------------

fn block_of(name: &str) -> Value {
    match name {
        "contexts" => json!({"part": {"values": [{"id": "a"}, {"id": "b"}]}, "mode": {"values": [{"id": "m"}]}}),
        "sound_transfers" => knobkraft::base()["sound_transfers"].clone(),
        "resources" => json!([{"resource": "patch", "canSet": "none", "export": "sysex"}, {"resource": "ChannelList", "canSet": "full", "export": "midnam"}]),
        other => panic!("{other}"),
    }
}

const BLOCKS: [&str; 3] = ["contexts", "sound_transfers", "resources"];

#[test]
fn the_contexts_sound_transfers_and_resources_of_a_device_are_each_lost_once() {
    let lost = losses(json!({"contexts": block_of("contexts"), "sound_transfers": block_of("sound_transfers"), "resources": block_of("resources")}));
    for block in BLOCKS {
        lost_once(&lost, &format!("/{block}"));
    }
}

#[test]
fn a_device_loses_only_the_contexts_sound_transfers_and_resources_it_gives() {
    for given in [None, Some("contexts"), Some("sound_transfers"), Some("resources")] {
        let mut blocks = json!({});
        if let Some(name) = given {
            blocks[name] = block_of(name);
        }
        let lost = losses(blocks);
        for block in BLOCKS {
            let place = format!("/{block}");
            if given == Some(block) {
                lost_once(&lost, &place);
            } else {
                not_lost(&lost, &place);
            }
        }
    }
}

// ---- the credit of midi_of_sources ----------------------------------------------------------

fn own_sources() -> Value {
    json!([
        {"type": "vendor-doc", "url": "https://example.org/d", "author": "Dee", "license": "CC0-1.0"},
        {"type": "community-re", "attribution": "Thanks to Eve", "license": "MIT"},
    ])
}

fn shared_sources() -> Value {
    json!([
        {"type": "community-re", "provider": "pencilresearch", "url": "https://example.org/m", "author": "Zed", "attribution": "Zed's table", "license": "CC-BY-SA-4.0"},
        {"type": "vendor-doc", "author": "Abe", "license": "Apache-2.0"},
    ])
}

const OWN_CREDIT: &str = "Dee, https://example.org/d, CC0-1.0 (vendor-doc); Thanks to Eve, MIT (community-re)";
const SHARED_CREDIT: &str = "Zed, Zed's table, https://example.org/m, CC-BY-SA-4.0 (community-re) from pencilresearch; Abe, Apache-2.0 (vendor-doc)";

fn description(namespace: &Value) -> &str {
    namespace["CONTENTS"]["trundler"]["DESCRIPTION"].as_str().unwrap_or_else(|| panic!("no DESCRIPTION: {namespace}"))
}

#[test]
fn the_description_credits_the_midi_of_sources_after_the_sources_in_the_order_written() {
    let (namespace, lost) = export_of(&doc(json!({"sources": own_sources(), "midi_of_sources": shared_sources()})));
    assert_eq!(description(&namespace), format!("Trundler by Lofty. Source: {OWN_CREDIT}; {SHARED_CREDIT}"));
    not_lost(&lost, "/midi_of_sources");
}

#[test]
fn the_description_of_a_device_whose_prefix_has_no_segment_credits_the_midi_of_sources() {
    let (namespace, lost) = export_of(&doc(json!({"device": {"osc_prefix": "/"}, "sources": own_sources(), "midi_of_sources": shared_sources()})));
    assert_eq!(namespace["DESCRIPTION"], json!(format!("Trundler by Lofty. Source: {OWN_CREDIT}; {SHARED_CREDIT}")));
    not_lost(&lost, "/midi_of_sources");
}

#[test]
fn a_device_without_midi_of_sources_keeps_its_description_and_loses_nothing_there() {
    for blocks in [json!({"sources": own_sources()}), json!({"sources": own_sources(), "midi_of_sources": []})] {
        let (namespace, lost) = export_of(&doc(blocks.clone()));
        assert_eq!(description(&namespace), format!("Trundler by Lofty. Source: {OWN_CREDIT}"));
        if blocks.get("midi_of_sources").is_none() {
            not_lost(&lost, "/midi_of_sources");
        }
    }
}

// ---- the virtual instrument -----------------------------------------------------------------

#[test]
fn the_stands_for_and_fidelity_of_a_software_device_are_lost_only_when_given() {
    let cases: [(Value, &[&str]); 3] = [
        (json!({"kind": "software", "stands_for": "acme/box", "fidelity": "modelled"}), &["stands_for", "fidelity"]),
        (json!({"kind": "software", "stands_for": "acme/box"}), &["stands_for"]),
        (json!({"kind": "software"}), &[]),
    ];
    for (device, given) in cases {
        let lost = losses(json!({"device": device}));
        for field in ["stands_for", "fidelity"] {
            let place = format!("/device/{field}");
            if given.contains(&field) {
                lost_once(&lost, &place);
            } else {
                not_lost(&lost, &place);
            }
        }
    }
}

// ---- the commands ---------------------------------------------------------------------------

fn command(osc: &str, fields: Value) -> Value {
    let mut c = json!({"osc": osc, "frame": [240, 247]});
    c.as_object_mut().unwrap().extend(fields.as_object().expect("an object").clone());
    c
}

fn readings() -> Value {
    json!([{"state": "valid", "firmware": "1.0", "_zz": "n"}, {"state": "refuted", "firmware": "2.0", "title": "Old"}])
}

#[test]
fn the_id_and_readings_of_a_command_are_lost_once_at_its_index_even_when_its_address_is_taken() {
    let lost = losses(json!({"commands": [
        command("/dump", json!({"id": 3, "readings": readings()})),
        command("/bare", json!({})),
        command("/dump", json!({"id": 0, "readings": readings()})),
        command("/only-id", json!({"id": 3})),
        command("/only-readings", json!({"readings": readings()})),
    ]}));
    assert!(lost.iter().any(|l| l.place == "/commands/2"), "the address of the third command is taken: {lost:?}");
    let given: [&[&str]; 5] = [&["id", "readings"], &[], &["id", "readings"], &["id"], &["readings"]];
    for (n, fields) in given.iter().enumerate() {
        for field in ["id", "readings"] {
            let place = format!("/commands/{n}/{field}");
            if fields.contains(&field) {
                lost_once(&lost, &place);
            } else {
                not_lost(&lost, &place);
            }
        }
    }
}

// ---- every property of the device schema ----------------------------------------------------

fn properties(schema: &Value, pointer: &str) -> Vec<String> {
    let o = schema.pointer(pointer).and_then(Value::as_object).unwrap_or_else(|| panic!("no {pointer} in the device schema"));
    o.keys().cloned().collect()
}

/// A device that fills every property of the root, of `device` and of a command.
fn full() -> Value {
    doc(json!({
        "device": {"device_id": [16], "rate_limit_hz": 10, "kind": "software", "stands_for": "acme/box", "fidelity": "modelled", "transport": {"kind": "midi"}},
        "capabilities": ["lua"],
        "midi_of": "acme/base",
        "contexts": block_of("contexts"),
        "loads_sounds_of": ["acme/other"],
        "sound_transfers": block_of("sound_transfers"),
        "resources": block_of("resources"),
        "identity": {"manufacturerId": [0, 32, 41]},
        "programs": {"banks": [{"name": "A", "size": 64}]},
        "sysex": {"header": [240]},
        "cc_params": {"entries": [{"osc": "/cutoff", "ways": [{"ctrlType": "cc", "ctrlIndex": [74]}]}]},
        "params": {"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7", "entries": [{"osc": "/p", "ways": [{"ctrlType": "sysex", "id": 5}]}]},
        "commands": [command("/dump", json!({
            "id": 3, "title": "Dump", "description": "Asks", "section": "Filter", "notes": "n",
            "args": [{"name": "value", "type": "u7"}], "readings": readings(),
            "pre": [{"bind": "x", "expr": 1}], "forward": {"path": "/x"}, "script": "x",
        }))],
        "triggers": {"entries": [{"osc": "/kick", "sound": "Kick", "note_range": [36, 36]}]},
        "midi_out": {"default_channel": 1},
        "midi_in": ["cc"],
        "replies": [{"match_osc": "/y", "emit_osc": "/x"}],
        "subscriptions": [{"forward": {"path": "/x"}}],
        "custom_commands": [{"osc": "/c", "script": "x"}],
        "midi_of_sources": [{"type": "vendor-doc", "url": "https://example.org/m", "license": "MIT"}],
        "_coverage": {"controls": 1},
    }))
}

#[test]
fn no_block_of_the_device_nor_field_of_its_identity_or_of_a_command_is_lost_in_silence() {
    let schema = highest_device_schema();
    let given = full();
    // Each object of the schema the case fills, with the properties that need no loss: judged by
    // their fields, credited in the DESCRIPTION or written by the namespace.
    let objects: [(&str, &str, &[&str]); 3] = [
        ("", "/properties", &["$schema", "device", "cc_params", "params", "commands", "triggers", "sources", "midi_of_sources"]),
        ("/device", "/$defs/device/properties", &["name", "vendor", "osc_prefix"]),
        ("/commands/0", "/$defs/command/properties", &["osc", "args"]),
    ];
    let lost = export_of(&given).1;
    let mut silent = Vec::new();
    for (at, in_schema, written) in objects {
        for p in properties(&schema, in_schema) {
            let place = format!("{at}/{p}");
            assert!(given.pointer(&place).is_some(), "the case does not fill `{place}`, a property of the schema");
            if !written.contains(&p.as_str()) && !lost.iter().any(|l| under(&l.place, &place) && !l.reason.is_empty()) {
                silent.push(place);
            }
        }
    }
    assert!(silent.is_empty(), "not in the losses: {silent:?}\n{lost:?}");
}

// ---- the fields of a source -----------------------------------------------------------------

/// The fields of a source the DESCRIPTION carries.
const CREDITED: [&str; 6] = ["type", "provider", "url", "author", "attribution", "license"];

/// The value a case gives a property of a source of the list.
fn source_value(list: &str, property: &str) -> Value {
    match property {
        "id" => json!(format!("{list}-1")),
        "type" => json!("vendor-doc"),
        "provider" => json!("pencilresearch"),
        "url" => json!("https://example.org/d"),
        "firmware" => json!("1.0"),
        "author" => json!("Dee"),
        "attribution" => json!("Thanks"),
        "license" => json!("CC0-1.0"),
        "commit" => json!("abc"),
        "profile" => json!("acme"),
        "notes" => json!("n"),
        other => panic!("the case fills no value for the property `{other}` of a source"),
    }
}

#[test]
fn no_field_of_a_source_or_of_a_midi_of_source_is_lost_in_silence() {
    let schema = highest_device_schema();
    // The schema forbids `imported_at`.
    let all: Vec<String> = properties(&schema, "/$defs/source/properties").into_iter().filter(|p| p != "imported_at").collect();
    let lists = ["sources", "midi_of_sources"];
    let mut blocks = json!({});
    for list in lists {
        let full: serde_json::Map<String, Value> = all.iter().map(|p| (p.clone(), source_value(list, p))).collect();
        // The second entry gives its credit alone.
        blocks[list] = json!([full, {"type": "vendor-doc", "url": "https://example.org/e", "license": "MIT"}]);
    }
    let lost = losses(blocks);
    for list in lists {
        for p in &all {
            let place = format!("/{list}/0/{p}");
            if CREDITED.contains(&p.as_str()) {
                not_lost(&lost, &place);
            } else {
                lost_once(&lost, &place);
            }
            not_lost(&lost, &format!("/{list}/1/{p}"));
        }
        assert!(!lost.iter().any(|l| l.place == format!("/{list}")), "/{list} is not lost whole: {lost:?}");
    }
}

// ---- the namespace ---------------------------------------------------------------------------

#[test]
fn what_the_losses_name_changes_nothing_of_the_namespace() {
    let namespace = |with: bool| {
        let mut source = json!({"type": "vendor-doc", "url": "https://example.org/d", "license": "CC0-1.0"});
        let mut fields = json!({});
        let mut blocks = json!({"device": {"kind": "software"}});
        if with {
            source["id"] = json!("s1");
            fields = json!({"id": 3, "readings": readings()});
            blocks = json!({"device": {"kind": "software", "stands_for": "acme/box", "fidelity": "modelled"}});
            for block in BLOCKS {
                blocks[block] = block_of(block);
            }
        }
        blocks["sources"] = json!([source]);
        blocks["commands"] = json!([command("/dump", fields)]);
        osd_formats::export(&resolved(device_from(&doc(blocks).to_string())), osd_formats::Format::OscQuery).expect("the device exports").value
    };
    assert_eq!(namespace(true), namespace(false));
}

// ---- the page -------------------------------------------------------------------------------

#[test]
fn the_page_says_what_the_description_credits_and_what_the_export_names_of_the_device_its_commands_and_sources() {
    let text = page("oscquery");
    let section = text.split_once("\n## What the export writes\n").expect("the section").1;
    let section = section.split("\n## ").next().unwrap();
    let sentences: Vec<&str> = section.split(". ").collect();
    assert!(
        sentences.iter().any(|s| ["DESCRIPTION", "`sources`", "`midi_of_sources`"].iter().all(|w| s.contains(w))),
        "no sentence says the DESCRIPTION credits `sources` and `midi_of_sources`"
    );
    for field in ["contexts", "sound_transfers", "resources", "device.stands_for", "device.fidelity", "id", "readings"] {
        assert!(section.contains(&format!("`{field}`")), "« What the export writes » does not name `{field}`");
    }
    for owner in ["source", "command"] {
        assert!(sentences.iter().any(|s| s.contains("`id`") && s.contains(owner)), "no sentence names the `id` of a {owner}");
    }
}
