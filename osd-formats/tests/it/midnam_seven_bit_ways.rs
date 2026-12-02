//! The `Max` a `Control` of MIDNAM states is the highest value of the control: on an NRPN or an
//! RPN with no `range`, it follows the `value_bits` of the way written (docs/midnam.md,
//! osd-formats/docs/CADRE.md R8).

use crate::common::midnam::*;
use crate::common::xml::Node;
use crate::common::{resolved, source};
use osd_formats::{export, import, Format, Loss};
use serde_json::{json, Value};

const KINDS: [&str; 2] = ["nrpn", "rpn"];

fn way(kind: &str, number: u8, bits: u8) -> Value {
    json!({"ctrlType": kind, "ctrlIndex": [1, number], "value_bits": bits})
}

fn ranged(mut way: Value, range: [i64; 2]) -> Value {
    way["range"] = json!(range);
    way
}

/// A device with one control per list of ways.
fn device_of(controls: &[Value]) -> osd::Resolved {
    let entries: Vec<Value> = controls
        .iter()
        .enumerate()
        .map(|(n, ways)| json!({"osc": format!("/c{n}"), "ways": ways}))
        .collect();
    device_with(json!({"cc_params": {"entries": entries}}))
}

/// The `Min` and `Max` of each control written, in order.
fn bounds(device: &osd::Resolved) -> Vec<(String, String)> {
    let root = parsed(&exported(device).0);
    root.all("Control")
        .iter()
        .map(|c| {
            let v = c.kid("Values").expect("a control has its Values");
            (
                v.attr("Min").unwrap().to_string(),
                v.attr("Max").unwrap().to_string(),
            )
        })
        .collect()
}

fn pair(min: i64, max: i64) -> (String, String) {
    (min.to_string(), max.to_string())
}

fn at_value_bits(lost: &[Loss]) -> Vec<&str> {
    lost.iter()
        .map(|l| l.place.as_str())
        .filter(|p| p.ends_with("/value_bits"))
        .collect()
}

#[test]
fn a_7_bit_nrpn_or_rpn_without_a_range_is_written_from_0_to_127() {
    for kind in KINDS {
        let d = device_of(&[json!([way(kind, 2, 7)]), json!([way(kind, 3, 7)])]);
        assert_eq!(bounds(&d), vec![pair(0, 127), pair(0, 127)], "{kind}");
    }
}

#[test]
fn the_width_of_the_way_written_decides_the_max_whatever_the_other_ways_say() {
    for kind in KINDS {
        let d = device_of(&[
            // The first way a Control can carry is the second one written.
            json!([{"ctrlType": "pBend"}, way(kind, 2, 7)]),
            // A wider way after the one written, whose scale is the reference of the default.
            json!([way(kind, 3, 7), {"ctrlType": "cc", "ctrlIndex": [5, 37], "value_bits": 14}]),
            // A 7-bit way after the one written changes nothing.
            json!([way(kind, 4, 14), way(kind, 5, 7)]),
        ]);
        assert_eq!(
            bounds(&d),
            vec![pair(0, 127), pair(0, 127), pair(0, 16383)],
            "{kind}"
        );
    }
}

#[test]
fn the_default_of_a_wider_reference_scale_stays_within_the_max_of_a_7_bit_way() {
    let d = device_with(
        json!({"cc_params": {"entries": [{"osc": "/a", "default": 16383,
        "ways": [way("nrpn", 2, 7), {"ctrlType": "cc", "ctrlIndex": [5, 37], "value_bits": 14}]}]}}),
    );
    let root = parsed(&exported(&d).0);
    let v = root.all("Control")[0].kid("Values").unwrap();
    assert_eq!(
        (v.attr("Min"), v.attr("Max"), v.attr("Default")),
        (Some("0"), Some("127"), Some("127"))
    );
}

#[test]
fn a_reversed_range_on_a_7_bit_way_is_named_at_its_range_and_the_control_is_written_from_0_to_127()
{
    for kind in KINDS {
        let d = device_of(&[json!([ranged(way(kind, 2, 7), [100, 10])])]);
        assert_eq!(bounds(&d), vec![pair(0, 127)], "{kind}");
        let lost = exported(&d).1;
        assert_eq!(
            lost_at(&lost, "/cc_params/entries/0/ways/0/range").len(),
            1,
            "{kind}: {lost:?}"
        );
    }
}

#[test]
fn a_14_bit_way_or_a_controller_without_a_range_keeps_the_max_of_its_type() {
    let d = device_of(&[
        json!([way("nrpn", 2, 14)]),
        json!([way("rpn", 3, 14)]),
        json!([{"ctrlType": "cc", "ctrlIndex": [5, 37], "value_bits": 14}]),
        json!([{"ctrlType": "cc", "ctrlIndex": [74]}]),
        json!([{"ctrlType": "cc", "ctrlIndex": [75], "value_bits": 7}]),
    ]);
    assert_eq!(
        bounds(&d),
        vec![
            pair(0, 16383),
            pair(0, 16383),
            pair(0, 16383),
            pair(0, 127),
            pair(0, 127)
        ]
    );
}

#[test]
fn a_valid_range_is_written_as_given_whatever_the_width_of_the_way() {
    for kind in KINDS {
        let d = device_of(&[
            json!([ranged(way(kind, 2, 7), [10, 100])]),
            json!([ranged(way(kind, 3, 7), [0, 127])]),
            json!([ranged(way(kind, 4, 14), [10, 900])]),
            json!([ranged(way(kind, 5, 14), [0, 127])]),
        ]);
        assert_eq!(
            bounds(&d),
            vec![pair(10, 100), pair(0, 127), pair(10, 900), pair(0, 127)],
            "{kind}"
        );
    }
}

