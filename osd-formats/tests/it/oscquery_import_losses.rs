//! The OSCQuery import names exactly what it loses (docs/oscquery.md, "What the import reads"):
//! each attribute of a node it does not write (OSCQueryProposal, "Attributes") is named at its
//! pointer or held by a loss of its node, and an attribute it writes is named by no loss.

use crate::common::fields::{held, page, under};
use crate::common::midnam::lost_at;
use crate::common::oscquery::*;
use crate::common::resolved;
use crate::common::round_trip::count;
use osd_formats::{export, import, Format, Loss};
use serde_json::{json, Value};

const BASE: &str = "/CONTENTS/synth/CONTENTS";

/// A node at this path with these attributes.
fn node(path: &str, attributes: Value) -> Value {
    let mut n = json!({"FULL_PATH": path});
    for (k, v) in attributes.as_object().expect("an object of attributes") {
        n[k.as_str()] = v.clone();
    }
    n
}

/// A node holding these nodes below it.
fn holding(path: &str, attributes: Value, children: Vec<(&str, Value)>) -> Value {
    let mut n = node(path, attributes);
    n["CONTENTS"] = container(path, children)["CONTENTS"].clone();
    n
}

/// A method that gives a command and loses nothing.
fn go(path: &str) -> Value {
    method(path, "i", &[Some((0, 127))])
}

/// The places of the losses at a pointer or under it, sorted, each loss once; each has a reason.
fn places(lost: &[Loss], pointer: &str) -> Vec<String> {
    let mut out: Vec<String> = lost
        .iter()
        .filter(|l| under(&l.place, pointer))
        .inspect(|l| assert!(!l.reason.is_empty(), "{}: no reason", l.place))
        .map(|l| l.place.clone())
        .collect();
    out.sort_unstable();
    out
}

/// The pointers of these attributes of the node at `pointer`, sorted; `""` is the node itself.
fn at(pointer: &str, attributes: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = attributes
        .iter()
        .map(|a| if a.is_empty() { pointer.to_string() } else { format!("{pointer}/{a}") })
        .collect();
    out.sort_unstable();
    out
}

/// The losses on the node's own attributes: those at or under its pointer, the nodes below it left out.
fn own(lost: &[Loss], pointer: &str) -> Vec<String> {
    let below = format!("{pointer}/CONTENTS/");
    places(lost, pointer).into_iter().filter(|p| !p.starts_with(&below)).collect()
}

fn command_count(d: &Value) -> usize {
    d["commands"].as_array().map_or(0, Vec::len)
}

fn nothing_unnamed(ns: &Value) {
    let got = count(Format::OscQuery, &ns.to_string());
    assert!(got.unnamed.is_empty(), "lost and named by no loss:\n{}", got.unnamed.join("\n"));
}

// ---- a method whose path makes no command -----------------------------------------------------

/// Writable methods whose every tag has an argument type, with all they can say of their arguments.
fn readable_types() -> Vec<Value> {
    vec![
        json!({}),
        json!({"TYPE": ""}),
        json!({"TYPE": "", "RANGE": {"MIN": 0, "MAX": 1}, "EXTENDED_TYPE": "x"}),
        json!({"EXTENDED_TYPE": ["x"]}),
        json!({"TYPE": "i", "RANGE": [{"MIN": 0, "MAX": 3}], "EXTENDED_TYPE": ["level"]}),
        json!({"TYPE": "[hd]", "RANGE": [[{"MIN": 0.5, "MAX": 1, "VALS": [1]}, {}]], "EXTENDED_TYPE": [["no name", 4]]}),
        json!({"TYPE": "ii", "RANGE": [null, null]}),
        json!({"TYPE": "ii", "RANGE": {"MIN": 0}, "EXTENDED_TYPE": "same"}),
        json!({"TYPE": "i", "RANGE": {}}),
        json!({"TYPE": "I"}),
        json!({"TYPE": "I", "RANGE": [{"MIN": 0, "MAX": 1}], "EXTENDED_TYPE": ["hit"]}),
    ]
}

