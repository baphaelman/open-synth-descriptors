//! The 0.7 keeps `device.revision`, `transform_reverse` (an entry of `cc_params` and of `params`) and
//! `identity.sends` as 0.6 has them (section 5.3.2 of `spec/0.7.md`): a 0.7 text that carries one
//! reads, writes back as it is and validates against the schema of 0.7; `transform_reverse` is a
//! field of Lua again; the converter 0.6 to 0.7 keeps the three with their value.
// @lit spec/0.7.md spec/proposals/0008-what-0-7-removes-and-what-changes-form.md schemas/0.7/device.schema.json conformance/0.7/**

use crate::common;

use osd::{Capability, FaultKind, Kind, Version};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const D07: &str = "https://w3id.org/osd/0.7/device.schema.json";
const D06: &str = "https://w3id.org/osd/0.6/device.schema.json";

fn device(schema: &str, extra: Value) -> Value {
    let mut doc = json!({"$schema": schema, "device": {"name": "Synth", "osc_prefix": "/synth"}});
    for (k, v) in extra.as_object().unwrap() {
        doc[k] = v.clone();
    }
    doc
}

fn cc_entry() -> Value {
    json!({"osc": "/a", "ways": [{"ctrlType": "cc", "ctrlIndex": [1]}], "transform": "x * 2", "transform_reverse": "x // 2"})
}

fn params_block() -> Value {
    json!({"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7",
        "entries": [{"osc": "/b", "ways": [{"ctrlType": "sysex", "id": 3}], "transform": "x * 2", "transform_reverse": "x // 2"}]})
}

/// Each of the three kept fields: its name, a 0.7 text that carries it and nothing else new.
fn kept() -> Vec<(&'static str, Value)> {
    let mut revision = device(D07, json!({}));
    revision["device"]["revision"] = json!("2");
    vec![
        ("cc_params transform_reverse", device(D07, json!({"capabilities": ["lua"], "cc_params": {"entries": [cc_entry()]}}))),
        ("params transform_reverse", device(D07, json!({"capabilities": ["lua"], "params": params_block()}))),
        ("device.revision", revision),
        ("identity.sends", device(D07, json!({"identity": {"reply": [240, 126, "any", 6, 2], "sends": {"clock": true}}}))),
        ("identity.sends null", device(D07, json!({"identity": {"reply": [240, 126, "any", 6, 2], "sends": null}}))),
    ]
}

fn read(doc: &Value) -> Result<osd::Descriptor, osd::Fault> {
    osd::read(&doc.to_string(), Kind::Device)
}

fn written(d: &osd::Descriptor) -> Value {
    serde_json::from_str(&osd::write(d)).unwrap()
}

fn converted(doc: &Value) -> Value {
    let out = osd::convert_to(&doc.to_string(), Kind::Device, Version::V0_7).unwrap_or_else(|f| panic!("{f}"));
    serde_json::from_str(&out).unwrap()
}

#[test]
fn a_0_7_device_that_carries_a_kept_field_reads_and_writes_back_as_it_is() {
    for (name, doc) in kept() {
        let d = read(&doc).unwrap_or_else(|f| panic!("{name}: {f}"));
        assert_eq!(written(&d), doc, "{name}");
    }
}

#[test]
fn the_schema_of_0_7_accepts_each_kept_field() {
    let schemas = common::Schemas::load("0.7");
    for (name, doc) in kept() {
        assert_eq!(schemas.errors(Kind::Device, &doc), Vec::<(String, String)>::new(), "{name}");
    }
}

#[test]
fn the_schema_and_the_reader_of_0_7_judge_a_kept_field_of_the_wrong_form_alike() {
    let schemas = common::Schemas::load("0.7");
    let mut cases = Vec::new();
    let mut revision = device(D07, json!({}));
    revision["device"]["revision"] = json!(2);
    cases.push(("device.revision as a number", revision, "/device/revision"));
    let mut reverse = kept().remove(0).1;
    reverse["cc_params"]["entries"][0]["transform_reverse"] = json!(5);
    cases.push(("transform_reverse as a number", reverse, "/cc_params/entries/0/transform_reverse"));
    let mut params = kept().remove(1).1;
    params["params"]["entries"][0]["transform_reverse"] = json!([1]);
    cases.push(("params transform_reverse as a list", params, "/params/entries/0/transform_reverse"));
    cases.push(("identity.sends as a string", device(D07, json!({"identity": {"reply": [240, 126, "any", 6, 2], "sends": "clock"}})), "/identity/sends"));
    for (name, doc, pointer) in cases {
        let f = read(&doc).expect_err(name);
        assert_eq!((f.kind, f.pointer.as_str()), (FaultKind::BadValue, pointer), "{name}: {f}");
        assert!(schemas.errors(Kind::Device, &doc).iter().any(|(p, _)| p == pointer), "{name}: {:?}", schemas.errors(Kind::Device, &doc));
    }
}