#[test]
fn the_width_of_a_7_bit_nrpn_or_rpn_written_is_lost_with_or_without_a_range() {
    for kind in KINDS {
        let d = device_of(&[
            json!([way(kind, 2, 7)]),
            json!([ranged(way(kind, 3, 7), [10, 100])]),
            json!([{"ctrlType": "pBend"}, way(kind, 4, 7)]),
        ]);
        let lost = exported(&d).1;
        let want = [
            "/cc_params/entries/0/ways/0/value_bits",
            "/cc_params/entries/1/ways/0/value_bits",
            "/cc_params/entries/2/ways/1/value_bits",
        ];
        assert_eq!(at_value_bits(&lost), want, "{kind}: {lost:?}");
        for place in want {
            let reason = &lost_at(&lost, place)[0].reason;
            for said in ["14", "data MSB", "data LSB", "127"] {
                assert!(
                    reason.contains(said),
                    "{kind}: the reason does not say {said:?}: {reason}"
                );
            }
        }
    }
}

#[test]
fn no_width_is_lost_for_a_14_bit_way_a_controller_or_a_7_bit_way_that_is_not_written() {
    let d = device_of(&[
        json!([way("nrpn", 2, 14)]),
        json!([ranged(way("rpn", 3, 14), [0, 10])]),
        json!([{"ctrlType": "cc", "ctrlIndex": [74], "value_bits": 7}]),
        json!([{"ctrlType": "cc", "ctrlIndex": [5, 37], "value_bits": 14}]),
        // The second way is lost whole, at its own place.
        json!([{"ctrlType": "cc", "ctrlIndex": [75], "value_bits": 7}, way("nrpn", 6, 7)]),
    ]);
    let lost = exported(&d).1;
    assert!(at_value_bits(&lost).is_empty(), "{lost:?}");
}

#[test]
fn a_7_bit_nrpn_or_rpn_comes_back_on_14_bits_from_0_to_127_with_its_values_and_is_written_again_the_same(
) {
    for kind in KINDS {
        let d = device_with(
            json!({"cc_params": {"entries": [{"osc": "/a", "default": 100,
            "values": [{"value": 0, "title": "Off"}, {"value": 64, "title": "Half"}, {"value": 127, "title": "Full"}],
            "ways": [way(kind, 2, 7)]}]}}),
        );
        let first = export(&d, Format::Midnam).expect("exports").value;
        let back =
            import(&first, Format::Midnam, &source()).unwrap_or_else(|f| panic!("{f}\n{first}"));
        let json = crate::common::electra::json_of(&back.value);
        let e = &json["cc_params"]["entries"][0];
        assert_eq!(e["ways"][0]["ctrlType"], kind);
        assert_eq!(e["ways"][0]["value_bits"], 14, "{kind}: {e}");
        assert_eq!(e["ways"][0]["range"], json!([0, 127]), "{kind}: {e}");
        assert_eq!(e["default"], 100, "{kind}: {e}");
        assert_eq!(
            e["values"],
            json!([{"value": 0, "title": "Off"}, {"value": 64, "title": "Half"}, {"value": 127, "title": "Full"}]),
            "{kind}"
        );
        let value_lines: Vec<String> = first
            .lines()
            .enumerate()
            .filter(|(_, l)| l.contains("<Value ") || l.contains("<Values "))
            .map(|(n, _)| format!("line {}", n + 1))
            .collect();
        assert_eq!(value_lines.len(), 4, "{first}");
        let out_of_bounds: Vec<&Loss> = back
            .lost
            .iter()
            .filter(|l| {
                value_lines
                    .iter()
                    .any(|v| l.place == *v || l.place.starts_with(&format!("{v},")))
            })
            .collect();
        assert!(out_of_bounds.is_empty(), "{kind}: {out_of_bounds:?}");
        let second = export(&resolved(back.value), Format::Midnam)
            .expect("exports again")
            .value;
        let written = |text: &str, name: &str| {
            parsed(text)
                .all(name)
                .iter()
                .map(|n: &&Node| n.to_xml())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            written(&second, "Control"),
            written(&first, "Control"),
            "{kind}"
        );
        assert_eq!(
            written(&second, "ValueNameList"),
            written(&first, "ValueNameList"),
            "{kind}"
        );
        let v = parsed(&second).all("Control")[0]
            .kid("Values")
            .unwrap()
            .clone();
        assert_eq!(
            (v.attr("Min"), v.attr("Max"), v.attr("Default")),
            (Some("0"), Some("127"), Some("100")),
            "{kind}"
        );
    }
}

#[test]
fn the_page_says_the_max_follows_the_width_and_how_a_7_bit_way_comes_back() {
    let page = include_str!("../../docs/midnam.md");
    assert!(
        page.split("\n\n").any(|p| ["NRPN", "RPN", "value_bits", "127", "16383"].iter().all(|w| p.contains(w))),
        "docs/midnam.md does not say the Max of an NRPN or an RPN with no range follows its value_bits"
    );
    for said in [
        "14 bits",
        "data LSB",
        "data MSB",
        "/cc_params/entries/N/ways/M/value_bits",
    ] {
        assert!(page.contains(said), "docs/midnam.md does not say {said:?}");
    }
}
