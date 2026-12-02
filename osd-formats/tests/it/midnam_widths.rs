//! The width of a control through MIDNAM. A `Control` of the DTD states no width for an NRPN or
//! an RPN: the import takes the 14 bits of MIDI 1.0 data entry (CC 6 then CC 38) and names that
//! deduction. A cc of two numbers that is no 14-bit pair of the DTD is written on 7 bits, its
//! numbers on one scale (spec/0.7.md, the scale of a control; osd-formats/docs/midnam.md).

use crate::common::midnam::*;
use crate::common::xml::{document_text, Node};
use crate::common::{resolved, source};
use osd_formats::{export, import, Format, Loss};
use serde_json::{json, Value};

const KINDS: [&str; 2] = ["NRPN", "RPN"];

fn entries(d: &Value) -> Vec<Value> {
    d["cc_params"]["entries"]
        .as_array()
        .expect("controls")
        .clone()
}

/// A document with these controls in its control list.
fn document_of(controls: Vec<Node>) -> String {
    let mut doc = rich_document();
    let list = doc.at_mut(&[1, 5]);
    assert_eq!(list.name, "ControlNameList");
    list.children = controls;
    document_text(&doc)
}

fn control(kind: &str, number: &str, name: &str, values: Option<&[(&str, &str)]>) -> Node {
    let c = Node::new(
        "Control",
        &[("Type", kind), ("Number", number), ("Name", name)],
    );
    match values {
        Some(v) => c.with(Node::new("Values", v)),
        None => c,
    }
}

/// The losses at the line of the `Control` named `name`, which name its width.
fn width_losses<'a>(text: &str, lost: &'a [Loss], name: &str) -> Vec<&'a Loss> {
    let name = format!("Name=\"{name}\"");
    let line = text
        .lines()
        .position(|l| l.trim_start().starts_with("<Control ") && l.contains(&name))
        .unwrap_or_else(|| panic!("no Control {name} in\n{text}"))
        + 1;
    lost.iter()
        .filter(|l| {
            l.place == format!("line {line}") || l.place.starts_with(&format!("line {line},"))
        })
        .filter(|l| l.reason.contains("width"))
        .collect()
}

fn assert_width_deduced(text: &str, lost: &[Loss], name: &str) {
    let found = width_losses(text, lost, name);
    assert_eq!(found.len(), 1, "{name}: {lost:?}\n{text}");
    let reason = &found[0].reason;
    assert!(reason.starts_with("Control"), "led by Control: {reason}");
    for said in ["14 bits", "MIDNAM"] {
        assert!(reason.contains(said), "{name}: not said {said:?}: {reason}");
    }
}

#[test]
fn an_nrpn_or_rpn_whose_max_fits_7_bits_is_read_on_14_bits_with_its_range_default_and_values() {
    for kind in KINDS {
        for (min, max) in [("0", "127"), ("3", "99"), ("0", "1"), ("1", "127")] {
            let list = Node::new("ValueNameList", &[])
                .with(Node::new("Value", &[("Number", max), ("Name", "Top")]));
            let c = control(kind, "300", "Fine", None).with(
                Node::new("Values", &[("Min", min), ("Max", max), ("Default", max)]).with(list),
            );
            let (d, _) = imported(&document_of(vec![c]));
            let e = &entries(&d)[0];
            let (min, max): (i64, i64) = (min.parse().unwrap(), max.parse().unwrap());
            assert_eq!(e["ways"][0]["value_bits"], 14, "{kind}: {e}");
            assert_eq!(e["ways"][0]["range"], json!([min, max]), "{kind}: {e}");
            assert_eq!(e["default"], max, "{kind}: {e}");
            assert_eq!(
                e["values"],
                json!([{"value": max, "title": "Top"}]),
                "{kind}: {e}"
            );
        }
    }
}

#[test]
fn the_import_names_at_the_control_the_width_it_takes_for_an_nrpn_or_rpn_whose_max_fits_7_bits() {
    for kind in KINDS {
        for (min, max) in [("0", "127"), ("3", "99"), ("0", "0")] {
            let text = control_document(kind, "300", min, max, "Fine", None);
            let (_, lost) = imported(&text);
            assert_width_deduced(&text, &lost, "Fine");
        }
    }
}

