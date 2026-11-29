//! A writable method whose TYPE holds a tag with no argument type is not imported (docs/oscquery.md,
//! "What the import reads"): each attribute of its node that nothing carries is named at its pointer
//! (OSCQueryProposal, "Attributes"), whatever holds the node.

use crate::common::midnam::lost_at;
use crate::common::oscquery::*;
use crate::common::round_trip::{count, Figures};
use osd_formats::{Format, Loss};
use serde_json::{json, Value};

const BASE: &str = "/CONTENTS/synth/CONTENTS";

/// A writable method node of this access and type, with these other attributes.
fn node(path: &str, access: i64, ty: &str, attributes: Value) -> Value {
    let mut n = json!({"FULL_PATH": path, "ACCESS": access, "TYPE": ty});
    for (k, v) in attributes.as_object().unwrap() {
        n[k.as_str()] = v.clone();
    }
    n
}

/// A method that gives a command.
fn kept(path: &str) -> Value {
    method(path, "i", &[Some((0, 127))])
}

/// The places of the losses at a pointer or under it, in order, each loss once.
fn places<'a>(lost: &'a [Loss], pointer: &str) -> Vec<&'a str> {
    let below = format!("{pointer}/");
    let mut out: Vec<&str> = lost.iter().map(|l| l.place.as_str()).filter(|p| *p == pointer || p.starts_with(&below)).collect();
    out.sort_unstable();
    out
}

/// The losses of the node at `pointer` are exactly one at each of these attributes, each with a
/// reason: none on the node itself, under an attribute, or at an attribute it does not have.
fn named_once(lost: &[Loss], pointer: &str, attributes: &[&str]) {
    let mut expected: Vec<String> = attributes.iter().map(|a| format!("{pointer}/{a}")).collect();
    expected.sort_unstable();
    assert_eq!(places(lost, pointer), expected, "{lost:#?}");
    for place in &expected {
        assert!(!lost_at(lost, place)[0].reason.is_empty(), "{place}: no reason");
    }
}

/// The loss of the TYPE names the tag and says the method is not imported.
fn type_refused(lost: &[Loss], pointer: &str, tag: char) {
    let found = lost_at(lost, &format!("{pointer}/TYPE"));
    assert_eq!(found.len(), 1, "{lost:#?}");
    let reason = &found[0].reason;
    assert!(reason.contains(&format!("{tag:?}")), "the tag {tag:?} is not named: {reason}");
    assert!(reason.contains("not imported"), "the method is not said to be left out: {reason}");
}

fn nothing_unnamed(ns: &Value) {
    let got = count(Format::OscQuery, &ns.to_string());
    assert!(got.unnamed.is_empty(), "lost and named by no loss:\n{}", got.unnamed.join("\n"));
}

#[test]
fn a_write_only_method_of_a_refused_tag_beside_a_command_names_its_address_its_access_and_its_type() {
    let alone = namespace(vec![("gain", kept("/synth/gain"))]);
    let ns = namespace(vec![("dump", node("/synth/dump", 2, "b", json!({}))), ("gain", kept("/synth/gain"))]);
    let (d, lost) = imported(&ns);
    let pointer = format!("{BASE}/dump");
    named_once(&lost, &pointer, &["FULL_PATH", "ACCESS", "TYPE"]);
    type_refused(&lost, &pointer, 'b');
    let (neighbour, neighbour_lost) = imported(&alone);
    assert_eq!(d["commands"], neighbour["commands"], "the command beside it is read as before");
    assert_eq!(places(&lost, &format!("{BASE}/gain")), places(&neighbour_lost, &format!("{BASE}/gain")));
    nothing_unnamed(&ns);
}

