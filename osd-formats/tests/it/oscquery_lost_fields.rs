//! The OSCQuery export names in its losses every field of a control, of a parameter, of their
//! first way and of the `params` block that its namespace does not carry (docs/CADRE.md R8,
//! docs/oscquery.md).

use crate::common::fields::{highest_device_schema, lost_once, not_lost, page, segment, under};
use crate::common::oscquery::exported;
use crate::common::{device_from, resolved};
use osd_formats::{export, Format, Loss};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

const FOUR: [&str; 4] = ["priority", "step_count", "readings", "scale"];
const TABLES: [&str; 2] = ["cc_params", "params"];

/// A device of these blocks, read strictly; it declares Lua when an entry holds a transform, the
/// only field of these cases that requires it.
fn device(blocks: Value) -> osd::Device {
    let transforms = TABLES
        .iter()
        .filter_map(|table| blocks[*table]["entries"].as_array())
        .flatten()
        .any(|e| e.get("transform").is_some() || e.get("transform_reverse").is_some());
    let mut doc = json!({
        "$schema": "https://w3id.org/osd/0.7/device.schema.json",
        "role_vocabulary": "1",
        "sources": [{"type": "vendor-doc", "url": "https://example.org/d", "license": "CC0-1.0"}],
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
    });
    if transforms {
        doc["capabilities"] = json!(["lua"]);
    }
    doc.as_object_mut().unwrap().extend(blocks.as_object().expect("an object of blocks").clone());
    device_from(&doc.to_string())
}

/// The block of a table holding these entries, each at an address of its own in the device.
fn block(table: &str, mut entries: Vec<Value>) -> Value {
    for (n, e) in entries.iter_mut().enumerate() {
        e["osc"] = json!(format!("/{table}/{n}"));
    }
    match table {
        "params" => json!({"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7", "entries": entries}),
        _ => json!({"entries": entries}),
    }
}

fn losses(table: &str, entries: Vec<Value>) -> Vec<Loss> {
    let mut blocks = Map::new();
    blocks.insert(table.to_string(), block(table, entries));
    exported(&resolved(device(Value::Object(blocks)))).1
}

/// The way of an entry of a table, the `n`th of its device; its scale is 0 to 127.
fn way(table: &str, n: usize) -> Value {
    match table {
        "params" => json!({"ctrlType": "sysex", "id": n, "range": [0, 127]}),
        _ => json!({"ctrlType": "cc", "ctrlIndex": [20 + n]}),
    }
}

/// An entry of these ways with these fields.
fn entry(ways: Vec<Value>, fields: &[(&str, Value)]) -> Value {
    let mut e = json!({"ways": ways});
    for (k, v) in fields {
        e[*k] = v.clone();
    }
    e
}

fn value_of(field: &str, scale: [i64; 2]) -> Value {
    match field {
        "priority" => json!(2),
        "step_count" => json!(8),
        "readings" => json!([
            {"state": "valid", "firmware": "1.0", "_zz": "n"},
            {"state": "refuted", "firmware": "2.0", "range": [0, 10]},
        ]),
        "scale" => json!(scale),
        other => panic!("{other}"),
    }
}

fn four(scale: [i64; 2]) -> Vec<(&'static str, Value)> {
    FOUR.iter().map(|f| (*f, value_of(f, scale))).collect()
}

/// An entry with a way, its scale that of the way or another: each of the four fields once.
fn an_entry_with_a_way_names_the_four_fields(table: &str) {
    for scale in [[0, 127], [0, 1000]] {
        let lost = losses(table, vec![entry(vec![way(table, 0)], &four(scale))]);
        for field in FOUR {
            lost_once(&lost, &format!("/{table}/entries/0/{field}"));
        }
    }
    let lost = losses(table, vec![entry(vec![way(table, 0), way(table, 1)], &four([0, 127]))]);
    for field in FOUR {
        lost_once(&lost, &format!("/{table}/entries/0/{field}"));
    }
}

