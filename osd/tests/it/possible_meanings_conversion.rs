//! Toward 0.7, the controls of `cc_params` of 0.4 or 0.5 that claim one message with nothing to
//! separate them become one control with its possible meanings (proposal 0025): its messages and
//! address, what stays on it and what each meaning keeps, and what stays refused.

use crate::common;

use osd::{FaultKind, Kind, Version};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const FLAT: [Version; 2] = [Version::V0_4, Version::V0_5];

fn address(version: Version) -> String {
    format!("https://w3id.org/osd/{}/device.schema.json", version.name())
}

fn device(version: Version, entries: &[Value]) -> Value {
    let mut doc = json!({"device": {"name": "T", "osc_prefix": "/t"}, "cc_params": {"channel": 0, "entries": entries}});
    if version != Version::V0_4 {
        doc["$schema"] = json!(address(version));
    }
    doc
}

/// The controls of `doc` converted to 0.7, once the result reads, validates and converts to itself.
fn converted(doc: &Value) -> Vec<Value> {
    let out = osd::convert_to(&doc.to_string(), Kind::Device, Version::V0_7).unwrap_or_else(|f| panic!("{f}\n{doc}"));
    let value: Value = serde_json::from_str(&out).unwrap();
    osd::read_as(&out, Kind::Device, Version::V0_7).unwrap_or_else(|f| panic!("{f}\n{out}"));
    assert_eq!(common::Schemas::load("0.7").check(Kind::Device, &value), None, "{out}");
    assert_eq!(osd::convert_to(&out, Kind::Device, Version::V0_7).as_deref(), Ok(out.as_str()), "converting the result changes it");
    value["cc_params"]["entries"].as_array().unwrap().clone()
}

/// The controls of the same entries from 0.4 and from 0.5, which say the same.
fn grouped(entries: &[Value]) -> Vec<Value> {
    let from_0_4 = converted(&device(Version::V0_4, entries));
    assert_eq!(from_0_4, converted(&device(Version::V0_5, entries)));
    from_0_4
}

fn cc(number: i64) -> Value {
    json!({"ctrlType": "cc", "ctrlIndex": [number]})
}

fn parameter(kind: &str, msb: i64, lsb: i64) -> Value {
    json!({"ctrlType": kind, "ctrlIndex": [msb, lsb], "value_bits": 14})
}

fn meanings(control: &Value) -> &Vec<Value> {
    control["possible_meanings"].as_array().unwrap_or_else(|| panic!("no possible meanings: {control}"))
}

/// The messages of a list of ways, as (kind, numbers).
fn messages(ways: &Value) -> BTreeSet<String> {
    ways.as_array().unwrap().iter().map(|w| format!("{} {}", w["ctrlType"], w["ctrlIndex"])).collect()
}

/// The messages a meaning reaches: its own ways when it writes some, else those of the control.
fn reached(control: &Value, meaning: &Value) -> BTreeSet<String> {
    messages(meaning.get("ways").unwrap_or(&control["ways"]))
}

fn set(ways: &[Value]) -> BTreeSet<String> {
    messages(&json!(ways))
}

#[test]
fn controls_on_one_message_become_one_control_at_the_place_of_the_first_in_the_order_of_the_text() {
    let out = grouped(&[
        json!({"osc": "/first", "cc": 1}),
        json!({"osc": "/z", "cc": 100}),
        json!({"osc": "/between", "cc": 2}),
        json!({"osc": "/a", "cc": 100}),
        json!({"osc": "/m", "cc": 100}),
        json!({"osc": "/last", "cc": 3}),
    ]);
    assert_eq!(
        json!(out),
        json!([
            {"osc": "/first", "ways": [cc(1)]},
            {"osc": "/cc/100", "ways": [cc(100)], "possible_meanings": [
                {"title": "/z", "_osc": "/z"}, {"title": "/a", "_osc": "/a"}, {"title": "/m", "_osc": "/m"}]},
            {"osc": "/between", "ways": [cc(2)]},
            {"osc": "/last", "ways": [cc(3)]}
        ])
    );
}

#[test]
fn the_title_of_a_meaning_is_the_name_of_its_source_control_and_else_its_address() {
    let out = grouped(&[json!({"osc": "/a", "_name": "Filter release", "cc": 100}), json!({"osc": "/b", "cc": 100})]);
    let titles: Vec<&str> = meanings(&out[0]).iter().map(|m| m["title"].as_str().unwrap()).collect();
    assert_eq!(titles, ["Filter release", "/b"]);
    assert!(out[0].get("title").is_none(), "{}", out[0]);
}

