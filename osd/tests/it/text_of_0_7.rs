//! The text of 0.7 (`spec/0.7.md`) says 0.7 wherever it describes 0.7. A mention of 0.6 stays
//! only under a reason of a closed list: the history of a field or of a title (section 21
//! included), a conversion from or to 0.6, an enumeration of earlier versions, a rule that 0.7
//! replaces or does not apply in the same way, a case or a folder of `conformance/0.6` (its
//! namesake under `conformance/0.7` cited too), and Annex A.
// @lit spec/0.7.md spec/proposals/0029-osc-ways-of-a-trigger.md schemas/0.7/device.schema.json conformance/**

use crate::common;

const TEXT: &str = "spec/0.7.md";

fn file(path: &str) -> String {
    std::fs::read_to_string(common::repo().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The lines of the section `number`, its heading included, up to the next section of level 2.
fn section<'a>(text: &'a str, number: &str) -> Vec<&'a str> {
    let heading = format!("## {number} ");
    let mut lines = text.lines().skip_while(|l| !l.starts_with(&heading));
    let first = lines.next().unwrap_or_else(|| panic!("{TEXT} has no section {number}"));
    std::iter::once(first).chain(lines.take_while(|l| !l.starts_with("## "))).collect()
}

/// The text before Annex A.
fn body(text: &str) -> &str {
    &text[..text.find("\n## Annex A ").expect("the text has an Annex A")]
}

/// The wordings that carry their reason in themselves, wherever they are written.
const WORDINGS: [(&str, &str); 12] = [
    ("(0.6)", "history of a title or a field"),
    ("(0.6, ", "history of a field"),
    ("from 0.6", "history of a field, or conversion"),
    ("new in 0.6", "history of a word"),
    ("to 0.6", "conversion"),
    ("toward 0.6", "conversion"),
    ("MUST return a 0.6 descriptor as it is", "conversion"),
    ("0.4, 0.5 or 0.6", "earlier versions"),
    ("0.4 to 0.6", "earlier versions"),
    ("0.6 or earlier", "earlier versions"),
    ("0.6 or before", "earlier versions"),
    ("0.6 or 0.7", "says both versions"),
];

/// The other mentions of 0.6 that stay: the words that hold each one, and why.
const KEPT: [(&str, &str); 35] = [
    ("`no type in 0.6`", "conversion: the note the converter writes"),
    ("A 0.6 text that carries the seven still reads as 0.6", "0.7 drops these fields: this section"),
    ("say for 0.6", "0.7 replaces these fields with `ways` (5.3.3)"),
    ("For a 0.6 control", "conversion"),
    ("which 0.6 refuses", "0.7 writes such a control as ways (21.3, 5.3.3)"),
    ("an entry of 0.6 that gives it", "conversion"),
    ("which 0.6 writes in that `range`", "0.7 has a reference scale in its place (5.3.3)"),
    ("those of the entry of 0.6", "history of the names"),
    ("where 0.6 said them", "history of four facts"),
    ("A conversion that ends in 0.6", "conversion"),
    ("a reader of 0.6 refuses a text of 0.6", "0.7 reads two controls of one message in contexts (5.3.3)"),
    ("The four terms of 0.6", "0.7 refuses these terms (6.8.4)"),
    ("`type` in 0.6", "conversion: the head of its table"),
    ("`type in 0.6: ", "conversion: the note the converter writes"),
    ("A source of 0.6 has no field `provider`", "0.7 adds `provider` (6.8.4)"),
    ("through 0.6,", "conversion"),
    ("a target of 0.6 to a file of 0.7", "conversion (23.22)"),
    ("Version 0.6 is published and frozen", "history of the published version"),
    ("0.6 is frozen", "history of the published version"),
    ("A control entry of 0.6 (CC", "0.7 gives the messages in `ways` (5.3.3)"),
    ("in 0.6 of the flat fields", "history of a field"),
    ("the rules below are those of 0.6", "0.7 requires `value_bits` otherwise (5.3.3)"),
    ("that 0.6 keeps as it was", "history of a field"),
    ("`kind` that 0.6 adds", "history of a word"),
    ("the form of 0.6", "0.7 gives one way each (5.3.3)"),
    ("a text of 0.6, nor", "0.7 joins them (23.22, 5.3.3)"),
    ("a 0.6 file over a 0.4 or 0.5 target by the rules of 0.6", "a file of 0.7 has its targets converted to 0.7 (23.22)"),
    ("a pair of 0.6, below", "0.7 removes `device.revision` (5.3.2)"),
    ("the five keys of 0.6", "0.7 has four identity keys (23.4)"),
    ("as 0.6 says", "0.7 has four identity keys (23.4)"),
    ("A 0.6 file with `revision` on a 0.7 target", "case 0.7/resolve/midi-of-0-6-file-revision-ignored"),
    ("a 0.5 or 0.6 target", "earlier versions (23.22)"),
    ("such a file of 0.6, converted alone", "conversion"),
    ("refuses the 0.6 text", "0.7 joins `midi_in`, 0.6 refuses it (23.9)"),
    ("a 0.6 file that uses none", "conversion"),
];

