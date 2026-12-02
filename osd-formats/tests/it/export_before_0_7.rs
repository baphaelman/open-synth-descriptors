//! The export of a device of a version before 0.7: each of the eight exports reads it as its
//! conversion to 0.7 by the converter chain of `osd`, the one form an exporter reads. A message
//! not fully known stays a loss at its field of the descriptor given, and a device the chain
//! refuses is still exported, from its typed form.

use crate::common::deluge::{comments, labels_read};
use crate::common::{case_devices, device_from, resolved};
use osd_formats::{credit_to_carry, export, Fault, Format, Loss, Translated};
use serde_json::{json, Value};

/// The formats that write the controls of `cc_params`.
const WRITING_CONTROLS: [Format; 6] = [Format::MidiCsv, Format::ElectraOne, Format::Midnam, Format::OscQuery, Format::Midi2Controllers, Format::Deluge];

const EARLIER: [&str; 3] = ["0.4", "0.5", "0.6"];

/// A document of `version`: one source, a device and the blocks given. 0.4 writes no `$schema`.
fn document(version: &str, blocks: Value) -> Value {
    let mut doc = json!({
        "_sources": [{"type": "community-re", "url": "https://example.org/x", "license": "CC0-1.0"}],
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
    });
    if version != "0.4" {
        doc["$schema"] = json!(format!("https://w3id.org/osd/{version}/device.schema.json"));
    }
    for (key, block) in blocks.as_object().expect("an object of blocks") {
        doc[key] = block.clone();
    }
    doc
}

fn controls(version: &str, entries: Value) -> Value {
    document(version, json!({"cc_params": {"entries": entries}}))
}

/// A device with every kind of thing an export reads under another name or form before 0.7: the
/// texts under their `_` keys, flat CC and NRPN fields, `also`, `device_id`, a CC above 119, a
/// trigger, a program bank and a sound transfer.
fn rich(version: &str) -> Value {
    let mut cutoff = json!({"osc": "/filter/cutoff", "_name": "Cutoff", "_description": "Opens", "_usage": "0 closed", "_notes": "n",
        "section": "Filter", "cc": 74, "range": [0, 127]});
    let mut doc = document(version, json!({
        "cc_params": {"channel": 3, "entries": []},
        "triggers": {"entries": [{"osc": "/drums/kick", "sound": "Kick", "section": "Drums", "channel": 9, "note_range": [36, 38], "note": 37, "_description": "The big one"}]},
    }));
    if version == "0.6" {
        cutoff["default"] = json!(64);
        cutoff["also"] = json!([{"nrpn_msb": 1, "nrpn_lsb": 8, "value_bits": 14}]);
        doc["programs"] = json!({"banks": [{"name": "A", "size": 64}], "dump": {"kind": "request", "request": [240, 66, 48, 0, 1, 81, 16, 247]}});
        doc["sound_transfers"] = crate::common::knobkraft::base()["sound_transfers"].clone();
    }
    doc["device"]["device_id"] = json!([16]);
    let mut rate = json!({"osc": "/lfo/rate", "_name": "Rate", "nrpn_msb": 0, "nrpn_lsb": 1, "range": [0, 16383]});
    if version == "0.6" {
        rate["value_bits"] = json!(14);
    }
    doc["cc_params"]["entries"] = json!([
        cutoff,
        {"osc": "/amp/level", "_name": "Level", "section": "/amp", "cc": 7, "cc_lsb": 39},
        rate,
        {"osc": "/high", "_name": "High", "cc": 125},
    ]);
    doc
}

#[track_caller]
fn in_0_7(doc: &Value) -> osd::Resolved {
    let converted = osd::convert_to(&doc.to_string(), osd::Kind::Device, osd::Version::V0_7).unwrap_or_else(|f| panic!("the chain refuses {doc}: {f:?}"));
    resolved(device_from(&converted))
}

fn as_given(doc: &Value) -> osd::Resolved {
    resolved(device_from(&doc.to_string()))
}

