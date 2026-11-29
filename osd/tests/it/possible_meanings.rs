//! A control of `cc_params` of 0.7 whose message has several possible meanings (proposal 0025):
//! read and written back as written, no role, `paramPath`, sound setting or title drawn from a
//! meaning, no key of 0.6 or earlier, and carried or replaced whole by a resolution.

use crate::common;

use osd::{Descriptor, FaultKind, Kind};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const S07: &str = "https://w3id.org/osd/0.7/device.schema.json";

fn device(entries: Value) -> Value {
    json!({"$schema": S07, "role_vocabulary": "1", "device": {"name": "T", "osc_prefix": "/t"}, "cc_params": {"entries": entries}})
}

fn cc(number: u8) -> Value {
    json!({"ctrlType": "cc", "ctrlIndex": [number]})
}

fn role(part: &str, setting: &str) -> Value {
    json!({"parts": [{"part": part}], "setting": setting})
}

/// A control whose meanings write every key a meaning has, in an order that is not that of the text
/// of the proposal, with notes between.
fn grouped() -> Value {
    json!({"osc": "/cc/100", "ways": [cc(100)], "possible_meanings": [
        {"_osc": "/z", "polarity": "bipolar", "title": "Cutoff", "role": role("filter", "cutoff"), "_a": {"b": [1]},
         "range": [0, 63], "values": [{"value": 0, "title": "Off", "_n": 1}]},
        {"title": "Amplifier attack", "ways": [cc(100), {"ctrlType": "nrpn", "ctrlIndex": [1, 60], "value_bits": 14}], "_osc": "/a"},
        {"title": "Third"}
    ]})
}

fn read(doc: &Value) -> Descriptor {
    osd::read(&doc.to_string(), Kind::Device).unwrap_or_else(|f| panic!("{f}\n{doc}"))
}

fn written(d: &Descriptor) -> Value {
    serde_json::from_str(&osd::write(d)).unwrap()
}

#[test]
fn possible_meanings_are_written_back_in_the_order_written_key_for_key_their_notes_included() {
    let doc = device(json!([grouped()]));
    let out = written(&read(&doc));
    // The text of the serialisation says the order of the meanings and of every key.
    let meanings = |d: &Value| serde_json::to_string(&d["cc_params"]["entries"][0]["possible_meanings"]).unwrap();
    assert_eq!(meanings(&out), meanings(&doc));
    assert_eq!(out, doc);
}

#[test]
fn no_role_param_path_or_title_of_a_control_is_drawn_from_a_possible_meaning() {
    let d = read(&device(json!([grouped(), {"osc": "/pan", "ways": [cc(10)], "role": role("output", "pan")}])));
    let pointers: Vec<String> = osd::roles(&d).into_iter().map(|r| r.pointer).collect();
    assert_eq!(pointers, ["/cc_params/entries/1/role"]);
    let Descriptor::Device(device) = &d else { panic!("a device") };
    let control = &device.cc_params.as_ref().unwrap().entries[0];
    assert_eq!((control.title.as_deref(), control.role.as_ref()), (None, None));
}

#[test]
fn a_control_with_possible_meanings_that_a_sound_transfer_places_gives_no_setting() {
    let doc = json!({"$schema": S07, "role_vocabulary": "1", "device": {"name": "T", "osc_prefix": "/t"},
        "cc_params": {"channel": 0, "entries": [
            {"osc": "/cc/74", "ways": [cc(74)], "possible_meanings": [
                {"title": "Cutoff", "role": role("filter", "cutoff")}, {"title": "Pan", "role": role("output", "pan")}]},
            {"osc": "/pan", "ways": [cc(10)], "role": role("output", "pan")}
        ]},
        "sound_transfers": [{"id": "single", "sound_id": "program", "carries": "sound",
            "match_frame": [240, 66, "any", "any", 247],
            "elements": {"data": {"from": 2, "length": 2}},
            "places": [{"control": "/cc_params/entries/0", "from": 0, "length": 1}, {"control": "/cc_params/entries/1", "from": 1, "length": 1}]}]
    });
    let Descriptor::Device(d) = read(&doc) else { panic!("a device") };
    let settings = osd::sound_settings(&d, "single", &[0xf0, 0x42, 5, 6, 0xf7], 0).unwrap_or_else(|f| panic!("{f}"));
    let controls: Vec<&str> = settings.iter().map(|s| s.control.as_str()).collect();
    assert_eq!(controls, ["/cc_params/entries/1"]);
}