#[test]
fn a_reverse_transform_alone_is_a_field_of_lua_in_0_7() {
    let doc = device(D07, json!({"cc_params": {"entries": [{"osc": "/a", "ways": [{"ctrlType": "cc", "ctrlIndex": [1]}], "transform_reverse": "x // 2"}]}}));
    let f = read(&doc).expect_err("lua is not declared");
    assert_eq!((f.kind, f.pointer.as_str()), (FaultKind::BadValue, "/capabilities"), "{f}");
    let mut declared = doc.clone();
    declared["capabilities"] = json!(["lua"]);
    let d = read(&declared).unwrap_or_else(|f| panic!("{f}"));
    match d {
        osd::Descriptor::Device(d) => assert_eq!(d.derived_capabilities(), vec![Capability::Lua]),
        _ => panic!("a device"),
    }
    let mut params = device(D07, json!({"params": params_block()}));
    params["params"]["entries"][0].as_object_mut().unwrap().remove("transform");
    assert_eq!(read(&params).expect_err("lua is not declared").pointer, "/capabilities");
    params["capabilities"] = json!(["lua"]);
    read(&params).unwrap_or_else(|f| panic!("{f}"));
}

#[test]
fn the_converter_keeps_the_three_fields_with_their_value_and_the_lua_they_require() {
    let mut doc = device(D06, json!({
        "capabilities": ["lua"],
        "identity": {"reply": [240, 126, "any", 6, 2], "sends": {"clock": true, "active_sensing": false}},
        "cc_params": {"entries": [{"osc": "/a", "cc": 1, "transform_reverse": "x // 2"}]},
        "params": {"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7", "entries": [{"osc": "/b", "id": 3, "transform_reverse": "x // 3"}]},
    }));
    doc["device"]["revision"] = json!("firmware 2.1");
    let out = converted(&doc);
    assert_eq!(out["device"]["revision"], "firmware 2.1");
    assert_eq!(out["identity"]["sends"], json!({"clock": true, "active_sensing": false}));
    assert_eq!(out["cc_params"]["entries"][0]["transform_reverse"], "x // 2");
    assert_eq!(out["params"]["entries"][0]["transform_reverse"], "x // 3");
    assert_eq!(out["capabilities"], json!(["lua"]));
    read(&out).unwrap_or_else(|f| panic!("{out}: {f}"));
    let again = |d: &Value| serde_json::from_str::<Value>(&osd::convert_to(&d.to_string(), Kind::Device, Version::V0_7).unwrap()).unwrap();
    assert_eq!(again(&out), again(&doc));
}

#[test]
fn the_converter_keeps_the_three_fields_of_a_0_4_and_a_0_5_text_too() {
    let four = json!({"device": {"name": "T", "osc_prefix": "/t", "revision": "r1"},
        "identity": {"sends": {"clock": true}},
        "cc_params": {"channel": 0, "entries": [{"osc": "/a", "cc": 1, "transform_reverse": "x // 2"}]}});
    let mut five = four.clone();
    five["$schema"] = json!("https://w3id.org/osd/0.5/device.schema.json");
    five["capabilities"] = json!(["lua"]);
    for (version, doc) in [("0.4", four), ("0.5", five)] {
        let out = converted(&doc);
        assert_eq!(out["device"]["revision"], "r1", "{version}");
        assert_eq!(out["identity"]["sends"], json!({"clock": true}), "{version}");
        assert_eq!(out["cc_params"]["entries"][0]["transform_reverse"], "x // 2", "{version}");
        assert_eq!(out["capabilities"], json!(["lua"]), "{version}");
    }
}

#[test]
fn the_pointers_the_chain_says_removed_name_none_of_the_kept_fields() {
    let mut doc = device(D06, json!({
        "capabilities": ["lua"],
        "identity": {"sends": {"clock": true}},
        "cc_params": {"entries": [{"osc": "/a", "cc": 1, "transform_reverse": "x // 2"}]},
    }));
    doc["device"]["revision"] = json!("2");
    assert_eq!(osd::removed_by_convert(&doc.to_string(), Kind::Device).unwrap(), Vec::<String>::new());
}

#[test]
fn a_maker_profile_of_0_7_keeps_identity_sends() {
    let profile = json!({"$schema": "https://w3id.org/osd/0.7/profile.schema.json", "identity": {"reply_text": "acme", "sends": {"clock": true}}});
    let d = osd::read(&profile.to_string(), Kind::Profile).unwrap_or_else(|f| panic!("{f}"));
    assert_eq!(serde_json::from_str::<Value>(&osd::write(&d)).unwrap(), profile);
}

