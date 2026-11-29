//! A row of a pencilresearch/midi CSV that shows a value an earlier row already shows (same
//! section, name, messages, bounds, defaults and orientation): one control, and each text or
//! identity cell that differs named (osd-formats/docs/CADRE.md R8).

use crate::common::{csv, entries, row, source};
use osd_formats::{import, Format, Loss};

type Cells = Vec<(&'static str, &'static str)>;

const FULL: [(&str, &str); 18] = [
    ("manufacturer", "Lofty"),
    ("device", "Trundler"),
    ("section", "Filter"),
    ("parameter_name", "Cutoff"),
    ("parameter_description", "Opens"),
    ("cc_msb", "5"),
    ("cc_lsb", ""),
    ("cc_min_value", "0"),
    ("cc_max_value", "63"),
    ("cc_default_value", "10"),
    ("nrpn_msb", "1"),
    ("nrpn_lsb", "2"),
    ("nrpn_min_value", "0"),
    ("nrpn_max_value", "63"),
    ("nrpn_default_value", ""),
    ("orientation", "0-based"),
    ("notes", "A note"),
    ("usage", "0: off"),
];

fn full(changes: &[(&'static str, &'static str)]) -> Cells {
    let mut cells = FULL.to_vec();
    for (column, value) in changes {
        cells.iter_mut().find(|c| c.0 == *column).unwrap().1 = value;
    }
    cells
}

fn imported(rows: &[Cells]) -> (Vec<osd::CcEntry>, Vec<Loss>) {
    let rows: Vec<Vec<String>> = rows.iter().map(|r| row(r)).collect();
    let t = import(&csv(&rows), Format::MidiCsv, &source()).unwrap_or_else(|f| panic!("refused: {f:?}"));
    (entries(&t.value).to_vec(), t.lost)
}

#[test]
fn two_identical_rows_give_one_control_and_no_loss() {
    let (alone, _) = imported(&[full(&[])]);
    let (list, lost) = imported(&[full(&[]), full(&[]), full(&[])]);
    assert_eq!(list, alone);
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn identical_rows_apart_in_the_file_are_merged_and_the_rows_between_stay() {
    let other = vec![("parameter_name", "Drive"), ("cc_msb", "9")];
    let (list, lost) = imported(&[full(&[]), other, full(&[])]);
    let titles: Vec<_> = list.iter().filter_map(|e| e.title.as_deref()).collect();
    assert_eq!(titles, ["Cutoff", "Drive"]);
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn each_text_or_identity_cell_of_the_second_row_that_differs_is_lost_at_its_cell_naming_the_line_kept() {
    let (alone, _) = imported(&[full(&[])]);
    for column in ["parameter_description", "notes", "usage", "manufacturer", "device"] {
        let (list, lost) = imported(&[full(&[]), full(&[(column, "Other")])]);
        assert_eq!(list, alone, "{column}: the control of the first row, as it was");
        let places: Vec<&str> = lost.iter().map(|l| l.place.as_str()).collect();
        assert_eq!(places, [format!("line 3, column {column}")], "{column}");
        assert!(lost[0].reason.contains("line 2"), "{column}: the reason names the line kept: {}", lost[0].reason);
    }
}

#[test]
fn several_differing_cells_are_each_a_loss_a_cell_the_first_row_leaves_empty_included() {
    let (list, lost) = imported(&[full(&[("notes", "")]), full(&[("notes", "Late"), ("usage", "1: on")])]);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].notes, None);
    let places: Vec<&str> = lost.iter().map(|l| l.place.as_str()).collect();
    assert_eq!(places, ["line 3, column notes", "line 3, column usage"]);
    assert!(lost.iter().all(|l| l.reason.contains("line 2")), "{lost:?}");
}

#[test]
fn a_row_of_another_section_is_not_merged_and_its_messages_are_lost_as_taken() {
    let (list, lost) = imported(&[full(&[]), full(&[("section", "Amp")])]);
    assert_eq!(list.len(), 1);
    for column in ["cc_msb", "nrpn_msb"] {
        let place = format!("line 3, column {column}");
        assert!(lost.iter().any(|l| l.place == place), "{place}: {lost:?}");
    }
}

#[test]
fn a_row_that_differs_in_name_bounds_default_orientation_or_message_is_not_merged() {
    for (column, value) in [
        ("parameter_name", "Other"),
        ("cc_min_value", "1"),
        ("cc_max_value", "62"),
        ("cc_default_value", "11"),
        ("nrpn_max_value", "62"),
        ("nrpn_default_value", "11"),
        ("orientation", "centered"),
        ("nrpn_lsb", "3"),
    ] {
        let (_, lost) = imported(&[full(&[]), full(&[(column, value)])]);
        assert!(lost.iter().any(|l| l.place == "line 3, column cc_msb"), "{column}: {lost:?}");
    }
}

#[test]
fn a_value_shown_twice_does_not_count_when_the_slices_are_judged() {
    let half = |min: &'static str, max: &'static str, name: &'static str| {
        vec![("parameter_name", name), ("cc_msb", "5"), ("cc_min_value", min), ("cc_max_value", max)]
    };
    let low = half("0", "63", "Low");
    let high = half("64", "127", "High");
    for rows in [[low.clone(), low.clone(), high.clone()], [low.clone(), high.clone(), low.clone()], [low, high.clone(), high]] {
        let (list, lost) = imported(&rows);
        let got: Vec<_> = list.iter().map(|e| (e.title.as_deref().unwrap(), e.ways()[0].slice)).collect();
        assert_eq!(got, [("Low", Some([0, 63])), ("High", Some([64, 127]))], "{rows:?}");
        assert!(lost.is_empty(), "{lost:?}");
    }
}