/// The byte ranges of `line` that the words `words` cover.
fn ranges<'a>(line: &'a str, words: &'a str) -> impl Iterator<Item = (usize, usize)> + 'a {
    line.match_indices(words).map(move |(at, _)| (at, at + words.len()))
}

/// The path under `conformance/<version>/` that the mention of the version at `at` opens, when it
/// cites a case or a folder of cases.
fn cited_at(line: &str, at: usize) -> Option<&str> {
    let before = &line[..at];
    if !before.ends_with('`') && !before.ends_with("conformance/") {
        return None;
    }
    let rest = line[at..].strip_prefix("0.6/")?;
    let end = rest.find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || "_-/".contains(c)));
    Some(&rest[..end.unwrap_or(rest.len())])
}

/// Whether `conformance/<version>/` holds `path`: the path itself, or a case of that name in one of
/// the folders of the version.
fn case_exists(version: &str, path: &str) -> bool {
    let root = common::repo().join("conformance").join(version);
    let path = path.trim_end_matches('/');
    let found = |dir: &std::path::Path| dir.join(path).exists() || dir.join(format!("{path}.json")).exists();
    found(&root)
        || std::fs::read_dir(&root).into_iter().flatten().any(|d| found(&d.expect("a folder of cases").path()))
}

/// The mentions of 0.6 of `text`, before Annex A and outside section 21 for the wordings, that no
/// reason covers.
fn uncovered(text: &str) -> Vec<String> {
    let mut faults = Vec::new();
    let mut in_section_21 = false;
    for (n, line) in body(text).lines().enumerate() {
        if line.starts_with("## ") {
            in_section_21 = line.starts_with("## 21 ");
        }
        for (at, _) in line.match_indices("0.6") {
            let excerpt = || {
                let from = (0..=at.saturating_sub(60)).rev().find(|i| line.is_char_boundary(*i)).unwrap_or(0);
                line[from..].chars().take(120).collect::<String>()
            };
            if let Some(path) = cited_at(line, at) {
                // A folder is cited by its path, a case by its name.
                let name = path.trim_end_matches('/');
                let name = if path.ends_with('/') { name } else { name.rsplit('/').next().unwrap_or(name) };
                if !name.is_empty() && case_exists("0.7", name) {
                    let also = if path.ends_with('/') {
                        text.contains(&format!("`conformance/0.7/{path}`"))
                    } else {
                        text.split('`').any(|c| c.starts_with("0.7/") && c.rsplit('/').next() == Some(name))
                    };
                    if !also {
                        faults.push(format!("line {}: 0.6/{path} is cited and not its namesake of 0.7", n + 1));
                    }
                }
                continue;
            }
            let covered = in_section_21
                || WORDINGS.iter().chain(KEPT.iter()).any(|(words, _)| ranges(line, words).any(|(a, b)| a <= at && at < b));
            if !covered {
                faults.push(format!("line {}: {}", n + 1, excerpt()));
            }
        }
    }
    faults
}

#[test]
fn every_mention_of_0_6_in_the_text_of_0_7_is_kept_under_a_reason() {
    let faults = uncovered(&file(TEXT));
    assert!(faults.is_empty(), "mentions of 0.6 that no reason covers ({}):\n{}", faults.len(), faults.join("\n"));
}

#[test]
fn a_mention_of_0_6_that_no_reason_covers_is_found() {
    let text = "## 1 Scope\n\nA 0.6 sound MAY hold a thing, from 0.6.\nCases: `0.6/profile-null-drops-key`.\n\n## 21 Words\n\nIn 0.6 a word.\n\n## Annex A What 0.6 changes\n\n0.6\n";
    let faults = uncovered(text);
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].starts_with("line 3:"), "{faults:?}");
}

