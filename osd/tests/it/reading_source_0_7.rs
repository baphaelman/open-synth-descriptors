//! What the `source` of a reading names (`spec/0.7.md`, 5.3.4 and 23.43): which sources judge it
//! in a file read alone and in a resolution, the same rule in proposals 0006 and 0022, that a
//! `source` is never empty (5.3.4, 5.3.6), and the conformance cases that hold it.

use crate::common;

use serde_json::{json, Value};
use std::collections::BTreeMap;

fn text_of(path: &str) -> String {
    std::fs::read_to_string(common::repo().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The lines of `path` under the heading that starts with `heading`, up to the next heading of
/// its level or above: one paragraph per line.
fn section(path: &str, heading: &str) -> Vec<String> {
    let text = text_of(path);
    let level = heading.chars().take_while(|c| *c == '#').count();
    let above = |l: &&str| {
        let n = l.chars().take_while(|c| *c == '#').count();
        n > 0 && n <= level
    };
    let lines: Vec<String> = text.lines().skip_while(|l| !l.starts_with(heading)).skip(1).take_while(|l| !above(l)).map(str::to_string).collect();
    assert!(!lines.is_empty(), "{path} has no section {heading:?}");
    lines
}

/// One paragraph of `lines` holds every one of `words`.
#[track_caller]
fn one_paragraph_says(lines: &[String], words: &[&str]) {
    assert!(
        lines.iter().any(|l| !l.starts_with("Cases:") && words.iter().all(|w| l.contains(w))),
        "no paragraph says {words:?}:\n{}",
        lines.join("\n")
    );
}

fn readings_section() -> Vec<String> {
    section("spec/0.7.md", "### 5.3.4 ")
}

/// A device file of 0.7 that holds the keys of `extra`.
fn device(extra: Value) -> String {
    let mut d = json!({"$schema": "https://w3id.org/osd/0.7/device.schema.json", "device": {"name": "T", "osc_prefix": "/t"}});
    for (k, v) in extra.as_object().unwrap() {
        d[k] = v.clone();
    }
    d.to_string()
}

// ---- 5.3.4: a file without `midi_of` read alone ----

#[test]
fn the_text_judges_a_file_without_midi_of_read_alone_on_its_sources_and_midi_of_sources_a_profile_entry_included() {
    let section = readings_section();
    one_paragraph_says(
        &section,
        &["MUST", "`source`", "command", "control", "`midi_of`", "without being resolved", "`sources`", "`midi_of_sources`", "`profile`"],
    );
    let text = section.join("\n");
    assert!(!text.contains("of the `sources` of the file alone"), "the text still judges a file alone on its `sources` only:\n{text}");
}

// ---- 5.3.4: a `midi_of` file read alone, then resolved ----

#[test]
fn the_text_says_a_reader_does_not_refuse_a_midi_of_file_read_alone_for_a_source_its_lists_do_not_hold() {
    one_paragraph_says(&readings_section(), &["MUST NOT refuse", "`midi_of`", "`source`", "`id`"]);
}

#[test]
fn the_sentence_of_the_refusals_bounds_a_source_that_names_no_id_by_midi_of() {
    let section = readings_section();
    let refusals = section.iter().find(|l| l.starts_with("A reader MUST refuse")).expect("the paragraph of the refusals of 5.3.4");
    assert!(refusals.contains("`source`"), "{refusals}");
    assert!(refusals.contains("`midi_of`"), "the refusal of a `source` that names no `id` has no bound for a `midi_of` file read alone: {refusals}");
}

#[test]
fn the_text_says_the_resolution_judges_each_kept_reading_on_the_sources_written_in_the_files_joined() {
    one_paragraph_says(
        &readings_section(),
        &["MUST", "resol", "`midi_of`", "`source`", "`sources`", "`midi_of_sources`", "file asked for", "target", "`BadValue`", "pointer", "joined device"],
    );
}

#[test]
fn the_text_judges_a_file_without_midi_of_the_end_of_a_chain_included_on_its_own_sources_in_a_resolution() {
    one_paragraph_says(
        &readings_section(),
        &["MUST", "without `midi_of`", "chain", "resol", "`source`", "its own", "kept", "discard", "that file", "pointer"],
    );
}

#[test]
fn the_text_says_a_reading_of_a_midi_of_file_that_the_join_discards_is_not_judged() {
    let section = readings_section();
    assert!(
        section.iter().map(|l| l.to_lowercase()).any(|l| ["reading", "`midi_of`", "replace", "judge", " not "].iter().all(|w| l.contains(w))),
        "no paragraph of 5.3.4 says a reading of a `midi_of` file that the join discards (its command or control replaced) is not judged:\n{}",
        section.join("\n")
    );
}

// ---- 5.3.4 and 23.43: the sources the resolution adds from profiles ----

#[test]
fn the_text_leaves_the_sources_the_resolution_adds_from_profiles_out_of_the_set_a_reading_names() {
    one_paragraph_says(&readings_section(), &["`source`", "profile", "23.42"]);
}

#[test]
fn the_rule_of_the_sources_of_a_profile_says_it_speaks_of_those_added_and_keeps_an_entry_a_file_writes() {
    let rule = section("spec/0.7.md", "### 23.43 ");
    let paragraph = rule
        .iter()
        .find(|l| l.contains("of a reading") && l.contains("source of a profile") && l.contains("judge"))
        .or_else(|| rule.iter().find(|l| l.contains("`source` of a reading")))
        .expect("the paragraph of 23.43 on the `source` of a reading");
    assert!(paragraph.contains("append") || paragraph.contains("add"), "it does not say it speaks of the sources the resolution adds: {paragraph}");
    assert!(paragraph.contains("write") || paragraph.contains("written"), "it does not say what a file writes stays in the set: {paragraph}");
    assert!(paragraph.contains("`profile`"), "it does not name an entry marked `profile`: {paragraph}");
}

#[test]
fn a_resolution_keeps_in_the_set_an_entry_marked_profile_that_a_target_writes_itself() {
    let reading = json!([{"state": "valid", "firmware": "1", "source": "written"}]);
    for list in ["sources", "midi_of_sources"] {
        let mut credit = json!({});
        credit[list] = json!([{"type": "vendor-doc", "id": "written", "profile": "acme"}]);
        let files: BTreeMap<String, String> = [
            ("acme/a".to_string(), device(json!({"midi_of": "acme/b", "commands": [{"osc": "/dump", "readings": reading}]}))),
            ("acme/b".to_string(), device(credit)),
        ]
        .into();
        osd::resolve("acme/a", &files).unwrap_or_else(|f| panic!("{list}: {f}"));
    }
}

// ---- the end of a chain: judged on its own text ----

#[test]
fn a_resolution_refuses_in_the_end_of_a_chain_a_reading_that_names_a_source_it_does_not_write_even_discarded() {
    let reading = json!([{"state": "valid", "firmware": "1", "source": "only-a"}]);
    let way = json!([{"ctrlType": "cc", "ctrlIndex": [74]}]);
    let command = json!({"commands": [{"osc": "/dump", "readings": reading}]});
    let control = json!({"cc_params": {"entries": [{"osc": "/cutoff", "readings": reading, "ways": way}]}});
    let replacing = [
        json!({"commands": [{"osc": "/dump"}]}),
        json!({"cc_params": {"entries": [{"osc": "/cutoff", "ways": way}]}}),
    ];
    for (end, replaced, pointer) in [
        (command, &replacing[0], "/commands/0/readings/0/source"),
        (control, &replacing[1], "/cc_params/entries/0/readings/0/source"),
    ] {
        let mut asked = replaced.clone();
        asked["midi_of"] = json!("acme/b");
        asked["sources"] = json!([{"type": "vendor-doc", "id": "only-a"}]);
        let files: BTreeMap<String, String> = [
            ("acme/a".to_string(), device(asked)),
            ("acme/b".to_string(), device(json!({"midi_of": "acme/c"}))),
            ("acme/c".to_string(), device(end)),
        ]
        .into();
        let fault = osd::resolve("acme/a", &files).expect_err(pointer);
        assert_eq!(
            (fault.kind, fault.file.as_deref(), fault.pointer.as_str()),
            (osd::FaultKind::BadValue, Some("acme/c"), pointer),
            "{fault}"
        );
    }
}

// ---- the cases ----

const CASES: [&str; 5] = [
    "0.7/read/reading-source-of-midi-of-sources-accepted",
    "0.7/read/midi-of-file-alone-reading-source-unknown-accepted",
    "0.7/resolve/midi-of-chain-reading-names-a-source-of-the-file-asked-accepted",
    "0.7/resolve/midi-of-chain-kept-reading-names-no-source-refused",
    "0.7/resolve/midi-of-chain-end-reading-names-a-source-of-the-file-asked-refused",
];

#[test]
fn the_cases_line_of_the_readings_names_the_cases_of_the_source_of_a_reading() {
    let section = readings_section();
    let cases = section.iter().find(|l| l.starts_with("Cases:")).expect("the Cases line of 5.3.4");
    for case in CASES {
        assert!(common::repo().join("conformance").join(case).join("case.json").is_file(), "{case}");
        assert!(cases.contains(&format!("`{case}`")), "the Cases line of 5.3.4 does not name {case}");
    }
}

#[test]
fn the_version_of_the_suite_that_holds_these_cases_is_at_least_1_21() {
    let version = text_of("conformance/VERSION");
    let mut parts = version.trim().split('.').map(|p| p.parse::<u32>().unwrap());
    let found = (parts.next().unwrap(), parts.next().unwrap());
    assert!(found >= (1, 21), "{version}");
}

// ---- 5.3.4 and 5.3.6: a `source` is never empty ----

/// A reading of `source`.
fn reading_of(source: &str) -> Value {
    json!({"state": "valid", "firmware": "1", "source": source})
}

/// The kinds of reading, by the list that holds the entry of the reading.
const KINDS: [&str; 3] = ["commands", "cc_params", "params"];

/// The keys of a file that writes in the list of `kind` the entries `(address, number, readings)`;
/// a `params` table of a file without `midi_of` (`end`) has the three keys of its shape.
fn entries(kind: &str, end: bool, list: &[(&str, u8, Option<Value>)]) -> Value {
    let list: Vec<Value> = list
        .iter()
        .map(|(osc, number, readings)| {
            let mut entry = json!({"osc": osc});
            match kind {
                "cc_params" => entry["ways"] = json!([{"ctrlType": "cc", "ctrlIndex": [number]}]),
                "params" => entry["ways"] = json!([{"ctrlType": "sysex", "id": number}]),
                _ => {}
            }
            if let Some(r) = readings {
                entry["readings"] = r.clone();
            }
            entry
        })
        .collect();
    match kind {
        "commands" => json!({"commands": list}),
        "params" if end => json!({"params": {"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7", "entries": list}}),
        _ => json!({kind: {"entries": list}}),
    }
}

/// The pointer of the `source` of reading `reading` of entry `entry` of the list of `kind`.
fn source_pointer(kind: &str, entry: usize, reading: usize) -> String {
    let list = if kind == "commands" { "/commands".to_string() } else { format!("/{kind}/entries") };
    format!("{list}/{entry}/readings/{reading}/source")
}

fn midi_of(target: &str, mut keys: Value) -> Value {
    keys["midi_of"] = json!(target);
    keys
}

#[track_caller]
fn read_refuses_at(text: &str, pointer: &str) {
    let fault = osd::read(text, osd::Kind::Device).expect_err(&format!("refused at {pointer}: {text}"));
    assert_eq!((fault.kind, fault.pointer.as_str()), (osd::FaultKind::BadValue, pointer), "{fault}");
}

#[test]
fn a_midi_of_file_read_alone_is_refused_for_an_empty_source_of_a_reading_at_that_source() {
    for kind in KINDS {
        let own = entries(kind, false, &[("/dump", 74, Some(json!([reading_of("")])))]);
        read_refuses_at(&device(midi_of("acme/b", own)), &source_pointer(kind, 0, 0));
    }
}

#[test]
fn a_midi_of_file_read_alone_is_refused_at_the_empty_source_among_other_entries_and_readings() {
    for kind in KINDS {
        let readings = json!([reading_of("elsewhere"), reading_of("")]);
        let own = entries(kind, false, &[("/first", 1, None), ("/dump", 74, Some(readings))]);
        let mut file = midi_of("acme/b", own);
        file["sources"] = json!([{"type": "vendor-doc", "id": "mine"}]);
        read_refuses_at(&device(file), &source_pointer(kind, 1, 1));
    }
}

#[test]
fn a_midi_of_file_read_alone_keeps_a_source_that_is_not_empty_and_names_no_id_of_its_lists() {
    for kind in KINDS {
        for source in [" ", "elsewhere"] {
            let own = entries(kind, false, &[("/dump", 74, Some(json!([reading_of(source)])))]);
            let text = device(midi_of("acme/b", own));
            osd::read(&text, osd::Kind::Device).unwrap_or_else(|f| panic!("{f}\n{text}"));
        }
    }
}

#[test]
fn a_file_without_midi_of_is_refused_for_an_empty_source_of_a_reading_at_that_source() {
    for kind in KINDS {
        let own = entries(kind, true, &[("/dump", 74, Some(json!([reading_of("")])))]);
        read_refuses_at(&device(own), &source_pointer(kind, 0, 0));
    }
}

/// Resolves `acme/a` of the chain A → B → C and expects the refusal of the `source` of the first
/// entry of `writer`, in that file.
#[track_caller]
fn resolution_refuses_in(writer: &str, kind: &str, a: Value, b: Value, c: Value) {
    let files: BTreeMap<String, String> = [
        ("acme/a".to_string(), device(midi_of("acme/b", a))),
        ("acme/b".to_string(), device(midi_of("acme/c", b))),
        ("acme/c".to_string(), device(c)),
    ]
    .into();
    let pointer = source_pointer(kind, 0, 0);
    let fault = osd::resolve("acme/a", &files).expect_err(&format!("{writer} {kind}: {files:?}"));
    assert_eq!(
        (fault.kind, fault.file.as_deref(), fault.pointer.as_str()),
        (osd::FaultKind::BadValue, Some(writer), pointer.as_str()),
        "{kind}: {fault}"
    );
}

#[test]
fn a_resolution_refuses_an_empty_source_the_join_keeps_in_the_file_asked_for_at_its_pointer_in_that_file() {
    for kind in KINDS {
        let a = entries(kind, false, &[("/dump", 74, Some(json!([reading_of("")])))]);
        let c = entries(kind, true, &[("/c", 1, None)]);
        resolution_refuses_in("acme/a", kind, a, json!({}), c);
    }
}

#[test]
fn a_resolution_refuses_an_empty_source_the_join_keeps_from_a_target_in_that_target_at_its_pointer_there() {
    for kind in KINDS {
        let b = entries(kind, false, &[("/dump", 74, Some(json!([reading_of("")])))]);
        let c = entries(kind, true, &[("/c", 1, None)]);
        resolution_refuses_in("acme/b", kind, json!({}), b, c);
    }
}

#[test]
fn a_resolution_refuses_an_empty_source_of_a_target_even_when_the_join_discards_the_reading() {
    for kind in KINDS {
        let a = entries(kind, false, &[("/dump", 74, None)]);
        let b = entries(kind, false, &[("/dump", 74, Some(json!([reading_of("")])))]);
        let c = entries(kind, true, &[("/c", 1, None)]);
        resolution_refuses_in("acme/b", kind, a, b, c);
    }
}

#[test]
fn a_resolution_refuses_an_empty_source_in_the_end_of_a_chain_kept_or_discarded() {
    for kind in KINDS {
        let c = entries(kind, true, &[("/dump", 74, Some(json!([reading_of("")])))]);
        resolution_refuses_in("acme/c", kind, json!({}), json!({}), c.clone());
        let replacing = entries(kind, false, &[("/dump", 74, None)]);
        resolution_refuses_in("acme/c", kind, json!({}), replacing, c);
    }
}

// ---- the text of an empty `source` ----

#[test]
fn the_text_of_the_readings_of_commands_and_of_controls_refuses_an_empty_source_in_the_file_that_writes_it() {
    for heading in ["### 5.3.4 ", "### 5.3.6 "] {
        let section = section("spec/0.7.md", heading);
        one_paragraph_says(
            &section,
            &["MUST", "`source`", "never empty", "`BadValue`", "file", "writes", "pointer", "23.33", "`midi_of`", "kept", "discard"],
        );
    }
}

#[test]
fn the_text_bounds_what_it_leaves_to_the_resolution_of_a_midi_of_file_to_a_source_that_is_not_empty() {
    let section = readings_section();
    for words in [["MUST NOT refuse", "`midi_of`"], ["joined device", "`BadValue`"], ["discards", "not judged"]] {
        let found: Vec<&String> = section.iter().filter(|l| !l.starts_with("Cases:") && words.iter().all(|w| l.contains(w))).collect();
        assert!(!found.is_empty(), "no paragraph says {words:?}");
        // The paragraph that says a `source` is never empty states the bound itself.
        for paragraph in found.into_iter().filter(|l| !l.contains("never empty")) {
            assert!(
                paragraph.contains("non-empty") || paragraph.contains("not empty"),
                "nothing bounds {words:?} to a `source` that is not empty: {paragraph}"
            );
        }
    }
}

#[test]
fn the_proposal_of_the_readings_refuses_an_empty_source_in_the_file_that_writes_it() {
    let lines = section(
        "spec/proposals/0006-a-command-carries-its-readings-each-with-its-state-and-its-firmware.md",
        "### How a reading names its firmware and its source",
    );
    one_paragraph_says(
        &lines,
        &["`source`", "never empty", "`BadValue`", "file", "writes", "pointer", "`midi_of`", "discard"],
    );
}

const EMPTY_SOURCE_CASES: [&str; 4] = [
    "0.7/read/midi-of-file-alone-reading-source-empty-refused",
    "0.7/read/midi-of-file-alone-control-reading-source-empty-refused",
    "0.7/resolve/midi-of-chain-discarded-reading-source-empty-refused",
    "0.7/resolve/midi-of-chain-kept-reading-source-empty-refused",
];

#[test]
fn the_cases_lines_of_the_readings_name_the_cases_of_an_empty_source() {
    let lines: Vec<String> = ["### 5.3.4 ", "### 5.3.6 "]
        .iter()
        .flat_map(|h| section("spec/0.7.md", h))
        .filter(|l| l.starts_with("Cases:"))
        .collect();
    for case in EMPTY_SOURCE_CASES {
        assert!(common::repo().join("conformance").join(case).join("case.json").is_file(), "{case}");
        assert!(lines.iter().any(|l| l.contains(&format!("`{case}`"))), "no Cases line of 5.3.4 or 5.3.6 names {case}");
    }
}

// ---- the proposals say the same rule ----

/// The words each proposal says of the set a `source` is judged in: the sources written in the
/// files joined (not those added from profiles), both lists of a file read alone with `profile`
/// included, and no judgement of a `midi_of` file read alone.
#[track_caller]
fn says_the_rule_of_the_source(lines: &[String]) {
    let text = lines.join("\n");
    for word in ["`midi_of`", "`sources`", "`midi_of_sources`", "`profile`", "without being resolved"] {
        assert!(text.contains(word) || (word == "`sources`" && text.contains("`_sources`")), "the text does not say {word}:\n{text}");
    }
    assert!(text.contains("append") || text.contains("add"), "nothing of the sources added from profiles:\n{text}");
    let lower = text.to_lowercase();
    assert!(
        lower.contains("must not refuse") || lower.contains("not judged") || lower.contains("not judge"),
        "nothing says a `midi_of` file read alone is not judged:\n{text}"
    );
    assert!(
        lines.iter().any(|l| l.contains("chain") && l.contains("without `midi_of`")),
        "nothing says a file without `midi_of`, the end of a chain included, is judged on its own sources:\n{text}"
    );
}

#[test]
fn the_proposal_of_the_readings_says_the_rule_of_their_source() {
    says_the_rule_of_the_source(&section(
        "spec/proposals/0006-a-command-carries-its-readings-each-with-its-state-and-its-firmware.md",
        "### How a reading names its firmware and its source",
    ));
}

#[test]
fn the_draft_of_the_origin_of_a_role_judges_its_source_by_the_same_rule() {
    says_the_rule_of_the_source(&section(
        "spec/proposals/0022-a-role-says-where-it-comes-from-and-whether-it-is-confirmed.md",
        "### What the `source` of a role names",
    ));
}

#[test]
fn the_draft_of_the_origin_of_a_role_leaves_no_open_point_on_a_midi_of_file_read_alone() {
    let open = section("spec/proposals/0022-a-role-says-where-it-comes-from-and-whether-it-is-confirmed.md", "### Open points").join("\n");
    assert!(!open.contains("`midi_of` file read alone"), "the point the text of 0.7 settles is still open:\n{open}");
}

// ---- the draft of the origin of a role bounds what it leaves to the resolution ----

const ROLE_DRAFT: &str = "spec/proposals/0022-a-role-says-where-it-comes-from-and-whether-it-is-confirmed.md";

/// The paragraph bounds the `source` it speaks of to one that is not empty.
fn bounds_to_non_empty(paragraph: &str) -> bool {
    paragraph.contains("non-empty") || paragraph.contains("not empty")
}

#[test]
fn the_draft_of_the_origin_of_a_role_says_a_resolution_refuses_a_non_empty_source_of_a_midi_of_file_in_the_file_asked_for() {
    let lines = section(ROLE_DRAFT, "### What the `source` of a role names");
    let words = ["`midi_of`", "resol", "`source`", "`id`", "refuse", "`BadValue`", "file asked for", "pointer", "joined device"];
    assert!(
        lines.iter().any(|l| bounds_to_non_empty(l) && words.iter().all(|w| l.contains(w))),
        "no paragraph says of a non-empty `source` {words:?}:\n{}",
        lines.join("\n")
    );
}

#[test]
fn the_draft_of_the_origin_of_a_role_bounds_to_a_non_empty_source_what_a_midi_of_file_read_alone_is_not_refused_for() {
    let lines = section(ROLE_DRAFT, "### What the `source` of a role names");
    let found: Vec<&String> = lines.iter().filter(|l| l.contains("MUST NOT refuse") && l.contains("`midi_of`")).collect();
    assert!(!found.is_empty(), "no paragraph says what a `midi_of` file read alone is not refused for:\n{}", lines.join("\n"));
    for paragraph in found {
        assert!(bounds_to_non_empty(paragraph), "nothing bounds it to a `source` that is not empty: {paragraph}");
    }
}

/// The rows of the table of the refusals of the draft whose fault holds `fault`.
fn refusal_rows(fault: &str) -> Vec<String> {
    section(ROLE_DRAFT, "### What a reader refuses")
        .into_iter()
        .filter(|l| l.starts_with('|') && l.split('|').nth(1).is_some_and(|cell| cell.contains(fault)))
        .collect()
}

#[test]
fn the_draft_of_the_origin_of_a_role_refuses_a_source_that_names_no_id_only_when_non_empty_and_not_in_a_midi_of_file_read_alone() {
    let rows = refusal_rows("names no `id`");
    assert_eq!(rows.len(), 1, "one row for a `source` that names no `id`: {rows:?}");
    let row = &rows[0];
    assert!(bounds_to_non_empty(row), "the row is not bounded to a `source` that is not empty: {row}");
    for word in ["`midi_of`", "read alone", "resolution", "`R/source`", "`BadValue`"] {
        assert!(row.contains(word), "the row does not say {word}: {row}");
    }
}

#[test]
fn the_draft_of_the_origin_of_a_role_refuses_an_empty_or_non_string_source_by_the_schema_and_the_reader() {
    let rows = refusal_rows("empty or no string");
    assert_eq!(rows.len(), 1, "one row for an empty or non-string `source`: {rows:?}");
    let row = &rows[0];
    for word in ["`source`", "`R/source`", "`BadValue`", "the schema and the reader"] {
        assert!(row.contains(word), "the row does not say {word}: {row}");
    }
    assert!(!row.contains("`midi_of`"), "an empty `source` is refused in a `midi_of` file too: {row}");
}