/// Entries that give some of the four fields, or none: a loss for each field given, at the index
/// of its entry, and none for a field the entry does not give.
fn only_the_fields_given_are_named(table: &str, ways: fn(&str, usize) -> Vec<Value>) {
    let mut given: Vec<Vec<&str>> = vec![vec![]];
    given.extend(FOUR.iter().map(|f| vec![*f]));
    given.push(vec!["step_count", "scale"]);
    let entries = given
        .iter()
        .enumerate()
        .map(|(n, fields)| entry(ways(table, n), &fields.iter().map(|f| (*f, value_of(f, [0, 127]))).collect::<Vec<_>>()))
        .collect();
    let lost = losses(table, entries);
    for (n, fields) in given.iter().enumerate() {
        for field in FOUR {
            let place = format!("/{table}/entries/{n}/{field}");
            if fields.contains(&field) {
                lost_once(&lost, &place);
            } else {
                not_lost(&lost, &place);
            }
        }
    }
}

fn one_way(table: &str, n: usize) -> Vec<Value> {
    vec![way(table, n)]
}

fn no_way(_: &str, _: usize) -> Vec<Value> {
    vec![]
}

#[test]
fn the_priority_steps_readings_and_scale_of_a_control_with_a_way_are_each_lost_once() {
    an_entry_with_a_way_names_the_four_fields("cc_params");
}

#[test]
fn a_control_with_a_way_loses_only_the_fields_it_gives_each_at_its_index() {
    only_the_fields_given_are_named("cc_params", one_way);
}

#[test]
fn the_priority_steps_readings_and_scale_of_a_parameter_with_a_way_are_each_lost_once() {
    an_entry_with_a_way_names_the_four_fields("params");
}

#[test]
fn a_parameter_with_a_way_loses_only_the_fields_it_gives_each_at_its_index() {
    only_the_fields_given_are_named("params", one_way);
}

#[test]
fn the_priority_steps_readings_and_scale_of_an_entry_without_a_way_are_each_lost_once() {
    for table in TABLES {
        let mut fields = four([0, 7]);
        fields[2] = ("readings", json!([{"state": "valid", "firmware": "1.0"}]));
        fields.push(("transmit", json!("absolute")));
        let lost = losses(table, vec![entry(vec![], &fields)]);
        for field in FOUR {
            lost_once(&lost, &format!("/{table}/entries/0/{field}"));
        }
        let reason = |field: &str| {
            let place = format!("/{table}/entries/0/{field}");
            lost.iter().find(|l| l.place == place).unwrap_or_else(|| panic!("{place}: {lost:?}")).reason.clone()
        };
        assert!(reason("scale").contains("gives no message"), "{table}: {}", reason("scale"));
        assert_eq!(reason("scale"), reason("transmit"), "{table}");
    }
}

#[test]
fn an_entry_without_a_way_loses_only_the_fields_it_gives_each_at_its_index() {
    for table in TABLES {
        only_the_fields_given_are_named(table, no_way);
    }
}

#[test]
fn the_value_type_of_the_params_block_is_lost_once_beside_its_frames() {
    for value_type in ["u7", "u14", "s32"] {
        let mut params = block("params", vec![entry(vec![way("params", 0)], &[])]);
        params["value_type"] = json!(value_type);
        let lost = exported(&resolved(device(json!({"params": params})))).1;
        for field in ["value_type", "get_frame", "set_frame"] {
            lost_once(&lost, &format!("/params/{field}"));
        }
    }
}

#[test]
fn a_params_block_without_a_value_type_loses_none() {
    // The reader asks for it in a file alone; a device in memory may hold none.
    let mut d = device(json!({"params": block("params", vec![entry(vec![way("params", 0)], &[])])}));
    d.params.as_mut().expect("a params block").value_type = None;
    let lost = exported(&resolved(d)).1;
    not_lost(&lost, "/params/value_type");
}

// ---- the first way of an entry --------------------------------------------------------------