#[track_caller]
fn exported(d: &osd::Resolved, format: Format) -> Translated<String> {
    export(d, format).unwrap_or_else(|f| panic!("{format:?}: {f}"))
}

fn places(lost: &[Loss]) -> Vec<&str> {
    lost.iter().map(|l| l.place.as_str()).collect()
}

/// The devices of the tests above and of the conformance cases and examples that are before 0.7,
/// that the chain converts and whose messages are all whole.
fn devices_of_whole_messages() -> Vec<(String, Value)> {
    let mut out: Vec<(String, Value)> = EARLIER.iter().map(|v| (format!("rich {v}"), rich(v))).collect();
    out.push(("0.6 a CC and an also CC".into(), controls("0.6", json!([{"osc": "/a", "cc": 74, "also": [{"cc": 71}]}]))));
    for version in ["0.4", "0.5"] {
        let grouped = controls(version, json!([{"osc": "/a", "cc": 74}, {"osc": "/b", "cc": 74}, {"osc": "/c", "cc": 7}]));
        out.push((format!("{version} two controls of one CC"), grouped));
    }
    for (name, text) in case_devices() {
        let Ok(osd::Descriptor::Device(device)) = osd::read(&text, osd::Kind::Device) else { continue };
        let whole = device.cc_params.iter().flat_map(|c| &c.entries).all(|e| e.fields_no_way_says().is_empty());
        if whole && osd::convert_to(&text, osd::Kind::Device, osd::Version::V0_7).is_ok() {
            out.push((name, serde_json::from_str(&text).unwrap()));
        }
    }
    out
}

/// The export of each device read as it is returns the text and the losses (places, reasons,
/// order), or the fault, of the export of its conversion to 0.7.
#[track_caller]
fn exports_as_its_conversion(format: Format) {
    let mut differ = Vec::new();
    let mut written = 0;
    for (name, doc) in devices_of_whole_messages() {
        let got: Result<Translated<String>, Fault> = export(&as_given(&doc), format);
        let want = export(&in_0_7(&doc), format);
        written += usize::from(want.is_ok());
        // A field the 0.7 removes is named lost by the export of the device given only.
        let removed = osd::removed_by_convert(&doc.to_string(), osd::Kind::Device).unwrap_or_default();
        let kept = |t: &Translated<String>| t.lost.iter().filter(|l| !removed.contains(&l.place)).cloned().collect::<Vec<Loss>>();
        match (&got, &want) {
            (Ok(g), Ok(w)) if g.value == w.value && kept(g) == w.lost => {}
            (Ok(g), Ok(w)) if g.value != w.value => differ.push(format!("{name}: the text\n{}\ninstead of\n{}", g.value, w.value)),
            (Ok(g), Ok(w)) => differ.push(format!("{name}: the losses {:?}\ninstead of {:?}", places(&kept(g)), places(&w.lost))),
            _ if got != want => differ.push(format!("{name}: {:?} instead of {:?}", got.err(), want.err())),
            _ => {}
        }
    }
    assert!(written > 0, "{format:?}: no device is written");
    assert!(differ.is_empty(), "{format:?}: {} device(s) differ; the first:\n{}", differ.len(), differ[0]);
}

#[test]
fn the_midi_csv_export_of_a_device_before_0_7_is_that_of_its_conversion() {
    exports_as_its_conversion(Format::MidiCsv);
}

#[test]
fn the_triggers_csv_export_of_a_device_before_0_7_is_that_of_its_conversion() {
    exports_as_its_conversion(Format::MidiTriggersCsv);
}

#[test]
fn the_electra_one_export_of_a_device_before_0_7_is_that_of_its_conversion() {
    exports_as_its_conversion(Format::ElectraOne);
}

#[test]
fn the_midnam_export_of_a_device_before_0_7_is_that_of_its_conversion() {
    exports_as_its_conversion(Format::Midnam);
}

#[test]
fn the_oscquery_export_of_a_device_before_0_7_is_that_of_its_conversion() {
    exports_as_its_conversion(Format::OscQuery);
}

