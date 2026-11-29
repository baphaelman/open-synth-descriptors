//! The named values of an argument cross OSCQuery as the VALS of its RANGE, the list of
//! permitted values the proposal says (integers for an integer argument, labels for a text
//! argument); what a list cannot hold is named in the losses. A controller without a range is
//! exported with the span MIDI fixes for its kind.

use crate::common::midnam::{device_with, lost_at};
use crate::common::oscquery::*;
use serde_json::{json, Value};

const OSC: &str = "/CONTENTS/synth/CONTENTS/x";

fn command_with(arg: Value) -> Value {
    json!({"commands": [{"osc": "/mode", "args": [arg], "frame": [240, 247]}]})
}

fn vals(ns: &Value, address: &str) -> Value {
    node_at(ns, address).unwrap_or_else(|| panic!("no node {address}: {ns}"))["RANGE"][0]["VALS"].clone()
}

fn sorted_texts(v: &Value) -> Vec<String> {
    let mut out: Vec<String> = v.as_array().unwrap_or_else(|| panic!("VALS is a list: {v}")).iter().map(|s| s.as_str().unwrap().to_string()).collect();
    out.sort();
    out
}

fn range_of(ns: &Value, address: &str) -> Value {
    node_at(ns, address).unwrap_or_else(|| panic!("no node {address}: {ns}"))["RANGE"].clone()
}

// ---- export: VALS ----

#[test]
fn an_integer_argument_with_values_writes_the_list_of_its_integers_in_ascending_order_as_vals() {
    let (ns, _) = exported(&device_with(command_with(json!({"name": "wave", "type": "int", "range": [0, 5], "values": {"Saw": 2, "Sine": 0, "Square": 1, "Noise": 5}}))));
    let range = range_of(&ns, "/trundler/mode");
    assert_eq!(range[0], json!({"MIN": 0, "MAX": 5, "VALS": [0, 1, 2, 5]}));
}

#[test]
fn the_labels_of_an_integer_argument_are_named_in_the_losses_with_their_reason() {
    let (_, lost) = exported(&device_with(command_with(json!({"name": "wave", "type": "u7", "values": {"Saw": 2, "Sine": 0}}))));
    let found = lost_at(&lost, "/commands/0/args/0/values");
    assert_eq!(found.len(), 1, "{lost:?}");
    assert!(found[0].reason.to_lowercase().contains("label"), "{:?}", found[0]);
}

#[test]
fn an_integer_argument_with_values_and_no_range_has_a_range_of_its_vals_alone() {
    let (ns, _) = exported(&device_with(command_with(json!({"name": "wave", "type": "int", "values": {"B": 3, "A": 1}}))));
    assert_eq!(range_of(&ns, "/trundler/mode"), json!([{"VALS": [1, 3]}]));
}

#[test]
fn a_text_argument_with_values_writes_the_list_of_its_labels_as_vals_and_names_the_integers_in_the_losses() {
    let (ns, lost) = exported(&device_with(command_with(json!({"name": "wave", "type": "string", "values": {"Saw": 2, "Sine": 0, "Square": 1}}))));
    assert_eq!(node_at(&ns, "/trundler/mode").unwrap()["TYPE"], "s");
    assert_eq!(sorted_texts(&vals(&ns, "/trundler/mode")), vec!["Saw", "Sine", "Square"]);
    let found = lost_at(&lost, "/commands/0/args/0/values");
    assert_eq!(found.len(), 1, "{lost:?}");
    assert!(found[0].reason.to_lowercase().contains("integer"), "{:?}", found[0]);
}

#[test]
fn an_enum_argument_is_a_text_argument_and_writes_its_labels() {
    let (ns, _) = exported(&device_with(command_with(json!({"name": "wave", "type": "enum", "values": {"x": 0, "y": 1}}))));
    assert_eq!(sorted_texts(&vals(&ns, "/trundler/mode")), vec!["x", "y"]);
}

#[test]
fn an_argument_without_values_writes_no_vals() {
    let (ns, _) = exported(&device_with(command_with(json!({"name": "level", "type": "int", "range": [0, 10]}))));
    assert_eq!(range_of(&ns, "/trundler/mode"), json!([{"MIN": 0, "MAX": 10}]));
}

#[test]
fn a_control_with_values_writes_the_list_of_its_integers_and_names_its_labels_in_the_losses() {
    let (ns, lost) = exported(&device_with(json!({"cc_params": {"entries": [{"osc": "/osc/wave", "cc": 70, "range": [0, 2], "values": {"Saw": 2, "Sine": 0, "Square": 1}}]}})));
    assert_eq!(range_of(&ns, "/trundler/osc/wave"), json!([{"MIN": 0, "MAX": 2, "VALS": [0, 1, 2]}]));
    let found = lost_at(&lost, "/cc_params/entries/0/values");
    assert_eq!(found.len(), 1, "{lost:?}");
    assert!(found[0].reason.to_lowercase().contains("label"), "{:?}", found[0]);
}

