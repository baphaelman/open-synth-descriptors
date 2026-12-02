// @lit spec/0.7.md spec/proposals/**
//! The definitions the text of 0.7 gives to the `notes` of a command, to the `description` and
//! the `release.date` of a firmware and to the `name`, the `description` and the `tags` of a
//! sound, and the proposals that carry them.

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

const COMMANDS: &str = "### 5.3.10 Commands, replies and triggers";
const FIRMWARE: &str = "### 5.3.14 The firmware";
const SOUND: &str = "### 5.3.15 The sound";

fn text_of(path: &str) -> String {
    std::fs::read_to_string(format!("{ROOT}/{path}")).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The text under a heading of 0.7, up to the next heading.
fn section(heading: &str) -> String {
    let text = text_of("spec/0.7.md");
    let mut lines = text.lines().skip_while(|l| *l != heading);
    assert!(lines.next().is_some(), "spec/0.7.md has no heading {heading:?}");
    lines.take_while(|l| !l.starts_with('#')).collect::<Vec<_>>().join("\n")
}

/// Asserts that one paragraph of the section starts by naming the field of its element, says each
/// word and holds no word of a requirement.
fn assert_defined(heading: &str, start: &str, words: &[&str]) {
    let section = section(heading);
    let found: Vec<&str> = section.lines().filter(|l| l.starts_with(start)).collect();
    assert_eq!(found.len(), 1, "{heading}: one paragraph starts with {start:?}, found {found:#?}");
    let paragraph = found[0];
    for word in words {
        assert!(paragraph.contains(word), "{heading}: no {word:?} in: {paragraph}");
    }
    let requirement = paragraph
        .split(|c: char| !c.is_ascii_alphabetic())
        .find(|w| ["may", "must", "should", "shall"].contains(&w.to_ascii_lowercase().as_str()));
    assert_eq!(requirement, None, "{heading}: a definition is descriptive: {paragraph}");
}

#[test]
fn the_notes_of_a_command_are_a_note_of_reserve_or_history_as_those_of_a_control() {
    assert_defined(COMMANDS, "The `notes` of a command ", &["reserve", "history", "control", "5.3.1"]);
}

#[test]
fn the_description_of_a_firmware_is_the_text_for_people_shown_with_it() {
    assert_defined(FIRMWARE, "The `description` of a firmware ", &["text", "firmware"]);
    assert_for_people_and_shown(FIRMWARE, "The `description` of a firmware ");
}

#[test]
fn the_release_date_of_a_firmware_is_the_day_its_author_publishes_the_version_not_a_download() {
    assert_defined(FIRMWARE, "The `release.date` of a firmware ", &["day", "version", "publish", "author", "download"]);
}

#[test]
fn the_description_of_a_sound_is_the_text_for_people_shown_with_it() {
    assert_defined(SOUND, "The `description` of a sound ", &["text", "sound"]);
    assert_for_people_and_shown(SOUND, "The `description` of a sound ");
}

#[test]
fn the_tags_of_a_sound_are_the_free_keywords_of_its_author_distinct_from_its_genres() {
    assert_defined(SOUND, "The `tags` of a sound ", &["free", "keyword", "author", "`genres`"]);
}

fn assert_for_people_and_shown(heading: &str, start: &str) {
    let section = section(heading);
    let paragraph = section.lines().find(|l| l.starts_with(start)).unwrap_or_else(|| panic!("{start:?}"));
    for choice in [["people", "person"], ["shown", "displayed"]] {
        assert!(choice.iter().any(|w| paragraph.contains(w)), "{heading}: none of {choice:?} in: {paragraph}");
    }
}

#[test]
fn the_description_of_a_firmware_and_of_a_sound_is_in_commonmark_0_28() {
    for (heading, element) in [(FIRMWARE, "firmware"), (SOUND, "sound")] {
        let section = section(heading);
        assert!(
            section.lines().any(|l| l.contains("`description`") && l.contains(element) && l.contains("CommonMark (0.28)")),
            "{heading}: no sentence gives the form of the `description` of a {element}: {section}"
        );
    }
}

#[test]
fn one_draft_proposal_for_0_7_carries_the_definitions_and_the_answer_of_the_owner() {
    let proposals: Vec<(String, String)> = std::fs::read_dir(format!("{ROOT}/spec/proposals"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|name| !name.starts_with("0005-"))
        .map(|name| {
            let text = text_of(&format!("spec/proposals/{name}"));
            (name, text)
        })
        .filter(|(_, text)| text.contains("release.date") && text.contains("`tags`") && text.contains("2026-12-01"))
        .collect();
    let names: Vec<&String> = proposals.iter().map(|(name, _)| name).collect();
    assert_eq!(proposals.len(), 1, "one proposal carries the definitions: {names:?}");
    let (name, text) = &proposals[0];
    for part in [
        "## What it changes", "## Why", "## The change", "## What a reference does", "## Objections",
        "0.7", "0005", "`description`", "`notes`", "5.3.10", "5.3.14", "5.3.15", "CommonMark (0.28)", "markup",
    ] {
        assert!(text.contains(part), "{name} does not say {part:?}");
    }
    let status = text
        .split_once("## Status")
        .and_then(|(_, after)| after.split_once("\n## "))
        .map(|(status, _)| status)
        .unwrap_or_else(|| panic!("{name}: no section Status"));
    for part in ["- State: `draft`", "2026-12-01"] {
        assert!(status.contains(part), "{name}: its section Status does not say {part:?}: {status}");
    }
    for private in ["synthhub", "patchstorage", "osc-bridge", "68 946", "68,946"] {
        assert!(!text.to_lowercase().contains(private), "{name} names a catalogue or a count of a base: {private}");
    }
}

#[test]
fn the_name_of_a_sound_is_the_name_its_author_gives_it_shown_with_it() {
    let start = "The `name` of a sound ";
    assert_defined(SOUND, start, &["name", "author", "sound"]);
    let paragraph = paragraph_of(SOUND, start);
    assert!(
        ["shown", "displayed"].iter().any(|w| paragraph.contains(w)),
        "{SOUND}: the name is not said to be shown: {paragraph}"
    );
}

#[test]
fn one_draft_proposal_for_0_7_carries_the_name_of_a_sound_its_reference_and_its_departure() {
    let proposals: Vec<(String, String)> = std::fs::read_dir(format!("{ROOT}/spec/proposals"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|name| name != "TEMPLATE.md" && !name.starts_with("0005-"))
        .map(|name| {
            let text = text_of(&format!("spec/proposals/{name}"));
            (name, text)
        })
        .filter(|(_, text)| part_of(text, "The change").is_some_and(|c| c.contains("`name` of a sound is")))
        .collect();
    let names: Vec<&String> = proposals.iter().map(|(name, _)| name).collect();
    assert_eq!(proposals.len(), 1, "one proposal carries the definition of the name of a sound: {names:?}");
    let (name, text) = &proposals[0];
    let part = |title: &str| part_of(text, title).unwrap_or_else(|| panic!("{name}: no section {title}"));

    for (title, words) in [
        ("Status", &["- State: `draft`", "2026-12-01"][..]),
        ("What it changes", &["0.7"][..]),
        ("Why", &[][..]),
        ("The change", &["5.3.15"][..]),
        ("What a reference does", &["ProgramList", "`title`", "M2-107-UM", "read"][..]),
        ("Objections", &[][..]),
    ] {
        let section = part(title);
        assert!(!section.trim().is_empty(), "{name}: its section {title} is empty");
        for word in words {
            assert!(section.contains(word), "{name}: its section {title} does not say {word:?}: {section}");
        }
    }

    let definition = paragraph_of(SOUND, "The `name` of a sound ");
    let sentence = definition.trim_start_matches("The ").split(". ").next().unwrap().trim_end_matches('.');
    assert!(part("The change").contains(sentence), "{name}: its change does not take up {sentence:?}");

    for word in ["`name`", "`title`", "5.3.1", "optional", "required", "0.6", "renam", "compatib"] {
        assert!(text.contains(word), "{name} does not say {word:?} of its departure");
    }
    for private in ["synthhub", "patchstorage", "osc-bridge", "68 946", "68,946"] {
        assert!(!text.to_lowercase().contains(private), "{name} names a catalogue or a count of a base: {private}");
    }
}

/// The one paragraph of the section that starts so.
fn paragraph_of(heading: &str, start: &str) -> String {
    section(heading)
        .lines()
        .find(|l| l.starts_with(start))
        .unwrap_or_else(|| panic!("{heading}: no paragraph starts with {start:?}"))
        .to_string()
}

/// The text of a proposal under one of its headings of second level.
fn part_of<'a>(text: &'a str, title: &str) -> Option<&'a str> {
    let (_, after) = text.split_once(&format!("\n## {title}\n"))?;
    Some(after.split_once("\n## ").map_or(after, |(part, _)| part))
}