#[test]
fn a_method_whose_braces_are_no_capture_loses_its_node_and_the_attributes_with_no_field_alone() {
    for (bad, access) in [("{a,b}", 2), ("{1x}", 3), ("{a}{b}", 2), ("{open", 3)] {
        for attributes in readable_types() {
            let mut n = node(&format!("/synth/{bad}"), attributes);
            n["ACCESS"] = json!(access);
            n["DESCRIPTION"] = json!("A knob");
            n["UNIT"] = json!(["dB"]);
            n["X_EXTENSION"] = json!(5);
            let ns = namespace(vec![(bad, n.clone()), ("gain", go("/synth/gain"))]);
            let (d, lost) = imported(&ns);
            assert_eq!(command_count(&d), 1, "{n}: {d}");
            let pointer = format!("{BASE}/{bad}");
            assert_eq!(places(&lost, &pointer), at(&pointer, &["", "DESCRIPTION", "UNIT", "X_EXTENSION"]), "{n}: {lost:#?}");
            let reason = &lost_at(&lost, &pointer)[0].reason;
            assert!(reason.contains("not imported"), "{n}: {reason}");
        }
    }
}

#[test]
fn a_method_whose_braces_are_no_capture_and_whose_contents_are_empty_has_the_one_loss_of_its_node() {
    for access in [2, 3] {
        let n = holding("/synth/{a,b}", json!({"ACCESS": access, "TYPE": "i"}), vec![]);
        let (_, lost) = imported(&namespace(vec![("{a,b}", n)]));
        let pointer = format!("{BASE}/{{a,b}}");
        assert_eq!(places(&lost, &pointer), at(&pointer, &[""]), "ACCESS {access}: {lost:#?}");
    }
}

#[test]
fn a_node_that_gives_no_command_never_says_only_its_command_is_carried() {
    for attributes in [json!({"TYPE": "i"}), json!({"TYPE": "I"}), json!({}), json!({"TYPE": "b"})] {
        let mut n = node("/synth/{a,b}", attributes);
        n["ACCESS"] = json!(3);
        let ns = namespace(vec![("{a,b}", n.clone()), ("gain", go("/synth/gain"))]);
        let (_, lost) = imported(&ns);
        assert!(!lost.iter().any(|l| l.reason.contains("only the command")), "{n}: {lost:#?}");
    }
}

#[test]
fn a_read_and_write_method_that_gives_a_command_keeps_the_loss_of_its_read_side() {
    for attributes in [json!({"TYPE": "i"}), json!({"TYPE": "I"}), json!({})] {
        let mut n = node("/synth/{k}", attributes);
        n["ACCESS"] = json!(3);
        let (d, lost) = imported(&namespace(vec![("{k}", n.clone())]));
        assert_eq!(command_count(&d), 1, "{n}: {d}");
        let found = lost_at(&lost, &format!("{BASE}/{{k}}/ACCESS"));
        assert_eq!(found.len(), 1, "{n}: {lost:#?}");
        assert!(found[0].reason.contains("only the command"), "{}", found[0].reason);
    }
}

// ---- a node that is neither a container nor a method ------------------------------------------