#[test]
fn a_sysex_parameter_with_values_and_no_range_writes_its_vals_and_no_bound() {
    let (ns, lost) = exported(&device_with(json!({"params": {"get_frame": [240, 1, 247], "set_frame": [240, 2, 247], "value_type": "u7",
        "entries": [{"osc": "/p/one", "pr": 1, "p": 2, "c": 3, "r": 4, "values": {"Off": 0, "On": 1}}]}})));
    assert_eq!(range_of(&ns, "/trundler/p/one"), json!([{"VALS": [0, 1]}]));
    assert_eq!(lost_at(&lost, "/params/entries/0/values").len(), 1, "{lost:?}");
}

// ---- export: the bounds of a kind ----

#[test]
fn a_controller_without_a_range_is_exported_with_the_bounds_its_kind_fixes() {
    let (ns, _) = exported(&device_with(json!({"cc_params": {"entries": [
        {"osc": "/a", "cc": 1},
        {"osc": "/b", "cc": 2, "cc_lsb": 34},
        {"osc": "/c", "nrpn_msb": 1, "nrpn_lsb": 1, "value_bits": 14},
        {"osc": "/d", "rpn_msb": 0, "rpn_lsb": 0, "value_bits": 14},
    ]}})));
    assert_eq!(range_of(&ns, "/trundler/a"), json!([{"MIN": 0, "MAX": 127}]));
    for address in ["/trundler/b", "/trundler/c", "/trundler/d"] {
        assert_eq!(range_of(&ns, address), json!([{"MIN": 0, "MAX": 16383}]), "{address}");
    }
}

#[test]
fn a_range_the_descriptor_gives_is_written_as_it_is_even_beside_the_span_of_its_kind() {
    let (ns, _) = exported(&device_with(json!({"cc_params": {"entries": [
        {"osc": "/a", "cc": 1, "range": [10, 100]},
        {"osc": "/b", "cc": 2, "range": [0, 127]},
        {"osc": "/c", "nrpn_msb": 1, "nrpn_lsb": 1, "value_bits": 14, "range": [0, 127]},
    ]}})));
    assert_eq!(range_of(&ns, "/trundler/a"), json!([{"MIN": 10, "MAX": 100}]));
    assert_eq!(range_of(&ns, "/trundler/b"), json!([{"MIN": 0, "MAX": 127}]));
    assert_eq!(range_of(&ns, "/trundler/c"), json!([{"MIN": 0, "MAX": 127}]));
}

#[test]
fn an_entry_of_no_midi_kind_and_without_a_range_is_exported_without_a_bound() {
    let (ns, _) = exported(&device_with(json!({
        "params": {"get_frame": [240, 1, 247], "set_frame": [240, 2, 247], "value_type": "u7",
            "entries": [{"osc": "/p/one", "pr": 1, "p": 2, "c": 3, "r": 4}]},
        "commands": [{"osc": "/mix", "args": [{"name": "level", "type": "int"}], "frame": [240, 247]}],
    })));
    for address in ["/trundler/p/one", "/trundler/mix"] {
        assert!(node_at(&ns, address).unwrap().get("RANGE").is_none(), "{address}: a bound the descriptor and MIDI do not give is not invented");
    }
}

// ---- export: the bounds of an NRPN or an RPN follow its value_bits ----

/// A first way of an NRPN or an RPN, with no range.
fn parameter_way(kind: &str, bits: i64) -> Value {
    json!({"ctrlType": kind, "ctrlIndex": [1, 2], "value_bits": bits})
}

/// The namespace and losses of a device of one control, at `/a`, with these fields.
fn one_control(mut fields: Value) -> (Value, Vec<osd_formats::Loss>) {
    fields["osc"] = json!("/a");
    exported(&device_with(json!({"cc_params": {"entries": [fields]}})))
}

fn following_ways() -> [Vec<Value>; 4] {
    [
        vec![],
        vec![json!({"ctrlType": "nrpn", "ctrlIndex": [3, 4], "value_bits": 14})],
        vec![json!({"ctrlType": "cc", "ctrlIndex": [1, 33], "value_bits": 14})],
        vec![json!({"ctrlType": "cc", "ctrlIndex": [74], "value_bits": 7, "range": [0, 100]}), json!({"ctrlType": "rpn", "ctrlIndex": [5, 6], "value_bits": 14})],
    ]
}