#[test]
fn the_address_of_a_group_is_drawn_from_its_first_shared_message() {
    for (fields, osc, way) in [
        (json!({"nrpn_msb": 1, "nrpn_lsb": 60}), "/nrpn/1/60", parameter("nrpn", 1, 60)),
        (json!({"rpn_msb": 0, "rpn_lsb": 2}), "/rpn/0/2", parameter("rpn", 0, 2)),
        (json!({"cc": 0}), "/cc/0", cc(0)),
    ] {
        let entries: Vec<Value> = ["/a", "/b"].iter().map(|o| {
            let mut e = fields.clone();
            e["osc"] = json!(o);
            e
        }).collect();
        let out = grouped(&entries);
        assert_eq!(out.len(), 1, "{out:?}");
        assert_eq!(out[0]["osc"], osc);
        assert_eq!(out[0]["ways"], json!([way]));
    }
}

#[test]
fn the_address_of_a_group_is_made_unique_when_another_control_holds_it() {
    for holder_first in [true, false] {
        let holder = json!({"osc": "/cc/100", "cc": 5});
        let mut entries = vec![json!({"osc": "/a", "cc": 100}), json!({"osc": "/b", "cc": 100})];
        entries.insert(if holder_first { 0 } else { 2 }, holder);
        let out = grouped(&entries);
        let group = out.iter().find(|e| e.get("possible_meanings").is_some()).unwrap();
        let kept = out.iter().find(|e| e.get("possible_meanings").is_none()).unwrap();
        assert_eq!(kept["osc"], "/cc/100");
        assert_ne!(group["osc"], "/cc/100", "{out:?}");
    }
}

#[test]
fn controls_of_two_channels_form_two_groups_with_two_addresses_and_do_not_join() {
    let out = grouped(&[
        json!({"osc": "/a", "cc": 100}),
        json!({"osc": "/b", "cc": 100, "channel": 1}),
        // The channel of the table, written out.
        json!({"osc": "/c", "cc": 100, "channel": 0}),
        json!({"osc": "/d", "cc": 100, "channel": 1}),
        json!({"osc": "/e", "cc": 100, "channel": 2}),
    ]);
    assert_eq!(out.len(), 3, "{out:?}");
    let titles = |e: &Value| meanings(e).iter().map(|m| m["title"].clone()).collect::<Vec<_>>();
    assert_eq!(titles(&out[0]), ["/a", "/c"]);
    assert_eq!(titles(&out[1]), ["/b", "/d"]);
    assert_eq!(out[1]["channel"], 1);
    assert_ne!(out[0]["osc"], out[1]["osc"]);
    assert_eq!(out[2]["osc"], "/e");
}

#[test]
fn a_group_has_the_messages_every_member_claims_and_a_meaning_that_differs_writes_all_its_own() {
    let both = json!({"osc": "/a", "cc": 53, "nrpn_msb": 1, "nrpn_lsb": 60});
    let alone = json!({"osc": "/b", "nrpn_msb": 1, "nrpn_lsb": 60});
    let all = json!([cc(53), parameter("nrpn", 1, 60)]);
    for (entries, differing) in [([both.clone(), alone.clone()], 0), ([alone, both], 1)] {
        let out = grouped(&entries);
        assert_eq!(out.len(), 1, "{out:?}");
        assert_eq!(out[0]["osc"], "/nrpn/1/60");
        assert_eq!(out[0]["ways"], json!([parameter("nrpn", 1, 60)]));
        for (i, m) in meanings(&out[0]).iter().enumerate() {
            assert_eq!(m.get("ways"), (i == differing).then_some(&all), "{out:?}");
        }
    }
}

#[test]
fn two_shared_messages_stay_on_the_group_in_the_order_of_the_ways() {
    let out = grouped(&[
        json!({"osc": "/a", "cc": 53, "nrpn_msb": 1, "nrpn_lsb": 60, "rpn_msb": 0, "rpn_lsb": 2}),
        json!({"osc": "/b", "cc": 53, "nrpn_msb": 1, "nrpn_lsb": 60}),
    ]);
    assert_eq!(out[0]["osc"], "/cc/53");
    assert_eq!(out[0]["ways"], json!([cc(53), parameter("nrpn", 1, 60)]));
    assert_eq!(meanings(&out[0])[0]["ways"], json!([cc(53), parameter("nrpn", 1, 60), parameter("rpn", 0, 2)]));
    assert!(meanings(&out[0])[1].get("ways").is_none(), "{out:?}");
}

