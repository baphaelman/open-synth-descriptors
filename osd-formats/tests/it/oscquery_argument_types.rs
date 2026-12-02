//! The type of an argument of a command in OSCQuery: a type tag says less than the types of the
//! descriptor, so the export names each argument it writes under a wider tag (see
//! osd-formats/docs/CADRE.md R8).

use crate::common::fields::{highest_device_schema, page, row_of};
use crate::common::midnam::{device_with, lost_at};
use crate::common::oscquery::{exported, node_at, source};
use crate::common::electra::json_of;
use osd_formats::{import, Format, Loss};
use serde_json::{json, Value};

/// The reason of the loss of an argument of `ty`, written under `tag` and read back as `read`.
fn reason(ty: &str, tag: &str, read: &str) -> String {
    format!("a namespace has no type tag for {ty}: its tag is {tag}, read back as {read}")
}

/// The types the import reads back as another: (type, its tag, the type read back).
const WIDENED: [(&str, &str, &str); 4] = [("u7", "i", "int"), ("u14", "i", "int"), ("s32", "i", "int"), ("enum", "s", "string")];

fn arg(name: &str, ty: &str) -> Value {
    json!({"name": name, "type": ty})
}

fn command(osc: &str, args: Vec<Value>) -> Value {
    json!({"osc": osc, "args": args, "frame": [240, 247]})
}

/// The losses at the type of an argument, as (pointer, reason).
fn type_losses(lost: &[Loss]) -> Vec<(String, String)> {
    let mut out: Vec<_> = lost
        .iter()
        .filter(|l| l.place.starts_with("/commands/") && l.place.contains("/args/") && l.place.ends_with("/type"))
        .map(|l| (l.place.clone(), l.reason.clone()))
        .collect();
    out.sort();
    out
}

fn expected(place: &str, ty: &str, tag: &str, read: &str) -> (String, String) {
    (place.to_string(), reason(ty, tag, read))
}

#[test]
fn an_argument_written_under_a_wider_tag_is_named_once_at_its_type_with_the_type_read_back() {
    for (ty, tag, read) in WIDENED {
        let (_, lost) = exported(&device_with(json!({"commands": [command("/set", vec![arg("value", ty)])]})));
        assert_eq!(type_losses(&lost), vec![expected("/commands/0/args/0/type", ty, tag, read)], "{ty}: {lost:?}");
    }
}

#[test]
fn each_wider_argument_is_named_at_the_indexes_of_its_command_and_of_its_argument() {
    let (_, lost) = exported(&device_with(json!({"commands": [
        command("/plain", vec![arg("a", "int"), arg("b", "float")]),
        command("/mixed", vec![arg("a", "u14"), arg("b", "string"), arg("c", "u14"), arg("d", "bool"), arg("e", "enum")]),
        command("/last", vec![arg("a", "int"), arg("b", "s32"), arg("c", "u7")]),
    ]})));
    let mut want = vec![
        expected("/commands/1/args/0/type", "u14", "i", "int"),
        expected("/commands/1/args/2/type", "u14", "i", "int"),
        expected("/commands/1/args/4/type", "enum", "s", "string"),
        expected("/commands/2/args/1/type", "s32", "i", "int"),
        expected("/commands/2/args/2/type", "u7", "i", "int"),
    ];
    want.sort();
    assert_eq!(type_losses(&lost), want, "{lost:?}");
}

#[test]
fn an_argument_with_a_range_and_values_is_still_named_at_its_type() {
    let (_, lost) = exported(&device_with(json!({"commands": [command("/set", vec![
        json!({"name": "n", "type": "u7", "range": [0, 5], "values": {"a": 0, "b": 1}, "default": 1}),
        json!({"name": "w", "type": "enum", "values": {"x": 0, "y": 1}}),
    ])]})));
    let mut want = vec![expected("/commands/0/args/0/type", "u7", "i", "int"), expected("/commands/0/args/1/type", "enum", "s", "string")];
    want.sort();
    assert_eq!(type_losses(&lost), want, "{lost:?}");
}