#[test]
fn a_read_and_write_method_of_a_refused_tag_in_an_array_names_each_attribute_once_and_nothing_under_them() {
    let attributes = json!({
        "RANGE": [{"MIN": 0, "MAX": 3, "VALS": [0, 3]}, [{"MIN": 0.5, "MAX": 1}]],
        "EXTENDED_TYPE": ["not a name", ["data"]],
        "DESCRIPTION": "A dump", "UNIT": ["dB"], "X_EXTENSION": 5,
    });
    let beside = json!({"FULL_PATH": "/synth/both", "ACCESS": 3, "TYPE": "i"});
    let ns = namespace(vec![("dump", node("/synth/dump", 3, "i[b]", attributes)), ("both", beside)]);
    let (d, lost) = imported(&ns);
    let pointer = format!("{BASE}/dump");
    named_once(&lost, &pointer, &["FULL_PATH", "ACCESS", "TYPE", "RANGE", "EXTENDED_TYPE", "DESCRIPTION", "UNIT", "X_EXTENSION"]);
    type_refused(&lost, &pointer, 'b');
    assert_eq!(d["commands"], json!([{"osc": "/both", "args": [{"name": "arg1", "type": "int"}]}]));
    let read_kept = lost_at(&lost, &format!("{BASE}/both/ACCESS"));
    assert_eq!(read_kept.len(), 1, "{lost:#?}");
    let reason = &lost_at(&lost, &format!("{pointer}/ACCESS"))[0].reason;
    assert_ne!(reason, &read_kept[0].reason, "the reason of a method whose command is kept");
    assert!(!reason.contains("command that writes it"), "no command is kept: {reason}");
    nothing_unnamed(&ns);
}

#[test]
fn a_range_and_a_name_written_alone_beside_a_refused_tag_have_one_loss_each_at_their_attribute() {
    let attributes = json!({"RANGE": {"MIN": 0.5, "VALS": [0, 1]}, "EXTENDED_TYPE": "not a name"});
    let ns = namespace(vec![("dump", node("/synth/dump", 2, "hib", attributes)), ("gain", kept("/synth/gain"))]);
    let (_, lost) = imported(&ns);
    let pointer = format!("{BASE}/dump");
    named_once(&lost, &pointer, &["FULL_PATH", "ACCESS", "TYPE", "RANGE", "EXTENDED_TYPE"]);
    type_refused(&lost, &pointer, 'b');
    nothing_unnamed(&ns);
}

#[test]
fn each_tag_with_no_argument_type_names_the_attributes_of_a_method_deep_below_the_device() {
    for (ty, tag) in [("t", 't'), ("r", 'r'), ("m", 'm'), ("N", 'N'), ("II", 'I'), ("fI", 'I'), ("[I]", 'I')] {
        let deep = container(
            "/synth/a/b",
            vec![("odd", node("/synth/a/b/odd", 2, ty, json!({}))), ("go", kept("/synth/a/b/go"))],
        );
        let ns = namespace(vec![("a", container("/synth/a", vec![("b", deep)]))]);
        let (d, lost) = imported(&ns);
        assert_eq!(d["commands"].as_array().map(Vec::len), Some(1), "{ty}: {d}");
        let pointer = format!("{BASE}/a/CONTENTS/b/CONTENTS/odd");
        named_once(&lost, &pointer, &["FULL_PATH", "ACCESS", "TYPE"]);
        type_refused(&lost, &pointer, tag);
        nothing_unnamed(&ns);
    }
}

#[test]
fn a_method_of_a_refused_tag_alone_below_the_device_names_its_attributes() {
    for access in [2, 3] {
        let ns = namespace(vec![("dump", node("/synth/dump", access, "b", json!({})))]);
        let (d, lost) = imported(&ns);
        assert!(d.get("commands").is_none(), "{d}");
        let pointer = format!("{BASE}/dump");
        named_once(&lost, &pointer, &["FULL_PATH", "ACCESS", "TYPE"]);
        type_refused(&lost, &pointer, 'b');
        nothing_unnamed(&ns);
    }
}