/// Ways of a control, each with every field its kind takes here, `range` aside; no two claim the
/// same message, and every `value_bits` is that of the kind.
fn cc_ways() -> Vec<Value> {
    let noted = |mut w: Value| {
        w["in"] = json!({"part": "a"});
        w["slice"] = json!([0, 63]);
        w["_zz"] = json!("n");
        w["_a/b~c"] = json!("n");
        w
    };
    vec![
        noted(json!({"ctrlType": "cc", "ctrlIndex": [74], "value_bits": 7, "transmit": "relative", "recognize": "absolute"})),
        json!({"ctrlType": "cc", "ctrlIndex": [1, 33], "value_bits": 14, "transmit": "none"}),
        noted(json!({"ctrlType": "nrpn", "ctrlIndex": [1, 2], "value_bits": 14, "recognize": "both", "nrpn_lsb_range": [0, 15]})),
        json!({"ctrlType": "rpn", "ctrlIndex": [0, 1], "value_bits": 14}),
        json!({"ctrlType": "chPress", "transmit": "absolute"}),
        json!({"ctrlType": "pPress", "ctrlIndex": [60], "recognize": "none"}),
        json!({"ctrlType": "pBend", "value_bits": 14}),
        json!({"ctrlType": "note", "ctrlIndex": [36]}),
    ]
}

/// Ways of a parameter: every number of the maker's frame, alone and together.
fn sysex_ways() -> Vec<Value> {
    vec![
        json!({"ctrlType": "sysex", "pr": 1, "p": 2, "c": 3, "r": 4, "id": 5, "value_bits": 14, "transmit": "relative", "recognize": "none", "_zz": "n", "_a/b~c": "n"}),
        json!({"ctrlType": "sysex", "p": 9}),
        json!({"ctrlType": "sysex", "id": 7, "transmit": "none"}),
    ]
}

fn ways_of(table: &str) -> Vec<Value> {
    match table {
        "params" => sysex_ways(),
        _ => cc_ways(),
    }
}

/// The device of the entries of a table, which declares the context its ways name, and its export.
fn exported_ways(table: &str, entries: Vec<Value>) -> (Value, Vec<Loss>) {
    let mut blocks = Map::new();
    blocks.insert(table.to_string(), block(table, entries));
    blocks.insert("contexts".to_string(), json!({"part": {"values": [{"id": "a"}]}}));
    exported(&resolved(device(Value::Object(blocks))))
}

/// The place of a field of the first way of the `n`th entry of a table.
fn first_way_place(table: &str, n: usize, field: &str) -> String {
    format!("/{table}/entries/{n}/ways/0/{}", segment(field))
}

/// One loss for each field the first way of each entry gives, its range aside, none for a field
/// it does not give, and none for the way whole, which would cover the range the node writes.
#[track_caller]
fn each_field_of_the_first_way_is_named(table: &str, lost: &[Loss], first_ways: &[Value]) {
    let mut expected = BTreeSet::new();
    for (n, w) in first_ways.iter().enumerate() {
        for field in w.as_object().expect("a way").keys().filter(|f| *f != "range") {
            let place = first_way_place(table, n, field);
            lost_once(lost, &place);
            expected.insert(place);
        }
    }
    let found: BTreeSet<String> = lost.iter().map(|l| l.place.clone()).filter(|p| p.contains("/ways/0")).collect();
    assert_eq!(found, expected, "{lost:?}");
}

#[test]
fn a_first_way_that_transmits_relative_values_names_its_message_and_its_direction() {
    let doc = json!({"entries": [{"osc": "/a", "ways": [{"ctrlType": "cc", "ctrlIndex": [74], "transmit": "relative"}]}]});
    let lost = exported(&resolved(device(json!({"cc_params": doc})))).1;
    for field in ["ctrlType", "ctrlIndex", "transmit"] {
        lost_once(&lost, &first_way_place("cc_params", 0, field));
    }
    for field in ["range", "recognize", "value_bits"] {
        not_lost(&lost, &first_way_place("cc_params", 0, field));
    }
}

#[test]
fn every_field_of_the_first_way_of_a_control_is_lost_once_at_its_place_whatever_its_kind() {
    let ways = cc_ways();
    let entries = ways.iter().map(|w| entry(vec![w.clone()], &[])).collect();
    let lost = exported_ways("cc_params", entries).1;
    each_field_of_the_first_way_is_named("cc_params", &lost, &ways);
}

#[test]
fn every_field_of_the_first_way_of_a_parameter_is_lost_once_at_its_place() {
    let ways = sysex_ways();
    let entries = ways.iter().map(|w| entry(vec![w.clone()], &[])).collect();
    let lost = exported_ways("params", entries).1;
    each_field_of_the_first_way_is_named("params", &lost, &ways);
}

