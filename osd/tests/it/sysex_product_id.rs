// @lit spec/0.7.md spec/proposals/** schemas/0.4/** schemas/0.5/** schemas/0.6/** schemas/0.7/** osd/docs/INTERFACE.md conformance/0.7/**
//! The bytes that name the product in the SysEx header are `device.sysex_product_id` from 0.7;
//! `device.device_id` is their name before 0.7. `identity.device_id` and the frame element
//! `{"device_id": true}` stay the unit number of MIDI.

use crate::common;

use osd::{FaultKind, Kind, Version};
use serde_json::{json, Value};

const D07: &str = "https://w3id.org/osd/0.7/device.schema.json";
/// The versions before 0.7; a 0.4 file carries no `$schema`.
const BEFORE: [&str; 3] = ["0.4", "0.5", "0.6"];

fn device_of(version: &str, device: Value, extra: Value) -> Value {
    let mut doc = json!({"device": {"name": "Synth", "osc_prefix": "/synth"}});
    if version != "0.4" {
        doc["$schema"] = json!(format!("https://w3id.org/osd/{version}/device.schema.json"));
    }
    for (k, v) in device.as_object().unwrap() {
        doc["device"][k] = v.clone();
    }
    for (k, v) in extra.as_object().unwrap() {
        doc[k] = v.clone();
    }
    doc
}

fn d07(device: Value) -> Value {
    device_of("0.7", device, json!({}))
}

/// A file alone, and a file with `midi_of`, without and with an `identity` block.
fn links() -> [Value; 3] {
    [
        json!({}),
        json!({"midi_of": "acme/b"}),
        json!({"midi_of": "acme/b", "identity": {"reply": [240, 126, "any", 6, 2]}}),
    ]
}

fn read_device(d: &Value) -> osd::Device {
    match osd::read(&d.to_string(), Kind::Device).unwrap_or_else(|f| panic!("{d}: {f}")) {
        osd::Descriptor::Device(d) => *d,
        _ => panic!("not a device"),
    }
}

fn written(d: &Value) -> Value {
    serde_json::from_str(&osd::write(&osd::Descriptor::Device(Box::new(read_device(d))))).unwrap()
}

fn refused(d: &Value) -> (FaultKind, String) {
    let f = osd::read(&d.to_string(), Kind::Device).expect_err(&format!("refused: {d}"));
    (f.kind, f.pointer)
}

fn converted(d: &Value) -> Value {
    let out = osd::convert_to(&d.to_string(), Kind::Device, Version::V0_7).unwrap_or_else(|f| panic!("{d}: {f}"));
    serde_json::from_str(&out).unwrap()
}

fn schema_accepts(version: &str, d: &Value) -> bool {
    common::Schemas::load(version).errors(Kind::Device, d).is_empty()
}

fn product_ids() -> [Value; 5] {
    [json!([]), json!([0]), json!([117]), json!([127, 0, 3]), json!([5, 4, 3, 2, 1, 0, 1, 2])]
}

// ---- reading 0.7

#[test]
fn a_0_7_device_reads_and_writes_back_sysex_product_id_as_it_is() {
    for bytes in product_ids() {
        let doc = d07(json!({"sysex_product_id": bytes}));
        assert_eq!(written(&doc), doc);
        assert!(schema_accepts("0.7", &doc), "{doc}");
    }
}

#[test]
fn a_midi_of_file_of_0_7_reads_and_writes_back_sysex_product_id() {
    for link in links() {
        let doc = device_of("0.7", json!({"sysex_product_id": [117, 2]}), link);
        assert_eq!(written(&doc), doc);
        assert!(schema_accepts("0.7", &doc), "{doc}");
    }
}

#[test]
fn a_0_7_device_without_sysex_product_id_gets_none() {
    let doc = d07(json!({}));
    assert_eq!(written(&doc), doc);
}