#[test]
fn the_wider_arguments_of_a_command_whose_address_is_taken_are_named_once_each() {
    let (_, lost) = exported(&device_with(json!({
        "cc_params": {"entries": [{"osc": "/taken", "cc": 1, "range": [0, 127]}]},
        "commands": [
            command("/free", vec![arg("a", "int")]),
            command("/taken", vec![arg("a", "u7"), arg("b", "float"), arg("c", "enum")]),
            command("/taken/below", vec![arg("a", "s32"), arg("b", "u14")]),
        ],
    })));
    for place in ["/commands/1", "/commands/2"] {
        assert_eq!(lost_at(&lost, place).len(), 1, "the address of {place} is taken: {lost:?}");
    }
    let mut want = vec![
        expected("/commands/1/args/0/type", "u7", "i", "int"),
        expected("/commands/1/args/2/type", "enum", "s", "string"),
        expected("/commands/2/args/0/type", "s32", "i", "int"),
        expected("/commands/2/args/1/type", "u14", "i", "int"),
    ];
    want.sort();
    assert_eq!(type_losses(&lost), want, "{lost:?}");
}

#[test]
fn an_argument_of_type_int_float_bool_or_string_comes_back_unchanged_and_is_not_named() {
    for ty in ["int", "float", "bool", "string"] {
        let (ns, lost) = exported(&device_with(json!({"commands": [command("/set", vec![arg("value", ty)])]})));
        assert!(lost_at(&lost, "/commands/0/args/0/type").is_empty(), "{ty}: {lost:?}");
        let back = import(&ns.to_string(), Format::OscQuery, &source()).expect("imports");
        assert_eq!(json_of(&back.value)["commands"][0]["args"][0]["type"], ty);
    }
}

#[test]
fn every_argument_type_of_the_highest_schema_comes_back_unchanged_or_is_named_at_its_type() {
    let schema = highest_device_schema();
    let types: Vec<&str> = schema
        .pointer("/$defs/arg/properties/type/enum")
        .and_then(Value::as_array)
        .expect("the argument types of the device schema")
        .iter()
        .map(|t| t.as_str().expect("a type is a text"))
        .collect();
    assert!(!types.is_empty());
    let mut broken = Vec::new();
    for ty in types {
        let (ns, lost) = exported(&device_with(json!({"commands": [command("/set", vec![arg("value", ty)])]})));
        let back = import(&ns.to_string(), Format::OscQuery, &source()).expect("imports");
        let read = json_of(&back.value)["commands"][0]["args"][0]["type"].as_str().expect("the argument comes back").to_string();
        let named = lost_at(&lost, "/commands/0/args/0/type").len();
        if named != usize::from(read != ty) {
            broken.push(format!("{ty}: read back as {read}, named {named} times"));
        }
    }
    assert!(broken.is_empty(), "{broken:?}");
}

#[test]
fn the_namespace_writes_the_tag_of_each_argument_type_and_infers_no_range() {
    let types = ["u7", "u14", "s32", "int", "enum", "string", "float", "bool"];
    let args = types.iter().map(|t| arg(&format!("a_{t}"), t)).collect();
    let (ns, _) = exported(&device_with(json!({"commands": [command("/all", args)]})));
    let node = node_at(&ns, "/trundler/all").expect("the method");
    assert_eq!(node["TYPE"], "iiiissfT");
    assert!(node.get("RANGE").is_none(), "{node}");
}

#[test]
fn the_page_says_a_wider_argument_type_is_named_in_the_losses_in_what_the_export_writes_and_in_the_type_row() {
    let words = ["u7", "u14", "s32", "enum", "/commands/N/args/M/type"];
    let text = page("oscquery");
    let section: Vec<&str> = text.lines().skip_while(|l| l.trim() != "## What the export writes").skip(1).take_while(|l| !l.starts_with("## ")).collect();
    assert!(
        section.iter().any(|paragraph| words.iter().all(|w| paragraph.contains(w))),
        "no paragraph of « What the export writes » holds all of {words:?}"
    );
    let row = row_of("oscquery", "Attribute", "TYPE").join(" | ");
    for w in words {
        assert!(row.contains(w), "the TYPE row does not say {w}: {row}");
    }
}