#[test]
fn a_method_of_a_refused_tag_alone_in_a_container_names_its_attributes_beside_the_loss_of_the_container() {
    let attributes = json!({"RANGE": [{"MIN": 0, "MAX": 1}], "EXTENDED_TYPE": ["data"]});
    let blobs = container("/synth/blobs", vec![("dump", node("/synth/blobs/dump", 2, "b", attributes))]);
    let ns = namespace(vec![("blobs", blobs)]);
    let (_, lost) = imported(&ns);
    let holder = format!("{BASE}/blobs");
    assert_eq!(lost_at(&lost, &holder).len(), 1, "the loss of the container stays: {lost:#?}");
    let pointer = format!("{holder}/CONTENTS/dump");
    named_once(&lost, &pointer, &["FULL_PATH", "ACCESS", "TYPE", "RANGE", "EXTENDED_TYPE"]);
    type_refused(&lost, &pointer, 'b');
    nothing_unnamed(&ns);
}

#[test]
fn a_method_of_a_refused_tag_that_holds_a_command_keeps_its_address_and_covers_nothing_below_it() {
    let direct = vec![("gain", kept("/synth/pad/gain"))];
    let deeper = vec![("sub", container("/synth/pad/sub", vec![("gain", kept("/synth/pad/sub/gain"))]))];
    for (access, children, nodes) in [(2, direct, 4), (3, deeper, 5)] {
        let attributes = json!({"RANGE": [{"MIN": 0, "MAX": 1}], "EXTENDED_TYPE": ["data"]});
        let mut pad = node("/synth/pad", access, "b", attributes);
        pad["CONTENTS"] = container("/synth/pad", children)["CONTENTS"].clone();
        let ns = namespace(vec![("pad", pad)]);
        let (d, lost) = imported(&ns);
        assert_eq!(d["commands"].as_array().map(Vec::len), Some(1), "{d}");
        let pointer = format!("{BASE}/pad");
        let mut expected: Vec<String> = ["ACCESS", "EXTENDED_TYPE", "RANGE", "TYPE"].iter().map(|a| format!("{pointer}/{a}")).collect();
        expected.sort_unstable();
        // Every loss of the file: none on the node, on its address, on its CONTENTS or below them.
        assert_eq!(places(&lost, &pointer), expected, "{lost:#?}");
        for above in ["", "/CONTENTS", "/CONTENTS/synth", BASE] {
            assert!(lost_at(&lost, above).is_empty(), "{above:?}: {lost:#?}");
        }
        type_refused(&lost, &pointer, 'b');
        if access == 3 {
            let reason = &lost_at(&lost, &format!("{pointer}/ACCESS"))[0].reason;
            assert!(!reason.contains("command that writes it"), "no command is kept: {reason}");
        }
        let got = count(Format::OscQuery, &ns.to_string());
        assert!(got.unnamed.is_empty(), "{:?}", got.unnamed);
        let carried = |kind: &str| got.kinds.get(kind).copied().unwrap_or_default();
        assert_eq!(carried("/FULL_PATH"), Figures::of(nodes, 0, 0), "{}", got.markdown());
        assert_eq!(carried("/ACCESS"), Figures::of(nodes - 1, 1, 0), "{}", got.markdown());
        assert_eq!(carried("/TYPE"), Figures::of(1, 1, 0), "{}", got.markdown());
        assert_eq!(carried("/RANGE/N/MIN"), Figures::of(1, 1, 0), "{}", got.markdown());
        assert_eq!(carried("/RANGE/N/MAX"), Figures::of(1, 1, 0), "{}", got.markdown());
    }
}

#[test]
fn a_method_of_a_refused_tag_whose_contents_lead_to_no_command_names_its_address_too() {
    let mut pad = node("/synth/pad", 2, "b", json!({}));
    pad["CONTENTS"] = json!({"void": container("/synth/pad/void", vec![])});
    let ns = namespace(vec![("pad", pad), ("gain", kept("/synth/gain"))]);
    let (_, lost) = imported(&ns);
    let pointer = format!("{BASE}/pad");
    for attribute in ["FULL_PATH", "ACCESS", "TYPE"] {
        assert_eq!(places(&lost, &format!("{pointer}/{attribute}")).len(), 1, "{attribute}: {lost:#?}");
    }
    assert_eq!(lost_at(&lost, &format!("{pointer}/CONTENTS/void")).len(), 1, "{lost:#?}");
    type_refused(&lost, &pointer, 'b');
    nothing_unnamed(&ns);
}