#[test]
fn possible_meanings_is_no_key_of_a_descriptor_of_0_6_or_earlier() {
    for version in [None, Some("0.5"), Some("0.6")] {
        for table in ["cc_params", "params"] {
            let entry = match table {
                "cc_params" => json!({"osc": "/a", "cc": 1}),
                _ => json!({"osc": "/a", "p": 1}),
            };
            let mut entry = entry;
            entry["possible_meanings"] = json!([{"title": "A"}, {"title": "B"}]);
            let mut doc = json!({"device": {"name": "T", "osc_prefix": "/t"}});
            doc[table] = json!({"entries": [entry]});
            if table == "params" {
                doc[table] = json!({"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7", "entries": doc[table]["entries"]});
            }
            if let Some(v) = version {
                doc["$schema"] = json!(format!("https://w3id.org/osd/{v}/device.schema.json"));
            }
            let f = osd::read(&doc.to_string(), Kind::Device).expect_err("an older version has no possible_meanings");
            assert_eq!(
                (f.kind, f.pointer.as_str()),
                (FaultKind::UnknownField, format!("/{table}/entries/0/possible_meanings").as_str()),
                "{f}\n{doc}"
            );
            if let Some(v) = version {
                let errors = common::Schemas::load(v).errors(Kind::Device, &doc);
                assert!(!errors.is_empty(), "the schema of {v} accepts {doc}");
            }
        }
    }
}

// ---- the order of the faults: that of the table, and within a row the earliest meaning

/// The one entry of the cases of the proposal: the way CC 100 and two meanings, each its title and
/// the members given.
fn two_meanings(first: Value, second: Value) -> Value {
    let meaning = |title: &str, mut members: Value| {
        members["title"] = json!(title);
        members
    };
    json!({"osc": "/cc/100", "ways": [cc(100)],
        "possible_meanings": [meaning("Filter release", first), meaning("Amplifier attack", second)]})
}

/// The fault the reader gives a descriptor of this one entry, its pointer under the entry.
fn refused(entry: Value, kind: FaultKind, under: &str) {
    let doc = device(json!([entry]));
    let f = osd::read(&doc.to_string(), Kind::Device).expect_err(&format!("a refusal at {under}: {doc}"));
    assert_eq!((f.kind, f.pointer.as_str()), (kind, format!("/cc_params/entries/0{under}").as_str()), "{f}\n{doc}");
}

fn value(v: i64) -> Value {
    json!({"values": [{"value": v, "title": "Saw"}]})
}

#[test]
fn a_fault_of_form_of_an_earlier_row_is_given_before_that_of_an_earlier_meaning() {
    // The role is judged before the polarity, the range and the ways.
    refused(
        two_meanings(json!({"polarity": "centered"}), json!({"role": "cutoff"})),
        FaultKind::BadValue,
        "/possible_meanings/1/role",
    );
    // A key a meaning does not define is judged before a title that is missing.
    refused(
        json!({"osc": "/cc/100", "ways": [cc(100)], "possible_meanings": [{}, {"title": "B", "state": "valid"}]}),
        FaultKind::UnknownField,
        "/possible_meanings/1/state",
    );
}

#[test]
fn polarity_range_and_ways_of_a_wrong_form_are_one_row_given_at_the_earliest_meaning() {
    refused(
        two_meanings(json!({"ways": "cc"}), json!({"polarity": "centered"})),
        FaultKind::BadValue,
        "/possible_meanings/0/ways",
    );
    refused(
        two_meanings(json!({"range": [0]}), json!({"polarity": "centered"})),
        FaultKind::BadValue,
        "/possible_meanings/0/range",
    );
}

#[test]
fn a_named_value_outside_the_scale_is_given_before_the_range_of_an_earlier_meaning() {
    refused(
        two_meanings(json!({"range": [0, 200]}), value(200)),
        FaultKind::BadValue,
        "/possible_meanings/1/values/0/value",
    );
}

