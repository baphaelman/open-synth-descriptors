//! Every export credits the sources of `midi_of_sources` after those of `sources`, an entry whose
//! credit line is already written not repeated (docs/CADRE.md R10, spec/0.7.md 23.13).

use crate::common::deluge::comments;
use crate::common::fields::{page, row_of};
use crate::common::midnam::parsed;
use crate::common::{device_from, resolved};
use osd_formats::{credit_to_carry, export, Format, Loss};
use serde_json::{json, Value};

/// The formats with no place for a credit: the caller carries it beside the file.
const NO_PLACE: [Format; 4] = [Format::MidiCsv, Format::MidiTriggersCsv, Format::ElectraOne, Format::Midi2Controllers];

/// The formats that write the credit in the file.
const IN_THE_FILE: [Format; 4] = [Format::Deluge, Format::Knobkraft, Format::Midnam, Format::OscQuery];

/// A device of 0.7 every export writes, with these two lists of sources.
fn device(sources: Value, midi_of_sources: Option<Value>) -> osd::Resolved {
    let mut doc = json!({
        "$schema": "https://w3id.org/osd/0.7/device.schema.json",
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
        "sources": sources,
        "cc_params": {"entries": [{"osc": "/cutoff", "title": "Cutoff", "ways": [{"ctrlType": "cc", "ctrlIndex": [74]}]}]},
        "sound_transfers": crate::common::knobkraft::base()["sound_transfers"].clone(),
    });
    if let Some(list) = midi_of_sources {
        doc["midi_of_sources"] = list;
    }
    resolved(device_from(&doc.to_string()))
}

fn source(author: &str, license: &str) -> Value {
    json!({"type": "community-re", "author": author, "license": license})
}

/// The line that credits `source(author, license)`.
fn line(author: &str, license: &str) -> String {
    format!("{author}, {license} (community-re)")
}

fn run(device: &osd::Resolved, format: Format) -> (String, Vec<Loss>) {
    let t = export(device, format).unwrap_or_else(|f| panic!("{}: {f}", format.name()));
    (t.value, t.lost)
}

/// What `credit_to_carry` returns when the losses list `/sources`.
fn credit(device: &osd::Resolved) -> Vec<String> {
    credit_to_carry(device, &[Loss { place: "/sources".into(), reason: "no place".into() }])
}

/// The credit lines a file of one of the formats that write it holds, as written.
fn written(device: &osd::Resolved, format: Format) -> Vec<String> {
    let (text, _) = run(device, format);
    match format {
        Format::Deluge => comments(&text).iter().map(|c| c.trim().to_string()).collect(),
        Format::Knobkraft => text.lines().filter_map(|l| l.strip_prefix("# Source: ")).map(str::to_string).collect(),
        Format::Midnam => split(&parsed(&text).kid("Author").expect("an Author").text),
        Format::OscQuery => {
            let namespace: Value = serde_json::from_str(&text).expect("a namespace is JSON");
            let description = namespace["CONTENTS"]["trundler"]["DESCRIPTION"].as_str().expect("a DESCRIPTION");
            split(description.split_once("Source: ").expect("a credit").1)
        }
        other => panic!("{} writes no credit", other.name()),
    }
}

fn split(credit: &str) -> Vec<String> {
    credit.split("; ").map(str::to_string).collect()
}

/// `sources` repeats Dee; `midi_of_sources` repeats a source, then one of its own entries.
fn doubled() -> osd::Resolved {
    let mut dee_noted = source("Dee", "MIT");
    dee_noted["id"] = json!("shared");
    dee_noted["notes"] = json!("read from the shared map");
    let mut zed_noted = source("Zed", "CC0-1.0");
    zed_noted["notes"] = json!("again");
    device(
        json!([source("Dee", "MIT"), source("Eve", "Apache-2.0"), source("Dee", "MIT")]),
        Some(json!([dee_noted, source("Zed", "CC0-1.0"), source("Abe", "CC-BY-4.0"), zed_noted, source("Eve", "Apache-2.0")])),
    )
}

fn doubled_lines() -> Vec<String> {
    [("Dee", "MIT"), ("Eve", "Apache-2.0"), ("Dee", "MIT"), ("Zed", "CC0-1.0"), ("Abe", "CC-BY-4.0")].iter().map(|(a, l)| line(a, l)).collect()
}

// ---- both lists are credited ----------------------------------------------------------------