fn catalogue(files: Vec<(&str, Value)>) -> BTreeMap<String, String> {
    files.into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

#[test]
fn a_resolved_device_of_0_7_keeps_its_revision_sends_and_reverse_transform() {
    let mut driver = kept().remove(0).1;
    driver["device"]["revision"] = json!("3");
    driver["identity"] = json!({"reply": [240, 126, "any", 6, 2], "sends": {"clock": true}});
    let files = catalogue(vec![("acme/a", driver.clone())]);
    let r = osd::resolve("acme/a", &files).unwrap_or_else(|f| panic!("{f}"));
    assert_eq!(r.capabilities, vec![Capability::Lua]);
    let out: Value = serde_json::from_str(&osd::write(&osd::Descriptor::Device(Box::new(r.device)))).unwrap();
    assert_eq!(out["device"]["revision"], "3");
    assert_eq!(out["identity"]["sends"], json!({"clock": true}));
    assert_eq!(out["cc_params"]["entries"][0]["transform_reverse"], "x // 2");
}

#[test]
fn the_revision_of_a_0_7_file_with_midi_of_is_an_identity_key_it_keeps_over_its_target() {
    let mut file = device(D07, json!({"midi_of": "acme/b"}));
    file["device"]["revision"] = json!("2");
    let mut target = device(D07, json!({"cc_params": {"entries": [{"osc": "/x", "ways": [{"ctrlType": "cc", "ctrlIndex": [1]}]}]}}));
    target["device"]["revision"] = json!("1");
    let files = catalogue(vec![("acme/a", file), ("acme/b", target)]);
    let r = osd::resolve("acme/a", &files).unwrap_or_else(|f| panic!("{f}"));
    assert_eq!(r.device.device.revision.as_deref(), Some("2"));
}

// ---- the text and the cases ----

fn text(path: &str) -> String {
    std::fs::read_to_string(common::repo().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The first sentence of the line that starts with `start`.
fn sentence(text: &str, start: &str) -> String {
    let line = text.lines().find(|l| l.starts_with(start)).unwrap_or_else(|| panic!("no line starts with {start:?}"));
    line.split(". ").next().unwrap().to_string()
}

#[test]
fn the_text_of_0_7_says_the_four_fields_it_removes_and_none_of_the_kept_three() {
    let spec = text("spec/0.7.md");
    for (start, what) in [("0.7 removes ", "section 5.3.2"), ("- **The removed fields**", "Annex A")] {
        let said = sentence(&spec, start);
        for field in ["transport.rate_limit_hz", "sysex.footer", "midi_out.note_offset", "sources[].imported_at"] {
            assert!(said.contains(field), "{what} does not say it removes {field}: {said}");
        }
        for field in ["transform_reverse", "device.revision", "identity.sends"] {
            assert!(!said.contains(field), "{what} still says it removes {field}: {said}");
        }
        assert!(!said.contains("seven"), "{what} counts seven fields: {said}");
    }
}

#[test]
fn the_text_of_0_7_gives_revision_back_to_the_identity_keys_of_a_midi_of_file() {
    let spec = text("spec/0.7.md");
    let at = spec.find("The identity keys are the keys of `device`").expect("23.4 gives the identity keys");
    let section: String = spec[at..].lines().take(6).collect::<Vec<_>>().join("\n");
    assert!(!section.contains("device.revision` is removed"), "23.4 still says revision is removed:\n{section}");
    assert!(!section.contains("the four keys, and `revision` does not count"), "23.4 still says a 0.6 revision does not count:\n{section}");
    assert!(section.contains("`revision`"), "{section}");
}

#[test]
fn the_proposal_0008_says_the_decision_of_2026_12_02_and_stays_a_draft() {
    let proposal = text("spec/proposals/0008-what-0-7-removes-and-what-changes-form.md");
    assert!(proposal.contains("2026-12-02"), "the proposal does not date the owner's decision");
    assert!(proposal.lines().any(|l| l.trim() == "- State: `draft`"), "the state is not draft");
}

#[test]
fn the_cases_of_the_kept_fields_exist_and_no_case_of_0_7_refuses_them_any_more() {
    let root = common::repo().join("conformance/0.7");
    for case in [
        "read/device-revision-accepted",
        "read/identity-sends-accepted",
        "read/transform-reverse-accepted",
        "read/params-transform-reverse-accepted",
        "convert/removed-fields-dropped",
        "convert/transport-rate-limit-dropped",
        "convert/sysex-footer-dropped",
        "convert/midi-out-note-offset-dropped",
        "resolve/midi-of-0-6-file-revision-kept",
    ] {
        assert!(root.join(case).join("case.json").is_file(), "{case}");
    }
    for gone in [
        "read/device-revision-refused",
        "read/identity-sends-refused",
        "read/transform-reverse-refused",
        "read/params-transform-reverse-refused",
        "convert/reverse-only-lua-capability-dropped",
        "convert/params-reverse-only-lua-capability-dropped",
        "resolve/midi-of-0-6-file-revision-ignored",
        "resolve/profile-0-7-drops-the-lua-only-a-removed-field-required",
    ] {
        assert!(!root.join(gone).exists(), "{gone} still says 0.7 removes a field it keeps");
    }
}