#[test]
fn a_sysex_product_id_that_is_not_a_list_of_bytes_from_0_to_127_is_a_bad_value_at_the_field() {
    for bad in [json!([128]), json!([0, 255]), json!([-1]), json!([1.5]), json!(["1"]), json!([[1]]), json!([null]), json!(66), json!("42"), json!({}), json!(true), json!(null)] {
        let doc = d07(json!({"sysex_product_id": bad}));
        let (kind, pointer) = refused(&doc);
        assert_eq!(kind, FaultKind::BadValue, "{doc}");
        let at = "/device/sysex_product_id";
        assert!(pointer == at || pointer.starts_with(&format!("{at}/")), "{doc}: {pointer}");
        assert!(!schema_accepts("0.7", &doc), "the schema accepts {doc}");
    }
}

// ---- device_id is no field of 0.7

#[test]
fn a_0_7_device_or_midi_of_file_refuses_device_device_id_whatever_its_value() {
    let want = (FaultKind::UnknownField, "/device/device_id".to_string());
    for value in [json!([66]), json!([]), json!(null), json!(0), json!("x"), json!({}), json!([200])] {
        for link in links() {
            let doc = device_of("0.7", json!({"device_id": value}), link);
            assert_eq!(refused(&doc), want, "{doc}");
            let f = osd::read_as(&doc.to_string(), Kind::Device, Version::V0_7).expect_err("refused");
            assert_eq!((f.kind, f.pointer), want, "{doc}");
            assert!(!schema_accepts("0.7", &doc), "the schema accepts {doc}");
        }
    }
}

#[test]
fn device_id_is_no_alias_beside_sysex_product_id() {
    let doc = d07(json!({"sysex_product_id": [66], "device_id": [66]}));
    assert_eq!(refused(&doc), (FaultKind::UnknownField, "/device/device_id".to_string()));
}

#[test]
fn a_0_7_device_keeps_a_note_named_device_id() {
    for link in links() {
        let doc = device_of("0.7", json!({"_device_id": [66]}), link);
        assert_eq!(written(&doc), doc);
        assert!(schema_accepts("0.7", &doc), "{doc}");
    }
}

// ---- before 0.7

#[test]
fn a_text_before_0_7_reads_and_writes_back_device_id_under_its_name() {
    for v in BEFORE {
        for bytes in product_ids() {
            let doc = device_of(v, json!({"device_id": bytes}), json!({}));
            assert_eq!(written(&doc), doc, "{v}");
            assert!(schema_accepts(v, &doc), "{doc}");
        }
    }
}

#[test]
fn a_text_before_0_7_faults_a_bad_device_id_at_its_own_pointer() {
    for v in BEFORE {
        for bad in [json!([128]), json!(66), json!("42")] {
            let (kind, pointer) = refused(&device_of(v, json!({"device_id": bad}), json!({})));
            assert_eq!(kind, FaultKind::BadValue, "{v} {bad}");
            assert!(pointer == "/device/device_id" || pointer.starts_with("/device/device_id/"), "{v} {bad}: {pointer}");
        }
    }
}

#[test]
fn a_text_before_0_7_refuses_sysex_product_id_as_an_unknown_field() {
    for v in BEFORE {
        for value in [json!([66]), json!([]), json!(null)] {
            let doc = device_of(v, json!({"sysex_product_id": value}), json!({}));
            assert_eq!(refused(&doc), (FaultKind::UnknownField, "/device/sysex_product_id".to_string()), "{doc}");
            assert!(!schema_accepts(v, &doc), "the schema accepts {doc}");
        }
    }
}

// ---- conversion

#[test]
fn the_conversion_to_0_7_renames_device_id_with_the_same_bytes_in_the_same_order() {
    for v in BEFORE {
        for bytes in product_ids() {
            for link in links() {
                let doc = device_of(v, json!({"device_id": bytes}), link);
                let out = converted(&doc);
                assert_eq!(out["device"], json!({"name": "Synth", "osc_prefix": "/synth", "sysex_product_id": bytes}), "{doc}: {out}");
                assert_eq!(out.get("identity"), doc.get("identity"), "{doc}: {out}");
                assert_eq!(converted(&out), out, "converting again changes it");
                assert_eq!(written(&out), out);
                assert!(schema_accepts("0.7", &out), "{out}");
            }
        }
    }
}

