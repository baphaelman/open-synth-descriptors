//! The conformance cases proposal 0027 names, the suite that carries them, and what the text of 0.7
//! and the proposal say of the pieces of a reading.

use crate::common;

use serde_json::Value;

/// The cases a reader accepts, under `conformance/0.7/read/`.
const ACCEPTED: [&str; 8] = [
    "control-reading-ways-and-values-accepted",
    "control-reading-ways-repeating-another-entry-accepted",
    "control-reading-ways-repeated-between-readings-accepted",
    "control-reading-ways-on-a-control-without-a-way-accepted",
    "params-entry-reading-sysex-way-accepted",
    "control-reading-locator-page-accepted",
    "control-reading-locator-section-accepted",
    "control-reading-without-a-piece-accepted",
];

/// The refused cases: the folder under `conformance/`, the kind, the end of the pointer.
const REFUSED: [(&str, &str, &str); 21] = [
    ("0.7/read/control-reading-ways-empty-refused", "BadValue", "/readings/0/ways"),
    ("0.7/read/control-reading-ways-not-a-list-refused", "BadValue", "/readings/0/ways"),
    ("0.7/read/control-reading-sysex-way-on-a-control-refused", "BadValue", "/readings/0/ways/0/ctrlType"),
    ("0.7/read/params-reading-way-with-in-refused", "UnknownField", "/readings/0/ways/0/in"),
    ("0.7/read/control-reading-way-without-value-bits-refused", "Missing", "/readings/0/ways/0/value_bits"),
    ("0.7/read/control-reading-way-slice-reversed-refused", "BadValue", "/readings/0/ways/0/slice"),
    ("0.7/read/control-reading-values-empty-refused", "BadValue", "/readings/0/values"),
    ("0.7/read/control-reading-values-not-a-list-refused", "BadValue", "/readings/0/values"),
    ("0.7/read/control-reading-value-without-title-refused", "Missing", "/readings/0/values/0/title"),
    ("0.7/read/control-reading-value-outside-the-scale-refused", "BadValue", "/readings/0/values/0/value"),
    ("0.7/read/control-reading-locator-not-an-object-refused", "BadValue", "/readings/0/locator"),
    ("0.7/read/control-reading-locator-empty-object-refused", "BadValue", "/readings/0/locator"),
    ("0.7/read/control-reading-locator-page-and-section-refused", "BadValue", "/readings/0/locator"),
    ("0.7/read/control-reading-locator-page-empty-refused", "BadValue", "/readings/0/locator/page"),
    ("0.7/read/control-reading-locator-unknown-key-refused", "UnknownField", "/readings/0/locator/line"),
    ("0.7/read/control-reading-locator-without-source-refused", "Missing", "/readings/0/source"),
    ("0.7/read/command-reading-ways-refused", "UnknownField", "/commands/0/readings/0/ways"),
    ("0.7/read/command-reading-values-refused", "UnknownField", "/commands/0/readings/0/values"),
    ("0.7/read/command-reading-locator-refused", "UnknownField", "/commands/0/readings/0/locator"),
    ("0.6/read/control-reading-locator-refused", "UnknownField", "/cc_params/entries/0/readings"),
    // The rule on possible meanings, with its case.
    ("0.7/read/possible-meanings-values-in-a-reading-refused", "UnknownField", "/readings/0/values"),
];