#[test]
fn a_first_way_with_a_range_names_its_other_fields_and_not_the_range_the_node_writes() {
    for table in TABLES {
        let mut first = ways_of(table).remove(0);
        first["range"] = json!([3, 60]);
        let (ns, lost) = exported_ways(table, vec![entry(vec![first.clone()], &[])]);
        each_field_of_the_first_way_is_named(table, &lost, &[first]);
        not_lost(&lost, &first_way_place(table, 0, "range"));
        let node = &ns["CONTENTS"]["trundler"]["CONTENTS"][table]["CONTENTS"]["0"];
        assert_eq!(node["RANGE"], json!([{"MIN": 3, "MAX": 60}]), "{table}: {ns}");
    }
}

#[test]
fn the_other_ways_stay_one_loss_each_beside_the_fields_of_the_first() {
    for table in TABLES {
        let ways: Vec<Value> = ways_of(table).into_iter().take(3).collect();
        let lost = exported_ways(table, vec![entry(ways.clone(), &[])]).1;
        for field in ways[0].as_object().expect("a way").keys() {
            lost_once(&lost, &first_way_place(table, 0, field));
        }
        for m in 1..ways.len() {
            lost_once(&lost, &format!("/{table}/entries/0/ways/{m}"));
        }
    }
}

#[test]
fn no_property_of_a_first_way_in_the_schema_but_its_range_is_lost_in_silence() {
    let schema = highest_device_schema();
    for (table, definition) in [("cc_params", "cc_way"), ("params", "sysex_way")] {
        let ways: Vec<Value> = ways_of(table);
        let all = properties(&schema, &format!("/$defs/{definition}/properties"));
        for p in all.iter().filter(|p| *p != "range") {
            assert!(ways.iter().any(|w| w.get(p).is_some()), "{table}: no way of the case fills `{p}`");
        }
        let lost = exported_ways(table, ways.iter().map(|w| entry(vec![w.clone()], &[])).collect()).1;
        each_field_of_the_first_way_is_named(table, &lost, &ways);
    }
}

#[test]
fn the_fields_of_a_first_way_but_its_range_change_nothing_of_the_namespace() {
    for table in TABLES {
        let full = ways_of(table).remove(0);
        let mut other = full.clone();
        for field in ["transmit", "recognize", "in", "slice", "_zz", "_a/b~c"] {
            other.as_object_mut().expect("a way").remove(field);
        }
        let namespace = |w: Value| exported_ways(table, vec![entry(vec![w], &[])]).0;
        assert_eq!(namespace(full), namespace(other), "{table}");
    }
}

// ---- every property of the device schema ----------------------------------------------------

/// The value a case gives a property of an entry of a table.
fn filled(table: &str, property: &str) -> Value {
    match property {
        "title" => json!("Cutoff"),
        "description" => json!("Opens"),
        "value_description" => json!("0 closed"),
        "notes" => json!("n"),
        "scale" | "priority" | "step_count" | "readings" => value_of(property, [0, 127]),
        "range" => json!([0, 63]),
        "transmit" => json!("absolute"),
        "recognize" => json!("none"),
        "nrpn_lsb_range" => json!([0, 15]),
        "default" => json!(5),
        "values" => json!([{"value": 0, "title": "Off"}, {"value": 1, "title": "On"}]),
        "polarity" => json!("bipolar"),
        "channel" => json!(2),
        "section" => json!("Filter"),
        "expects" => json!("switch"),
        "transform" => json!("x * 2"),
        "role" => json!({"parts": [{"part": "filter"}], "setting": "cutoff"}),
        other => panic!("{table}: the case fills no value for the property `{other}` of the schema"),
    }
}

fn properties(schema: &Value, pointer: &str) -> BTreeSet<String> {
    let o = schema.pointer(pointer).and_then(Value::as_object).unwrap_or_else(|| panic!("no {pointer} in the device schema"));
    o.keys().cloned().collect()
}

