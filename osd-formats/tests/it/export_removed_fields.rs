//! The export of a device before 0.7 names each field the 0.7 removes (`transport.rate_limit_hz`,
//! `sysex.footer`, `midi_out.note_offset`) as lost, at its pointer in the descriptor given, once, in
//! every export, with the reason that 0.7 no longer carries it; `device.revision`, `identity.sends` and
//! `transform_reverse`, which 0.7 keeps, are named lost at their pointer with the ordinary reason, in a
//! device of any version, whenever the export does not write them; the `imported_at` of a source goes
//! with `/sources`; a `cc_lsb` that repeats its `cc` is named with
//! that reason (osd-formats/docs/INTERFACE.md, line export).

use crate::common::{device_from, resolved};
use osd_formats::{export, Fault, Format, Loss, Translated};
use serde_json::{json, Value};

const EARLIER: [&str; 3] = ["0.4", "0.5", "0.6"];

/// The formats that write the controls of `cc_params`.
const WRITING_CONTROLS: [Format; 6] = [Format::MidiCsv, Format::ElectraOne, Format::Midnam, Format::OscQuery, Format::Midi2Controllers, Format::Deluge];

/// A device of `version` with one source (dated) and these blocks; 0.4 writes no `$schema`, and 0.5
/// and 0.6 declare the `lua` a transform requires.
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
    for (key, block) in blocks.as_object().expect("an object of blocks") {
        doc[key] = block.clone();
    }
    doc
}

fn given(doc: &Value) -> osd::Resolved {
    resolved(device_from(&doc.to_string()))
}

/// The exports that write, with their format.
fn exports(d: &osd::Resolved) -> Vec<(Format, Translated<String>)> {
    Format::ALL.into_iter().filter_map(|f| export(d, f).ok().map(|t| (f, t))).collect()
}

fn named(lost: &[Loss], place: &str) -> Vec<Loss> {
    lost.iter().filter(|l| l.place == place).cloned().collect()
}

/// Every export that writes names `pointer` once, with a reason that says 0.7 no longer carries it.
#[track_caller]
fn each_export_names_once(d: &osd::Resolved, version: &str, pointers: &[&str]) {
    names_once(d, version, pointers, true);
}

/// Every export that writes names `pointer` once, with the ordinary reason of a field it does not
/// write, never the reason of a field 0.7 removes.
#[track_caller]
fn each_export_names_once_as_kept(d: &osd::Resolved, version: &str, pointers: &[&str]) {
    names_once(d, version, pointers, false);
}

#[track_caller]
fn names_once(d: &osd::Resolved, version: &str, pointers: &[&str], removed: bool) {
    let all = exports(d);
    assert!(all.len() >= 6, "{version}: only {} exports write", all.len());
    for (format, t) in &all {
        for pointer in pointers {
            // A block the format loses whole (`/params`) names its fields no more.
            let block = t.lost.iter().any(|l| pointer.starts_with(&format!("{}/", l.place)));
            if block {
                continue;
            }
            let at = named(&t.lost, pointer);
            assert_eq!(at.len(), 1, "{version} {format:?}: one loss at {pointer}: {:?}", t.lost.iter().map(|l| &l.place).collect::<Vec<_>>());
            if removed {
                assert!(at[0].reason.contains("0.7"), "{version} {format:?} {pointer}: the reason says 0.7 no longer carries it: {}", at[0].reason);
            } else {
                assert!(!at[0].reason.contains("0.7") && !at[0].reason.contains("no longer"), "{version} {format:?} {pointer}: the reason is the ordinary one: {}", at[0].reason);
            }
        }
    }
}

/// The fields of a device the 0.7 removes, with the three it keeps (`device.revision`,
/// `identity.sends`), in the blocks of a device.
fn removed_blocks() -> Value {
    json!({
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler", "revision": "r2", "transport": {"kind": "midi", "rate_limit_hz": 10}},
        "sysex": {"header": [240], "footer": [247]},
        "midi_out": {"default_channel": 1, "note_offset": 2},
        "identity": {"sends": {"clock": true}},
    })
}

const REMOVED_POINTERS: [&str; 3] = ["/device/transport/rate_limit_hz", "/sysex/footer", "/midi_out/note_offset"];