#[test]
fn a_14_bit_cc_and_a_cc_on_one_of_its_numbers_are_one_control_where_each_keeps_its_messages() {
    let out = grouped(&[json!({"osc": "/a", "cc": 8, "cc_lsb": 40}), json!({"osc": "/b", "cc": 40})]);
    assert_eq!(out.len(), 1, "{out:?}");
    let m = meanings(&out[0]);
    assert_eq!(reached(&out[0], &m[0]), set(&[json!({"ctrlType": "cc", "ctrlIndex": [8, 40]})]));
    assert_eq!(reached(&out[0], &m[1]), set(&[cc(40)]));
}

#[test]
fn controls_joined_only_through_a_third_become_one_control_whose_meanings_write_all_their_ways() {
    let out = grouped(&[
        json!({"osc": "/delay_pingpong", "cc": 108, "nrpn_msb": 2, "nrpn_lsb": 108}),
        json!({"osc": "/character_circuit", "cc": 108, "nrpn_msb": 1, "nrpn_lsb": 108}),
        json!({"osc": "/expr_b_destination", "cc": 106, "nrpn_msb": 1, "nrpn_lsb": 108}),
    ]);
    assert_eq!(out.len(), 1, "{out:?}");
    let first = json!([cc(108), parameter("nrpn", 2, 108)]);
    assert_eq!(out[0]["osc"], "/cc/108");
    assert_eq!(out[0]["ways"], first);
    let ways: Vec<Value> = meanings(&out[0]).iter().map(|m| m["ways"].clone()).collect();
    assert_eq!(
        ways,
        [first, json!([cc(108), parameter("nrpn", 1, 108)]), json!([cc(106), parameter("nrpn", 1, 108)])]
    );
}

#[test]
fn a_field_equal_on_all_members_stays_on_the_control() {
    let out = grouped(&[
        json!({"osc": "/a", "cc": 100, "section": "Filter", "expects": "switch", "orientation": "centered", "range": [0, 1]}),
        json!({"osc": "/b", "cc": 100, "section": "Filter", "expects": "switch", "orientation": "centered", "range": [0, 1]}),
    ]);
    let control = &out[0];
    assert_eq!((&control["section"], &control["expects"], &control["polarity"]), (&json!("Filter"), &json!("switch"), &json!("bipolar")));
    assert_eq!(control["ways"], json!([{"ctrlType": "cc", "ctrlIndex": [100], "range": [0, 1]}]));
    for m in meanings(control) {
        for key in ["polarity", "range", "ways", "section", "_section", "expects", "_expects"] {
            assert!(m.get(key).is_none(), "{key} stays on the control: {control}");
        }
    }
}

/// The text a meaning keeps under one of these note keys.
fn note<'v>(m: &'v Value, keys: &[&str]) -> Option<&'v Value> {
    keys.iter().find_map(|k| m.get(*k))
}

#[test]
fn every_other_differing_key_is_kept_on_its_meaning_as_a_note_and_leaves_the_control() {
    let out = grouped(&[
        json!({"osc": "/a", "cc": 100, "section": "Filter", "expects": "switch", "_usage": "0: Off; 1: On",
               "_description": "one", "_source": "chart A"}),
        json!({"osc": "/b", "cc": 100, "section": "Amplifier", "expects": "continuous", "_usage": "level",
               "_description": "two", "_source": "chart B"}),
    ]);
    let control = &out[0];
    for key in ["section", "expects", "value_description", "_usage", "description", "_source", "title"] {
        assert!(control.get(key).is_none(), "{key} differs, so it is not on the control: {control}");
    }
    let m = meanings(control);
    for (i, (osc, section, expects, usage, description, source)) in [
        ("/a", "Filter", "switch", "0: Off; 1: On", "one", "chart A"),
        ("/b", "Amplifier", "continuous", "level", "two", "chart B"),
    ].into_iter().enumerate() {
        assert_eq!(m[i]["_osc"], osc, "{control}");
        assert_eq!(m[i]["_section"], section, "{control}");
        assert_eq!(m[i]["_expects"], expects, "{control}");
        assert_eq!(note(&m[i], &["_value_description", "_usage"]), Some(&json!(usage)), "{control}");
        assert_eq!(note(&m[i], &["_description"]), Some(&json!(description)), "{control}");
        assert_eq!(note(&m[i], &["_source"]), Some(&json!(source)), "{control}");
    }
}