/// The fields an entry has only when it has no way.
const WITHOUT_A_WAY: [&str; 4] = ["range", "transmit", "recognize", "nrpn_lsb_range"];

#[test]
fn no_property_of_an_entry_or_of_the_params_block_in_the_schema_is_lost_in_silence() {
    let schema = highest_device_schema();
    let of_block = properties(&schema, "/properties/params/properties");
    let mut blocks = Map::new();
    let mut given = Vec::new();
    for (table, definition) in [("cc_params", "cc_entry"), ("params", "param_entry")] {
        let all = properties(&schema, &format!("/$defs/{definition}/properties"));
        // An entry with a way, then one without: each fills every property it may hold.
        // A control with possible meanings has no title and no role: it is a third entry.
        let mut entries: Vec<Value> = [vec![way(table, 0)], vec![]]
            .into_iter()
            .map(|ways| {
                let with_a_way = !ways.is_empty();
                let fields: Vec<(&str, Value)> = all
                    .iter()
                    .map(String::as_str)
                    .filter(|p| !["osc", "ways", "possible_meanings"].contains(p) && !(with_a_way && WITHOUT_A_WAY.contains(p)))
                    .map(|p| (p, filled(table, p)))
                    .collect();
                entry(ways, &fields)
            })
            .collect();
        if all.contains("possible_meanings") {
            let meanings = json!([{"title": "Release"}, {"title": "Attack"}]);
            entries.push(entry(vec![way(table, 1)], &[("possible_meanings", meanings)]));
        }
        let written = block(table, entries);
        let entries = written["entries"].as_array().expect("the entries").clone();
        for p in &all {
            assert!(entries.iter().any(|e| e.get(p).is_some()), "{table}: no entry of the case fills `{p}`");
        }
        given.push((table, entries.clone()));
        blocks.insert(table.to_string(), written);
    }
    for p in &of_block {
        assert!(blocks["params"].get(p).is_some(), "the params block of the case does not fill `{p}`");
    }
    let lost = exported(&resolved(device(Value::Object(blocks)))).1;

    let mut silent = Vec::new();
    let mut check = |place: String| {
        if !lost.iter().any(|l| under(&l.place, &place) && !l.reason.is_empty()) {
            silent.push(place);
        }
    };
    for (table, entries) in &given {
        for (n, e) in entries.iter().enumerate() {
            let without_a_way = e["ways"].as_array().is_some_and(Vec::is_empty);
            for p in e.as_object().unwrap().keys() {
                // The node carries the address, the ways and, without a way, the range.
                if !(p == "osc" || p == "ways" || (without_a_way && p == "range")) {
                    check(format!("/{table}/entries/{n}/{p}"));
                }
            }
        }
    }
    for p in of_block.iter().filter(|p| *p != "entries") {
        check(format!("/params/{p}"));
    }
    assert!(silent.is_empty(), "not in the losses: {silent:?}\n{lost:?}");
}

#[test]
fn the_priority_steps_and_readings_of_an_entry_change_nothing_of_the_namespace() {
    let namespace = |with: bool| {
        let fields: Vec<(&str, Value)> = ["priority", "step_count", "readings"].iter().filter(|_| with).map(|f| (*f, value_of(f, [0, 127]))).collect();
        let blocks: Map<String, Value> = TABLES
            .iter()
            .map(|table| {
                let mut other = fields.clone();
                other.push(("scale", json!([0, 1000])));
                let entries = vec![entry(vec![way(table, 0)], &other), entry(vec![], &fields)];
                (table.to_string(), block(table, entries))
            })
            .collect();
        export(&resolved(device(Value::Object(blocks))), Format::OscQuery).expect("the device exports").value
    };
    assert_eq!(namespace(true), namespace(false));
}

#[test]
fn the_page_says_the_export_names_the_fields_of_an_entry_and_of_the_params_block_it_does_not_write() {
    let text = page("oscquery");
    let section = text.split_once("\n## What the export writes\n").expect("the section").1;
    let section = section.split("\n## ").next().unwrap();
    for field in ["priority", "step_count", "readings", "scale", "get_frame", "set_frame", "value_type"] {
        assert!(section.contains(&format!("`{field}`")), "« What the export writes » does not name `{field}`");
    }
}
