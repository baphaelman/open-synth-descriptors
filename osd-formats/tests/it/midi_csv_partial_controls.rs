//! A row of a pencilresearch/midi CSV that names a parameter and no message: the import keeps it as
//! a partial control (`ways: []`, spec/0.7.md section 5.3, an entry with no way), and the export of
//! a control with no way writes what the import reads back (osd-formats/docs/CADRE.md R8).

use crate::common::{csv, device_from, entries, parse, resolved, row, source, HEADER};
use osd_formats::{export, import, import_into, Format, Loss, Translated};
use serde_json::{json, Value};

/// A row of the device Trundler of Lofty with these cells and no other.
fn named(cells: &[(&'static str, &'static str)]) -> Vec<String> {
    let mut all = vec![("manufacturer", "Lofty"), ("device", "Trundler")];
    all.extend_from_slice(cells);
    row(&all)
}

fn imported(rows: &[Vec<String>]) -> Translated<osd::Device> {
    import(&csv(rows), Format::MidiCsv, &source()).unwrap_or_else(|f| panic!("refused: {f:?}"))
}

fn places(lost: &[Loss]) -> Vec<&str> {
    let mut out: Vec<&str> = lost.iter().map(|l| l.place.as_str()).collect();
    out.sort_unstable();
    out
}

/// The device reads strictly in 0.7 and comes back equal.
fn reads_in_0_7(device: &osd::Device) {
    assert_eq!(device.schema, Some(osd::Version::V0_7));
    let text = osd::write(&osd::Descriptor::Device(Box::new(device.clone())));
    match osd::read(&text, osd::Kind::Device) {
        Ok(osd::Descriptor::Device(back)) => assert_eq!(&*back, device),
        other => panic!("not read back: {other:?}\n{text}"),
    }
}

fn titles(device: &osd::Device) -> Vec<String> {
    entries(device).iter().filter_map(|e| e.title.clone()).collect()
}

// ---- the import ---------------------------------------------------------------------------------

#[test]
fn a_named_row_with_neither_a_cc_nor_an_nrpn_becomes_a_control_with_an_empty_ways_and_its_cells() {
    let r = named(&[
        ("section", "Oscillators"),
        ("parameter_name", "Wave shape"),
        ("parameter_description", "Picks the wave"),
        ("cc_min_value", "0"),
        ("cc_max_value", "101"),
        ("cc_default_value", "7"),
        ("orientation", "centered"),
        ("notes", "message to be found"),
        ("usage", "0: saw"),
    ]);
    let t = imported(&[r]);
    assert!(t.lost.is_empty(), "{:?}", t.lost);
    let list = entries(&t.value);
    assert_eq!(list.len(), 1);
    let e = &list[0];
    assert!(e.ways().is_empty(), "{:?}", e.ways());
    assert_eq!(e.title.as_deref(), Some("Wave shape"));
    assert_eq!(e.section.as_deref(), Some("Oscillators"));
    assert_eq!(e.range, Some([0, 101]));
    assert_eq!(e.default, Some(7));
    assert_eq!(e.description.as_deref(), Some("Picks the wave"));
    assert_eq!(e.notes.as_deref(), Some("message to be found"));
    assert_eq!(e.value_description.as_deref(), Some("0: saw"));
    assert_eq!(e.polarity, Some(osd::Polarity::Bipolar));
    assert_eq!(e.scale, None);
    reads_in_0_7(&t.value);
}

#[test]
fn a_row_that_holds_a_parameter_name_alone_becomes_a_partial_control_without_a_loss() {
    for name in ["Sysex only", "Osc 2 Pitch"] {
        let t = imported(&[named(&[("parameter_name", name)])]);
        assert!(t.lost.is_empty(), "{:?}", t.lost);
        let list = entries(&t.value);
        assert_eq!(list.len(), 1);
        assert!(list[0].ways().is_empty());
        assert_eq!((list[0].title.as_deref(), list[0].range, list[0].default, list[0].section.as_deref()), (Some(name), None, None, None));
        reads_in_0_7(&t.value);
    }
}