#[test]
fn the_credit_to_carry_of_a_format_with_no_place_for_it_holds_the_sources_then_the_midi_of_sources() {
    let d = device(json!([source("Dee", "MIT")]), Some(json!([source("Zed", "CC-BY-SA-4.0"), source("Abe", "Apache-2.0")])));
    let expected = [line("Dee", "MIT"), line("Zed", "CC-BY-SA-4.0"), line("Abe", "Apache-2.0")];
    for format in NO_PLACE {
        let (_, lost) = run(&d, format);
        assert_eq!(credit_to_carry(&d, &lost), expected, "{}", format.name());
    }
}

#[test]
fn the_deluge_and_knobkraft_files_credit_the_sources_then_the_midi_of_sources() {
    let d = device(json!([source("Dee", "MIT")]), Some(json!([source("Zed", "CC-BY-SA-4.0"), source("Abe", "Apache-2.0")])));
    let expected = [line("Dee", "MIT"), line("Zed", "CC-BY-SA-4.0"), line("Abe", "Apache-2.0")];
    for format in [Format::Deluge, Format::Knobkraft] {
        assert_eq!(written(&d, format), expected, "{}", format.name());
    }
}

#[test]
fn the_credit_to_carry_is_empty_when_the_losses_do_not_list_the_sources() {
    let d = device(json!([source("Dee", "MIT")]), Some(json!([source("Zed", "CC0-1.0")])));
    for place in ["/midi_of_sources", "/sources/0/license", "/device"] {
        let lost = [Loss { place: place.into(), reason: "r".into() }];
        assert!(credit_to_carry(&d, &lost).is_empty(), "{place}");
    }
    assert!(credit_to_carry(&d, &[]).is_empty());
}

// ---- one source written once ----------------------------------------------------------------

#[test]
fn a_midi_of_source_whose_credit_line_is_already_written_is_not_repeated_and_the_sources_stay_as_written() {
    let d = doubled();
    assert_eq!(credit(&d), doubled_lines());
}

#[test]
fn every_file_that_writes_a_credit_writes_an_entry_of_both_lists_once() {
    let d = doubled();
    for format in IN_THE_FILE {
        assert_eq!(written(&d, format), doubled_lines(), "{}", format.name());
    }
}

#[test]
fn two_entries_are_the_same_source_when_their_credit_line_is_the_same_whatever_field_says_it() {
    let by_attribution = json!({"type": "community-re", "attribution": "Dee", "license": "MIT"});
    let d = device(json!([source("Dee", "MIT")]), Some(json!([by_attribution])));
    assert_eq!(credit(&d), [line("Dee", "MIT")]);
    for format in IN_THE_FILE {
        assert_eq!(written(&d, format), [line("Dee", "MIT")], "{}", format.name());
    }
}

#[test]
fn entries_whose_credit_lines_differ_in_licence_kind_or_provider_are_each_written() {
    let mut of_vendor = source("Dee", "MIT");
    of_vendor["type"] = json!("vendor-doc");
    let mut provided = source("Dee", "MIT");
    provided["provider"] = json!("pencilresearch");
    let d = device(json!([source("Dee", "MIT")]), Some(json!([source("Dee", "CC0-1.0"), of_vendor, provided])));
    let expected = [
        line("Dee", "MIT"),
        line("Dee", "CC0-1.0"),
        "Dee, MIT (vendor-doc)".to_string(),
        format!("{} from pencilresearch", line("Dee", "MIT")),
    ];
    assert_eq!(credit(&d), expected);
    for format in IN_THE_FILE {
        assert_eq!(written(&d, format), expected, "{}", format.name());
    }
}

#[test]
fn midnam_and_oscquery_name_at_its_index_each_field_they_do_not_carry_of_an_entry_not_written_again() {
    let d = doubled();
    for format in [Format::Midnam, Format::OscQuery] {
        let (_, lost) = run(&d, format);
        for place in ["/midi_of_sources/0/id", "/midi_of_sources/0/notes", "/midi_of_sources/3/notes"] {
            assert_eq!(lost.iter().filter(|l| l.place == place).count(), 1, "{} {place}: {lost:?}", format.name());
        }
    }
}

#[test]
fn a_device_without_midi_of_sources_or_with_none_in_it_keeps_its_credit_repetitions_included() {
    let sources = json!([source("Dee", "MIT"), source("Eve", "Apache-2.0"), source("Dee", "MIT")]);
    let expected = [line("Dee", "MIT"), line("Eve", "Apache-2.0"), line("Dee", "MIT")];
    for midi_of in [None, Some(json!([]))] {
        let d = device(sources.clone(), midi_of);
        assert_eq!(credit(&d), expected);
        for format in IN_THE_FILE {
            assert_eq!(written(&d, format), expected, "{}", format.name());
        }
    }
}