fn text(path: &str) -> String {
    std::fs::read_to_string(common::repo().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn case(folder: &str) -> Value {
    serde_json::from_str(&text(&format!("conformance/{folder}/case.json"))).unwrap()
}

#[test]
fn the_accepted_cases_of_the_proposal_exist_and_give_their_descriptor_back_as_written() {
    for name in ACCEPTED {
        let folder = format!("0.7/read/{name}");
        let case = case(&folder);
        let descriptor: Value = serde_json::from_str(&text(&format!("conformance/{folder}/descriptor.json"))).unwrap();
        assert_eq!(case.get("result"), Some(&descriptor), "{name}");
    }
}

#[test]
fn the_entry_without_a_way_case_warns_of_the_partial_control() {
    let case = case("0.7/read/control-reading-ways-on-a-control-without-a-way-accepted");
    assert_eq!(case["warnings"][0]["kind"], "PartialControl", "{case}");
}

#[test]
fn the_refused_cases_of_the_proposal_give_their_kind_at_their_place() {
    for (folder, kind, end) in REFUSED {
        let case = case(folder);
        assert_eq!(case["fault"]["kind"], kind, "{folder}: {case}");
        let pointer = case["fault"]["pointer"].as_str().unwrap();
        assert!(pointer.ends_with(end), "{folder}: {pointer} does not end with {end}");
    }
}

#[test]
fn the_cases_only_the_reader_refuses_say_the_schema_accepts_them() {
    for name in ["control-reading-way-slice-reversed-refused", "control-reading-value-outside-the-scale-refused"] {
        assert_eq!(case(&format!("0.7/read/{name}"))["schema_accepts"], true, "{name}");
    }
}

#[test]
fn the_suite_rises_by_a_minor_version_for_the_cases_added() {
    let version = text("conformance/VERSION");
    let parts: Vec<u32> = version.trim().split('.').map(|p| p.parse().unwrap()).collect();
    assert!((parts[0], parts[1]) >= (1, 23), "{version}");
}

/// The section of a document from the line that opens with `head` to the next heading of its level.
fn section(document: &str, head: &str) -> String {
    let level = head.split(' ').next().unwrap();
    let all = text(document);
    let start = all.lines().position(|l| l.starts_with(head)).unwrap_or_else(|| panic!("{document}: no {head}"));
    all.lines()
        .skip(start + 1)
        .take_while(|l| !(l.starts_with('#') && l.split(' ').next().is_some_and(|h| h.len() <= level.len())))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn section_5_3_6_of_0_7_states_the_keys_and_names_the_cases() {
    let s = section("spec/0.7.md", "### 5.3.6 ");
    for word in ["`ways`", "`values`", "`locator`", "`page`", "`section`", "0027", "UnknownField", "BadValue", "Missing"] {
        assert!(s.contains(word), "5.3.6 does not say {word}");
    }
    let meanings = section("spec/0.7.md", "### 5.3.9");
    for name in ACCEPTED.iter().copied().chain(REFUSED.iter().map(|(f, _, _)| f.rsplit('/').next().unwrap())) {
        // The case on possible meanings may be named beside the table of 5.3.9.
        let named = s.contains(name) || (name.starts_with("possible-meanings") && meanings.contains(name));
        assert!(named, "5.3.6 does not name the case {name}");
    }
}

#[test]
fn section_5_3_6_of_0_7_no_longer_says_a_reading_replaces_only_title_and_range() {
    let s = section("spec/0.7.md", "### 5.3.6 ");
    assert!(!s.contains("`title` and `range` raw"), "{s}");
}

/// The row of the tables of faults that refuses `values` of a reading of an entry a meaning of which
/// has `values`.
const ROW: &str = "| `E/readings/K/values` | `UnknownField` |";

#[test]
fn the_table_of_faults_of_possible_meanings_holds_the_values_of_a_reading() {
    let s = section("spec/0.7.md", "### 5.3.9");
    let title = s.find("`E/readings/K/title`").expect("the row of the title of a reading");
    let values = s.find(ROW).expect("the row of the values of a reading");
    let entry = s.find("| `E/values` |").expect("the row of the values of the entry");
    assert!(title < values && values < entry, "the order of the rows");
}

const PROPOSAL: &str = "spec/proposals/0027-a-reading-certifies-the-pieces-it-writes-and-cites-its-page.md";

#[test]
fn proposal_0027_is_back_to_draft_its_text_having_changed() {
    let status = section(PROPOSAL, "## Status");
    assert!(status.contains("State: `draft`"), "{status}");
    let since = status.lines().find(|l| l.contains("Candidate since:")).unwrap();
    assert!(since.trim_end().ends_with("Candidate since: —"), "{since}");
}

#[test]
fn proposal_0027_states_the_rule_on_possible_meanings_without_a_condition_with_its_row() {
    let all = text(PROPOSAL);
    assert!(!all.contains("If [proposal 0025]"), "the sentence on proposal 0025 stays conditional");
    assert!(section(PROPOSAL, "### What a reader refuses").contains("a meaning"), "no row on possible meanings");
    assert!(all.contains("possible-meanings-values-in-a-reading-refused"), "no case on possible meanings");
}

#[test]
fn proposal_0027_lists_the_two_limits_among_its_open_points() {
    let points = section(PROPOSAL, "### Open points");
    assert!(points.contains("meaning"), "the pieces of a meaning are not covered: {points}");
    assert!(points.contains("whole"), "a way is covered only whole: {points}");
}
