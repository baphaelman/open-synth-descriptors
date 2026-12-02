//! Annex A of `spec/0.7.md` says what 0.7 changes from 0.6, then what 0.6 changed from 0.5, and
//! section 7 says how a 0.6 descriptor reaches 0.7.
// @lit spec/0.7.md schemas/0.6/** schemas/0.7/**

use crate::common;

use serde_json::Value;
use std::collections::BTreeSet;

const TEXT: &str = "spec/0.7.md";
const KINDS: [&str; 6] = ["assembly", "device", "fingerprint", "firmware", "profile", "sound"];

/// The titles of the changes of 0.7: each has its own line in the annex, which opens with it.
const CHANGES_0_7: [&str; 40] = [
    "The text of 0.7 says 0.7",
    "Address",
    "The name of a sound defined",
    "Five fields defined",
    "The product bytes of the SysEx header",
    "The definitions of the fields 0.6 leaves undefined",
    "The readings of a command and of a control",
    "The removed fields",
    "The changes of form",
    "A licence is an SPDX expression",
    "A licence id may start in lowercase",
    "A control carries its possible meanings",
    "A reading holds no state of confirmation",
    "A reading reports the pieces it writes",
    "A control with no message",
    "The numbers of a `sysex` way",
    "A control that mixes kinds of message",
    "A message not fully known",
    "The block and the range of a control",
    "Title and description",
    "Contexts",
    "Who supplies a source",
    "The credit of every kind",
    "The credit of the profiles of a resolution",
    "The number of a command",
    "The source of a reading",
    "A `source` of a reading is never empty",
    "The category of a sound is a list",
    "The category of a sound names its source",
    "The date of a source",
    "Port names and the signs of MIDI 2.0",
    "`midi_of`",
    "Who a direction is said of",
    "The transport of a software",
    "A control placed twice in one sound transfer",
    "A setting neither sound has",
    "The roles of a `midi_of` file",
    "What a module changes",
    "`midi_in` of a `midi_of` file",
    "The element alone",
];

/// The titles of the changes of 0.6.
const CHANGES_0_6: [&str; 19] = [
    "A fingerprint names its subject",
    "Address",
    "`capabilities`",
    "Null keys",
    "Roles",
    "Controls",
    "Banks and dumps",
    "Resources",
    "Software devices",
    "Sounds",
    "One spelling",
    "Open lists",
    "Sound `kind`",
    "Firmware",
    "Host device without MIDI",
    "Versions",
    "Assembly",
    "`midi_of`",
    "Fingerprint",
];

/// The proposals 0.7 integrates.
const PROPOSALS: [&str; 15] = [
    "0003", "0004", "0005", "0006", "0007", "0008", "0009", "0010", "0024", "0025", "0027", "0030", "0031", "0032",
    "0033",
];

fn text() -> String {
    std::fs::read_to_string(common::repo().join(TEXT)).unwrap_or_else(|e| panic!("{TEXT}: {e}"))
}

/// The headings of `text` outside fenced code: (line index, level, title).
fn headings(text: &str) -> Vec<(usize, usize, &str)> {
    let mut fenced = false;
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim_start_matches(['>', ' ']).starts_with("```") {
            fenced = !fenced;
            continue;
        }
        let level = line.len() - line.trim_start_matches('#').len();
        if !fenced && level > 0 && line[level..].starts_with(' ') {
            out.push((n, level, line[level + 1..].trim()));
        }
    }
    out
}

/// The lines under the heading at line `at`, up to the next heading of its level or above.
fn under(text: &str, at: usize, level: usize) -> Vec<&str> {
    let end = headings(text).into_iter().find(|(n, l, _)| *n > at && *l <= level).map_or(usize::MAX, |h| h.0);
    text.lines().enumerate().filter(|(n, _)| *n > at && *n < end).map(|(_, l)| l).collect()
}

/// The two parts of Annex A: its subsections, 0.7 first, then 0.6.
fn annex_parts(text: &str) -> [Vec<&str>; 2] {
    let all = headings(text);
    let annex: Vec<_> = all.iter().filter(|(_, l, t)| *l == 2 && t.starts_with("Annex A ")).collect();
    assert_eq!(annex.len(), 1, "the text has one heading `## Annex A `");
    let start = annex[0].0;
    let end = all.iter().find(|(n, l, _)| *n > start && *l <= 2).map_or(usize::MAX, |h| h.0);
    let parts: Vec<_> = all.iter().filter(|(n, l, _)| *n > start && *n < end && *l == 3).collect();
    let titles: Vec<&str> = parts.iter().map(|h| h.2).collect();
    assert_eq!(parts.len(), 2, "Annex A has two subsections, 0.7 then 0.6: {titles:?}");
    assert!(titles[0].contains("0.7"), "the first subsection of Annex A is not that of 0.7: {titles:?}");
    assert!(titles[1].contains("0.6") && !titles[1].contains("0.7"), "the second subsection is not that of 0.6: {titles:?}");
    [under(text, parts[0].0, 3), under(text, parts[1].0, 3)]
}