#[test]
fn the_midi2_controllers_export_of_a_device_before_0_7_is_that_of_its_conversion() {
    exports_as_its_conversion(Format::Midi2Controllers);
}

#[test]
fn the_deluge_export_of_a_device_before_0_7_is_that_of_its_conversion() {
    exports_as_its_conversion(Format::Deluge);
}

#[test]
fn the_knobkraft_export_of_a_device_before_0_7_is_that_of_its_conversion() {
    exports_as_its_conversion(Format::Knobkraft);
}

#[test]
fn the_deluge_export_of_a_0_6_device_writes_a_label_for_each_cc_it_accepts_and_names_the_controls_it_cannot_carry() {
    let doc = controls("0.6", json!([
        {"osc": "/filter/cutoff", "_name": "Cutoff", "cc": 74},
        {"osc": "/volume", "cc": 7},
        {"osc": "/wide", "cc": 1, "cc_lsb": 33},
        {"osc": "/second", "nrpn_msb": 1, "nrpn_lsb": 2, "value_bits": 14, "also": [{"cc": 20}]},
        {"osc": "/nrpn", "nrpn_msb": 1, "nrpn_lsb": 3, "value_bits": 14},
        {"osc": "/high", "cc": 125},
        {"osc": "/last", "cc": 119},
    ]));
    let out = exported(&as_given(&doc), Format::Deluge);
    let expected = [(1, "/wide"), (7, "/volume"), (20, "/second"), (74, "/filter/cutoff"), (119, "/last")];
    assert_eq!(labels_read(&out.value), expected.map(|(n, name)| (n, name.to_string())), "{}", out.value);
    let lost = places(&out.lost);
    for control in ["/cc_params/entries/4", "/cc_params/entries/5"] {
        assert!(lost.contains(&control), "{control}: {lost:?}");
    }
    assert_eq!(labels_read(&out.value), labels_read(&exported(&in_0_7(&doc), Format::Deluge).value));
}

#[test]
fn the_deluge_export_of_a_0_6_control_with_a_second_cc_writes_the_first_and_names_the_second_way() {
    let doc = controls("0.6", json!([{"osc": "/a", "cc": 74, "also": [{"cc": 71}]}]));
    let out = exported(&as_given(&doc), Format::Deluge);
    assert_eq!(labels_read(&out.value), [(74, "/a".to_string())], "{}", out.value);
    assert!(places(&out.lost).contains(&"/cc_params/entries/0/ways/1"), "{:?}", out.lost);
}

#[test]
fn the_midi_csv_export_of_a_0_6_control_writes_its_name_and_not_its_address() {
    let doc = controls("0.6", json!([{"osc": "/filter/cutoff", "_name": "Cutoff", "cc": 74}]));
    let records = crate::common::parse(&exported(&as_given(&doc), Format::MidiCsv).value);
    assert_eq!(records[1][3], "Cutoff", "{records:?}");
}

#[test]
fn two_controls_of_one_cc_before_0_7_are_exported_to_the_deluge_as_the_one_control_the_conversion_makes() {
    for version in ["0.4", "0.5"] {
        let doc = controls(version, json!([{"osc": "/a", "cc": 74}, {"osc": "/b", "cc": 74}]));
        let out = exported(&as_given(&doc), Format::Deluge);
        assert_eq!(labels_read(&out.value), [(74, "/cc/74".to_string())], "{version}: {}", out.value);
        assert!(places(&out.lost).contains(&"/cc_params/entries/0/possible_meanings"), "{version}: {:?}", out.lost);
    }
}

// ---- the credit ----------------------------------------------------------------------------------

/// A device with a source under a type 0.7 writes as a provider, and a `_midi_of_sources`.
fn credited_by_two_lists(version: &str) -> Value {
    let mut doc = controls(version, json!([{"osc": "/a", "_name": "A", "cc": 74}]));
    doc["_sources"] = json!([{"type": "pencilresearch", "author": "Dee", "url": "https://example.org/d", "license": "CC-BY-SA-4.0"}]);
    doc["_midi_of_sources"] = json!([{"type": "pencilresearch", "author": "Zed", "url": "https://example.org/z", "license": "CC0-1.0"}]);
    doc
}