const KEPT_POINTERS: [&str; 2] = ["/device/revision", "/identity/sends"];

#[test]
fn every_export_names_each_removed_field_of_a_device_before_0_7_at_its_pointer_once() {
    for version in EARLIER {
        let doc = document(version, removed_blocks());
        each_export_names_once(&given(&doc), version, &REMOVED_POINTERS);
        each_export_names_once_as_kept(&given(&doc), version, &KEPT_POINTERS);
    }
}

/// A device of 0.7 with the kept fields: a revision, what it sends, and a reverse transform on an
/// entry of each table.
fn kept_device_0_7() -> Value {
    json!({
        "$schema": "https://w3id.org/osd/0.7/device.schema.json",
        "capabilities": ["lua"],
        "sources": [{"type": "community-re", "url": "https://example.org/x", "license": "CC0-1.0"}],
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler", "revision": "r2"},
        "identity": {"sends": {"clock": true}},
        "cc_params": {"entries": [{"osc": "/a", "ways": [{"ctrlType": "cc", "ctrlIndex": [74]}], "transform": "x * 2", "transform_reverse": "x // 2"}]},
        "params": {"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7",
            "entries": [{"osc": "/p", "ways": [{"ctrlType": "sysex", "id": 3}], "transform": "x", "transform_reverse": "x"}]},
    })
}

#[test]
fn every_export_names_each_kept_field_of_a_device_of_0_7_at_its_pointer_once_with_the_ordinary_reason() {
    each_export_names_once_as_kept(
        &given(&kept_device_0_7()),
        "0.7",
        &["/device/revision", "/identity/sends", "/cc_params/entries/0/transform_reverse", "/params/entries/0/transform_reverse"],
    );
}

#[test]
fn a_kept_field_is_named_lost_at_the_same_pointer_before_0_7_and_in_0_7() {
    let in_0_7 = exports(&given(&kept_device_0_7()));
    let mut blocks = removed_blocks();
    blocks["cc_params"] = json!({"entries": [{"osc": "/a", "cc": 74, "transform": "x * 2", "transform_reverse": "x // 2"}]});
    for version in EARLIER {
        let before = exports(&given(&document(version, blocks.clone())));
        for (format, t) in &before {
            let Some((_, want)) = in_0_7.iter().find(|(f, _)| f == format) else { continue };
            for pointer in ["/device/revision", "/identity/sends", "/cc_params/entries/0/transform_reverse"] {
                assert_eq!(named(&t.lost, pointer), named(&want.lost, pointer), "{version} {format:?} {pointer}");
            }
        }
    }
}

#[test]
fn a_kept_field_a_device_does_not_carry_is_not_named_in_0_7() {
    let mut doc = kept_device_0_7();
    for key in ["identity", "params"] {
        doc.as_object_mut().unwrap().remove(key);
    }
    doc["device"].as_object_mut().unwrap().remove("revision");
    doc["cc_params"]["entries"][0].as_object_mut().unwrap().remove("transform_reverse");
    for (format, t) in exports(&given(&doc)) {
        let places: Vec<&str> = t.lost.iter().map(|l| l.place.as_str()).filter(|p| ["transform_reverse", "revision", "sends"].iter().any(|f| p.ends_with(f))).collect();
        assert!(places.is_empty(), "{format:?}: {places:?}");
    }
}

#[test]
fn every_export_names_transform_reverse_of_a_control_and_of_a_param_at_its_pointer() {
    for version in EARLIER {
        let doc = document(version, json!({
            "cc_params": {"entries": [{"osc": "/a", "cc": 74, "transform": "x * 2", "transform_reverse": "x // 2"}]},
            "params": {"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7",
                "entries": [{"osc": "/p", "id": 3, "transform": "x", "transform_reverse": "x"}]},
        }));
        each_export_names_once_as_kept(&given(&doc), version, &["/cc_params/entries/0/transform_reverse", "/params/entries/0/transform_reverse"]);
    }
}