#[test]
fn within_one_row_of_the_scale_the_earliest_meaning_is_given() {
    refused(two_meanings(value(200), value(200)), FaultKind::BadValue, "/possible_meanings/0/values/0/value");
    refused(
        two_meanings(json!({"range": [0, 200]}), json!({"range": [0, 200]})),
        FaultKind::BadValue,
        "/possible_meanings/0/range",
    );
}

#[test]
fn the_terms_of_the_roles_of_the_meanings_are_judged_row_by_row_across_the_meanings() {
    let of = |part: &str, setting: &str| json!({"role": role(part, setting)});
    let unknown_part = of("nowhere", "cutoff");
    // `envelope` stands under other parts: it does not open a path.
    let misplaced_part = of("envelope", "attack-time");
    let unknown_setting = of("filter", "nowhere");
    let setting_that_does_not_apply = of("filter", "pan");
    // An unknown part, then a part misplaced, then an unknown setting, then one that does not apply.
    refused(two_meanings(unknown_setting.clone(), unknown_part.clone()), FaultKind::BadValue, "/possible_meanings/1/role/parts/0/part");
    refused(two_meanings(misplaced_part.clone(), unknown_part.clone()), FaultKind::BadValue, "/possible_meanings/1/role/parts/0/part");
    refused(two_meanings(unknown_setting.clone(), misplaced_part), FaultKind::BadValue, "/possible_meanings/1/role/parts/0");
    refused(two_meanings(setting_that_does_not_apply, unknown_setting), FaultKind::BadValue, "/possible_meanings/1/role/setting");
    // Within one row, the earliest meaning.
    refused(two_meanings(unknown_part.clone(), unknown_part), FaultKind::BadValue, "/possible_meanings/0/role/parts/0/part");
}

#[test]
fn the_terms_of_a_meaning_are_judged_before_the_scale_of_an_earlier_meaning() {
    refused(
        two_meanings(value(200), json!({"role": role("nowhere", "cutoff")})),
        FaultKind::BadValue,
        "/possible_meanings/1/role/parts/0/part",
    );
    let mut doc = device(json!([two_meanings(value(200), json!({"role": role("filter", "cutoff")}))]));
    doc.as_object_mut().unwrap().remove("role_vocabulary");
    let f = osd::read(&doc.to_string(), Kind::Device).expect_err("a role with no vocabulary");
    assert_eq!((f.kind, f.pointer.as_str()), (FaultKind::Missing, "/role_vocabulary"), "{f}");
}

#[test]
fn the_meanings_are_judged_before_what_the_entry_may_not_write_beside_them() {
    let mut entry = two_meanings(json!({}), json!({"range": [0, 200]}));
    entry["title"] = json!("Release");
    refused(entry, FaultKind::BadValue, "/possible_meanings/1/range");
    let mut entry = two_meanings(json!({}), json!({"role": role("nowhere", "cutoff")}));
    entry["title"] = json!("Release");
    refused(entry, FaultKind::BadValue, "/possible_meanings/1/role/parts/0/part");
}

// ---- resolution

fn resolved_entries(target: Value, own: Value) -> Value {
    let mut file = device(own);
    file["midi_of"] = json!("acme/b");
    let files: BTreeMap<String, String> =
        [("acme/a", file), ("acme/b", device(target))].into_iter().map(|(id, v)| (id.to_string(), v.to_string())).collect();
    let r = osd::resolve("acme/a", &files).unwrap_or_else(|f| panic!("{f}"));
    written(&Descriptor::Device(Box::new(r.device)))["cc_params"]["entries"].clone()
}

#[test]
fn a_resolution_carries_a_control_with_possible_meanings_whole() {
    let other = json!({"osc": "/b", "title": "B", "ways": [cc(2)]});
    assert_eq!(resolved_entries(json!([grouped()]), json!([other])), json!([grouped(), other]));
}

#[test]
fn a_route_of_a_midi_of_file_replaces_whole_the_control_at_its_address_meanings_included() {
    let ordinary = json!({"osc": "/cc/100", "title": "Release", "ways": [cc(101)]});
    assert_eq!(resolved_entries(json!([grouped()]), json!([ordinary])), json!([ordinary]));
    assert_eq!(resolved_entries(json!([ordinary]), json!([grouped()])), json!([grouped()]));
}