fn part_0_7(text: &str) -> Vec<&str> {
    let [part, _] = annex_parts(text);
    part
}

/// The numbers of the sections of the text, annexes aside.
fn sections(text: &str) -> BTreeSet<&str> {
    headings(text)
        .into_iter()
        .filter_map(|(_, _, t)| t.split_whitespace().next())
        .filter(|w| w.starts_with(|c: char| c.is_ascii_digit()))
        .collect()
}

/// The sections of `known` that `line` names: a dotted number, or a number after "section".
fn named<'a>(line: &str, known: &BTreeSet<&'a str>) -> Vec<&'a str> {
    let spaced = line.replace(['(', ')', '[', ']', ',', ';', ':'], " ");
    let mut before = "";
    let mut listing = false;
    let mut out = Vec::new();
    for word in spaced.split_whitespace() {
        let word = word.trim_end_matches('.');
        listing = matches!(before, "section" | "sections" | "Section" | "Sections" | "§") || (listing && before == "and");
        if let Some(section) = known.get(word) {
            if word.contains('.') || listing {
                out.push(*section);
            }
        }
        before = word;
    }
    out
}

/// Whether `line` is the item of a list or the row of a table that opens with `title`.
fn opens_with(line: &str, title: &str) -> bool {
    let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("| ")) else { return false };
    let item = item.strip_prefix("**").unwrap_or(item);
    item.strip_prefix(title).is_some_and(|rest| {
        rest.is_empty() || rest.starts_with("**") || rest.starts_with(" |") || rest.starts_with(" (") || rest.starts_with([':', '.', ','])
    })
}

/// Whether `line` holds the code span `name`.
fn spans(line: &str, name: &str) -> bool {
    line.split('`').skip(1).step_by(2).any(|s| s == name)
}

#[test]
fn annex_a_gives_each_change_of_0_7_its_own_line_with_a_section_of_the_text() {
    let text = text();
    let known = sections(&text);
    let part = part_0_7(&text);
    let mut faults = Vec::new();
    for title in CHANGES_0_7 {
        let lines: Vec<&&str> = part.iter().filter(|l| opens_with(l, title)).collect();
        match lines[..] {
            [line] if !named(line, &known).is_empty() => {}
            [_] => faults.push(format!("the line of {title:?} names no section of the text")),
            _ => faults.push(format!("{} lines open with {title:?}", lines.len())),
        }
    }
    common::report("changes of 0.7 without their line in Annex A", faults);
}

#[test]
fn annex_a_gives_each_proposal_0_7_integrates_a_line_with_a_section_of_the_text() {
    let text = text();
    let known = sections(&text);
    let part = part_0_7(&text);
    let missing: Vec<String> = PROPOSALS
        .iter()
        .filter(|p| !part.iter().any(|l| l.contains(*p) && !named(l, &known).is_empty()))
        .map(|p| p.to_string())
        .collect();
    common::report("proposals without a line and its section in Annex A", missing);
}

/// The property names the schema holds, at any depth.
fn properties(schema: &Value, out: &mut BTreeSet<String>) {
    match schema {
        Value::Object(map) => {
            if let Some(Value::Object(p)) = map.get("properties") {
                out.extend(p.keys().cloned());
            }
            map.values().for_each(|v| properties(v, out));
        }
        Value::Array(items) => items.iter().for_each(|v| properties(v, out)),
        _ => {}
    }
}

#[test]
fn annex_a_names_every_property_the_schemas_of_0_7_add_to_or_remove_from_those_of_0_6() {
    let names = |version: &str, kind: &str| {
        let path = common::repo().join(format!("schemas/{version}/{kind}.schema.json"));
        let schema = serde_json::from_str(&std::fs::read_to_string(path).expect("a schema")).expect("the schema is JSON");
        let mut out = BTreeSet::new();
        properties(&schema, &mut out);
        out
    };
    let mut changed = BTreeSet::new();
    for kind in KINDS {
        changed.extend(names("0.6", kind).symmetric_difference(&names("0.7", kind)).cloned());
    }
    assert!(!changed.is_empty(), "the schemas of 0.6 and 0.7 give the same names");
    let text = text();
    let part = part_0_7(&text).join("\n");
    let said: BTreeSet<&str> = part
        .split('`')
        .skip(1)
        .step_by(2)
        .map(|span| span.trim_end_matches("[]").rsplit(['.', '/']).next().unwrap_or(span).trim_end_matches("[]"))
        .collect();
    let missing: Vec<String> = changed.into_iter().filter(|n| !said.contains(n.as_str())).collect();
    common::report("properties added or removed that the 0.7 part of Annex A does not name", missing);
}