#[test]
fn a_node_with_neither_access_nor_contents_names_its_access_its_address_and_what_it_says_of_arguments() {
    let cases: Vec<(Value, Vec<&str>)> = vec![
        (json!({}), vec!["ACCESS", "FULL_PATH"]),
        (json!({"TYPE": "i"}), vec!["ACCESS", "FULL_PATH", "TYPE"]),
        (json!({"TYPE": ""}), vec!["ACCESS", "FULL_PATH", "TYPE"]),
        (json!({"EXTENDED_TYPE": ["x", "y"]}), vec!["ACCESS", "FULL_PATH", "EXTENDED_TYPE"]),
        (
            json!({"TYPE": "ib", "RANGE": [{"MIN": 0, "MAX": 1}, null], "EXTENDED_TYPE": "x", "DESCRIPTION": "d"}),
            vec!["ACCESS", "FULL_PATH", "TYPE", "RANGE", "EXTENDED_TYPE", "DESCRIPTION"],
        ),
    ];
    for (attributes, expected) in cases {
        let idle = node("/synth/a/idle", attributes);
        let a = container("/synth/a", vec![("idle", idle.clone()), ("go", go("/synth/a/go"))]);
        let ns = namespace(vec![("a", a)]);
        let (_, lost) = imported(&ns);
        let pointer = format!("{BASE}/a/CONTENTS/idle");
        assert_eq!(places(&lost, &pointer), at(&pointer, &expected), "{idle}: {lost:#?}");
        nothing_unnamed(&ns);
    }
}

// ---- the containers the export writes ---------------------------------------------------------

/// What a container may say of arguments, without ACCESS: each is lost at its pointer.
fn said_of_arguments() -> Value {
    json!({"TYPE": "ii", "RANGE": [{"MIN": 0, "MAX": 1}, null], "EXTENDED_TYPE": ["a", "b"]})
}

fn with(mut n: Value, attributes: &Value) -> Value {
    for (k, v) in attributes.as_object().unwrap() {
        n[k.as_str()] = v.clone();
    }
    n
}

fn without_access(mut n: Value) -> Value {
    n.as_object_mut().unwrap().remove("ACCESS");
    n
}

/// A namespace whose root, device node and a lower container, which leads to a command, are
/// changed by the functions given.
fn containers(root: impl Fn(Value) -> Value, device: impl Fn(Value) -> Value, lower: impl Fn(Value) -> Value) -> Value {
    let a = lower(container("/synth/a", vec![("go", go("/synth/a/go"))]));
    root(container("/", vec![("synth", device(container("/synth", vec![("a", a)])))]))
}

fn same(n: Value) -> Value {
    n
}

/// The pointers of the root, of the device node and of the lower container of `containers`.
fn written_containers() -> [String; 3] {
    [String::new(), "/CONTENTS/synth".to_string(), format!("{BASE}/a")]
}

/// The losses of the file are exactly these.
fn all_lost(ns: &Value, expected: Vec<String>) {
    let (d, lost) = imported(ns);
    assert_eq!(command_count(&d), 1, "{d}");
    assert_eq!(places(&lost, ""), expected, "{ns}\n{lost:#?}");
}

#[test]
fn a_container_the_export_writes_loses_the_argument_names_it_says_with_or_without_access() {
    for names in [json!("x"), json!(["a", "b"]), json!(7)] {
        for drop in [false, true] {
            let change = |n: Value| {
                let n = with(n, &json!({"EXTENDED_TYPE": names}));
                if drop { without_access(n) } else { n }
            };
            for (n, pointer) in written_containers().iter().enumerate() {
                let pick = |m: usize| move |v: Value| if m == n { change(v) } else { v };
                all_lost(&containers(pick(0), pick(1), pick(2)), at(pointer, &["EXTENDED_TYPE"]));
            }
        }
    }
}

#[test]
fn a_container_without_access_loses_its_type_its_range_and_its_argument_names_each_at_its_pointer() {
    let change = |v: Value| without_access(with(v, &said_of_arguments()));
    for (n, pointer) in written_containers().iter().enumerate() {
        let pick = |m: usize| move |v: Value| if m == n { change(v) } else { v };
        let ns = containers(pick(0), pick(1), pick(2));
        all_lost(&ns, at(pointer, &["TYPE", "RANGE", "EXTENDED_TYPE"]));
        nothing_unnamed(&ns);
    }
}