#[test]
fn the_credit_to_carry_of_a_device_before_0_7_is_that_of_its_conversion_the_lines_the_files_write() {
    for version in EARLIER {
        let doc = credited_by_two_lists(version);
        let (given, converted) = (as_given(&doc), in_0_7(&doc));
        // The Deluge file holds the credit, a comment per line.
        let file = exported(&given, Format::Deluge).value;
        let in_the_file: Vec<String> = comments(&file).iter().map(|c| c.trim().to_string()).collect();
        assert_eq!(in_the_file.len(), 2, "{version}: {file}");
        for (line, author) in in_the_file.iter().zip(["Dee", "Zed"]) {
            assert!(line.starts_with(author) && line.ends_with("from pencilresearch"), "{version}: {line}");
        }
        // The formats with no place for a credit leave it to the caller, who has the device given.
        for format in [Format::MidiCsv, Format::MidiTriggersCsv, Format::ElectraOne, Format::Midi2Controllers] {
            let (got, want) = (exported(&given, format), exported(&converted, format));
            let lines = credit_to_carry(&given, &got.lost);
            assert_eq!(lines, credit_to_carry(&converted, &want.lost), "{version} {format:?}");
            assert_eq!(lines, in_the_file, "{version} {format:?}");
        }
    }
}

// ---- a message not fully known -------------------------------------------------------------------

fn is_note_of_incomplete(place: &str) -> bool {
    place.split('/').any(|segment| segment.starts_with("_incomplete"))
}

/// For each device: every export writes the text of the export of the conversion, and names no
/// `_incomplete`; each export that writes controls names each field no way says at its pointer in
/// the descriptor given (`(N, field)`), and its other losses are those of the conversion.
#[track_caller]
fn writes_as_its_conversion_and_names(devices: &[(&str, Value)], fields: &[(usize, &str)]) {
    for (version, entries) in devices {
        let doc = controls(version, entries.clone());
        let expected: Vec<String> = fields.iter().map(|(n, field)| format!("/cc_params/entries/{n}/{field}")).collect();
        for format in Format::ALL {
            let at = format!("{version} {format:?} {entries}");
            let (got, want) = (export(&as_given(&doc), format), export(&in_0_7(&doc), format));
            let (Ok(got), Ok(want)) = (&got, &want) else {
                assert_eq!(got, want, "{at}");
                continue;
            };
            assert_eq!(got.value, want.value, "{at}: the text");
            assert!(!got.lost.iter().any(|l| is_note_of_incomplete(&l.place)), "{at}: {:?}", places(&got.lost));
            if !WRITING_CONTROLS.contains(&format) {
                continue;
            }
            for place in &expected {
                let named: Vec<&Loss> = got.lost.iter().filter(|l| &l.place == place).collect();
                assert_eq!(named.len(), 1, "{at}: one loss at {place}: {:?}", places(&got.lost));
                assert!(!named[0].reason.is_empty(), "{at}");
            }
            let others: Vec<&Loss> = got.lost.iter().filter(|l| !expected.contains(&l.place)).collect();
            let of_the_conversion: Vec<&Loss> = want.lost.iter().filter(|l| !is_note_of_incomplete(&l.place) && !expected.contains(&l.place)).collect();
            assert_eq!(others, of_the_conversion, "{at}: the other losses");
        }
    }
}

#[test]
fn each_export_names_an_nrpn_of_one_number_at_its_field_and_never_the_note_of_the_conversion() {
    let alone = json!([{"osc": "/a", "nrpn_msb": 1}]);
    writes_as_its_conversion_and_names(&[("0.4", alone.clone()), ("0.5", alone)], &[(0, "nrpn_msb")]);
    // Beside a whole CC.
    writes_as_its_conversion_and_names(&[("0.5", json!([{"osc": "/a", "cc": 74, "nrpn_lsb": 8}]))], &[(0, "nrpn_lsb")]);
    writes_as_its_conversion_and_names(&[("0.6", json!([{"osc": "/a", "nrpn_lsb": 8, "value_bits": 14}]))], &[(0, "nrpn_lsb"), (0, "value_bits")]);
}