// ---- each export keeps its escaping -----------------------------------------------------------

#[test]
fn the_deluge_comment_of_a_midi_of_source_breaks_each_double_hyphen() {
    let d = device(json!([source("Dee", "MIT")]), Some(json!([source("Foo--Bar-", "CC0-1.0")])));
    let (text, _) = run(&d, Format::Deluge);
    crate::common::deluge::assert_well_formed(&text);
    assert_eq!(written(&d, Format::Deluge), [line("Dee", "MIT"), line("Foo- -Bar-", "CC0-1.0")]);
}

#[test]
fn a_knobkraft_source_line_of_a_midi_of_source_holds_no_line_break() {
    let d = device(json!([source("Dee", "MIT")]), Some(json!([source("Zed\nimport os\r!", "CC0-1.0")])));
    let (text, _) = run(&d, Format::Knobkraft);
    assert_eq!(written(&d, Format::Knobkraft), [line("Dee", "MIT"), line("Zed import os !", "CC0-1.0")]);
    assert!(!text.lines().any(|l| l.starts_with("import os")), "{text}");
}

#[test]
fn midnam_and_oscquery_join_the_lines_of_the_credit_to_carry() {
    let d = doubled();
    let joined = credit(&d).join("; ");
    let (document, _) = run(&d, Format::Midnam);
    assert_eq!(parsed(&document).kid("Author").expect("an Author").text, joined);
    let (namespace, _) = run(&d, Format::OscQuery);
    let namespace: Value = serde_json::from_str(&namespace).expect("a namespace is JSON");
    let description = namespace["CONTENTS"]["trundler"]["DESCRIPTION"].as_str().expect("a DESCRIPTION");
    assert_eq!(description.split_once("Source: ").expect("a credit").1, joined);
}

// ---- KnobKraft judges the licence of a midi_of_source ----------------------------------------

const NOT_ALLOWED: &str = "# Licence not allowed under AGPL-3.0: ";
const NOT_RECOGNISED: &str = "# Licence not recognised, not checked against AGPL-3.0: ";

/// The line under the `# Source:` line of `author`, of which there is one.
fn under_source(text: &str, author: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = format!("# Source: {author}, ");
    let found: Vec<usize> = (0..lines.len()).filter(|i| lines[*i].starts_with(&start)).collect();
    assert_eq!(found.len(), 1, "one source line for {author}: {text}");
    lines[found[0] + 1].to_string()
}

fn licence_losses(lost: &[Loss]) -> Vec<(&str, &str)> {
    lost.iter().filter(|l| l.place.ends_with("/license")).map(|l| (l.place.as_str(), l.reason.as_str())).collect()
}

#[test]
fn knobkraft_warns_under_the_line_of_a_midi_of_source_and_names_the_loss_at_its_index() {
    let mut d = device(
        json!([source("Dee", "MIT")]),
        Some(json!([source("Dee", "MIT"), source("Eve", "GPL-2.0-only"), source("Fay", "CC-BY-4.0"), source("Gil", "CC0-1.0"), source("Hal", "MIT")])),
    );
    // Free text and no licence, which a reader refuses, still reach the export.
    let shared = d.device.midi_of_sources.as_mut().expect("the shared sources");
    shared[3].license = Some("MIT-like".to_string());
    shared[4].license = None;
    let (text, lost) = run(&d, Format::Knobkraft);
    let eve = format!("{NOT_ALLOWED}GPL-2.0-only");
    let gil = format!("{NOT_RECOGNISED}MIT-like");
    let hal = format!("{NOT_RECOGNISED}none declared");
    assert_eq!(under_source(&text, "Eve"), eve);
    assert_eq!(under_source(&text, "Gil"), gil);
    let hal_line = text.lines().position(|l| l == "# Source: Hal (community-re)").unwrap_or_else(|| panic!("{text}"));
    assert_eq!(text.lines().nth(hal_line + 1), Some(hal.as_str()));
    assert!(!under_source(&text, "Fay").starts_with("# Licence"), "{text}");
    assert!(!under_source(&text, "Dee").starts_with("# Licence"), "{text}");
    let words = |l: &str| l.trim_start_matches("# ").to_string();
    assert_eq!(
        licence_losses(&lost),
        [
            ("/midi_of_sources/1/license", words(&eve).as_str()),
            ("/midi_of_sources/3/license", words(&gil).as_str()),
            ("/midi_of_sources/4/license", words(&hal).as_str()),
        ]
    );
}