#[test]
fn a_root_of_another_access_than_0_loses_it_and_what_it_says_of_arguments() {
    for access in [1, 2, 3] {
        let ns = containers(|v| with(with(v, &said_of_arguments()), &json!({"ACCESS": access})), same, same);
        all_lost(&ns, at("", &["ACCESS", "TYPE", "RANGE", "EXTENDED_TYPE"]));
        let bare = containers(|v| with(v, &json!({"ACCESS": access})), same, same);
        all_lost(&bare, at("", &["ACCESS"]));
    }
}

#[test]
fn the_root_and_the_device_node_of_a_namespace_without_a_command_lose_what_they_say_of_arguments_too() {
    let device = without_access(with(container("/synth", vec![]), &said_of_arguments()));
    let ns = without_access(with(container("/", vec![("synth", device)]), &said_of_arguments()));
    let (_, lost) = imported(&ns);
    let mut expected = at("", &["TYPE", "RANGE", "EXTENDED_TYPE"]);
    expected.extend(at("/CONTENTS/synth", &["TYPE", "RANGE", "EXTENDED_TYPE"]));
    expected.sort_unstable();
    assert_eq!(places(&lost, ""), expected, "{lost:#?}");
}

#[test]
fn the_address_the_access_0_and_the_contents_of_a_written_container_are_no_loss() {
    all_lost(&containers(same, same, same), vec![]);
    all_lost(&containers(without_access, without_access, without_access), vec![]);
}

#[test]
fn a_container_below_the_device_that_leads_to_no_command_stays_held_by_the_loss_of_its_pointer() {
    let void = without_access(with(container("/synth/void", vec![]), &said_of_arguments()));
    let ns = namespace(vec![("void", void), ("go", go("/synth/go"))]);
    let (_, lost) = imported(&ns);
    assert_eq!(lost_at(&lost, &format!("{BASE}/void")).len(), 1, "{lost:#?}");
    nothing_unnamed(&ns);
}

// ---- a read-only method -----------------------------------------------------------------------

#[test]
fn a_read_only_method_that_leads_to_a_command_names_what_it_says_of_itself_and_not_its_node_address_or_contents() {
    let direct = || vec![("go", go("/synth/meter/go"))];
    let deeper = || vec![("sub", container("/synth/meter/sub", vec![("go", go("/synth/meter/sub/go"))]))];
    let cases: Vec<(Value, Vec<&str>)> = vec![
        (json!({}), vec!["ACCESS"]),
        (json!({"TYPE": "f"}), vec!["ACCESS", "TYPE"]),
        (json!({"EXTENDED_TYPE": "x"}), vec!["ACCESS", "EXTENDED_TYPE"]),
        (
            json!({"TYPE": "fb", "RANGE": [{"MIN": 0, "MAX": 1}, null], "EXTENDED_TYPE": ["a", "b"], "UNIT": ["dB"]}),
            vec!["ACCESS", "TYPE", "RANGE", "EXTENDED_TYPE", "UNIT"],
        ),
    ];
    for children in [direct(), deeper()] {
        for (attributes, expected) in &cases {
            let meter = holding("/synth/meter", with(json!({"ACCESS": 1}), attributes), children.clone());
            let ns = namespace(vec![("meter", meter.clone())]);
            let (d, lost) = imported(&ns);
            assert_eq!(command_count(&d), 1, "{meter}: {d}");
            let pointer = format!("{BASE}/meter");
            // Every loss of the file: none on the node, on its address, on its CONTENTS or below.
            assert_eq!(places(&lost, ""), at(&pointer, expected), "{meter}: {lost:#?}");
            nothing_unnamed(&ns);
        }
    }
}