#[test]
fn an_unknown_orientation_word_of_a_row_without_a_message_is_a_loss_at_its_cell_and_the_control_stays() {
    let t = imported(&[named(&[("parameter_name", "Shape"), ("orientation", "weird")])]);
    assert_eq!(places(&t.lost), ["line 2, column orientation"]);
    assert_eq!(titles(&t.value), ["Shape"]);
}

#[test]
fn a_row_with_neither_a_parameter_name_nor_a_message_is_no_control_and_is_lost_at_its_line() {
    let none = named(&[("section", "Misc"), ("notes", "n"), ("cc_min_value", "0"), ("cc_max_value", "5"), ("cc_default_value", "1")]);
    let t = imported(&[named(&[("parameter_name", "Cutoff"), ("cc_msb", "74")]), none]);
    assert_eq!(titles(&t.value), ["Cutoff"]);
    assert_eq!(entries(&t.value).len(), 1);
    assert_eq!(places(&t.lost), ["line 3"]);
    assert!(!t.lost[0].reason.is_empty());
}

// ---- the one range and the default of a row without a message -----------------------------------

/// The cells of a named row without a message, the range and default of its control, and the
/// columns lost.
type Case = (&'static [(&'static str, &'static str)], Option<[i64; 2]>, Option<i64>, &'static [&'static str]);

fn judge(cases: &[Case]) {
    for (cells, range, default, columns) in cases {
        let mut all = vec![("parameter_name", "Bare")];
        all.extend_from_slice(cells);
        let t = imported(&[named(&all)]);
        let list = entries(&t.value);
        assert_eq!(list.len(), 1, "{cells:?}: {:?}", t.lost);
        let e = &list[0];
        assert!(e.ways().is_empty(), "{cells:?}");
        assert_eq!((e.range, e.default, e.scale), (*range, *default, None), "{cells:?}");
        assert_eq!(e.title.as_deref(), Some("Bare"), "{cells:?}");
        let mut expected: Vec<String> = columns.iter().map(|c| format!("line 2, column {c}")).collect();
        expected.sort();
        assert_eq!(places(&t.lost), expected, "{cells:?}");
        assert!(t.lost.iter().all(|l| !l.reason.is_empty()), "{cells:?}");
        reads_in_0_7(&t.value);
    }
}

#[test]
fn the_only_complete_pair_of_bounds_of_a_row_without_a_message_is_the_range_of_its_control() {
    judge(&[
        (&[("cc_min_value", "0"), ("cc_max_value", "101")], Some([0, 101]), None, &[]),
        (&[("nrpn_min_value", "-64"), ("nrpn_max_value", "63")], Some([-64, 63]), None, &[]),
        // The family of the default does not choose a pair that is the only one.
        (&[("cc_min_value", "0"), ("cc_max_value", "10"), ("nrpn_default_value", "5")], Some([0, 10]), Some(5), &[]),
        (&[("nrpn_min_value", "0"), ("nrpn_max_value", "10"), ("cc_default_value", "5")], Some([0, 10]), Some(5), &[]),
    ]);
}

#[test]
fn two_equal_pairs_of_bounds_of_a_row_without_a_message_give_one_range_without_a_loss() {
    judge(&[(&[("cc_min_value", "0"), ("cc_max_value", "10"), ("nrpn_min_value", "0"), ("nrpn_max_value", "10")], Some([0, 10]), None, &[])]);
}

#[test]
fn two_different_pairs_of_bounds_give_the_range_of_the_family_of_the_default_and_lose_the_other() {
    const BOTH: [(&str, &str); 4] = [("cc_min_value", "0"), ("cc_max_value", "127"), ("nrpn_min_value", "0"), ("nrpn_max_value", "16383")];
    for (defaults, range, default, columns) in [
        (vec![], [0, 127], None, vec!["nrpn_min_value", "nrpn_max_value"]),
        (vec![("cc_default_value", "64")], [0, 127], Some(64), vec!["nrpn_min_value", "nrpn_max_value"]),
        (vec![("nrpn_default_value", "8192")], [0, 16383], Some(8192), vec!["cc_min_value", "cc_max_value"]),
        (
            vec![("cc_default_value", "64"), ("nrpn_default_value", "8192")],
            [0, 127],
            Some(64),
            vec!["nrpn_min_value", "nrpn_max_value", "nrpn_default_value"],
        ),
    ] {
        let mut cells = vec![("parameter_name", "Both")];
        cells.extend(BOTH);
        cells.extend(defaults);
        let t = imported(&[named(&cells)]);
        let list = entries(&t.value);
        assert_eq!(list.len(), 1, "{cells:?}: {:?}", t.lost);
        assert!(list[0].ways().is_empty(), "{cells:?}");
        assert_eq!((list[0].range, list[0].default), (Some(range), default), "{cells:?}");
        let mut expected: Vec<String> = columns.iter().map(|c| format!("line 2, column {c}")).collect();
        expected.sort();
        assert_eq!(places(&t.lost), expected, "{cells:?}");
        reads_in_0_7(&t.value);
    }
}

#[test]
fn a_lone_bound_of_a_row_without_a_message_is_a_loss_at_its_cell() {
    judge(&[
        (&[("cc_min_value", "0")], None, None, &["cc_min_value"]),
        (&[("nrpn_max_value", "9")], None, None, &["nrpn_max_value"]),
        (&[("cc_max_value", "9"), ("nrpn_min_value", "0")], None, None, &["cc_max_value", "nrpn_min_value"]),
        (&[("cc_min_value", "3"), ("nrpn_min_value", "0"), ("nrpn_max_value", "9")], Some([0, 9]), None, &["cc_min_value"]),
        (&[("cc_min_value", "0"), ("cc_max_value", "9"), ("nrpn_max_value", "50")], Some([0, 9]), None, &["nrpn_max_value"]),
    ]);
}

#[test]
fn the_default_of_a_row_without_a_message_comes_from_the_cc_cell_else_from_the_nrpn_cell() {
    judge(&[
        (&[("cc_default_value", "3")], None, Some(3), &[]),
        (&[("nrpn_default_value", "4")], None, Some(4), &[]),
        (&[("cc_default_value", "3"), ("nrpn_default_value", "4")], None, Some(3), &["nrpn_default_value"]),
    ]);
}

#[test]
fn a_default_of_a_row_without_a_message_outside_its_range_is_a_loss_and_the_rest_is_carried() {
    judge(&[
        (&[("cc_min_value", "0"), ("cc_max_value", "10"), ("cc_default_value", "11")], Some([0, 10]), None, &["cc_default_value"]),
        (&[("nrpn_min_value", "5"), ("nrpn_max_value", "10"), ("nrpn_default_value", "4")], Some([5, 10]), None, &["nrpn_default_value"]),
        (&[("cc_min_value", "5"), ("cc_max_value", "10"), ("cc_default_value", "5")], Some([5, 10]), Some(5), &[]),
        (&[("cc_min_value", "5"), ("cc_max_value", "10"), ("cc_default_value", "10")], Some([5, 10]), Some(10), &[]),
    ]);
}

#[test]
fn a_default_of_a_row_without_a_message_and_without_a_range_is_written_as_it_is() {
    judge(&[
        (&[("cc_default_value", "20000")], None, Some(20000), &[]),
        (&[("cc_default_value", "-3")], None, Some(-3), &[]),
        (&[("nrpn_default_value", "200"), ("cc_min_value", "0")], None, Some(200), &["cc_min_value"]),
    ]);
}

// ---- addresses, identity, claims, order ----------------------------------------------------------

fn addresses(device: &osd::Device) -> Vec<String> {
    entries(device).iter().map(|e| e.osc.clone()).collect()
}

#[test]
fn a_partial_control_takes_a_unique_address_from_its_section_and_name() {
    let rows = [
        named(&[("section", "Filter"), ("parameter_name", "Cutoff"), ("cc_msb", "74")]),
        named(&[("section", "Filter"), ("parameter_name", "Cutoff")]),
        named(&[("section", "Filter"), ("parameter_name", "Cutoff")]),
        named(&[("parameter_name", "Env Amount")]),
        named(&[("section", "Misc"), ("parameter_name", "!!!")]),
        named(&[("parameter_name", "???")]),
        named(&[("section", "--"), ("parameter_name", "!!!")]),
    ];
    let t = imported(&rows);
    assert!(t.lost.is_empty(), "{:?}", t.lost);
    assert_eq!(
        addresses(&t.value),
        ["/filter/cutoff", "/filter/cutoff-2", "/filter/cutoff-3", "/env-amount", "/misc", "/control", "/control-2"]
    );
    reads_in_0_7(&t.value);
}

#[test]
fn a_partial_control_claims_no_message_so_the_rows_after_it_keep_theirs() {
    let t = imported(&[
        named(&[("parameter_name", "Unknown"), ("cc_min_value", "0"), ("cc_max_value", "127")]),
        named(&[("parameter_name", "Cutoff"), ("cc_msb", "0"), ("cc_min_value", "0"), ("cc_max_value", "127")]),
        named(&[("parameter_name", "Depth"), ("nrpn_msb", "0"), ("nrpn_lsb", "0")]),
    ]);
    assert!(t.lost.is_empty(), "{:?}", t.lost);
    let list = entries(&t.value);
    assert_eq!(list.iter().map(|e| e.ways().len()).collect::<Vec<_>>(), [0, 1, 1]);
    assert_eq!(list[1].ways()[0].slice, None);
    reads_in_0_7(&t.value);
}

#[test]
fn a_file_of_rows_without_a_message_names_the_device_and_its_manufacturer() {
    let mut other = named(&[("parameter_name", "B")]);
    other[0] = "Other".into();
    let t = imported(&[named(&[("parameter_name", "A")]), other]);
    assert_eq!((t.value.device.name.as_str(), t.value.device.vendor.as_deref()), ("Trundler", Some("Lofty")));
    assert_eq!(places(&t.lost), ["line 3, column manufacturer"]);
    assert_eq!(titles(&t.value), ["A", "B"]);
    reads_in_0_7(&t.value);
}

fn base(version: &str) -> osd::Device {
    let (entry, sources) = if version == "0.7" {
        (json!({"osc": "/filter/cutoff", "title": "Held", "ways": [{"ctrlType": "cc", "ctrlIndex": [74]}]}), "sources")
    } else {
        (json!({"osc": "/filter/cutoff", "cc": 74}), "_sources")
    };
    let mut doc = json!({
        "$schema": format!("https://w3id.org/osd/{version}/device.schema.json"),
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
        "cc_params": {"entries": [entry]},
    });
    doc[sources] = json!([{"type": "vendor-doc", "url": "https://example.org/d", "license": "CC0-1.0"}]);
    device_from(&doc.to_string())
}

#[test]
fn import_into_adds_a_partial_control_to_a_base_of_0_7_or_before_which_comes_out_in_0_7() {
    let file = csv(&[named(&[("section", "Filter"), ("parameter_name", "Cutoff"), ("cc_min_value", "0"), ("cc_max_value", "9"), ("cc_default_value", "2")])]);
    for version in ["0.5", "0.6", "0.7"] {
        let t = import_into(base(version), &file, Format::MidiCsv, &source()).unwrap_or_else(|f| panic!("{version}: {f:?}"));
        assert!(t.lost.is_empty(), "{version}: {:?}", t.lost);
        let list = entries(&t.value);
        assert_eq!(list.len(), 2, "{version}");
        assert_eq!(list[1].osc, "/filter/cutoff-2", "{version}: the address is unique beside the base's");
        assert!(list[1].ways().is_empty(), "{version}");
        assert_eq!((list[1].title.as_deref(), list[1].range, list[1].default), (Some("Cutoff"), Some([0, 9]), Some(2)), "{version}");
        reads_in_0_7(&t.value);
    }
}

#[test]
fn rows_without_a_message_are_never_merged_even_when_every_cell_is_the_same() {
    let twin = || {
        named(&[("section", "Filter"), ("parameter_name", "Shape"), ("parameter_description", "d"), ("cc_min_value", "0"), ("cc_max_value", "9"), ("notes", "n")])
    };
    let t = imported(&[twin(), named(&[("parameter_name", "Between"), ("cc_msb", "9")]), twin(), twin()]);
    assert!(t.lost.is_empty(), "{:?}", t.lost);
    assert_eq!(titles(&t.value), ["Shape", "Between", "Shape", "Shape"]);
    assert_eq!(addresses(&t.value), ["/filter/shape", "/between", "/filter/shape-2", "/filter/shape-3"]);
    reads_in_0_7(&t.value);
}

#[test]
fn a_named_row_with_one_number_of_an_nrpn_and_no_cc_stays_no_control() {
    for column in ["nrpn_msb", "nrpn_lsb"] {
        let t = imported(&[named(&[("parameter_name", "Half"), (column, "3")])]);
        assert!(entries(&t.value).is_empty(), "{column}");
        let missing = if column == "nrpn_msb" { "nrpn_lsb" } else { "nrpn_msb" };
        assert_eq!(places(&t.lost), ["line 2".to_string(), format!("line 2, column {missing}")], "{column}");
    }
}

#[test]
fn a_named_row_whose_every_message_is_already_taken_stays_no_control() {
    let r = |name: &'static str| named(&[("parameter_name", name), ("cc_msb", "5")]);
    let t = imported(&[r("First"), r("Second")]);
    assert_eq!(titles(&t.value), ["First"]);
    assert_eq!(places(&t.lost), ["line 3", "line 3, column cc_msb"]);
}

// ---- the export and the round trip ---------------------------------------------------------------

/// A device of 0.7 holding these controls.
fn device(controls: Value) -> osd::Device {
    device_from(
        &json!({
            "$schema": "https://w3id.org/osd/0.7/device.schema.json",
            "sources": [{"type": "community-re", "url": "https://example.org/x", "license": "CC0-1.0"}],
            "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
            "cc_params": {"entries": controls},
        })
        .to_string(),
    )
}

/// The cells of the rows written, the controls read back and the losses under `/cc_params`.
fn trip(controls: Value) -> (Vec<Vec<String>>, Vec<osd::CcEntry>, Vec<String>) {
    let out = export(&resolved(device(controls)), Format::MidiCsv).unwrap();
    assert!(out.lost.iter().all(|l| !l.reason.is_empty()), "{:?}", out.lost);
    let back = import(&out.value, Format::MidiCsv, &source()).unwrap();
    assert!(back.lost.is_empty(), "{:?}", back.lost);
    reads_in_0_7(&back.value);
    let lost = places(&out.lost).into_iter().filter(|p| p.starts_with("/cc_params")).map(String::from).collect();
    (parse(&out.value).split_off(1), entries(&back.value), lost)
}

fn cell<'a>(record: &'a [String], column: &str) -> &'a str {
    &record[HEADER.iter().position(|h| *h == column).unwrap()]
}

