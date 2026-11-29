//! The import of a pencilresearch/midi CSV whose rows take one message: separated by slices when
//! their ranges in the bounds columns of that message are pairwise disjoint (spec/0.7.md, `slice`
//! and the one rule of claims), else a named loss (osd-formats/docs/CADRE.md R8).

use crate::common::{csv, entries, row, source};
use osd_formats::{import, Format, Loss};

type Cells = &'static [(&'static str, &'static str)];
/// The kind, the numbers and the slice of a way.
type Sliced = (&'static str, Vec<i64>, Option<[i64; 2]>);

/// The import of the rows, each given a name of its own (`L2` for the row of line 2); the document
/// reads strictly in 0.7, and the import writes neither `contexts` nor `in`.
fn imported(rows: &[Cells]) -> (Vec<osd::CcEntry>, Vec<Loss>) {
    let rows: Vec<Vec<String>> = rows
        .iter()
        .enumerate()
        .map(|(n, cells)| {
            let name = format!("L{}", n + 2);
            let mut all = vec![("parameter_name", name.as_str())];
            all.extend_from_slice(cells);
            row(&all)
        })
        .collect();
    let t = import(&csv(&rows), Format::MidiCsv, &source()).unwrap_or_else(|f| panic!("refused: {f:?}"));
    assert_eq!(t.value.schema, Some(osd::Version::V0_7));
    let text = osd::write(&osd::Descriptor::Device(Box::new(t.value.clone())));
    assert!(osd::read(&text, osd::Kind::Device).is_ok(), "the import does not read in 0.7: {text}");
    assert!(!text.contains("\"contexts\"") && !text.contains("\"in\":"), "the CSV names no dimension: {text}");
    (entries(&t.value).to_vec(), t.lost)
}

/// The name of each control, with the kind, the numbers and the slice of each of its ways.
fn slices(list: &[osd::CcEntry]) -> Vec<(String, Vec<Sliced>)> {
    list.iter()
        .map(|e| {
            let ways = e.ways().into_iter().map(|w| {
                let kind = if w.ctrl_type == "cc" { "cc" } else { "nrpn" };
                (kind, w.ctrl_index.clone().unwrap_or_default(), w.slice)
            });
            (e.title.clone().unwrap_or_default(), ways.collect())
        })
        .collect()
}

fn one(title: &str, kind: &'static str, numbers: &[i64], slice: Option<[i64; 2]>) -> (String, Vec<Sliced>) {
    (title.to_string(), vec![(kind, numbers.to_vec(), slice)])
}

fn places(lost: &[Loss]) -> Vec<&str> {
    lost.iter().map(|l| l.place.as_str()).collect()
}

/// The loss at the cell says the message is already taken and names the line of the way written.
#[track_caller]
fn taken_by(lost: &[Loss], line: usize, column: &str, kept: usize) {
    let place = format!("line {line}, column {column}");
    let found: Vec<&Loss> = lost.iter().filter(|l| l.place == place).collect();
    assert_eq!(found.len(), 1, "one loss at {place}: {lost:?}");
    let reason = &found[0].reason;
    assert!(reason.contains("already"), "{place}: the reason says the message is already taken: {reason}");
    let named = format!("line {kept}");
    let names_it = reason.match_indices(&named).any(|(at, _)| !reason[at + named.len()..].starts_with(|c: char| c.is_ascii_digit()));
    assert!(names_it, "{place}: the reason names {named}: {reason}");
}

const LOW: Cells = &[("cc_msb", "5"), ("cc_min_value", "0"), ("cc_max_value", "63")];
const HIGH: Cells = &[("cc_msb", "5"), ("cc_min_value", "64"), ("cc_max_value", "127")];
const WHOLE: Cells = &[("cc_msb", "5"), ("cc_min_value", "0"), ("cc_max_value", "127")];

#[test]
fn two_rows_of_one_cc_with_disjoint_ranges_give_two_controls_each_sliced_to_its_range() {
    let (list, lost) = imported(&[LOW, HIGH]);
    assert_eq!(slices(&list), [one("L2", "cc", &[5], Some([0, 63])), one("L3", "cc", &[5], Some([64, 127]))]);
    let ranges: Vec<_> = list.iter().map(|e| e.ways()[0].range).collect();
    assert_eq!(ranges, [Some([0, 63]), Some([64, 127])]);
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn any_number_of_disjoint_ranges_in_any_order_each_give_a_sliced_control_one_value_wide_included() {
    let (list, lost) = imported(&[
        &[("cc_msb", "5"), ("cc_min_value", "64"), ("cc_max_value", "127")],
        &[("cc_msb", "5"), ("cc_min_value", "0"), ("cc_max_value", "0")],
        &[("cc_msb", "5"), ("cc_min_value", "1"), ("cc_max_value", "1")],
        &[("cc_msb", "5"), ("cc_min_value", "10"), ("cc_max_value", "63")],
    ]);
    let expected = [[64, 127], [0, 0], [1, 1], [10, 63]];
    let expected: Vec<_> = expected.iter().enumerate().map(|(n, s)| one(&format!("L{}", n + 2), "cc", &[5], Some(*s))).collect();
    assert_eq!(slices(&list), expected);
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn rows_of_one_nrpn_with_disjoint_ranges_in_its_bounds_columns_are_sliced() {
    let (list, lost) = imported(&[
        &[("nrpn_msb", "1"), ("nrpn_lsb", "2"), ("nrpn_min_value", "0"), ("nrpn_max_value", "99")],
        &[("nrpn_msb", "1"), ("nrpn_lsb", "2"), ("nrpn_min_value", "100"), ("nrpn_max_value", "16383")],
    ]);
    assert_eq!(slices(&list), [one("L2", "nrpn", &[1, 2], Some([0, 99])), one("L3", "nrpn", &[1, 2], Some([100, 16383]))]);
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn rows_of_one_14_bit_cc_pair_with_disjoint_ranges_are_sliced() {
    let (list, lost) = imported(&[
        &[("cc_msb", "1"), ("cc_lsb", "33"), ("cc_min_value", "0"), ("cc_max_value", "8191")],
        &[("cc_msb", "1"), ("cc_lsb", "33"), ("cc_min_value", "8192"), ("cc_max_value", "16383")],
    ]);
    assert_eq!(slices(&list), [one("L2", "cc", &[1, 33], Some([0, 8191])), one("L3", "cc", &[1, 33], Some([8192, 16383]))]);
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn a_row_with_two_messages_is_sliced_on_each_one_that_its_own_columns_separate() {
    let first: Cells = &[("cc_msb", "5"), ("cc_min_value", "0"), ("cc_max_value", "63"), ("nrpn_msb", "1"), ("nrpn_lsb", "2"), ("nrpn_min_value", "0"), ("nrpn_max_value", "99")];
    let second: Cells = &[("cc_msb", "5"), ("cc_min_value", "64"), ("cc_max_value", "127"), ("nrpn_msb", "1"), ("nrpn_lsb", "2"), ("nrpn_min_value", "100"), ("nrpn_max_value", "200")];
    let (list, lost) = imported(&[first, second]);
    let both = |title: &str, cc: [i64; 2], nrpn: [i64; 2]| (title.to_string(), vec![("cc", vec![5], Some(cc)), ("nrpn", vec![1, 2], Some(nrpn))]);
    assert_eq!(slices(&list), [both("L2", [0, 63], [0, 99]), both("L3", [64, 127], [100, 200])]);
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn a_message_no_other_row_takes_gets_no_slice_beside_a_separated_one() {
    let first: Cells = &[("cc_msb", "5"), ("cc_min_value", "0"), ("cc_max_value", "63"), ("nrpn_msb", "1"), ("nrpn_lsb", "2"), ("nrpn_min_value", "0"), ("nrpn_max_value", "99")];
    let other: Cells = &[("cc_msb", "6"), ("cc_min_value", "0"), ("cc_max_value", "63")];
    let (list, lost) = imported(&[first, HIGH, other]);
    assert_eq!(
        slices(&list),
        [
            ("L2".to_string(), vec![("cc", vec![5], Some([0, 63])), ("nrpn", vec![1, 2], None)]),
            one("L3", "cc", &[5], Some([64, 127])),
            one("L4", "cc", &[6], None),
        ]
    );
    assert!(lost.is_empty(), "{lost:?}");
}

#[test]
fn a_range_meeting_another_leaves_the_first_row_alone_without_a_slice_even_when_a_later_one_is_disjoint() {
    let (list, lost) = imported(&[LOW, WHOLE, HIGH]);
    assert_eq!(slices(&list), [one("L2", "cc", &[5], None)]);
    assert_eq!(places(&lost), ["line 3", "line 3, column cc_msb", "line 4", "line 4, column cc_msb"]);
    taken_by(&lost, 3, "cc_msb", 2);
    taken_by(&lost, 4, "cc_msb", 2);
}

#[test]
fn whatever_the_order_of_rows_that_are_not_separated_only_the_first_is_written() {
    for rows in [[WHOLE, LOW, HIGH], [HIGH, WHOLE, LOW], [LOW, HIGH, WHOLE], [HIGH, LOW, WHOLE]] {
        let (list, lost) = imported(&rows);
        assert_eq!(slices(&list), [one("L2", "cc", &[5], None)], "{rows:?}");
        taken_by(&lost, 3, "cc_msb", 2);
        taken_by(&lost, 4, "cc_msb", 2);
    }
}

#[test]
fn two_ranges_that_share_a_bound_are_not_separated() {
    let to_63: Cells = &[("cc_msb", "5"), ("cc_min_value", "0"), ("cc_max_value", "63")];
    let from_63: Cells = &[("cc_msb", "5"), ("cc_min_value", "63"), ("cc_max_value", "127")];
    for rows in [[to_63, from_63], [from_63, to_63]] {
        let (list, lost) = imported(&rows);
        assert_eq!(slices(&list), [one("L2", "cc", &[5], None)], "{rows:?}");
        taken_by(&lost, 3, "cc_msb", 2);
    }
}

#[test]
fn a_row_without_both_bounds_keeps_its_message_from_being_sliced() {
    for short in [
        &[("cc_msb", "5")] as Cells,
        &[("cc_msb", "5"), ("cc_min_value", "100")],
        &[("cc_msb", "5"), ("cc_max_value", "127")],
    ] {
        for rows in [[LOW, short, HIGH], [short, LOW, HIGH], [LOW, HIGH, short]] {
            let (list, lost) = imported(&rows);
            assert_eq!(slices(&list), [one("L2", "cc", &[5], None)], "{rows:?}");
            taken_by(&lost, 3, "cc_msb", 2);
            taken_by(&lost, 4, "cc_msb", 2);
        }
    }
}

#[test]
fn a_range_held_from_the_columns_of_the_other_message_does_not_separate() {
    // The second row has no NRPN bounds: its NRPN way takes the CC's range, which separates nothing.
    let first: Cells = &[("cc_msb", "5"), ("cc_min_value", "0"), ("cc_max_value", "63"), ("nrpn_msb", "1"), ("nrpn_lsb", "2"), ("nrpn_min_value", "0"), ("nrpn_max_value", "63")];
    let second: Cells = &[("cc_msb", "5"), ("cc_min_value", "64"), ("cc_max_value", "127"), ("nrpn_msb", "1"), ("nrpn_lsb", "2")];
    let (list, lost) = imported(&[first, second]);
    assert_eq!(
        slices(&list),
        [
            ("L2".to_string(), vec![("cc", vec![5], Some([0, 63])), ("nrpn", vec![1, 2], None)]),
            one("L3", "cc", &[5], Some([64, 127])),
        ]
    );
    assert_eq!(places(&lost), ["line 3, column nrpn_msb"]);
    taken_by(&lost, 3, "nrpn_msb", 2);
}

#[test]
fn a_cc_range_held_from_the_nrpn_columns_does_not_separate_and_the_row_keeps_its_nrpn() {
    let second: Cells = &[("cc_msb", "5"), ("nrpn_msb", "1"), ("nrpn_lsb", "2"), ("nrpn_min_value", "64"), ("nrpn_max_value", "127")];
    let (list, lost) = imported(&[LOW, second]);
    assert_eq!(slices(&list), [one("L2", "cc", &[5], None), one("L3", "nrpn", &[1, 2], None)]);
    assert_eq!(places(&lost), ["line 3, column cc_msb"]);
    taken_by(&lost, 3, "cc_msb", 2);
}

#[test]
fn a_cc_number_shared_by_a_14_bit_pair_and_a_7_bit_cc_is_not_sliced() {
    let pair: Cells = &[("cc_msb", "5"), ("cc_lsb", "37"), ("cc_min_value", "200"), ("cc_max_value", "300")];
    for rows in [[LOW, HIGH, pair], [LOW, pair, HIGH]] {
        let (list, lost) = imported(&rows);
        assert_eq!(slices(&list), [one("L2", "cc", &[5], None)], "{rows:?}");
        taken_by(&lost, 3, "cc_msb", 2);
        taken_by(&lost, 4, "cc_msb", 2);
    }
    let (list, lost) = imported(&[pair, LOW, HIGH]);
    assert_eq!(slices(&list), [one("L2", "cc", &[5, 37], None)]);
    taken_by(&lost, 3, "cc_msb", 2);
    taken_by(&lost, 4, "cc_msb", 2);
}

#[test]
fn two_pairs_sharing_one_cc_number_are_not_sliced() {
    let first: Cells = &[("cc_msb", "5"), ("cc_lsb", "37"), ("cc_min_value", "0"), ("cc_max_value", "100")];
    let second: Cells = &[("cc_msb", "6"), ("cc_lsb", "37"), ("cc_min_value", "200"), ("cc_max_value", "300")];
    let (list, lost) = imported(&[first, second]);
    assert_eq!(slices(&list), [one("L2", "cc", &[5, 37], None)]);
    taken_by(&lost, 3, "cc_msb", 2);
}

#[test]
fn a_loss_of_a_taken_nrpn_names_the_line_of_the_way_written() {
    let a: Cells = &[("nrpn_msb", "1"), ("nrpn_lsb", "2")];
    let other: Cells = &[("cc_msb", "9")];
    let (list, lost) = imported(&[other, a, a]);
    assert_eq!(list.len(), 2);
    taken_by(&lost, 4, "nrpn_msb", 3);
}

#[test]
fn a_section_notes_or_usage_does_not_separate_two_rows() {
    for column in ["section", "notes", "usage"] {
        let one_row = |name: &str, value: &str| row(&[("parameter_name", name), (column, value), ("cc_msb", "5")]);
        // Rows of two sections show two values; elsewhere the names tell them apart.
        let second = if column == "section" { "First" } else { "Second" };
        let t = import(&csv(&[one_row("First", "A"), one_row(second, "B")]), Format::MidiCsv, &source()).unwrap();
        assert_eq!(entries(&t.value).len(), 1, "{column}");
        assert_eq!(entries(&t.value)[0].ways()[0].slice, None, "{column}");
        taken_by(&t.lost, 3, "cc_msb", 2);
    }
}