#[test]
fn a_key_one_member_alone_gives_is_kept_on_its_meaning() {
    let out = grouped(&[json!({"osc": "/a", "cc": 100, "expects": "switch", "orientation": "0-based"}), json!({"osc": "/b", "cc": 100})]);
    let control = &out[0];
    assert!(control.get("expects").is_none() && control.get("polarity").is_none(), "{control}");
    let m = meanings(control);
    assert_eq!((m[0].get("_expects"), m[0].get("polarity")), (Some(&json!("switch")), Some(&json!("unipolar"))));
    assert_eq!((m[1].get("_expects"), m[1].get("polarity")), (None, None));
}

#[test]
fn a_polarity_that_differs_goes_to_each_meaning() {
    let out = grouped(&[json!({"osc": "/a", "cc": 100, "orientation": "centered"}), json!({"osc": "/b", "cc": 100, "orientation": "0-based"})]);
    assert!(out[0].get("polarity").is_none(), "{}", out[0]);
    let polarities: Vec<&Value> = meanings(&out[0]).iter().map(|m| &m["polarity"]).collect();
    assert_eq!(polarities, ["bipolar", "unipolar"]);
}

#[test]
fn a_range_that_differs_on_the_same_messages_goes_to_each_meaning_and_leaves_the_way() {
    for (ranges, beyond_the_width) in [([[0, 1], [0, 127]], false), ([[-64, 63], [0, 100]], true)] {
        let out = grouped(&[json!({"osc": "/a", "cc": 100, "range": ranges[0]}), json!({"osc": "/b", "cc": 100, "range": ranges[1]})]);
        let control = &out[0];
        assert_eq!(control["ways"], json!([cc(100)]), "{control}");
        for (m, range) in meanings(control).iter().zip(ranges) {
            assert_eq!(m["range"], json!(range), "{control}");
            assert!(m.get("ways").is_none(), "{control}");
        }
        assert_eq!(control.get("scale").is_some(), beyond_the_width, "{control}");
    }
}

#[test]
fn a_meaning_with_its_own_ways_writes_its_range_on_them_alone() {
    let out = grouped(&[
        json!({"osc": "/a", "cc": 53, "nrpn_msb": 1, "nrpn_lsb": 60, "range": [0, 10]}),
        json!({"osc": "/b", "nrpn_msb": 1, "nrpn_lsb": 60, "range": [0, 20]}),
    ]);
    let control = &out[0];
    let m = meanings(control);
    assert!(m[0].get("range").is_none(), "the range is written once: {control}");
    for way in m[0]["ways"].as_array().unwrap() {
        assert_eq!(way["range"], json!([0, 10]), "{control}");
    }
    let second = m[1].get("range").cloned().unwrap_or_else(|| m[1]["ways"][0]["range"].clone());
    assert_eq!(second, json!([0, 20]), "{control}");
    assert!(control["ways"][0].get("range").is_none(), "{control}");
}

#[test]
fn an_exact_duplicate_in_a_group_is_refused_at_the_later_control_naming_the_earlier() {
    let a = json!({"osc": "/a", "cc": 100, "_usage": "x"});
    let b = json!({"osc": "/b", "cc": 100});
    let mixed = json!({"osc": "/m", "cc": 1, "nrpn_msb": 1, "nrpn_lsb": 2});
    for (entries, later, earlier) in [
        (vec![a.clone(), a.clone()], 1, 0),
        (vec![a.clone(), b.clone(), a.clone()], 2, 0),
        (vec![a.clone(), b.clone(), b.clone()], 2, 1),
        (vec![json!({"osc": "/x", "cc": 9}), mixed.clone(), mixed], 2, 1),
    ] {
        for version in FLAT {
            let doc = device(version, &entries);
            let f = match osd::convert_to(&doc.to_string(), Kind::Device, Version::V0_7) {
                Err(f) => f,
                Ok(out) => panic!("converted: {doc}\ninto {out}"),
            };
            assert_eq!((f.kind, f.pointer.clone()), (FaultKind::NotConvertible, format!("/cc_params/entries/{later}")), "{f}\n{doc}");
            assert!(f.rule.contains(&format!("/cc_params/entries/{earlier}")), "the rule names the earlier control: {f}");
        }
    }
}

