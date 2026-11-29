//! The preset of tiles (`schemaVersion`, `tiles`; docs/electra-one.md): the versions the import
//! reads, each tile that is a control read by the rules of the form of controls, the label and
//! group tiles that write nothing, and each key it does not read named in the losses
//! (osd-formats/docs/CADRE.md R8, osd-formats/docs/CADRE.md R9).

use crate::common::electra::*;
use crate::common::fields::held;
use osd_formats::{import, FaultKind, Format, Loss};
use serde_json::{json, Value};

fn one(tile_of: Value) -> Value {
    tiled(vec![preset_device(1, 1, 1)], vec![tile_of])
}

fn refusal(p: &Value) -> (FaultKind, String) {
    let f = import(&p.to_string(), Format::ElectraOne, &source()).expect_err("refused");
    (f.kind, f.place)
}

fn assert_held(lost: &[Loss], pointers: &[&str]) {
    let silent: Vec<&&str> = pointers.iter().filter(|p| !held(lost, p)).collect();
    assert!(silent.is_empty(), "not in the losses: {silent:?}\n{lost:?}");
}

// ---- the versions read ------------------------------------------------------------------

#[test]
fn a_preset_of_tiles_of_schema_version_absent_2_or_3_is_read_without_version_or_controls() {
    for version in [None, Some(2), Some(3)] {
        let mut p = one(fader("Cutoff", 1, tile_message("cc7", 74)));
        match version {
            Some(v) => p["schemaVersion"] = json!(v),
            None => drop(p.as_object_mut().unwrap().remove("schemaVersion")),
        }
        let (d, _) = imported(&p);
        assert_eq!(titles(&entries_of(&d)), ["Cutoff"], "{version:?}");
        assert_eq!(entries_of(&d)[0]["ways"][0]["ctrlIndex"], json!([74]), "{version:?}");
    }
}

#[test]
fn any_other_schema_version_of_a_preset_of_tiles_is_refused_at_its_pointer() {
    for version in [json!(1), json!(4), json!(0), json!("2"), json!(2.5)] {
        let mut p = one(fader("Cutoff", 1, tile_message("cc7", 74)));
        p["schemaVersion"] = version.clone();
        assert_eq!(refusal(&p), (FaultKind::InvalidFile, "/schemaVersion".to_string()), "{version}");
    }
}

#[test]
fn a_preset_without_tiles_keeps_the_refusals_of_the_form_of_controls() {
    let p = json!({"schemaVersion": 2, "name": "A preset", "controls": []});
    assert_eq!(refusal(&p), (FaultKind::InvalidFile, "/version".to_string()));
    let p = json!({"schemaVersion": 2, "name": "A preset", "version": 3});
    assert_eq!(refusal(&p), (FaultKind::InvalidFile, "/controls".to_string()));
}

#[test]
fn a_preset_with_tiles_and_controls_is_read_as_the_form_of_controls() {
    let mut p = preset(&[], vec![control(1, "Kept", None, cc7(1), None)]);
    p["tiles"] = json!([fader("Tile", 1, tile_message("cc7", 2))]);
    let (d, lost) = imported(&p);
    assert_eq!(titles(&entries_of(&d)), ["Kept"]);
    assert_held(&lost, &["/tiles"]);
}

// ---- a tile that is a control -----------------------------------------------------------

/// The device without its sources, which hold the hash of the text.
fn without_sources(mut d: Value) -> Value {
    for s in d["sources"].as_array_mut().into_iter().flatten() {
        s.as_object_mut().unwrap().remove("sha256");
    }
    d
}