fn assert_a_first_way_of_7_bits_is_bounded_0_to_127(kind: &str) {
    for after in following_ways() {
        let mut ways = vec![parameter_way(kind, 7)];
        ways.extend(after);
        let (ns, _) = one_control(json!({"ways": ways}));
        assert_eq!(range_of(&ns, "/trundler/a"), json!([{"MIN": 0, "MAX": 127}]), "{ways:?}");
    }
}

#[test]
fn a_first_way_nrpn_of_7_bits_without_a_range_is_exported_from_0_to_127_whatever_ways_follow() {
    assert_a_first_way_of_7_bits_is_bounded_0_to_127("nrpn");
}

#[test]
fn a_first_way_rpn_of_7_bits_without_a_range_is_exported_from_0_to_127_whatever_ways_follow() {
    assert_a_first_way_of_7_bits_is_bounded_0_to_127("rpn");
}

#[test]
fn a_first_way_without_a_range_is_exported_with_the_bounds_of_its_own_width_not_of_a_following_way() {
    let narrow = json!({"ctrlType": "nrpn", "ctrlIndex": [3, 4], "value_bits": 7});
    for (first, max) in [
        (parameter_way("nrpn", 14), 16383),
        (parameter_way("rpn", 14), 16383),
        (json!({"ctrlType": "cc", "ctrlIndex": [1, 33], "value_bits": 14}), 16383),
        (json!({"ctrlType": "cc", "ctrlIndex": [74], "value_bits": 7}), 127),
    ] {
        let (ns, _) = one_control(json!({"ways": [first, narrow]}));
        assert_eq!(range_of(&ns, "/trundler/a"), json!([{"MIN": 0, "MAX": max}]), "{first}");
    }
}

#[test]
fn a_range_a_first_way_gives_is_written_as_it_is_whatever_its_value_bits() {
    for kind in ["nrpn", "rpn"] {
        for (bits, range) in [(7, [10, 100]), (7, [0, 1000]), (14, [0, 127]), (14, [5, 9000])] {
            let mut way = parameter_way(kind, bits);
            way["range"] = json!(range);
            let (ns, _) = one_control(json!({"ways": [way]}));
            assert_eq!(range_of(&ns, "/trundler/a"), json!([{"MIN": range[0], "MAX": range[1]}]), "{kind} {bits}");
        }
    }
}

#[test]
fn a_first_way_that_is_no_cc_nrpn_or_rpn_and_has_no_range_is_exported_without_a_bound() {
    for way in [json!({"ctrlType": "pBend", "value_bits": 14}), json!({"ctrlType": "chPress"})] {
        let (ns, _) = one_control(json!({"ways": [way]}));
        assert!(node_at(&ns, "/trundler/a").unwrap().get("RANGE").is_none(), "{way}: {ns}");
    }
}

#[test]
fn the_vals_converted_to_a_first_way_of_7_bits_lie_between_the_min_and_max_written() {
    for kind in ["nrpn", "rpn"] {
        let (ns, _) = one_control(json!({
            "ways": [parameter_way(kind, 7)],
            "scale": [0, 3],
            "values": [{"value": 0, "title": "A"}, {"value": 1, "title": "B"}, {"value": 2, "title": "C"}, {"value": 3, "title": "D"}],
        }));
        let range = range_of(&ns, "/trundler/a");
        assert_eq!((&range[0]["MIN"], &range[0]["MAX"]), (&json!(0), &json!(127)), "{kind}: {range}");
        let vals: Vec<i64> = range[0]["VALS"].as_array().expect("VALS").iter().map(|v| v.as_i64().unwrap()).collect();
        assert_eq!(vals.len(), 4, "{kind}: {vals:?}");
        assert_eq!((vals[0], vals[3]), (0, 127), "{kind}: the ends of the reference scale are those of the way");
        assert!(vals.windows(2).all(|w| w[0] < w[1]), "{kind}: {vals:?}");
    }
}

#[test]
fn a_first_way_of_7_bits_without_a_range_names_its_value_bits_in_the_losses_and_no_range() {
    for kind in ["nrpn", "rpn"] {
        let (_, lost) = one_control(json!({"ways": [parameter_way(kind, 7)]}));
        assert_eq!(lost_at(&lost, "/cc_params/entries/0/ways/0/value_bits").len(), 1, "{kind}: {lost:?}");
        assert!(lost_at(&lost, "/cc_params/entries/0/ways/0/range").is_empty(), "{kind}: {lost:?}");
    }
}

#[test]
fn the_page_says_the_bounds_of_an_nrpn_or_rpn_without_a_range_follow_its_value_bits() {
    let page = include_str!("../../docs/oscquery.md");
    let says = |sentence: &str| ["NRPN", "RPN", "`range`", "`value_bits`", "127", "16383"].iter().all(|w| sentence.contains(w));
    assert!(page.split(['\n']).flat_map(|line| line.split(". ")).any(says), "no sentence of oscquery.md ties the bounds of an NRPN or an RPN to its value_bits");
}