fn range_and_default_cells(record: &[String]) -> [&str; 6] {
    ["cc_min_value", "cc_max_value", "cc_default_value", "nrpn_min_value", "nrpn_max_value", "nrpn_default_value"].map(|c| cell(record, c))
}

#[test]
fn a_partial_control_exported_and_imported_again_comes_back_the_same_and_is_not_named_lost() {
    let controls = json!([
        {"osc": "/filter/shape", "title": "Shape", "section": "Filter", "description": "d", "value_description": "u", "notes": "n",
         "polarity": "bipolar", "ways": [], "range": [0, 101], "default": 7},
        {"osc": "/bare", "title": "Bare", "ways": []},
    ]);
    let given = entries(&device(controls.clone()));
    let (_, back, lost) = trip(controls);
    assert_eq!(back, given);
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn the_export_of_a_control_without_a_way_writes_its_range_and_default_in_the_cc_cells() {
    for scale in [None, Some([-5, 20])] {
        let mut control = json!({"osc": "/a", "title": "A", "section": "", "ways": [], "range": [-5, 20], "default": 3});
        control.as_object_mut().unwrap().remove("section");
        if let Some(s) = scale {
            control["scale"] = json!(s);
        }
        let (records, back, lost) = trip(json!([control]));
        assert_eq!(range_and_default_cells(&records[0]), ["-5", "20", "3", "", "", ""], "{scale:?}");
        for column in ["cc_msb", "cc_lsb", "nrpn_msb", "nrpn_lsb"] {
            assert_eq!(cell(&records[0], column), "", "{column}");
        }
        assert_eq!(back.len(), 1);
        assert!(back[0].ways().is_empty());
        assert_eq!((back[0].title.as_deref(), back[0].range, back[0].default), (Some("A"), Some([-5, 20]), Some(3)), "{scale:?}");
        let expected: Vec<&str> = scale.map(|_| "/cc_params/entries/0/scale").into_iter().collect();
        assert_eq!(lost, expected, "{scale:?}");
    }
}

#[test]
fn the_default_of_a_control_without_a_way_is_lost_when_its_scale_differs_from_its_range_or_it_has_none() {
    for (fields, range_cells, expected) in [
        (json!({"scale": [0, 7], "range": [0, 3], "default": 5}), ["0", "3"], vec!["default", "scale"]),
        (json!({"scale": [0, 7], "default": 5}), ["", ""], vec!["default", "scale"]),
        (json!({"default": 5}), ["", ""], vec!["default"]),
    ] {
        let mut control = json!({"osc": "/a", "title": "A", "ways": []});
        control.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
        let (records, back, lost) = trip(json!([control]));
        assert_eq!(range_and_default_cells(&records[0]), [range_cells[0], range_cells[1], "", "", "", ""], "{fields}");
        assert_eq!(back.len(), 1, "{fields}");
        assert_eq!(back[0].default, None, "{fields}");
        let expected: Vec<String> = expected.iter().map(|f| format!("/cc_params/entries/0/{f}")).collect();
        assert_eq!(lost, expected, "{fields}");
    }
}

#[test]
fn the_export_names_scale_transmit_recognize_and_nrpn_lsb_range_of_a_control_without_a_way_each_at_its_pointer() {
    let control = json!({"osc": "/a", "title": "A", "ways": [], "scale": [0, 7], "range": [0, 3], "transmit": "absolute", "recognize": "none", "nrpn_lsb_range": [0, 15]});
    let (_, back, lost) = trip(json!([control]));
    assert_eq!(back[0].range, Some([0, 3]));
    let expected = ["nrpn_lsb_range", "recognize", "scale", "transmit"].map(|f| format!("/cc_params/entries/0/{f}"));
    assert_eq!(lost, expected);
}

#[test]
fn two_controls_without_a_way_of_one_title_section_and_range_both_come_back() {
    let control = |osc: &str| json!({"osc": osc, "title": "Shape", "section": "Filter", "ways": [], "range": [0, 3]});
    let controls = json!([control("/filter/shape"), control("/filter/shape-2")]);
    let given = entries(&device(controls.clone()));
    let (records, back, lost) = trip(controls);
    assert_eq!(records.len(), 2);
    assert_eq!(back, given);
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn the_export_of_controls_without_a_way_alone_names_neither_the_name_nor_the_manufacturer_of_the_device() {
    let given = device(json!([{"osc": "/a", "title": "A", "ways": []}]));
    let out = export(&resolved(given), Format::MidiCsv).unwrap();
    assert!(out.lost.iter().all(|l| l.place != "/device/name" && l.place != "/device/vendor"), "{:?}", out.lost);
    let back = import(&out.value, Format::MidiCsv, &source()).unwrap().value;
    assert_eq!((back.device.name.as_str(), back.device.vendor.as_deref()), ("Trundler", Some("Lofty")));
}

#[test]
fn a_control_none_of_whose_ways_has_a_column_comes_back_partial_with_each_way_and_its_default_named() {
    for ways in [
        json!([{"ctrlType": "rpn", "ctrlIndex": [0, 1], "value_bits": 14, "range": [0, 10]}]),
        json!([{"ctrlType": "rpn", "ctrlIndex": [0, 1], "value_bits": 14}, {"ctrlType": "pBend"}]),
    ] {
        let count = ways.as_array().unwrap().len();
        let control = json!({"osc": "/filter/tune", "title": "Tune", "section": "Filter", "ways": ways, "default": 5});
        let (records, back, lost) = trip(json!([control]));
        assert_eq!(range_and_default_cells(&records[0]), ["", "", "", "", "", ""]);
        assert_eq!(back.len(), 1);
        assert!(back[0].ways().is_empty());
        assert_eq!((back[0].title.as_deref(), back[0].section.as_deref(), back[0].default), (Some("Tune"), Some("Filter"), None));
        let mut expected = vec!["/cc_params/entries/0/default".to_string()];
        expected.extend((0..count).map(|m| format!("/cc_params/entries/0/ways/{m}")));
        assert_eq!(lost, expected);
    }
}