#[test]
fn the_import_names_the_width_taken_for_an_nrpn_or_rpn_that_states_no_whole_max() {
    for kind in KINDS {
        let text = document_of(vec![
            control(kind, "1", "Bare", None),
            control(kind, "2", "Half", Some(&[("Min", "0"), ("Max", "12.5")])),
        ]);
        let (d, lost) = imported(&text);
        for e in entries(&d) {
            assert_eq!(e["ways"][0]["value_bits"], 14, "{kind}: {e}");
            assert!(e["ways"][0].get("range").is_none(), "{kind}: {e}");
        }
        assert_width_deduced(&text, &lost, "Bare");
        assert_width_deduced(&text, &lost, "Half");
    }
}

#[test]
fn each_control_whose_width_is_taken_is_named_at_its_own_line_and_the_others_are_not() {
    let narrow = [("Min", "0"), ("Max", "10")];
    let wide = [("Min", "0"), ("Max", "128")];
    let text = document_of(vec![
        control("NRPN", "1", "First", Some(&narrow)),
        control("NRPN", "2", "Wide", Some(&wide)),
        control("7bit", "70", "Seven", Some(&narrow)),
        control("14bit", "5", "Pair", Some(&narrow)),
        control("RPN", "3", "Last", Some(&narrow)),
    ]);
    let (_, lost) = imported(&text);
    assert_width_deduced(&text, &lost, "First");
    assert_width_deduced(&text, &lost, "Last");
    for name in ["Wide", "Seven", "Pair"] {
        assert!(
            width_losses(&text, &lost, name).is_empty(),
            "{name}: {lost:?}"
        );
    }
    assert_eq!(
        lost.iter().filter(|l| l.reason.contains("width")).count(),
        2,
        "{lost:?}"
    );
}

#[test]
fn a_max_above_127_names_no_width() {
    for kind in KINDS {
        for max in ["128", "16382", "16383"] {
            let text = control_document(kind, "300", "0", max, "Fine", None);
            let (d, lost) = imported(&text);
            assert_eq!(entries(&d)[0]["ways"][0]["value_bits"], 14, "{kind} {max}");
            assert!(
                width_losses(&text, &lost, "Fine").is_empty(),
                "{kind} {max}: {lost:?}"
            );
        }
    }
}

#[test]
fn a_control_of_each_width_midnam_carries_comes_back_with_its_width_and_its_bytes() {
    let ways = [
        json!({"ctrlType": "cc", "ctrlIndex": [74]}),
        json!({"ctrlType": "cc", "ctrlIndex": [74], "range": [10, 100]}),
        json!({"ctrlType": "cc", "ctrlIndex": [5, 37], "value_bits": 14}),
        json!({"ctrlType": "cc", "ctrlIndex": [5, 37], "value_bits": 14, "range": [0, 100]}),
        json!({"ctrlType": "nrpn", "ctrlIndex": [2, 44], "value_bits": 14}),
        json!({"ctrlType": "nrpn", "ctrlIndex": [2, 44], "value_bits": 14, "range": [10, 900]}),
        json!({"ctrlType": "nrpn", "ctrlIndex": [2, 44], "value_bits": 14, "range": [0, 100]}),
        json!({"ctrlType": "rpn", "ctrlIndex": [1, 2], "value_bits": 14}),
        json!({"ctrlType": "rpn", "ctrlIndex": [1, 2], "value_bits": 14, "range": [0, 127]}),
    ];
    for way in ways {
        let d = device_with(
            json!({"cc_params": {"entries": [{"osc": "/a", "default": 50, "ways": [way]}]}}),
        );
        let first = export(&d, Format::Midnam).expect("exports").value;
        let back =
            import(&first, Format::Midnam, &source()).unwrap_or_else(|f| panic!("{f}\n{first}"));
        let json = crate::common::electra::json_of(&back.value);
        let e = &entries(&json)[0];
        for field in ["ctrlType", "ctrlIndex", "value_bits", "range"] {
            assert_eq!(e["ways"][0].get(field), way.get(field), "{way}: {field}");
        }
        assert_eq!(e["default"], 50, "{way}");
        let second = export(&resolved(back.value), Format::Midnam)
            .expect("exports again")
            .value;
        let written = |text: &str| {
            parsed(text)
                .all("Control")
                .iter()
                .map(|n: &&Node| n.to_xml())
                .collect::<Vec<_>>()
        };
        assert_eq!(written(&second), written(&first), "{way}");
    }
}