#[test]
fn a_read_only_method_with_no_command_below_it_has_the_one_loss_of_its_node() {
    let attributes = json!({"ACCESS": 1, "TYPE": "f", "RANGE": [{"MIN": 0, "MAX": 1}], "EXTENDED_TYPE": ["a"]});
    let alone = node("/synth/meter", attributes.clone());
    let empty = holding("/synth/meter", attributes.clone(), vec![]);
    let void = holding("/synth/meter", attributes, vec![("void", container("/synth/meter/void", vec![]))]);
    for meter in [alone, empty, void] {
        let (_, lost) = imported(&namespace(vec![("meter", meter.clone()), ("go", go("/synth/go"))]));
        let pointer = format!("{BASE}/meter");
        assert_eq!(own(&lost, &pointer), at(&pointer, &[""]), "{meter}: {lost:#?}");
    }
}

// ---- the contents of a writable method --------------------------------------------------------

#[test]
fn the_contents_of_a_writable_method_that_lead_to_no_command_are_lost_at_their_pointer() {
    let cases: Vec<(Value, Vec<&str>)> = vec![
        (json!({"ACCESS": 2, "TYPE": "i"}), vec!["CONTENTS"]),
        (json!({"ACCESS": 2}), vec!["CONTENTS"]),
        (json!({"ACCESS": 3, "TYPE": "i"}), vec!["ACCESS", "CONTENTS"]),
        (json!({"ACCESS": 2, "TYPE": "I"}), vec!["TYPE", "CONTENTS"]),
        (json!({"ACCESS": 2, "TYPE": "b"}), vec!["FULL_PATH", "ACCESS", "TYPE", "CONTENTS"]),
        (json!({"ACCESS": 3, "TYPE": "iN"}), vec!["FULL_PATH", "ACCESS", "TYPE", "CONTENTS"]),
    ];
    for (attributes, expected) in cases {
        let pad = holding("/synth/pad", attributes, vec![]);
        let ns = namespace(vec![("pad", pad.clone()), ("go", go("/synth/go"))]);
        let (_, lost) = imported(&ns);
        let pointer = format!("{BASE}/pad");
        assert_eq!(places(&lost, &pointer), at(&pointer, &expected), "{pad}: {lost:#?}");
        nothing_unnamed(&ns);
    }
}

#[test]
fn the_nodes_below_a_writable_method_with_no_command_under_it_keep_their_own_losses() {
    for ty in ["i", "b"] {
        let inner = holding("/synth/pad/meter", json!({"ACCESS": 1, "TYPE": "f"}), vec![]);
        let children = vec![
            ("meter", inner),
            ("void", container("/synth/pad/void", vec![])),
            ("idle", node("/synth/pad/idle", json!({"TYPE": "i"}))),
            ("dump", node("/synth/pad/dump", json!({"ACCESS": 2, "TYPE": "b"}))),
        ];
        let pad = holding("/synth/pad", json!({"ACCESS": 2, "TYPE": ty}), children);
        let ns = namespace(vec![("pad", pad)]);
        let (_, lost) = imported(&ns);
        let pointer = format!("{BASE}/pad");
        assert_eq!(lost_at(&lost, &format!("{pointer}/CONTENTS")).len(), 1, "{ty}: {lost:#?}");
        let below = format!("{pointer}/CONTENTS");
        let mut expected = at(&format!("{below}/meter"), &[""]);
        expected.extend(at(&format!("{below}/void"), &[""]));
        expected.extend(at(&format!("{below}/idle"), &["ACCESS", "FULL_PATH", "TYPE"]));
        expected.extend(at(&format!("{below}/dump"), &["FULL_PATH", "ACCESS", "TYPE"]));
        expected.sort_unstable();
        assert_eq!(places(&lost, &format!("{pointer}/CONTENTS"))[1..], expected[..], "{ty}: {lost:#?}");
    }
}

