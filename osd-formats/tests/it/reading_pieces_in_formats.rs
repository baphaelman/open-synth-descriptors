//! The readings of a control, whatever pieces they write (`spec/0.7.md` 5.3.6), in the exports and
//! in the imports that add to a base: carried or named as a loss, never written in the place of the
//! ways and values of the entry, kept as written, and no way of a reading claims a message.

use crate::common::fields::{held, written};
use crate::common::{csv, device_from, entries, knobkraft, midnam, resolved, row, source};
use osd_formats::{export, import_into, Format, Loss};
use serde_json::{json, Value};

const AT: &str = "/cc_params/entries/0/readings";
const PAT: &str = "/params/entries/0/readings";

fn sources() -> Value {
    json!([{"id": "bench", "type": "hardware-verified", "title": "Bench", "url": "https://example.org/b", "license": "CC0-1.0"}])
}

/// The readings that write no key of this version, and those that write them all.
fn plain() -> Value {
    json!([{"firmware": "1.0", "source": "bench"}])
}

fn pieces(way: Value) -> Value {
    json!([{"firmware": "1.0", "source": "bench", "locator": {"page": "42", "_p": "n"},
        "ways": [way], "values": [{"value": 5, "title": "Zedvalue"}]}])
}

fn cc_entry(osc: &str, number: u8, readings: Option<Value>) -> Value {
    let mut e = json!({"osc": osc, "title": "Wave", "ways": [{"ctrlType": "cc", "ctrlIndex": [number]}],
        "values": [{"value": 0, "title": "Sine"}]});
    if let Some(r) = readings {
        e["readings"] = r;
    }
    e
}

fn param_entry(readings: Option<Value>) -> Value {
    let mut e = json!({"osc": "/p", "title": "Shape", "ways": [{"ctrlType": "sysex", "id": 5}]});
    if let Some(r) = readings {
        e["readings"] = r;
    }
    e
}

/// Two controls and one parameter with readings, or none of them.
fn blocks(readings: Option<&dyn Fn(Value) -> Value>) -> Value {
    let cc = |n: u8| readings.map(|f| f(json!({"ctrlType": "cc", "ctrlIndex": [n]})));
    let sysex = readings.map(|f| f(json!({"ctrlType": "sysex", "id": 99})));
    json!({"sources": sources(),
        "cc_params": {"channel": 0, "entries": [cc_entry("/a", 70, cc(110)), cc_entry("/b", 71, cc(111))]},
        "params": {"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7", "entries": [param_entry(sysex)]}})
}

fn device(format: Format, blocks: Value) -> osd::Resolved {
    match format {
        Format::Knobkraft => knobkraft::device(blocks),
        _ => midnam::device_with(blocks),
    }
}

fn lost(format: Format, d: &osd::Resolved) -> (String, Vec<Loss>) {
    let t = export(d, format).unwrap_or_else(|f| panic!("{format:?}: {f}"));
    (t.value, t.lost)
}

#[test]
fn the_midnam_and_knobkraft_exports_name_the_readings_of_each_control_that_has_some() {
    for format in [Format::Midnam, Format::Knobkraft] {
        for build in [&(|_| plain()) as &dyn Fn(Value) -> Value, &pieces] {
            let (_, losses) = lost(format, &device(format, blocks(Some(build))));
            for n in 0..2 {
                let at = format!("/cc_params/entries/{n}/readings");
                assert_eq!(losses.iter().filter(|l| l.place == at && !l.reason.is_empty()).count(), 1, "{format:?}: {at}: {losses:?}");
            }
        }
    }
}

#[test]
fn the_midnam_and_knobkraft_exports_cover_the_readings_of_each_parameter_that_has_some() {
    for build in [&(|_| plain()) as &dyn Fn(Value) -> Value, &pieces] {
        let (_, losses) = lost(Format::Knobkraft, &device(Format::Knobkraft, blocks(Some(build))));
        assert!(losses.iter().any(|l| l.place == PAT && !l.reason.is_empty()), "KnobKraft: {PAT}: {losses:?}");
        let (_, losses) = lost(Format::Midnam, &device(Format::Midnam, blocks(Some(build))));
        assert!(losses.iter().any(|l| l.place == "/params/entries/0" && !l.reason.is_empty()), "MIDNAM: {losses:?}");
    }
}