#[test]
fn the_conversion_renames_device_id_beside_the_move_of_the_manufacturer_id() {
    for v in BEFORE {
        for link in links() {
            let doc = device_of(v, json!({"manufacturer_id": [66], "device_id": [117]}), link);
            let out = converted(&doc);
            assert_eq!(out["device"]["sysex_product_id"], json!([117]), "{out}");
            assert!(out["device"].get("device_id").is_none() && out["device"].get("_device_id").is_none(), "{out}");
        }
    }
}

#[test]
fn the_conversion_gives_a_file_without_device_id_no_product_id() {
    for v in BEFORE {
        for link in links() {
            let out = converted(&device_of(v, json!({}), link));
            assert_eq!(out["device"], json!({"name": "Synth", "osc_prefix": "/synth"}), "{out}");
        }
    }
}

#[test]
fn the_conversion_keeps_a_note_named_device_id_as_it_is() {
    let out = converted(&device_of("0.6", json!({"_device_id": [1], "device_id": [2]}), json!({})));
    assert_eq!(out["device"]["_device_id"], json!([1]), "{out}");
    assert_eq!(out["device"]["sysex_product_id"], json!([2]), "{out}");
}

// ---- the unit number

#[test]
fn identity_device_id_and_the_frame_element_keep_their_name_in_0_7() {
    let extra = json!({
        "identity": {"device_id": {"default": 16, "min": 0, "max": 31}},
        "commands": [{"osc": "/dump", "frame": [240, 66, {"device_id": true}, 117, 247]}],
    });
    let doc = device_of("0.7", json!({"sysex_product_id": [117]}), extra.clone());
    assert_eq!(written(&doc), doc);
    assert!(schema_accepts("0.7", &doc), "{doc}");
    let out = converted(&device_of("0.6", json!({"device_id": [117]}), extra.clone()));
    assert_eq!(out["identity"], extra["identity"], "{out}");
    assert_eq!(out["commands"], extra["commands"], "{out}");
}

// ---- the type the reader publishes

/// The `Debug` text of the `DeviceInfo` read from `doc`: the names of its public fields.
fn device_info(doc: &Value) -> String {
    format!("{:?}", read_device(doc).device)
}

#[test]
fn the_device_info_of_every_version_publishes_the_bytes_as_sysex_product_id_and_no_device_id() {
    let mut docs = vec![d07(json!({"sysex_product_id": [117, 3]}))];
    docs.extend(BEFORE.map(|v| device_of(v, json!({"device_id": [117, 3]}), json!({}))));
    for doc in docs {
        let info = device_info(&doc);
        assert!(info.contains("sysex_product_id: Some([117, 3])"), "{doc}: {info}");
        assert!(!info.contains(" device_id:"), "{doc}: {info}");
    }
}

#[test]
fn the_interface_publishes_sysex_product_id_and_its_refusals_by_version() {
    let text = std::fs::read_to_string(common::repo().join("osd/docs/INTERFACE.md")).unwrap();
    let row = text
        .lines()
        .find(|l| l.contains("`DeviceInfo.sysex_product_id`"))
        .expect("a line of INTERFACE.md for `DeviceInfo.sysex_product_id`");
    for pointer in ["`/device/sysex_product_id`", "`/device/device_id`"] {
        assert!(row.contains(pointer), "no {pointer} in: {row}");
    }
}

// ---- the text, the schema, the cases and the proposal

