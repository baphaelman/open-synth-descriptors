//! `import_into` of a controller CSV on a base that takes a message of the file: the rows are
//! sliced only beside slices of the base, else their way is a loss naming the base's way.

use crate::common::{csv, device_from, entries, row, source};
use osd_formats::{import_into, Format, Loss};
use serde_json::{json, Value};

fn base(ways: &[Value]) -> osd::Device {
    let list: Vec<Value> = ways.iter().enumerate().map(|(n, w)| json!({"osc": format!("/base/{n}"), "title": format!("Base {n}"), "ways": [w]})).collect();
    let doc = json!({
        "$schema": "https://w3id.org/osd/0.7/device.schema.json",
        "sources": [{"type": "vendor-doc", "url": "https://example.org/d", "license": "CC0-1.0"}],
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
        "cc_params": {"entries": list},
    });
    device_from(&doc.to_string())
}

fn cc(slice: Option<[i64; 2]>) -> Value {
    let mut way = json!({"ctrlType": "cc", "ctrlIndex": [5]});
    if let Some(s) = slice {
        way["slice"] = json!(s);
    }
    way
}

fn nrpn(bits: u8, slice: [i64; 2]) -> Value {
    json!({"ctrlType": "nrpn", "ctrlIndex": [1, 2], "value_bits": bits, "slice": slice})
}

fn cc_row(name: &str, min: &str, max: &str) -> Vec<String> {
    row(&[("parameter_name", name), ("cc_msb", "5"), ("cc_min_value", min), ("cc_max_value", max)])
}

/// The base with the rows added: the controls added and the losses. The controls of the base stay
/// as they were.
fn joined(base: osd::Device, rows: &[Vec<String>]) -> (Vec<osd::CcEntry>, Vec<Loss>) {
    let before = entries(&base).to_vec();
    let t = import_into(base, &csv(rows), Format::MidiCsv, &source()).unwrap_or_else(|f| panic!("refused: {f:?}"));
    let all = entries(&t.value);
    assert_eq!(all[..before.len()], before[..], "the controls of the base are changed");
    (all[before.len()..].to_vec(), t.lost)
}

fn added(list: &[osd::CcEntry]) -> Vec<(&str, Option<[i64; 2]>)> {
    list.iter().map(|e| (e.title.as_deref().unwrap(), e.ways()[0].slice)).collect()
}

/// Each line loses its way at the cell, with a reason naming a way of the base.
#[track_caller]
fn lost_to_the_base(lost: &[Loss], lines: &[usize], column: &str, ways: usize) {
    for line in lines {
        let place = format!("line {line}, column {column}");
        let found: Vec<&Loss> = lost.iter().filter(|l| l.place == place).collect();
        assert_eq!(found.len(), 1, "one loss at {place}: {lost:?}");
        let named = (0..ways).any(|n| found[0].reason.contains(&format!("/cc_params/entries/{n}/ways/0")));
        assert!(named, "{place}: the reason names a way of the base: {}", found[0].reason);
    }
}

#[test]
fn rows_disjoint_from_every_slice_of_the_base_are_written_each_sliced_to_its_range() {
    let (list, lost) = joined(base(&[cc(Some([0, 31])), cc(Some([32, 63]))]), &[cc_row("A", "64", "99"), cc_row("B", "100", "127")]);
    assert_eq!(added(&list), [("A", Some([64, 99])), ("B", Some([100, 127]))]);
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn a_lone_row_on_a_sliced_message_of_the_base_is_sliced() {
    let (list, lost) = joined(base(&[cc(Some([0, 63]))]), &[cc_row("A", "64", "127")]);
    assert_eq!(added(&list), [("A", Some([64, 127]))]);
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn rows_on_an_nrpn_of_the_base_sliced_on_14_bits_are_sliced() {
    let r = row(&[("parameter_name", "A"), ("nrpn_msb", "1"), ("nrpn_lsb", "2"), ("nrpn_min_value", "100"), ("nrpn_max_value", "200")]);
    let (list, lost) = joined(base(&[nrpn(14, [0, 99])]), &[r]);
    assert_eq!(added(&list), [("A", Some([100, 200]))]);
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn a_value_shown_twice_in_the_file_gives_one_sliced_control_beside_the_base() {
    let r = cc_row("A", "64", "127");
    let (list, lost) = joined(base(&[cc(Some([0, 63]))]), &[r.clone(), r]);
    assert_eq!(added(&list), [("A", Some([64, 127]))]);
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn a_base_way_without_a_slice_keeps_the_message_from_every_row() {
    let (list, lost) = joined(base(&[cc(None)]), &[cc_row("A", "0", "63"), cc_row("B", "64", "127")]);
    assert!(list.is_empty(), "{list:?}");
    lost_to_the_base(&lost, &[2, 3], "cc_msb", 1);
}

#[test]
fn one_row_meeting_a_slice_of_the_base_makes_every_row_of_the_message_lose_it() {
    for meeting in [cc_row("A", "63", "70"), cc_row("A", "0", "127")] {
        let (list, lost) = joined(base(&[cc(Some([0, 63]))]), &[meeting, cc_row("B", "100", "127")]);
        assert!(list.is_empty(), "{list:?}");
        lost_to_the_base(&lost, &[2, 3], "cc_msb", 1);
    }
}

#[test]
fn rows_meeting_each_other_or_without_both_bounds_all_lose_a_message_of_the_base() {
    for second in [cc_row("B", "99", "127"), cc_row("B", "100", ""), cc_row("B", "", "")] {
        let (list, lost) = joined(base(&[cc(Some([0, 63]))]), &[cc_row("A", "64", "99"), second]);
        assert!(list.is_empty(), "{list:?}");
        lost_to_the_base(&lost, &[2, 3], "cc_msb", 1);
    }
}

#[test]
fn a_base_way_of_other_numbers_or_another_width_keeps_the_message_from_the_rows() {
    let pair = json!({"ctrlType": "cc", "ctrlIndex": [5, 37], "value_bits": 14, "slice": [0, 63]});
    let (list, lost) = joined(base(&[pair]), &[cc_row("A", "64", "127")]);
    assert!(list.is_empty(), "{list:?}");
    lost_to_the_base(&lost, &[2], "cc_msb", 1);

    let r = row(&[("parameter_name", "A"), ("nrpn_msb", "1"), ("nrpn_lsb", "2"), ("nrpn_min_value", "100"), ("nrpn_max_value", "127")]);
    let (list, lost) = joined(base(&[nrpn(7, [0, 63])]), &[r]);
    assert!(list.is_empty(), "{list:?}");
    lost_to_the_base(&lost, &[2], "nrpn_msb", 1);
}

#[test]
fn a_row_that_loses_one_way_to_the_base_keeps_its_other_way() {
    let r = row(&[("parameter_name", "A"), ("cc_msb", "5"), ("nrpn_msb", "1"), ("nrpn_lsb", "2")]);
    let (list, lost) = joined(base(&[cc(Some([0, 63]))]), &[r]);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].ways().len(), 1);
    assert_eq!((list[0].ways()[0].ctrl_type.as_str(), list[0].ways()[0].slice), ("nrpn", None));
    lost_to_the_base(&lost, &[2], "cc_msb", 1);
}

#[test]
fn a_row_that_repeats_a_control_of_the_base_is_not_merged_into_it() {
    let mut way = cc(Some([0, 63]));
    way["range"] = json!([0, 63]);
    let (list, lost) = joined(base(&[way]), &[cc_row("Base 0", "0", "63")]);
    assert!(list.is_empty(), "{list:?}");
    lost_to_the_base(&lost, &[2], "cc_msb", 1);
}