#[test]
fn a_command_below_a_writable_method_is_read_and_its_refusal_is_a_loss_of_the_export() {
    for (access, expected) in [(2, vec![]), (3, vec!["ACCESS"])] {
        let sub = container("/synth/pad/sub", vec![("go", go("/synth/pad/sub/go"))]);
        let pad = holding("/synth/pad", json!({"ACCESS": access, "TYPE": "i"}), vec![("sub", sub)]);
        let ns = namespace(vec![("pad", pad)]);
        let read = import(&ns.to_string(), Format::OscQuery, &source()).expect("imports");
        let pointer = format!("{BASE}/pad");
        assert_eq!(places(&read.lost, ""), at(&pointer, &expected), "{:#?}", read.lost);
        assert_eq!(read.value.commands.as_ref().map(Vec::len), Some(2));
        let out = export(&resolved(read.value), Format::OscQuery).expect("exports");
        assert_eq!(lost_at(&out.lost, "/commands/1").len(), 1, "{:#?}", out.lost);
    }
}

// ---- a RANGE that says nothing ----------------------------------------------------------------

/// The losses at and under the RANGE of a writable method of this type.
fn range_losses(ty: &str, range: Value) -> Vec<String> {
    let ns = namespace(vec![("x", node("/synth/x", json!({"ACCESS": 2, "TYPE": ty, "RANGE": range})))]);
    let (d, lost) = imported(&ns);
    assert_eq!(command_count(&d), 1, "{d}");
    // The count of the round trip does not know that an impulse has no argument to bound.
    if ty != "I" {
        nothing_unnamed(&ns);
    }
    places(&lost, &format!("{BASE}/x/RANGE"))
}

#[test]
fn an_empty_range_entry_the_export_writes_back_as_null_is_no_loss() {
    let b = json!({"MIN": 0, "MAX": 1});
    for (ty, range) in [("ii", json!([b, {}])), ("iii", json!([{}, b, null])), ("if", json!([{}, b]))] {
        assert_eq!(range_losses(ty, range.clone()), Vec::<String>::new(), "{ty} {range}");
    }
}

#[test]
fn an_empty_range_entry_the_export_does_not_write_back_is_lost_at_its_pointer() {
    let x = format!("{BASE}/x");
    let cases: Vec<(&str, Value, Vec<&str>)> = vec![
        ("i", json!([{}]), vec!["RANGE/0"]),
        ("ii", json!([{}, {}]), vec!["RANGE/0", "RANGE/1"]),
        ("ii", json!([null, {}]), vec!["RANGE/0", "RANGE/1"]),
        // The export writes the entries one after the other: RANGE/1/0 is not its place.
        ("i[i]", json!([{"MIN": 0, "MAX": 1}, [{}]]), vec!["RANGE/1/0"]),
    ];
    for (ty, range, expected) in cases {
        assert_eq!(range_losses(ty, range.clone()), at(&x, &expected), "{ty} {range}");
    }
    // Bounds that are not whole give no RANGE: the empty entry beside them has no place either.
    let lost = range_losses("ii", json!([{"MIN": 0.5, "MAX": 1}, {}]));
    assert!(lost.contains(&format!("{x}/RANGE/1")), "{lost:?}");
}

#[test]
fn an_empty_range_written_alone_on_a_typed_method_is_lost_at_its_attribute() {
    for ty in ["i", "ifs"] {
        assert_eq!(range_losses(ty, json!({})), at(&format!("{BASE}/x"), &["RANGE"]), "{ty}");
    }
}

#[test]
fn a_range_of_an_impulse_method_that_says_nothing_is_no_loss() {
    for range in [json!({}), json!([null]), json!([{}])] {
        assert_eq!(range_losses("I", range.clone()), Vec::<String>::new(), "{range}");
    }
}

// ---- every attribute, written or named --------------------------------------------------------