/// The type of a tile, the message of its value, the bounds of the value.
type Case = (&'static str, Value, Option<(i64, i64)>);

#[test]
fn a_tile_gives_the_way_or_command_the_same_message_gives_in_the_form_of_controls() {
    let template = json!([67, {"type": "value"}, {"type": "checksum", "algorithm": "roland", "start": 1, "length": 2}]);
    let cases: [Case; 10] = [
        ("fader", tile_message("cc7", 74), None),
        ("fader", ranged(74, 10, 20), None),
        ("fader", tile_message("cc7", 74), Some((10, 20))),
        ("fader", tile_message("cc14", 5), Some((100, 200))),
        ("list", tile_message("nrpn", 300), None),
        ("list", tile_message("rpn", 2), None),
        ("fader", json!({"type": "relcc", "parameterNumber": 9, "relative": "twosComplement"}), None),
        ("pad", json!({"type": "cc7", "parameterNumber": 3, "offValue": 0, "onValue": 1}), None),
        ("fader", json!({"type": "sysex", "parameterNumber": 4, "min": 0, "max": 100, "data": template}), None),
        ("pad", json!({"type": "sysex", "data": [240, 1, 247]}), None),
    ];
    for (kind, message, bounds) in cases {
        let mut value = json!({"message": message});
        if let Some((low, high)) = bounds {
            value["min"] = json!(low);
            value["max"] = json!(high);
        }
        let (of_tiles, _) = imported(&one(tile(kind, "Knob", 1, vec![value.clone()])));
        let mut with_device = message.clone();
        with_device["deviceId"] = json!(1);
        let mut c = control(1, "Knob", None, with_device, bounds);
        c["type"] = json!(kind);
        let (of_controls, _) = imported(&preset(&[], vec![c]));
        assert_eq!(without_sources(of_tiles), without_sources(of_controls), "{kind} {message} {bounds:?}");
    }
}

#[test]
fn each_value_of_a_tile_gives_its_own_way_or_command_titled_by_the_tile() {
    let values = vec![
        json!({"message": tile_message("cc7", 10)}),
        json!({"message": tile_message("cc7", 11)}),
        json!({"message": {"type": "sysex", "data": [67, 1]}}),
        json!({"message": tile_message("cc7", 12)}),
    ];
    let (d, _) = imported(&one(tile("adsr", "Envelope", 1, values)));
    let numbers: Vec<Value> = entries_of(&d).iter().map(|e| e["ways"][0]["ctrlIndex"].clone()).collect();
    assert_eq!(numbers, [json!([10]), json!([11]), json!([12])]);
    assert_eq!(titles(&entries_of(&d)), ["Envelope", "Envelope", "Envelope"]);
    assert_eq!(titles(&commands_of(&d)), ["Envelope"]);
}

#[test]
fn a_message_of_a_lost_kind_in_a_tile_is_named_at_its_message_and_an_unknown_kind_is_refused() {
    let (d, lost) = imported(&one(fader("Bend", 1, tile_message("pitchbend", 0))));
    assert!(entries_of(&d).is_empty());
    assert!(lost.iter().any(|l| l.place == "/tiles/0/values/0/message" && l.reason.contains("pitchbend")), "{lost:?}");
    let p = one(fader("Odd", 1, tile_message("teleport", 0)));
    assert_eq!(refusal(&p), (FaultKind::InvalidFile, "/tiles/0/values/0/message/type".to_string()));
}

#[test]
fn the_text_values_of_a_value_are_the_values_of_the_control_and_the_others_are_named() {
    let text_values = json!([
        {"value": 3, "label": "Saw", "index": 0},
        {"value": 0, "label": "Square", "index": 1},
        {"value": 21, "label": "Outside"},
        {"value": 4},
        {"label": "No value"},
        {"value": 5.5, "label": "Fraction"},
        {"value": 6, "label": 9},
        {"value": 7, "label": "Sine"},
    ]);
    let value = json!({"message": ranged(1, 0, 20), "textValues": text_values});
    let (d, lost) = imported(&one(tile("list", "Wave", 1, vec![value])));
    assert_eq!(
        entries_of(&d)[0]["values"],
        json!([{"value": 3, "title": "Saw"}, {"value": 0, "title": "Square"}, {"value": 7, "title": "Sine"}])
    );
    for i in 2..=6 {
        assert_held(&lost, &[&format!("/tiles/0/values/0/textValues/{i}")]);
    }
    for i in [0, 1, 7] {
        for key in ["value", "label"] {
            let at = format!("/tiles/0/values/0/textValues/{i}/{key}");
            assert!(!held(&lost, &at), "{at} is carried and is named: {lost:?}");
        }
    }
}

#[test]
fn no_section_and_no_context_comes_from_a_group_a_category_or_a_page() {
    let mut a = fader("Cutoff", 1, tile_message("cc7", 74));
    (a["group"], a["categoryId"]) = (json!("Filter"), json!("c1"));
    let b = json!({"id": "g", "type": "group", "name": "Filter", "deviceId": 1});
    let c = fader("Dump", 1, json!({"type": "sysex", "data": [67, 1]}));
    let mut p = tiled(vec![preset_device(1, 1, 1)], vec![a, b, c]);
    p["pages"] = json!([{"id": 1, "name": "Main"}]);
    p["categories"] = json!([{"id": "c1", "name": "Filter"}]);
    let (d, _) = imported(&p);
    assert!(entries_of(&d)[0].get("section").is_none(), "{d}");
    assert!(commands_of(&d)[0].get("section").is_none(), "{d}");
    assert!(d.get("contexts").is_none(), "{d}");
}

// ---- tiles that write no control --------------------------------------------------------

#[test]
fn a_label_or_a_group_tile_writes_no_control_and_is_named() {
    for kind in ["label", "group"] {
        let shown = tile(kind, "Title", 1, vec![json!({"message": tile_message("cc7", 1)})]);
        let bare = json!({"id": "b", "type": kind, "name": "Bare"});
        let p = tiled(vec![preset_device(1, 1, 1)], vec![shown, bare, fader("Cutoff", 1, tile_message("cc7", 1))]);
        let (d, lost) = imported(&p);
        assert_eq!(titles(&entries_of(&d)), ["Cutoff"], "{kind}");
        assert!(commands_of(&d).is_empty(), "{kind}");
        assert_held(&lost, &["/tiles/0/name", "/tiles/0/values", "/tiles/1/name"]);
    }
}

#[test]
fn a_tile_without_values_that_holds_its_message_itself_writes_no_control_and_is_named() {
    let odd = json!({"id": "o", "type": "fader", "name": "Old", "deviceId": 1, "msg": "cc7", "parameterId": 5});
    let p = tiled(vec![preset_device(1, 1, 1)], vec![fader("Cutoff", 1, tile_message("cc7", 74)), odd]);
    let (d, lost) = imported(&p);
    assert_eq!(titles(&entries_of(&d)), ["Cutoff"]);
    assert!(lost.iter().any(|l| l.place == "/tiles/1" && !l.reason.is_empty()), "{lost:?}");
}

// ---- the keys not read ------------------------------------------------------------------

/// A preset that holds the keys of the observed form, and one unknown key at several depths.
fn full() -> Value {
    let device = json!({"id": 1, "name": "Synth", "instrumentId": "i", "port": 1, "channel": 1,
        "patch": [{"name": "p", "request": ["F0"], "responses": []}], "zz": 1});
    let value = json!({"defaultValue": 1, "zz": 1,
        "message": {"type": "cc7", "parameterNumber": 74, "zz": 1},
        "textValues": [{"value": 0, "label": "Off", "index": 0, "bitmap": "AA", "zz": 1}]});
    let mut tile_of = json!({"id": "t1", "type": "fader", "name": "Cutoff", "categoryId": "c1", "variant": "dial",
        "group": "Filter", "default": true, "deviceId": 1, "color": "FF0000", "slotId": 1, "reference": 2, "span": 1,
        "visible": true, "mode": "unipolar", "zz": 1});
    tile_of["values"] = json!([value]);
    let mut p = json!({"schemaVersion": 2, "id": "abc", "name": "A preset", "description": "d", "lua": "print(1)",
        "categories": [{"id": "c1"}], "firstPageId": 1, "pages": [{"id": 1, "name": "Main"}], "groups": [{"id": 4}], "zz": 1});
    p["devices"] = json!([device]);
    p["tiles"] = json!([tile_of]);
    p
}

#[test]
fn each_key_of_a_preset_of_tiles_the_import_does_not_read_is_in_the_losses_at_any_depth() {
    let (_, lost) = imported(&full());
    assert_held(&lost, &["/id", "/description", "/lua", "/categories", "/firstPageId", "/pages", "/groups", "/zz"]);
    assert_held(&lost, &["/devices/0/instrumentId", "/devices/0/port", "/devices/0/patch", "/devices/0/zz"]);
    for key in ["id", "categoryId", "variant", "group", "default", "color", "slotId", "reference", "span", "visible", "mode", "zz"] {
        assert_held(&lost, &[&format!("/tiles/0/{key}")]);
    }
    assert_held(&lost, &[
        "/tiles/0/values/0/defaultValue",
        "/tiles/0/values/0/zz",
        "/tiles/0/values/0/message/zz",
        "/tiles/0/values/0/textValues/0/index",
        "/tiles/0/values/0/textValues/0/bitmap",
        "/tiles/0/values/0/textValues/0/zz",
    ]);
}

#[test]
fn what_the_import_of_a_preset_of_tiles_carries_is_not_named() {
    let (_, lost) = imported(&full());
    for at in [
        "/schemaVersion",
        "/name",
        "/devices/0/channel",
        "/tiles/0/name",
        "/tiles/0/deviceId",
        "/tiles/0/values/0/message/type",
        "/tiles/0/values/0/message/parameterNumber",
        "/tiles/0/values/0/textValues/0/value",
        "/tiles/0/values/0/textValues/0/label",
    ] {
        assert!(!held(&lost, at), "{at} is carried and is named: {lost:?}");
    }
}

#[test]
fn the_losses_of_the_tiles_devices_groups_pages_and_lua_each_give_the_reason_of_their_block() {
    let (_, lost) = imported(&full());
    let reason = |block: &str| {
        let found = lost.iter().find(|l| l.place == block || l.place.starts_with(&format!("{block}/")));
        found.unwrap_or_else(|| panic!("no loss under {block}: {lost:?}")).reason.clone()
    };
    let reasons = [
        reason("/tiles/0/color"),
        reason("/devices/0/instrumentId"),
        reason("/groups"),
        reason("/pages"),
        reason("/lua"),
    ];
    for (i, a) in reasons.iter().enumerate() {
        assert!(!a.is_empty() && !reasons[..i].contains(a), "{reasons:?}");
    }
}