// ---- import: VALS ----

fn imported_vals(ty: &str, range: Value) -> (Value, Vec<osd_formats::Loss>) {
    let node = json!({"FULL_PATH": "/synth/x", "ACCESS": 2, "TYPE": ty, "RANGE": [range], "EXTENDED_TYPE": ["x"]});
    imported(&namespace(vec![("x", node)]))
}

fn arg0(d: &Value) -> Value {
    d["commands"][0]["args"][0].clone()
}

#[test]
fn a_vals_of_integers_is_a_list_of_permitted_values_the_descriptor_cannot_hold_without_labels_and_names_it() {
    let (d, lost) = imported_vals("i", json!({"MIN": 0, "MAX": 5, "VALS": [0, 2, 5]}));
    assert!(arg0(&d).get("values").is_none(), "no label is invented: {d}");
    assert_eq!(arg0(&d)["range"], json!([0, 5]));
    let found = lost_at(&lost, &format!("{OSC}/RANGE/0/VALS"));
    assert_eq!(found.len(), 1, "{lost:?}");
    assert!(found[0].reason.to_lowercase().contains("label"), "{:?}", found[0]);
}

#[test]
fn a_vals_of_texts_is_a_list_the_descriptor_cannot_hold_without_integers_and_names_it() {
    let (d, lost) = imported_vals("s",json!({"VALS": ["Saw", "Sine"]}));
    assert!(arg0(&d).get("values").is_none(), "no integer is invented: {d}");
    let found = lost_at(&lost, &format!("{OSC}/RANGE/0/VALS"));
    assert_eq!(found.len(), 1, "{lost:?}");
    assert!(found[0].reason.to_lowercase().contains("integer"), "{:?}", found[0]);
}

#[test]
fn a_vals_that_is_not_a_list_is_named_whole_in_the_losses_with_its_reason_and_nothing_is_carried_of_it() {
    for (what, vals) in [("an object", json!({"Saw": 2, "Sine": 0})), ("a text", json!("Saw")), ("a number", json!(3)), ("a boolean", json!(true))] {
        let (d, lost) = imported_vals("i", json!({"MIN": 0, "MAX": 5, "VALS": vals}));
        assert!(arg0(&d).get("values").is_none(), "{what}: {d}");
        let found = lost_at(&lost, &format!("{OSC}/RANGE/0/VALS"));
        assert_eq!(found.len(), 1, "{what}: {lost:?}");
        assert!(found[0].reason.to_lowercase().contains("list"), "{what}: {:?}", found[0]);
    }
}

#[test]
fn a_vals_of_numbers_that_are_not_integers_is_named_in_the_losses() {
    let (d, lost) = imported_vals("f",json!({"VALS": [0.5, 1.5]}));
    assert!(arg0(&d).get("values").is_none(), "{d}");
    let found = lost_at(&lost, &format!("{OSC}/RANGE/0/VALS"));
    assert_eq!(found.len(), 1, "{lost:?}");
    assert!(!found[0].reason.is_empty());
}

#[test]
fn a_range_with_vals_alone_gives_no_bound_and_a_loss_only_for_the_vals() {
    let (d, lost) = imported_vals("i", json!({"VALS": [1, 2]}));
    assert!(arg0(&d).get("range").is_none(), "{d}");
    assert!(lost_at(&lost, &format!("{OSC}/RANGE/0")).is_empty() && lost_at(&lost, &format!("{OSC}/RANGE")).is_empty(), "{lost:?}");
    assert_eq!(lost_at(&lost, &format!("{OSC}/RANGE/0/VALS")).len(), 1, "{lost:?}");
}

// ---- the round trip of the permitted values ----

#[test]
fn an_integer_argument_with_values_comes_back_with_its_bounds_and_the_loss_of_its_labels_is_named() {
    use crate::common::electra::json_of;
    use osd_formats::{export, import, Format};
    let d = device_with(command_with(json!({"name": "wave", "type": "int", "range": [0, 2], "values": {"Saw": 2, "Sine": 0, "Square": 1}})));
    let out = export(&d, Format::OscQuery).unwrap();
    let t = import(&out.value, Format::OscQuery, &source()).unwrap();
    let back = json_of(&t.value);
    assert_eq!(back["commands"][0]["args"][0]["range"], json!([0, 2]));
    assert!(back["commands"][0]["args"][0].get("values").is_none(), "no label comes back: {back}");
    assert_eq!(lost_at(&out.lost, "/commands/0/args/0/values").len(), 1, "{:?}", out.lost);
    assert_eq!(t.lost.iter().filter(|l| l.place.ends_with("/RANGE/0/VALS")).count(), 1, "{:?}", t.lost);
}
