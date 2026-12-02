//! The chain of `osd` says, for a text before 0.7, the pointers of the fields it removes
//! (`removed_by_convert`), said in the text given and not in the converted text: the three fields
//! 0.7 removes (`transport.rate_limit_hz`, `sysex.footer`, `midi_out.note_offset`), never `transform_reverse`,
//! `device.revision` or `identity.sends` (kept), never the `imported_at` of a source (kept as the note `_imported_at`), and a text
//! converted as it was before.

use osd::{Kind, Version};
use serde_json::{json, Value};

fn document(version: &str, blocks: Value) -> Value {
    let mut doc = json!({
        "_sources": [{"type": "community-re", "url": "https://example.org/x", "license": "CC0-1.0", "imported_at": "2025-06-07"}],
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
    });
    if version != "0.4" {
        doc["$schema"] = json!(format!("https://w3id.org/osd/{version}/device.schema.json"));
    }
    if version != "0.4" && blocks.to_string().contains("\"transform") {
        doc["capabilities"] = json!(["lua"]);
    }
    for (key, block) in blocks.as_object().unwrap() {
        doc[key] = block.clone();
    }
    doc
}

fn removed(doc: &Value) -> Vec<String> {
    let mut out = osd::removed_by_convert(&doc.to_string(), Kind::Device).unwrap_or_else(|f| panic!("{f}\n{doc}"));
    out.sort();
    out
}

#[test]
fn a_reverse_transform_is_kept_through_a_grouping_and_never_said_removed() {
    for version in ["0.4", "0.5"] {
        let doc = document(version, json!({"cc_params": {"entries": [
            {"osc": "/a", "cc": 74}, {"osc": "/b", "cc": 74}, {"osc": "/c", "cc": 7, "transform": "x * 2", "transform_reverse": "x // 2"}]}}));
        let converted: Value = serde_json::from_str(&osd::convert_to(&doc.to_string(), Kind::Device, Version::V0_7).unwrap()).unwrap();
        assert_eq!(converted["cc_params"]["entries"].as_array().unwrap().len(), 2, "{version}: the grouping changes the ranks");
        assert_eq!(converted["cc_params"]["entries"][1]["transform_reverse"], "x // 2", "{version}: {converted}");
        assert_eq!(removed(&doc), Vec::<String>::new(), "{version}");
    }
}

#[test]
fn each_field_0_7_removes_is_listed_at_its_pointer_and_the_kept_ones_and_the_date_of_a_source_are_not() {
    for version in ["0.4", "0.5", "0.6"] {
        let doc = document(version, json!({
            "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler", "revision": "r2", "transport": {"kind": "midi", "rate_limit_hz": 10}},
            "sysex": {"header": [240], "footer": [247]},
            "midi_out": {"default_channel": 1, "note_offset": 2},
            "identity": {"sends": {"clock": true}},
            "cc_params": {"entries": [{"osc": "/a", "cc": 74, "transform": "x", "transform_reverse": "x"}]},
            "params": {"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7", "entries": [{"osc": "/p", "id": 3, "transform": "x", "transform_reverse": "x"}]},
        }));
        let mut want = vec!["/device/transport/rate_limit_hz", "/midi_out/note_offset", "/sysex/footer"];
        want.sort();
        assert_eq!(removed(&doc), want, "{version}");
    }
}

#[test]
fn a_text_that_carries_none_of_them_removes_nothing() {
    for version in ["0.4", "0.5", "0.6"] {
        assert_eq!(removed(&document(version, json!({"cc_params": {"entries": [{"osc": "/a", "cc": 74}]}}))), Vec::<String>::new(), "{version}");
    }
}

#[test]
fn a_text_of_0_7_removes_nothing() {
    let doc = json!({"$schema": "https://w3id.org/osd/0.7/device.schema.json", "device": {"name": "T", "osc_prefix": "/t"}});
    assert_eq!(removed(&doc), Vec::<String>::new());
}

#[test]
fn the_text_converted_is_the_same_whether_or_not_the_removed_are_asked() {
    let doc = document("0.6", json!({"device": {"name": "T", "osc_prefix": "/t", "revision": "r"}, "sysex": {"header": [240], "footer": [247]}}));
    let converted = osd::convert_to(&doc.to_string(), Kind::Device, Version::V0_7).unwrap();
    assert!(converted.contains("\"revision\""), "{converted}");
    assert!(!converted.contains("footer"), "{converted}");
    assert_eq!(removed(&doc), ["/sysex/footer"]);
    assert_eq!(osd::convert_to(&doc.to_string(), Kind::Device, Version::V0_7).unwrap(), converted);
}

#[test]
fn a_text_the_chain_refuses_is_a_fault() {
    assert!(osd::removed_by_convert("{", Kind::Device).is_err());
}