/// A namespace with a node of each kind, whose written values the export gives back as they are.
fn every_kind_of_node() -> Value {
    let said = said_of_arguments();
    let filter = without_access(with(container("/synth/filter", vec![("cutoff", go("/synth/filter/cutoff"))]), &said));
    let meter = holding(
        "/synth/meter",
        json!({"ACCESS": 1, "TYPE": "f", "RANGE": [{"MIN": 0, "MAX": 1}], "EXTENDED_TYPE": ["m"]}),
        vec![("go", go("/synth/meter/go"))],
    );
    let pad = holding("/synth/pad", json!({"ACCESS": 2, "TYPE": "b"}), vec![("go", go("/synth/pad/go"))]);
    let knob = holding("/synth/knob", json!({"ACCESS": 2, "TYPE": "i", "DESCRIPTION": "A knob"}), vec![]);
    let device = without_access(with(
        container(
            "/synth",
            vec![
                ("filter", filter),
                ("meter", meter),
                ("pad", pad),
                ("knob", knob),
                ("idle", node("/synth/idle", said.clone())),
                ("status", node("/synth/status", json!({"ACCESS": 1, "TYPE": "s"}))),
                ("{a,b}", node("/synth/{a,b}", json!({"ACCESS": 3, "TYPE": "i", "UNIT": ["dB"]}))),
            ],
        ),
        &said,
    ));
    with(with(container("/", vec![("synth", device)]), &said), &json!({"ACCESS": 2}))
}

/// Each attribute of each node: its pointer, whether the export writes it as the file has it.
fn attributes(source: &Value, back: &Value, pointer: &str, path: &str, out: &mut Vec<(String, bool)>) {
    let written = node_at(back, path);
    for (k, v) in source.as_object().unwrap() {
        let same = written.and_then(|n| n.get(k)).is_some_and(|w| k == "CONTENTS" || w == v);
        out.push((format!("{pointer}/{k}"), same));
    }
    for (k, c) in source.get("CONTENTS").and_then(Value::as_object).into_iter().flatten() {
        let segment = k.replace('~', "~0").replace('/', "~1");
        attributes(c, back, &format!("{pointer}/CONTENTS/{segment}"), &format!("{}/{k}", path.trim_end_matches('/')), out);
    }
}

fn written_or_named() -> (Vec<(String, bool)>, Vec<Loss>) {
    let ns = every_kind_of_node();
    let read = import(&ns.to_string(), Format::OscQuery, &source()).expect("imports");
    let out = export(&resolved(read.value), Format::OscQuery).expect("exports");
    let mut found = Vec::new();
    attributes(&ns, &serde_json::from_str(&out.value).unwrap(), "", "/", &mut found);
    (found, read.lost)
}

#[test]
fn each_attribute_of_a_node_the_export_does_not_write_back_is_named_by_a_loss_of_the_import() {
    let (found, lost) = written_or_named();
    // A node that holds nodes is named by its attributes, or whole.
    let silent: Vec<&String> = found.iter().filter(|(p, written)| !written && !held(&lost, p)).map(|(p, _)| p).collect();
    assert!(silent.is_empty(), "neither written nor named: {silent:#?}\n{lost:#?}");
}

#[test]
fn no_attribute_the_export_writes_back_is_named_by_a_loss_of_the_import() {
    let (found, lost) = written_or_named();
    let named: Vec<&String> = found.iter().filter(|(p, written)| *written && held(&lost, p)).map(|(p, _)| p).collect();
    assert!(named.is_empty(), "written and named lost: {named:#?}\n{lost:#?}");
}

// ---- the page ---------------------------------------------------------------------------------

#[test]
fn the_page_says_what_the_import_loses_of_a_container_and_of_an_empty_range() {
    let text = page("oscquery");
    let section = text.split_once("\n## What the import reads\n").expect("the section").1;
    let section = section.split("\n## Attributes of a node").next().unwrap();
    let sentences: Vec<&str> = section.split(['\n']).flat_map(|line| line.split(". ")).collect();
    for words in [["container", "`EXTENDED_TYPE`"], ["`{}`", "`RANGE`"]] {
        assert!(sentences.iter().any(|s| words.iter().all(|w| s.contains(w))), "no sentence says both {words:?}");
    }
}