// ---- a cc of two numbers that is no pair of the DTD ----

fn unpaired(msb: u8, lsb: u8) -> Value {
    json!({"ctrlType": "cc", "ctrlIndex": [msb, lsb], "value_bits": 14})
}

fn one_control(entry: Value) -> (Node, Vec<Loss>) {
    let (text, lost) = exported(&device_with(json!({"cc_params": {"entries": [entry]}})));
    (parsed(&text).all("Control")[0].clone(), lost)
}

/// The `Min`, `Max` and `Default` written for a control.
fn written_bounds(c: &Node) -> (String, String, Option<String>) {
    let v = c.kid("Values").expect("a control has its Values");
    (
        v.attr("Min").unwrap().to_string(),
        v.attr("Max").unwrap().to_string(),
        v.attr("Default").map(str::to_string),
    )
}

fn want(min: &str, max: &str, default: &str) -> (String, String, Option<String>) {
    (min.into(), max.into(), Some(default.into()))
}

/// The (number, name) pairs of the value names of a document, in the order written.
fn written_values(entry: Value) -> (Vec<(String, String)>, Vec<Loss>) {
    let (text, lost) = exported(&device_with(json!({"cc_params": {"entries": [entry]}})));
    let pairs = parsed(&text)
        .all("Value")
        .iter()
        .map(|v| {
            (
                v.attr("Number").unwrap().to_string(),
                v.attr("Name").unwrap().to_string(),
            )
        })
        .collect();
    (pairs, lost)
}