#[test]
fn a_control_whose_cc_lsb_is_its_cc_claims_that_number_once_and_groups_with_its_note_kept() {
    let pair = json!({"osc": "/a", "cc": 7, "cc_lsb": 7});
    let alone = json!({"osc": "/b", "cc": 7});
    for (entries, noted) in [([pair.clone(), alone.clone()], 0), ([alone, pair.clone()], 1)] {
        let out = grouped(&entries);
        assert_eq!(out.len(), 1, "{out:?}");
        assert_eq!(out[0]["ways"], json!([cc(7)]), "{}", out[0]);
        assert_eq!(out[0].get("_incomplete"), None, "{}", out[0]);
        let list = meanings(&out[0]);
        assert_eq!(list[noted]["_incomplete"], json!([{"cc_lsb": 7}]), "{}", out[0]);
        assert_eq!(list[1 - noted].get("_incomplete"), None, "{}", out[0]);
    }
    let both = grouped(&[pair.clone(), json!({"osc": "/b", "cc": 7, "cc_lsb": 7})]);
    assert_eq!(both.len(), 1, "{both:?}");
    assert_eq!(both[0]["_incomplete"], json!([{"cc_lsb": 7}]), "{}", both[0]);
    let apart = grouped(&[pair, json!({"osc": "/b", "cc": 7, "channel": 1})]);
    assert_eq!(apart.len(), 2, "{apart:?}");
}

#[test]
fn a_conversion_that_ends_in_0_6_refuses_a_double_claim_and_the_0_6_reader_does_too() {
    let entries = [json!({"osc": "/a", "cc": 100}), json!({"osc": "/b", "cc": 100})];
    for version in FLAT {
        let f = osd::convert_to(&device(version, &entries).to_string(), Kind::Device, Version::V0_6).expect_err("0.6 has no possible meanings");
        assert_eq!((f.kind, f.pointer.as_str()), (FaultKind::NotConvertible, "/cc_params/entries/1"), "{f}");
    }
    let f = osd::read(&device(Version::V0_6, &entries).to_string(), Kind::Device).expect_err("0.6 refuses it");
    assert_eq!((f.kind, f.pointer.as_str()), (FaultKind::BadValue, "/cc_params/entries/1"), "{f}");
}

// ---- what names a source address

fn resolve_over_a_grouped_target(own: Value) -> Result<Value, osd::Fault> {
    let target = device(Version::V0_5, &[json!({"osc": "/a", "cc": 100}), json!({"osc": "/b", "cc": 100})]);
    let file = json!({"$schema": address(Version::V0_7), "device": {"name": "T", "osc_prefix": "/v"}, "midi_of": "acme/b",
        "cc_params": {"entries": [own]}});
    let files: BTreeMap<String, String> =
        [("acme/a", file), ("acme/b", target)].into_iter().map(|(id, v)| (id.to_string(), v.to_string())).collect();
    let r = osd::resolve("acme/a", &files)?;
    let text = osd::write(&osd::Descriptor::Device(Box::new(r.device)));
    Ok(serde_json::from_str::<Value>(&text).unwrap()["cc_params"]["entries"].clone())
}

#[test]
fn a_route_at_a_source_address_is_added_beside_the_group_and_refused_when_it_claims_its_message() {
    let f = resolve_over_a_grouped_target(json!({"osc": "/a", "ways": [cc(100)]})).expect_err("it claims the message of the group");
    assert_eq!(f.kind, FaultKind::BadValue, "{f}");
    let out = resolve_over_a_grouped_target(json!({"osc": "/a", "ways": [cc(5)]})).unwrap_or_else(|f| panic!("{f}"));
    let addresses: Vec<&str> = out.as_array().unwrap().iter().map(|e| e["osc"].as_str().unwrap()).collect();
    assert_eq!(addresses, ["/cc/100", "/a"]);
}

#[test]
fn a_route_at_the_address_of_a_group_replaces_it_whole() {
    let own = json!({"osc": "/cc/100", "title": "Release", "ways": [cc(100)]});
    let out = resolve_over_a_grouped_target(own.clone()).unwrap_or_else(|f| panic!("{f}"));
    assert_eq!(out, json!([own]));
}