/// The faults of `part` against `wanted`: for each, a line that names the section and holds the
/// words and the code spans.
fn unsaid(part: &[&str], known: &BTreeSet<&str>, wanted: &[(&str, &str, &[&str])]) -> Vec<String> {
    wanted
        .iter()
        .filter(|(section, proposal, names)| {
            !part.iter().any(|l| {
                named(l, known).contains(section) && l.contains(proposal) && names.iter().all(|n| spans(l, n))
            })
        })
        .map(|(section, proposal, names)| format!("no line with {section}, proposal {proposal} and {names:?}"))
        .collect()
}

#[test]
fn annex_a_says_the_readings_of_a_command_and_of_a_control_that_0_7_adds() {
    let text = text();
    let faults = unsaid(
        &part_0_7(&text),
        &sections(&text),
        &[("5.3.4", "0006", &["readings"]), ("5.3.6", "0006", &["readings"])],
    );
    common::report("readings not said in Annex A", faults);
}

#[test]
fn annex_a_says_each_removed_field_with_what_its_conversion_keeps() {
    let text = text();
    let mut wanted: Vec<(&str, &str, &[&str])> = vec![
        ("5.3.2", "0008", &["transport.rate_limit_hz"]),
        ("5.3.2", "0008", &["sysex.footer"]),
        ("5.3.2", "0008", &["midi_out.note_offset"]),
        ("5.3.2", "0008", &["sources[].imported_at"]),
    ];
    wanted.push(("5.3.2", "", &["_imported_at"]));
    let faults = unsaid(&part_0_7(&text), &sections(&text), &wanted);
    common::report("removed fields not said in Annex A", faults);
}

#[test]
fn annex_a_says_each_change_of_form_with_its_conversion() {
    let text = text();
    let faults = unsaid(
        &part_0_7(&text),
        &sections(&text),
        &[
            ("5.3.5", "0008", &["orientation", "polarity", "centered", "0-based"]),
            ("5.3.5", "0008", &["device.manufacturer_id", "identity.manufacturerId"]),
            ("5.3.5", "0008", &["_electra", "id"]),
        ],
    );
    common::report("changes of form not said in Annex A", faults);
}

#[test]
fn annex_a_keeps_what_0_6_changes_in_its_second_subsection() {
    let text = text();
    let [_, part] = annex_parts(&text);
    let missing: Vec<String> = CHANGES_0_6
        .iter()
        .filter(|t| !part.iter().any(|l| opens_with(l, t)))
        .map(|t| t.to_string())
        .collect();
    common::report("changes of 0.6 gone from their subsection", missing);
}

#[test]
fn the_title_of_annex_a_is_not_limited_to_0_6() {
    let text = text();
    let title = headings(&text)
        .into_iter()
        .find(|(_, l, t)| *l == 2 && t.starts_with("Annex A "))
        .expect("the text has an Annex A")
        .2;
    assert!(!title.contains("0.6") || title.contains("0.7"), "the title of Annex A is that of 0.6 alone: {title}");
}

/// The words that say, in section 7 and in the annex, how a 0.6 descriptor reaches 0.7.
fn says_the_conversion(lines: &[&str]) -> Vec<String> {
    let text = lines.join("\n");
    ["convert", "`$schema`", "a 0.6 file that uses none"]
        .iter()
        .filter(|w| !text.contains(*w))
        .map(|w| format!("no {w:?}"))
        .collect()
}

#[test]
fn section_7_says_the_candidate_0_7_and_its_conversion_before_the_published_0_6() {
    let text = text();
    let at = headings(&text).into_iter().find(|(_, l, t)| *l == 2 && t.starts_with("7 ")).expect("section 7").0;
    let section = under(&text, at, 2);
    let published = section
        .iter()
        .position(|l| l.starts_with("Version 0.6 is published and frozen"))
        .expect("section 7 says the published 0.6");
    let before = &section[..published];
    assert!(
        before.iter().any(|l| l.contains("0.7") && l.contains("candidate") && l.contains("not published")),
        "section 7 does not say 0.7, a candidate not published, before 0.6:\n{}",
        before.join("\n")
    );
    common::report("section 7 does not say the conversion from 0.6 to 0.7", says_the_conversion(before));
}

#[test]
fn the_0_7_part_of_annex_a_says_the_conversion_from_0_6() {
    let text = text();
    common::report("the 0.7 part of Annex A does not say the conversion", says_the_conversion(&part_0_7(&text)));
}

/// The anchor GitHub gives a heading.
fn anchor(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

#[test]
fn every_link_of_the_text_to_one_of_its_headings_names_an_anchor_that_exists() {
    let text = text();
    let anchors: BTreeSet<String> = headings(&text).into_iter().map(|h| anchor(h.2)).collect();
    let links: Vec<&str> = text.split("](#").skip(1).filter_map(|s| s.split(')').next()).collect();
    assert!(links.iter().any(|l| l.starts_with("annex-a-")), "no link of the text goes to Annex A");
    let broken: Vec<String> = links.iter().filter(|l| !anchors.contains(**l)).map(|l| l.to_string()).collect();
    common::report("links to a heading that does not exist", broken);
}