fn text_of(path: &str) -> String {
    std::fs::read_to_string(common::repo().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn section_of_the_changes_of_form() -> String {
    let spec = text_of("spec/0.7.md");
    let from = spec.find("### 5.3.5 ").expect("5.3.5");
    let rest = &spec[from..];
    rest[..rest.find("### 5.3.6 ").expect("5.3.6")].to_string()
}

const CASES: [&str; 3] = [
    "0.7/convert/device-id-becomes-sysex-product-id",
    "0.7/read/device-id-refused",
    "0.7/read/sysex-product-id-accepted",
];

#[test]
fn the_section_of_the_changes_of_form_defines_sysex_product_id_and_names_its_cases() {
    let section = section_of_the_changes_of_form();
    for part in ["`device.sysex_product_id`", "`device.device_id`", "SysEx header", "`identity.manufacturerId`", "`sysex.header`", "`identity.device_id`", "`UnknownField`"] {
        assert!(section.contains(part), "5.3.5 does not say {part}");
    }
    assert!(!section.contains("`device.device_id` stays in `device`"));
    let cases = section.lines().filter(|l| l.starts_with("Cases:")).collect::<Vec<_>>().join(" ");
    for case in CASES {
        assert!(common::repo().join("conformance").join(case).join("case.json").is_file(), "{case}");
        assert!(cases.contains(&format!("`{case}`")), "5.3.5 does not name {case}");
    }
}

#[test]
fn the_0_7_schema_describes_sysex_product_id_by_the_sysex_header_and_has_no_device_id() {
    let schema: Value = serde_json::from_str(&text_of("schemas/0.7/device.schema.json")).unwrap();
    let properties = &schema["$defs"]["device"]["properties"];
    assert!(properties.get("device_id").is_none(), "{properties}");
    let description = properties["sysex_product_id"]["description"].as_str().expect("a description of sysex_product_id");
    assert!(description.contains("SysEx header"), "{description}");
}

#[test]
fn a_proposal_for_0_7_carries_the_rename_and_cites_what_it_replaces() {
    let proposals: Vec<String> = std::fs::read_dir(common::repo().join("spec/proposals"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|name| !name.starts_with("0005-") && !name.starts_with("0008-"))
        .map(|name| text_of(&format!("spec/proposals/{name}")))
        .filter(|text| text.contains("device.sysex_product_id"))
        .collect();
    assert_eq!(proposals.len(), 1, "one proposal carries the rename");
    let text = &proposals[0];
    for part in ["## Status", "- State: ", "## What it changes", "## Why", "## The change", "## What a reference does", "## Objections", "0.7", "2026-12-01", "0005", "0008", "device.device_id"] {
        assert!(text.contains(part), "the proposal does not say {part:?}");
    }
}

#[test]
fn the_version_of_the_suite_rose_by_a_minor_number_for_the_cases_of_the_product_id() {
    let text = text_of("conformance/VERSION");
    let mut parts = text.trim().split('.').map(|p| p.parse::<u32>().unwrap());
    assert!((parts.next().unwrap(), parts.next().unwrap()) >= (1, 27), "{text}");
}

#[test]
fn the_new_cases_show_the_refusal_the_acceptance_and_the_rename() {
    let file = |case: &str, f: &str| -> Value { serde_json::from_str(&text_of(&format!("conformance/{case}/{f}"))).unwrap() };
    let [convert, refusal, accepted] = CASES;
    assert_eq!(file(refusal, "case.json")["fault"], json!({"kind": "UnknownField", "pointer": "/device/device_id"}));
    assert_eq!(file(accepted, "case.json")["result"], file(accepted, "descriptor.json"));
    assert!(file(accepted, "descriptor.json")["device"]["sysex_product_id"].is_array());
    let (from, to) = (file(convert, "descriptor.json"), file(convert, "case.json"));
    assert!(from["device"]["device_id"].is_array(), "{from}");
    assert_eq!(to["result"]["device"]["sysex_product_id"], from["device"]["device_id"]);
    assert!(to["result"]["device"].get("device_id").is_none(), "{to}");
    assert_eq!(D07, to["result"]["$schema"]);
}