#[test]
fn a_control_without_readings_gets_no_loss_for_them() {
    for format in [Format::Midnam, Format::Knobkraft] {
        let (_, losses) = lost(format, &device(format, blocks(None)));
        assert!(!losses.iter().any(|l| l.place.ends_with("/readings")), "{format:?}: {losses:?}");
    }
}

#[test]
fn every_export_covers_the_readings_of_a_control_and_a_parameter_with_ways_and_values() {
    for format in Format::ALL {
        let d = device(format, blocks(Some(&pieces)));
        let Ok(out) = export(&d, format) else { continue };
        for at in [AT, "/cc_params/entries/1/readings", PAT] {
            assert!(held(&out.lost, at), "{format:?}: no loss covers {at}: {:?}", out.lost);
        }
    }
}

#[test]
fn no_export_writes_a_way_or_a_named_value_of_a_reading_in_the_place_of_those_of_the_entry() {
    for format in Format::ALL {
        let with = device(format, blocks(Some(&pieces)));
        let without = device(format, blocks(None));
        let (Ok(with), Ok(without)) = (export(&with, format), export(&without, format)) else { continue };
        assert_eq!(with.value, without.value, "{format:?}");
        assert!(!with.value.contains("Zedvalue"), "{format:?}:\n{}", with.value);
    }
}

#[test]
fn the_knobkraft_loss_of_the_readings_names_no_state_of_a_reading() {
    let (_, losses) = lost(Format::Knobkraft, &device(Format::Knobkraft, blocks(Some(&pieces))));
    let reasons: Vec<&str> = losses.iter().filter(|l| l.place.ends_with("/readings")).map(|l| l.reason.as_str()).collect();
    assert_eq!(reasons.len(), 3, "{losses:?}");
    for reason in reasons {
        assert!(reason.contains("source") && !reason.contains("state"), "{reason}");
    }
}

#[test]
fn the_pages_of_the_knobkraft_and_midnam_formats_name_no_state_of_a_reading() {
    let pages = [
        ("knobkraft", include_str!("../../docs/knobkraft.md")),
        ("midnam", include_str!("../../docs/midnam.md")),
    ];
    for (name, page) in pages {
        let lines: Vec<&str> = page.lines().filter(|l| l.contains("/cc_params/entries/N/readings")).collect();
        assert!(!lines.is_empty(), "{name}");
        for line in lines {
            assert!(line.contains("source") && !line.contains("state"), "{name}: {line}");
        }
    }
}

// ---- adding to a base

fn base(readings: Value) -> osd::Device {
    device_from(
        &json!({"$schema": "https://w3id.org/osd/0.7/device.schema.json", "sources": sources(),
            "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
            "cc_params": {"entries": [cc_entry("/a", 70, Some(readings))]}})
        .to_string(),
    )
}

#[test]
fn adding_to_a_base_keeps_the_readings_of_its_controls_as_written_and_claims_no_way_of_a_reading() {
    let readings = pieces(json!({"ctrlType": "cc", "ctrlIndex": [110], "_w": 1}));
    let base = base(readings.clone());
    let before = entries(&base);
    let text = csv(&[row(&[("manufacturer", "Lofty"), ("device", "Trundler"), ("parameter_name", "Added"), ("cc_msb", "110")])]);
    let t = import_into(base, &text, Format::MidiCsv, &source()).unwrap_or_else(|f| panic!("{f}"));
    let after = entries(&t.value);
    assert_eq!(after.len(), 2, "the row on a message only a reading names adds its control: {:?}", t.lost);
    assert_eq!(after[..1], before[..]);
    let doc = written(&t.value);
    assert_eq!(doc["cc_params"]["entries"][0]["readings"], readings);
    let text = doc.to_string();
    osd::read(&text, osd::Kind::Device).unwrap_or_else(|f| panic!("the reader refuses the result: {f}\n{text}"));
}

#[test]
fn an_import_writes_no_ways_values_or_locator_of_a_reading() {
    let text = csv(&[row(&[("manufacturer", "Lofty"), ("device", "Trundler"), ("parameter_name", "Added"), ("cc_msb", "110")])]);
    let t = import_into(base(plain()), &text, Format::MidiCsv, &source()).unwrap_or_else(|f| panic!("{f}"));
    let doc = written(&t.value);
    let added = &doc["cc_params"]["entries"][1];
    assert!(added.get("readings").is_none(), "{added}");
    assert_eq!(doc["cc_params"]["entries"][0]["readings"], plain());
    assert_eq!(resolved(t.value).device.cc_params.unwrap().entries.len(), 2);
}