#[test]
fn each_export_names_an_rpn_of_one_number_at_its_field() {
    writes_as_its_conversion_and_names(&[("0.6", json!([{"osc": "/a", "rpn_msb": 0, "value_bits": 14}]))], &[(0, "rpn_msb"), (0, "value_bits")]);
}

#[test]
fn each_export_names_the_nrpn_lsb_range_no_way_takes_at_its_field() {
    let entries = json!([{"osc": "/a", "nrpn_msb": 1, "value_bits": 14, "nrpn_lsb_range": [0, 15]}]);
    // `writes_as_its_conversion_and_names` compares the other losses, the block's among them.
    writes_as_its_conversion_and_names(&[("0.6", entries.clone())], &[(0, "nrpn_msb"), (0, "value_bits")]);
    // The block is named at its field, or with the whole control where the format writes none of it.
    let d = as_given(&controls("0.6", entries));
    for format in WRITING_CONTROLS {
        let lost = exported(&d, format).lost;
        let named = ["/cc_params/entries/0", "/cc_params/entries/0/nrpn_lsb_range"];
        assert!(lost.iter().any(|l| named.contains(&l.place.as_str())), "{format:?}: {:?}", places(&lost));
    }
}

#[test]
fn each_export_names_a_cc_lsb_without_its_cc_at_its_field() {
    let entries = json!([{"osc": "/a", "cc_lsb": 38}]);
    writes_as_its_conversion_and_names(&[("0.5", entries.clone()), ("0.6", entries)], &[(0, "cc_lsb")]);
}

#[test]
fn each_export_names_the_incomplete_message_of_an_also_at_its_place_in_the_list() {
    let entries = json!([{"osc": "/a", "cc": 74, "also": [{"nrpn_msb": 1, "value_bits": 14}]}]);
    writes_as_its_conversion_and_names(&[("0.6", entries)], &[(0, "also/0/nrpn_msb"), (0, "also/0/value_bits")]);
}

#[test]
fn a_field_no_way_says_is_named_at_the_rank_of_its_control_in_the_descriptor_given() {
    // The conversion makes one control of the first two: the third becomes the second.
    let entries = json!([{"osc": "/a", "cc": 74}, {"osc": "/b", "cc": 74}, {"osc": "/c", "nrpn_msb": 1}]);
    writes_as_its_conversion_and_names(&[("0.4", entries.clone()), ("0.5", entries)], &[(2, "nrpn_msb")]);
}

// ---- a device the chain refuses ------------------------------------------------------------------

/// Two controls of 0.5 equal in every key, which the chain refuses to make one control of.
fn refused_by_the_chain() -> Value {
    controls("0.5", json!([{"osc": "/a", "cc": 74}, {"osc": "/a", "cc": 74}]))
}

#[test]
fn a_device_before_0_7_the_chain_refuses_is_still_exported_by_each_format_that_needs_no_sound_transfer() {
    let doc = refused_by_the_chain();
    assert!(osd::convert_to(&doc.to_string(), osd::Kind::Device, osd::Version::V0_7).is_err(), "the chain refuses the fixture");
    let d = as_given(&doc);
    for format in Format::ALL.into_iter().filter(|f| *f != Format::Knobkraft) {
        exported(&d, format);
    }
}

#[test]
fn the_deluge_export_of_a_device_the_chain_refuses_writes_the_first_control_and_names_the_second_lost() {
    let out = exported(&as_given(&refused_by_the_chain()), Format::Deluge);
    assert_eq!(labels_read(&out.value), [(74, "/a".to_string())], "{}", out.value);
    assert!(places(&out.lost).contains(&"/cc_params/entries/1"), "{:?}", out.lost);
}