fn owned(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

#[test]
fn an_unpaired_cc_of_two_numbers_is_written_as_a_7_bit_control_on_its_msb() {
    for (msb, lsb) in [(74, 10), (100, 5), (3, 36)] {
        let (c, _) =
            one_control(json!({"osc": "/a", "default": 200, "ways": [unpaired(msb, lsb)]}));
        assert_eq!(
            (c.attr("Type"), c.attr("Number")),
            (Some("7bit"), Some(msb.to_string().as_str()))
        );
        assert_eq!(written_bounds(&c), want("0", "127", "2"), "[{msb}, {lsb}]");
    }
}

#[test]
fn the_default_of_an_unpaired_cc_is_scaled_to_the_7_bits_written_the_half_upward() {
    for (default, scaled) in [(0, "0"), (64, "0"), (65, "1"), (8192, "64"), (16383, "127")] {
        let (c, _) =
            one_control(json!({"osc": "/a", "default": default, "ways": [unpaired(74, 10)]}));
        assert_eq!(written_bounds(&c), want("0", "127", scaled), "{default}");
    }
}

#[test]
fn the_range_of_an_unpaired_cc_and_its_numbers_are_scaled_to_7_bits_together() {
    let mut way = unpaired(74, 10);
    way["range"] = json!([1000, 9000]);
    for (default, scaled) in [(1000, "8"), (3000, "24"), (9000, "70")] {
        let (c, _) = one_control(json!({"osc": "/a", "default": default, "ways": [way]}));
        assert_eq!(written_bounds(&c), want("8", "70", scaled), "{default}");
    }
    let (values, _) = written_values(json!({"osc": "/a", "ways": [way],
        "values": [{"value": 1000, "title": "Low"}, {"value": 3000, "title": "Mid"}, {"value": 9000, "title": "High"}]}));
    assert_eq!(
        values,
        owned(&[("8", "Low"), ("24", "Mid"), ("70", "High")])
    );
}

#[test]
fn the_numbers_of_an_unpaired_cc_are_scaled_from_the_reference_scale_of_the_control() {
    for (default, scaled) in [(-64, "0"), (0, "64"), (63, "127")] {
        let (c, _) = one_control(
            json!({"osc": "/a", "scale": [-64, 63], "default": default, "ways": [unpaired(74, 10)]}),
        );
        assert_eq!(written_bounds(&c), want("0", "127", scaled), "{default}");
    }
    // The reference is a wider way after the one written, narrower than 14 bits by its range.
    let mut narrow = unpaired(74, 10);
    narrow["range"] = json!([0, 1000]);
    let (c, _) = one_control(json!({"osc": "/a", "default": 8192,
        "ways": [narrow, {"ctrlType": "nrpn", "ctrlIndex": [1, 2], "value_bits": 14}]}));
    assert_eq!(written_bounds(&c), want("0", "8", "4"));
}

#[test]
fn a_reversed_range_on_an_unpaired_cc_leaves_the_control_from_0_to_127_with_its_default_inside() {
    let mut way = unpaired(74, 10);
    way["range"] = json!([9000, 1000]);
    let (c, lost) =
        one_control(json!({"osc": "/a", "scale": [0, 16383], "default": 16383, "ways": [way]}));
    assert_eq!(written_bounds(&c), want("0", "127", "127"));
    assert_eq!(
        lost_at(&lost, "/cc_params/entries/0/ways/0/range").len(),
        1,
        "{lost:?}"
    );
}

#[test]
fn the_values_of_an_unpaired_cc_are_scaled_and_the_loss_says_the_lsb_and_the_7_bits() {
    let (values, lost) = written_values(json!({"osc": "/a",
        "values": [{"value": 5, "title": "Alpha"}, {"value": 100, "title": "Bravo"}],
        "ways": [{"ctrlType": "pBend"}, unpaired(74, 10)]}));
    assert_eq!(values, owned(&[("0", "Alpha"), ("1", "Bravo")]));
    let at = lost_at(&lost, "/cc_params/entries/0/ways/1/ctrlIndex");
    assert_eq!(at.len(), 1, "{lost:?}");
    for said in ["LSB", "7"] {
        assert!(at[0].reason.contains(said), "{said}: {:?}", at[0]);
    }
    assert!(
        at[0].reason.contains("7 bits") || at[0].reason.contains("7-bit"),
        "{:?}",
        at[0]
    );
    assert!(
        lost_at(&lost, "/cc_params/entries/0/values").is_empty(),
        "{lost:?}"
    );
}

#[test]
fn named_values_that_fall_on_one_number_are_all_written_and_named_in_the_losses() {
    let (values, lost) = written_values(json!({"osc": "/a", "ways": [unpaired(74, 10)],
        "values": [{"value": 5, "title": "Alpha"}, {"value": 40, "title": "Bravo"}, {"value": 100, "title": "Charlie"}]}));
    assert_eq!(
        values,
        owned(&[("0", "Alpha"), ("0", "Bravo"), ("1", "Charlie")])
    );
    let at = lost_at(&lost, "/cc_params/entries/0/values");
    assert_eq!(at.len(), 1, "{lost:?}");
    let reason = &at[0].reason;
    assert!(
        reason.contains("Alpha") && reason.contains("Bravo"),
        "{reason}"
    );
    assert!(!reason.contains("Charlie"), "{reason}");
}

#[test]
fn two_titles_of_one_value_of_an_unpaired_cc_are_not_named_as_merged() {
    let (values, lost) = written_values(json!({"osc": "/a", "ways": [unpaired(74, 10)],
        "values": [{"value": 100, "title": "Alpha"}, {"value": 100, "title": "Bravo"}]}));
    assert_eq!(values, owned(&[("1", "Alpha"), ("1", "Bravo")]));
    assert!(
        lost_at(&lost, "/cc_params/entries/0/values").is_empty(),
        "{lost:?}"
    );
}

#[test]
fn a_14_bit_pair_of_the_dtd_keeps_its_numbers() {
    let mut way = unpaired(5, 37);
    way["range"] = json!([1000, 9000]);
    let (c, _) = one_control(json!({"osc": "/a", "default": 3000, "ways": [way]}));
    assert_eq!(c.attr("Type"), Some("14bit"));
    assert_eq!(written_bounds(&c), want("1000", "9000", "3000"));
}

#[test]
fn the_page_says_how_an_unpaired_cc_is_written_and_where_the_width_taken_is_named() {
    let page = include_str!("../../docs/midnam.md");
    let said = |words: &[&str]| {
        page.split("\n\n")
            .any(|p| words.iter().all(|w| p.contains(w)))
    };
    assert!(
        said(&["ctrlIndex", "LSB", "16383", "127"]),
        "docs/midnam.md does not say how a cc of two numbers that is no pair is written"
    );
    assert!(
        said(&["NRPN", "width", "14 bits", "line", "`Control`"]),
        "docs/midnam.md does not say the import names at the line of the Control the width it takes"
    );
}