#[test]
fn the_banner_of_the_text_of_0_7_says_a_candidate_with_its_proposals_and_no_copy() {
    let text = file(TEXT);
    let banner = text.lines().find(|l| l.starts_with('>')).expect("the text opens with a banner").to_lowercase();
    for words in ["candidate", "not published", "proposal"] {
        assert!(banner.contains(words), "the banner does not say {words:?}: {banner}");
    }
    for words in ["copy of", "change of address", "not yet carried", "added by later tickets"] {
        assert!(!banner.contains(words), "the banner still says {words:?}: {banner}");
    }
}

#[test]
fn the_scope_of_the_text_of_0_7_names_the_format_osd_0_7() {
    let text = file(TEXT);
    let scope = section(&text, "1").join("\n");
    assert!(scope.contains("format OSD 0.7"), "section 1 does not specify OSD 0.7:\n{scope}");
    assert!(!scope.contains("OSD 0.6:"), "section 1 still specifies OSD 0.6:\n{scope}");
}

#[test]
fn every_case_the_text_of_0_7_cites_exists_under_the_version_it_names() {
    let text = file(TEXT);
    let mut cited = 0;
    let mut missing = Vec::new();
    for span in text.split('`') {
        let Some((version, path)) = span.split_once('/') else { continue };
        let is_case = ["0.4", "0.5", "0.6", "0.7"].contains(&version)
            && !path.is_empty()
            && path.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-/".contains(c));
        if is_case {
            cited += 1;
            if !case_exists(version, path) {
                missing.push(span);
            }
        }
    }
    assert!(cited > 100, "only {cited} cases read in the text");
    assert!(missing.is_empty(), "cases cited and absent: {missing:?}");
}

#[test]
fn the_text_of_0_7_writes_no_schema_path_or_address_of_0_6_before_annex_a() {
    let text = file(TEXT);
    let found: Vec<_> = body(&text)
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains("schemas/0.6/") || l.contains("https://w3id.org/osd/0.6/"))
        .map(|(n, _)| n + 1)
        .collect();
    assert!(found.is_empty(), "lines that name a schema of 0.6: {found:?}");
}

#[test]
fn the_assembly_section_and_made_on_name_the_assembly_schema_of_0_7() {
    let text = file(TEXT);
    let assembly = section(&text, "15");
    assert!(
        assembly.iter().any(|l| l.contains("schemas/0.7/assembly.schema.json")),
        "section 15 does not name the schema of 0.7"
    );
    let row = assembly.iter().find(|l| l.starts_with("| `$schema` |")).expect("the table of section 15 has its `$schema` row");
    assert!(row.contains("0.7") && !row.contains("0.6"), "the `$schema` row does not name the 0.7 address: {row}");
    let made_on = section(&text, "16");
    let row = made_on.iter().find(|l| l.starts_with("| `made_on` |")).expect("section 16 has the row of `made_on`");
    assert!(row.contains("schemas/0.7/assembly.schema.json"), "`made_on` does not point to the schema of 0.7: {row}");
}

#[test]
fn the_reader_reads_the_assembly_example_of_section_15_as_a_0_7_document() {
    let text = file(TEXT);
    let example: Vec<&str> = section(&text, "15")
        .iter()
        .filter_map(|l| l.strip_prefix('>'))
        .map(str::trim_start)
        .skip_while(|l| !l.starts_with("```json"))
        .skip(1)
        .take_while(|l| !l.starts_with("```"))
        .collect();
    let read = osd::read(&example.join("\n"), osd::Kind::Assembly).unwrap_or_else(|f| panic!("the example is refused: {f}"));
    assert_eq!(read.schema(), Some(osd::Version::V0_7), "the example is not a 0.7 document");
}

/// The sentences that give a field or a rule that 0.7 applies as 0.6 does: words of each that
/// hold no version.
const BOTH_VERSIONS: [&str; 17] = [
    "MAY hold `external_ids`",
    "(of any `kind`: `firmware`, `mod`",
    "at the first level of a",
    "says three things about firmware",
    "MAY name a `builder`",
    "with `midi_of` MAY add parameters",
    "with `midi_of` MAY declare `capabilities`",
    "that adds a script (`custom_commands`",
    "that adds a script without `lua`",
    "as `entries` only, its message shape",
    "that lacks one of the three keys",
    "of a setting of a sound transfer of a",
    "which it takes from its target (`/params/<key>`)",
    "MUST accept `null` on every optional key",
    "- `settings` on a",
    "sound: a `sound`;",
    "even over a",
];

