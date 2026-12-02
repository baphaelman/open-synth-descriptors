//! A reading of 0.7 reports what its source gives and holds no state of confidence
//! (`spec/0.7.md` 5.3.4 and 5.3.6, proposals 0006, 0022, 0025, 0027 and 0028): what the schema,
//! the suite, the texts and the interface of the reader say.

use crate::common;

use serde_json::Value;
use std::path::Path;

fn text(path: &str) -> String {
    std::fs::read_to_string(common::repo().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

const SPEC: &str = "spec/0.7.md";
const P0006: &str = "spec/proposals/0006-a-command-carries-its-readings-each-with-its-state-and-its-firmware.md";
const P0022: &str = "spec/proposals/0022-a-role-says-where-it-comes-from-and-whether-it-is-confirmed.md";
const P0025: &str = "spec/proposals/0025-a-control-carries-its-possible-meanings.md";
const P0027: &str = "spec/proposals/0027-a-reading-certifies-the-pieces-it-writes-and-cites-its-page.md";
const P0028: &str = "spec/proposals/0028-a-child-names-the-version-of-its-parent.md";

/// The lines of the section of `document` whose heading starts with `head`.
fn section(document: &str, head: &str) -> String {
    let level = head.chars().take_while(|c| *c == '#').count();
    let all = text(document);
    let start = all.lines().position(|l| l.starts_with(head)).unwrap_or_else(|| panic!("{document}: no {head}"));
    all.lines()
        .skip(start + 1)
        .take_while(|l| {
            let n = l.chars().take_while(|c| *c == '#').count();
            n == 0 || n > level
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A document without its section `## Status`, where an amendment names what it removes.
fn body(document: &str) -> String {
    let mut in_status = false;
    text(document)
        .lines()
        .filter(|l| {
            if l.starts_with("## ") {
                in_status = l.starts_with("## Status");
            }
            !in_status
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The texts that speak of the readings: the two sections of 0.7 and the proposals 0006 and 0027.
fn texts_of_the_readings() -> [(&'static str, String); 4] {
    [
        ("5.3.4", section(SPEC, "### 5.3.4 ")),
        ("5.3.6", section(SPEC, "### 5.3.6 ")),
        ("0006", body(P0006)),
        ("0027", body(P0027)),
    ]
}

// ---- no state of confirmation ----

#[test]
fn the_texts_of_the_readings_write_no_rank_no_level_and_no_state_key() {
    for (name, t) in texts_of_the_readings() {
        for word in ["to-confirm", "refuted", "The three levels", "checked on the maker", "checked on the device", "\"state\":"] {
            assert!(!t.contains(word), "{name} still says {word:?}");
        }
        assert!(!t.lines().any(|l| l.starts_with("| `state` |")), "{name} still has the row of `state` in a table of keys");
    }
}

#[test]
fn the_schema_of_a_reading_requires_the_firmware_alone_and_defines_no_state() {
    let schema: Value = serde_json::from_str(&text("schemas/0.7/device.schema.json")).unwrap();
    for name in ["reading", "control_reading"] {
        let def = &schema["$defs"][name];
        assert_eq!(def["required"], serde_json::json!(["firmware"]), "{name}");
        assert!(def["properties"].get("state").is_none(), "{name}");
        assert_eq!(def["additionalProperties"], false, "{name}");
    }
    let whole = text("schemas/0.7/device.schema.json");
    for words in ["each with its state", "with no state", "to-confirm", "refuted"] {
        assert!(!whole.contains(words), "the schema still says {words:?}");
    }
}

// ---- what a reading says ----

#[test]
fn the_texts_say_a_reading_reports_what_its_source_gives_at_its_locator() {
    for (name, t) in texts_of_the_readings() {
        if name == "5.3.4" {
            continue;
        }
        assert!(
            t.lines().any(|l| l.contains("report") && l.contains("`source`")),
            "no paragraph of {name} says what a reading reports of its `source`"
        );
    }
}

#[test]
fn the_texts_say_two_readings_that_contradict_each_other_are_ranked_neither_by_their_order_nor_by_the_format() {
    for (name, t) in [("5.3.4 and 5.3.6", section(SPEC, "### 5.3.4 ") + "\n" + &section(SPEC, "### 5.3.6 ")), ("0006", body(P0006))] {
        assert!(
            t.lines().any(|l| l.contains("contradict") && l.contains("order") && l.contains("source")),
            "no paragraph of {name} says what the order of two contradicting readings means"
        );
    }
}

#[test]
fn the_texts_keep_the_types_of_a_source_and_the_rule_of_the_covered_piece() {
    let spec = text(SPEC);
    for word in ["`vendor-doc`", "`hardware-verified`"] {
        assert!(spec.contains(word), "{word}");
    }
    assert!(section(SPEC, "### 5.3.6 ").contains("key for key"));
}

// ---- the suite ----

/// Every object of a list `readings`, at any depth.
fn readings_of<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                if k == "readings" {
                    out.extend(x.as_array().into_iter().flatten());
                }
                readings_of(x, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|x| readings_of(x, out)),
        _ => {}
    }
}

fn json_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            json_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "json") {
            out.push(p);
        }
    }
}

#[test]
fn only_the_two_refused_cases_of_0_7_write_a_state_on_a_reading() {
    let mut files = Vec::new();
    json_files(&common::repo().join("conformance/0.7"), &mut files);
    let mut holders: Vec<String> = files
        .iter()
        .filter(|p| {
            let v: Result<Value, _> = serde_json::from_str(&std::fs::read_to_string(p).unwrap());
            let Ok(v) = v else { return false };
            let mut found = Vec::new();
            readings_of(&v, &mut found);
            found.iter().any(|r| r.get("state").is_some())
        })
        .map(|p| p.parent().unwrap().file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    holders.sort();
    assert_eq!(holders, ["control-reading-state-refused", "reading-state-refused"]);
}

const RENAMED: [(&str, &str); 4] = [
    ("reading-accepted", "reading-state-accepted"),
    ("control-reading-accepted", "control-reading-state-accepted"),
    ("reading-state-refused", "reading-state-outside-the-three-refused"),
    ("control-reading-state-refused", "control-reading-state-outside-the-three-refused"),
];

#[test]
fn the_renamed_cases_are_in_the_suite_under_their_new_names_alone() {
    for (new, old) in RENAMED {
        let read = common::repo().join("conformance/0.7/read");
        assert!(read.join(new).join("case.json").is_file(), "{new}");
        assert!(!read.join(old).exists(), "{old}");
    }
    let version = text("conformance/VERSION");
    let mut parts = version.trim().split('.').map(|p| p.parse::<u32>().unwrap());
    assert!((parts.next().unwrap(), parts.next().unwrap()) >= (1, 25), "{version}");
}

#[test]
fn the_cases_lines_and_the_proposal_of_the_readings_name_the_cases_by_their_new_names() {
    let lines = [section(SPEC, "### 5.3.4 "), section(SPEC, "### 5.3.6 ")]
        .join("\n")
        .lines()
        .filter(|l| l.starts_with("Cases:"))
        .collect::<Vec<_>>()
        .join("\n");
    let proposal = body(P0006);
    for (new, old) in RENAMED {
        assert!(lines.contains(&format!("`0.7/read/{new}`")), "no Cases line names {new}");
        assert!(proposal.contains(&format!("`{new}`")), "0006 does not name {new}");
        assert!(!lines.contains(old) && !proposal.contains(old), "{old} is still named");
    }
}

// ---- the proposals ----

#[test]
fn the_draft_of_the_origin_of_a_role_keeps_origin_and_source_without_a_state() {
    let t = body(P0022);
    let title = t.lines().next().unwrap();
    assert!(!title.contains("confirm"), "{title}");
    for word in ["to-confirm", "refuted", "\"state\":", "R/state", "| `state` |", "`state` without `origin`"] {
        assert!(!t.contains(word), "0022 still says {word:?}");
    }
    for word in ["| `origin` |", "| `source` |", "R/origin", "R/source"] {
        assert!(t.contains(word), "0022 no longer says {word:?}");
    }
}

#[test]
fn the_proposal_of_the_possible_meanings_writes_no_state_of_a_reading_or_of_a_role() {
    let t = body(P0025);
    for line in t.lines() {
        if line.contains("\"readings\"") {
            assert!(!line.contains("\"state\""), "{line}");
        }
        if line.contains("draft 0022") {
            assert!(!line.contains("`state`"), "{line}");
        }
    }
}

#[test]
fn the_proposal_of_the_versions_says_the_readings_unchanged_without_a_state() {
    let t = body(P0028);
    assert!(!t.contains("to-confirm`"), "0028 still speaks of the state of a reading");
    assert!(!t.contains("`state` included") && !t.contains("their `state`"), "0028 still names the `state` of a reading");
    assert!(
        t.lines().any(|l| l.starts_with("- a reading") && l.contains("differs") && l.contains("unchanged")),
        "no case of a reading unchanged under a link that differs"
    );
    assert!(t.contains("\"To confirm\""), "the fact of the resolution stays");
}

#[test]
fn each_amended_proposal_says_its_amendment_in_its_status() {
    for p in [P0006, P0022, P0025, P0027, P0028] {
        let status = section(p, "## Status");
        assert!(status.contains("Amended on 2026-11-30"), "{p}: {status}");
    }
}

// ---- the interface of the reader ----

#[test]
fn the_interface_of_the_reader_gives_the_readings_of_a_firmware_with_no_state_and_no_option() {
    let t = text("osd/docs/INTERFACE.md");
    assert!(!t.contains("with_refuted"), "the interface still takes `with_refuted`");
    assert!(!t.contains("state: ReadingState"), "a reading of the interface still has a state");
    assert!(t.contains("readings_for(&self, firmware: &str) ->"), "the signature of `readings_for` is not given");
}
