//! An export that loses the bytes of the product in the SysEx header names them at
//! `/device/sysex_product_id`, whatever the version of the descriptor read (as
//! `/identity/manufacturerId`).

use crate::common::{device_from, resolved};
use osd_formats::{export, Format};
use serde_json::{json, Value};

const LOSING: [Format; 5] = [Format::MidiCsv, Format::MidiTriggersCsv, Format::ElectraOne, Format::Midnam, Format::OscQuery];

fn device(version: &str, key: Option<&str>) -> Value {
    let entry = if version == "0.7" {
        json!({"osc": "/a", "ways": [{"ctrlType": "cc", "ctrlIndex": [74]}]})
    } else {
        json!({"osc": "/a", "cc": 74})
    };
    let mut doc = json!({
        "device": {"name": "Trundler", "osc_prefix": "/trundler"},
        "cc_params": {"entries": [entry]},
        "triggers": {"entries": [{"osc": "/kick", "sound": "Kick", "note_range": [36, 36]}]},
    });
    if version != "0.4" {
        doc["$schema"] = json!(format!("https://w3id.org/osd/{version}/device.schema.json"));
    }
    let sources = if version == "0.7" { "sources" } else { "_sources" };
    doc[sources] = json!([{"type": "vendor-doc", "url": "https://example.org/d", "license": "CC0-1.0"}]);
    if let Some(key) = key {
        doc["device"][key] = json!([16]);
    }
    doc
}

/// The places of the losses of the export that speak of the product bytes, under either name.
fn product_places(doc: &Value, format: Format) -> Vec<String> {
    let out = export(&resolved(device_from(&doc.to_string())), format).unwrap_or_else(|f| panic!("{}: {f}", format.name()));
    out.lost.iter().map(|l| l.place.clone()).filter(|p| p.contains("device_id") || p.contains("sysex_product_id")).collect()
}

#[test]
fn every_export_that_loses_the_product_bytes_names_them_at_sysex_product_id_for_every_version() {
    for version in ["0.4", "0.5", "0.6", "0.7"] {
        let key = if version == "0.7" { "sysex_product_id" } else { "device_id" };
        for format in LOSING {
            assert_eq!(product_places(&device(version, Some(key)), format), ["/device/sysex_product_id"], "{version} {}", format.name());
        }
    }
}

#[test]
fn a_device_without_product_bytes_loses_none() {
    for version in ["0.6", "0.7"] {
        for format in LOSING {
            assert!(product_places(&device(version, None), format).is_empty(), "{version} {}", format.name());
        }
    }
}