#[test]
fn a_rule_that_0_7_applies_as_0_6_does_is_said_of_0_6_or_0_7() {
    let text = file(TEXT);
    let mut faults = Vec::new();
    for words in BOTH_VERSIONS {
        let lines: Vec<&str> = body(&text).lines().filter(|l| l.contains(words)).collect();
        if lines.is_empty() {
            faults.push(format!("no sentence holds {words:?}"));
        }
        faults.extend(lines.iter().filter(|l| !l.contains("0.6 or 0.7")).map(|l| format!("{words:?}: {l}")));
    }
    assert!(faults.is_empty(), "sentences that do not say 0.6 or 0.7:\n{}", faults.join("\n"));
}

#[test]
fn the_resolution_section_lists_the_resolution_cases_of_0_7() {
    let text = file(TEXT);
    let list = section(&text, "23")
        .into_iter()
        .find(|l| l.starts_with("The rules of this section hold for every version read"))
        .expect("23.1 lists the folders of resolution cases");
    for version in ["0.4", "0.5", "0.6", "0.7"] {
        let folder = format!("`conformance/{version}/resolve/`");
        assert!(list.contains(&folder), "the list does not name {folder}: {list}");
    }
}

const PROPOSAL: &str = "spec/proposals/0029-osc-ways-of-a-trigger.md";

/// The cells of the row of the field `field` of a trigger in the table of 0029, without backticks.
fn row(field: &str) -> Vec<String> {
    let start = format!("| `{field}` of a trigger |");
    let text = file(PROPOSAL);
    let line = text.lines().find(|l| l.starts_with(&start)).unwrap_or_else(|| panic!("0029 has no row of {field}"));
    line.trim_matches('|').split('|').map(|c| c.trim().replace('`', "").to_lowercase()).collect()
}

#[test]
fn the_row_of_the_note_of_a_trigger_cites_its_definition_in_the_text_of_0_7() {
    let text = file(TEXT);
    let definition = text
        .lines()
        .find_map(|l| l.strip_prefix("The `note` of a trigger is "))
        .expect("the text defines the note of a trigger");
    let definition = definition.trim_end_matches('.').replace('`', "").to_lowercase();
    let cell = &row("note")[1];
    assert!(cell.contains(&definition), "the text of 0.7 column does not cite {definition:?}: {cell}");
    assert!(!cell.contains("no definition"), "{cell}");
}

#[test]
fn the_row_of_the_note_of_a_trigger_takes_up_the_description_of_the_schema_of_0_7() {
    let schema: serde_json::Value = serde_json::from_str(&file("schemas/0.7/device.schema.json")).expect("the schema is JSON");
    let mut found = Vec::new();
    descriptions(&schema, "note", &mut found);
    let description = found
        .iter()
        .find(|d| d.contains("trigger"))
        .expect("the schema describes the note of a trigger");
    let description = description.split(" (5.").next().unwrap().trim_end_matches('.').replace('`', "").to_lowercase();
    let cell = &row("note")[2];
    assert!(cell.contains(&description), "the schemas column does not take up {description:?}: {cell}");
    assert!(!cell.contains("no description"), "{cell}");
}

/// The descriptions of every property `name` of the schema.
fn descriptions(v: &serde_json::Value, name: &str, out: &mut Vec<String>) {
    if let Some(d) = v.get("properties").and_then(|p| p.get(name)).and_then(|p| p.get("description")) {
        out.extend(d.as_str().map(str::to_string));
    }
    match v {
        serde_json::Value::Object(o) => o.values().for_each(|v| descriptions(v, name, out)),
        serde_json::Value::Array(a) => a.iter().for_each(|v| descriptions(v, name, out)),
        _ => {}
    }
}

#[test]
fn the_row_of_a_field_the_text_of_0_7_does_not_define_says_so() {
    assert_eq!(row("note_range")[1], "no definition");
}

#[test]
fn the_description_of_the_reply_script_writes_no_lowercase_must() {
    let schema: serde_json::Value = serde_json::from_str(&file("schemas/0.7/device.schema.json")).expect("the schema is JSON");
    let mut found = Vec::new();
    descriptions(&schema, "script", &mut found);
    let description = found
        .iter()
        .find(|d| d.starts_with("A Lua script that says whether a reply is this device's"))
        .expect("the schema describes the script of the identity reply");
    assert!(description.contains("both") && description.contains("reply"), "the meaning is gone: {description}");
    let must = description.split(|c: char| !c.is_ascii_alphabetic()).any(|w| w == "must");
    assert!(!must, "a lowercase must: {description}");
}