#[test]
fn knobkraft_adds_no_warning_nor_loss_for_a_midi_of_source_not_written_again() {
    let d = device(
        json!([source("Dee", "GPL-2.0-only")]),
        Some(json!([source("Dee", "GPL-2.0-only"), source("Eve", "CC-BY-NC-4.0"), source("Eve", "CC-BY-NC-4.0")])),
    );
    let (text, lost) = run(&d, Format::Knobkraft);
    assert_eq!(text.matches(NOT_ALLOWED).count(), 2, "{text}");
    let places: Vec<&str> = licence_losses(&lost).into_iter().map(|(p, _)| p).collect();
    assert_eq!(places, ["/sources/0/license", "/midi_of_sources/1/license"]);
}

#[test]
fn knobkraft_adds_no_loss_at_the_sources_for_the_credit_it_writes() {
    let d = device(json!([source("Dee", "MIT")]), Some(json!([source("Zed", "CC0-1.0")])));
    let (_, lost) = run(&d, Format::Knobkraft);
    assert!(!lost.iter().any(|l| l.place == "/sources"), "{lost:?}");
}

// ---- the reason of the loss at /midi_of_sources ------------------------------------------------

/// The reason of the one loss at `place`.
fn reason(format: Format, place: &str) -> String {
    let d = device(json!([source("Dee", "MIT")]), Some(json!([source("Zed", "CC0-1.0")])));
    let (_, lost) = run(&d, format);
    let found: Vec<&Loss> = lost.iter().filter(|l| l.place == place).collect();
    assert_eq!(found.len(), 1, "{} {place}: {lost:?}", format.name());
    found[0].reason.clone()
}

#[test]
fn the_deluge_says_the_credit_of_the_midi_of_sources_goes_in_a_comment_of_the_file() {
    for place in ["/sources", "/midi_of_sources"] {
        let said = reason(Format::Deluge, place);
        assert!(said.contains("credit") && said.contains("comment"), "{place}: {said}");
        assert!(!said.contains("nothing of this"), "{place}: {said}");
    }
}

#[test]
fn a_format_with_no_place_for_a_credit_says_so_of_the_midi_of_sources_as_of_the_sources() {
    for format in NO_PLACE {
        for place in ["/sources", "/midi_of_sources"] {
            let said = reason(format, place);
            let no_place = ["no place", "no field", "no column"].iter().any(|w| said.contains(w));
            assert!(no_place && said.contains("credit") && said.contains("licence"), "{} {place}: {said}", format.name());
            assert!(!said.contains("controls") && !said.contains("triggers"), "{} {place}: {said}", format.name());
        }
    }
}

// ---- the documents ----------------------------------------------------------------------------

#[test]
fn the_interface_says_the_credit_to_carry_holds_the_midi_of_sources_not_repeated() {
    let interface = page("INTERFACE");
    let row = interface.lines().find(|l| l.starts_with("| `credit_to_carry` |")).expect("the row of credit_to_carry");
    for word in ["midi_of_sources", "repeated", "Deluge", "KnobKraft", "MIDNAM", "OSCQuery"] {
        assert!(row.contains(word), "the row of credit_to_carry does not say {word}: {row}");
    }
}

#[test]
fn each_format_page_that_speaks_of_the_credit_says_it_holds_the_midi_of_sources() {
    for name in ["midi-csv", "midi-triggers-csv", "electra-one", "midi2-controllers", "deluge", "knobkraft", "midnam", "oscquery"] {
        let text = page(name);
        assert!(
            text.lines().any(|l| l.contains("credit") && l.contains("midi_of_sources")),
            "docs/{name}.md: no paragraph or row says the credit holds midi_of_sources"
        );
    }
}

#[test]
fn the_rows_of_the_midi_of_sources_say_the_file_has_no_place_for_a_credit_or_a_licence() {
    for name in ["midi-csv", "electra-one"] {
        let row = row_of(name, "OSD field", "/midi_of_sources").join(" | ");
        assert!(row.contains("credit") && row.contains("licence"), "docs/{name}.md: {row}");
    }
}

#[test]
fn the_knobkraft_page_says_the_licence_of_a_midi_of_source_is_judged_and_where_its_loss_is() {
    let text = page("knobkraft");
    assert!(text.contains("/midi_of_sources/N/license"), "docs/knobkraft.md does not name the loss");
}