#[test]
fn transform_reverse_of_the_third_control_is_named_at_its_rank_in_the_descriptor_given_after_a_grouping() {
    for version in ["0.4", "0.5"] {
        let doc = document(version, json!({"cc_params": {"entries": [
            {"osc": "/a", "cc": 74}, {"osc": "/b", "cc": 74}, {"osc": "/c", "cc": 7, "transform": "x * 2", "transform_reverse": "x // 2"}]}}));
        let converted = osd::convert_to(&doc.to_string(), osd::Kind::Device, osd::Version::V0_7).unwrap();
        let converted: Value = serde_json::from_str(&converted).unwrap();
        assert_eq!(converted["cc_params"]["entries"].as_array().unwrap().len(), 2, "{version}: the conversion groups the two controls of one CC");
        let d = given(&doc);
        for (format, t) in exports(&d) {
            assert_eq!(named(&t.lost, "/cc_params/entries/2/transform_reverse").len(), 1, "{version} {format:?}: {:?}", t.lost);
            assert!(named(&t.lost, "/cc_params/entries/1/transform_reverse").is_empty(), "{version} {format:?}");
        }
    }
}

#[test]
fn a_field_the_descriptor_does_not_carry_is_not_named() {
    for version in EARLIER {
        let doc = document(version, json!({"cc_params": {"entries": [{"osc": "/a", "cc": 74}]}, "sysex": {"header": [240]}}));
        for (format, t) in exports(&given(&doc)) {
            let places: Vec<&str> = t.lost.iter().map(|l| l.place.as_str()).filter(|p| ["transform_reverse", "revision", "rate_limit_hz", "footer", "note_offset", "sends"].iter().any(|f| p.ends_with(f))).collect();
            assert!(places.is_empty(), "{version} {format:?}: {places:?}");
        }
    }
}

#[test]
fn the_imported_at_of_a_source_is_lost_with_sources_and_never_named_on_its_own() {
    let doc = document("0.6", json!({"cc_params": {"entries": [{"osc": "/a", "cc": 74}]}}));
    let all = exports(&given(&doc));
    let mut without_credit = 0;
    for (format, t) in &all {
        if t.lost.iter().any(|l| l.place == "/sources") {
            without_credit += 1;
            assert!(!t.lost.iter().any(|l| l.place.contains("imported_at")), "{format:?}: {:?}", t.lost);
            assert_eq!(named(&t.lost, "/sources").len(), 1, "{format:?}");
        }
    }
    assert!(without_credit > 0, "an export that does not carry the sources loses them with their date");
}

#[test]
fn the_losses_of_a_device_before_0_7_are_those_of_its_conversion_without_the_removed_fields() {
    for version in EARLIER {
        let mut blocks = removed_blocks();
        blocks["cc_params"] = json!({"entries": [{"osc": "/a", "cc": 74, "transform": "x * 2", "transform_reverse": "x // 2"}]});
        let doc = document(version, blocks);
        let converted = osd::convert_to(&doc.to_string(), osd::Kind::Device, osd::Version::V0_7).unwrap();
        let in_0_7 = given_text(&converted);
        for format in Format::ALL {
            let (Ok(got), Ok(want)) = (export(&given(&doc), format), export(&in_0_7, format)) else { continue };
            let kept: Vec<&Loss> = got.lost.iter().filter(|l| !l.reason.contains("no longer")).collect();
            let kept: Vec<&Loss> = kept.into_iter().filter(|l| !REMOVED_POINTERS.contains(&l.place.as_str())).collect();
            assert_eq!(kept, want.lost.iter().collect::<Vec<_>>(), "{version} {format:?}");
        }
    }
}

fn given_text(text: &str) -> osd::Resolved {
    resolved(device_from(text))
}

#[test]
fn a_cc_lsb_that_repeats_its_cc_is_named_lost_at_its_field_with_that_reason() {
    for version in EARLIER {
        for n in [7, 74] {
            let doc = document(version, json!({"cc_params": {"entries": [{"osc": "/a", "cc": n, "cc_lsb": n}]}}));
            let d = given(&doc);
            for format in WRITING_CONTROLS {
                let t: Result<Translated<String>, Fault> = export(&d, format);
                let t = t.unwrap_or_else(|f| panic!("{version} {format:?}: {f}"));
                let at = named(&t.lost, "/cc_params/entries/0/cc_lsb");
                assert_eq!(at.len(), 1, "{version} {format:?} CC {n}: {:?}", t.lost);
                assert!(at[0].reason.contains("repeat"), "{version} {format:?}: the reason says the cc_lsb repeats the cc: {}", at[0].reason);
            }
        }
    }
}
