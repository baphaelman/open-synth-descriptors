//! No meaning is lost toward 0.7: every control of `cc_params` of a catalogue is found in its
//! converted device as a control or as a possible meaning, its messages, ranges and polarity kept.
//! The catalogue is the folder `SYNTHHUB_DEVICES` names; the check is proved on small catalogues.

use crate::common::{catalogue_of, report, Folder};

use osd::{Kind, Version};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;

/// What the check found: the controls found, the files refused for data that is not the matter of
/// possible meanings, named apart, and every other failure.
#[derive(Debug, Default)]
struct Found {
    controls: usize,
    exact_duplicates: Vec<String>,
    cc_lsb_equal_to_cc: Vec<String>,
    failures: Vec<String>,
}

/// A message and its range, by its kind and numbers.
type Messages = BTreeMap<String, Option<Value>>;

/// The messages fully known of a flat entry and of its `also`, each with its range.
fn source_messages(entry: &Value) -> Messages {
    let mut out = Messages::new();
    let also = entry.get("also").and_then(Value::as_array).into_iter().flatten();
    for from in std::iter::once(entry).chain(also) {
        let range = from.get("range").cloned();
        let number = |k: &str| from.get(k).and_then(Value::as_i64);
        if let Some(cc) = number("cc") {
            let index = match number("cc_lsb") {
                Some(lsb) => json!([cc, lsb]),
                None => json!([cc]),
            };
            out.insert(format!("cc {index}"), range.clone());
        }
        for kind in ["nrpn", "rpn"] {
            if let (Some(msb), Some(lsb)) = (number(&format!("{kind}_msb")), number(&format!("{kind}_lsb"))) {
                out.insert(format!("{kind} {}", json!([msb, lsb])), range.clone());
            }
        }
    }
    out
}

fn polarity_of_source(entry: &Value) -> Option<&str> {
    match entry.get("orientation").and_then(Value::as_str) {
        Some("centered") => Some("bipolar"),
        Some("0-based") => Some("unipolar"),
        _ => entry.get("polarity").and_then(Value::as_str),
    }
}

/// What one control or possible meaning of the output says.
struct Said {
    names: Vec<String>,
    messages: Messages,
    polarity: Option<String>,
}

fn said(output: &[Value]) -> Vec<Said> {
    let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    let messages = |ways: Option<&Value>, range: Option<&Value>| -> Messages {
        let ways = ways.and_then(Value::as_array).into_iter().flatten();
        ways.map(|w| (format!("{} {}", w["ctrlType"].as_str().unwrap(), w["ctrlIndex"]), range.or_else(|| w.get("range")).cloned())).collect()
    };
    let mut out = Vec::new();
    for control in output {
        match control.get("possible_meanings").and_then(Value::as_array) {
            None => out.push(Said {
                names: text(control, "osc").into_iter().collect(),
                messages: messages(control.get("ways"), None),
                polarity: text(control, "polarity"),
            }),
            Some(list) => out.extend(list.iter().map(|m| Said {
                names: match text(m, "_osc") {
                    Some(osc) => vec![osc],
                    None => text(m, "title").into_iter().chain(text(control, "_osc")).collect(),
                },
                messages: match m.get("ways") {
                    Some(own) => messages(Some(own), None),
                    None => messages(control.get("ways"), m.get("range")),
                },
                polarity: text(m, "polarity").or_else(|| text(control, "polarity")),
            })),
        }
    }
    out
}

/// The controls of `input` that `output` does not say, each said once.
fn lost(input: &[Value], output: &[Value]) -> Vec<String> {
    let mut left = said(output);
    let mut lost = Vec::new();
    for (n, entry) in input.iter().enumerate() {
        let osc = entry["osc"].as_str().unwrap_or_default();
        let title = entry.get("_name").or_else(|| entry.get("title")).and_then(Value::as_str);
        let want = source_messages(entry);
        // A range beside `also` alone is on no way.
        let found = left.iter().position(|s| {
            s.names.iter().any(|name| name == osc || Some(name.as_str()) == title)
                && s.messages.keys().eq(want.keys())
                && want.iter().all(|(k, range)| range.is_none() || s.messages[k] == *range)
                && s.polarity.as_deref() == polarity_of_source(entry)
        });
        match found {
            Some(i) => {
                left.remove(i);
            }
            None => lost.push(format!("/cc_params/entries/{n} ({osc}) {want:?}")),
        }
    }
    lost
}

fn entries(doc: &Value) -> Vec<Value> {
    doc.pointer("/cc_params/entries").and_then(Value::as_array).cloned().unwrap_or_default()
}

/// Every driver of the catalogue converted to 0.7 and compared with its text.
fn check(dir: &Folder) -> Found {
    let mut found = Found::default();
    for id in dir.drivers() {
        let text = dir.text(&id);
        let input = entries(&serde_json::from_str(&text).unwrap_or_default());
        match osd::convert_to(&text, Kind::Device, Version::V0_7) {
            Ok(out) => {
                let output = entries(&serde_json::from_str(&out).unwrap());
                let missing = lost(&input, &output);
                found.controls += input.len() - missing.len();
                found.failures.extend(missing.into_iter().map(|m| format!("{id}: not found: {m}")));
            }
            Err(f) => {
                let at = f.pointer.strip_prefix("/cc_params/entries/").and_then(|p| p.split('/').next()?.parse::<usize>().ok());
                let entry = at.and_then(|n| input.get(n).map(|e| (n, e)));
                match entry {
                    Some((_, e)) if e.get("cc").is_some() && e.get("cc") == e.get("cc_lsb") => {
                        found.cc_lsb_equal_to_cc.push(format!("{id}: {f}"));
                    }
                    Some((n, e)) if input[..n].contains(e) => found.exact_duplicates.push(format!("{id}: {f}")),
                    _ => found.failures.push(format!("{id}: refused: {f}")),
                }
            }
        }
    }
    found
}

#[test]
fn every_control_of_the_catalogue_is_found_in_0_7_as_a_control_or_a_possible_meaning() {
    let Some(dir) = std::env::var_os("SYNTHHUB_DEVICES") else {
        let skipped = "possible_meanings_catalogue: skipped, SYNTHHUB_DEVICES is not set";
        writeln!(std::io::stderr(), "{skipped}").unwrap();
        return;
    };
    let found = check(&Folder(PathBuf::from(dir)));
    let mut shown = std::io::stderr();
    writeln!(shown, "{} controls found; {} files refused for an exact duplicate:", found.controls, found.exact_duplicates.len()).unwrap();
    found.exact_duplicates.iter().for_each(|f| writeln!(shown, "  {f}").unwrap());
    writeln!(shown, "{} files refused for a cc_lsb equal to its cc:", found.cc_lsb_equal_to_cc.len()).unwrap();
    found.cc_lsb_equal_to_cc.iter().for_each(|f| writeln!(shown, "  {f}").unwrap());
    assert!(found.controls > 0, "no control in the catalogue");
    report("controls lost or files refused", found.failures);
}

fn d05(entries: Value) -> Value {
    json!({"$schema": "https://w3id.org/osd/0.5/device.schema.json", "device": {"name": "T", "osc_prefix": "/t"}, "cc_params": {"entries": entries}})
}

#[test]
fn a_catalogue_of_shared_messages_keeps_every_control_and_names_apart_the_refused_data() {
    let groups = d05(json!([
        {"osc": "/a", "cc": 100, "orientation": "centered", "range": [-64, 63]},
        {"osc": "/b", "_name": "B", "cc": 100, "orientation": "0-based", "range": [0, 127]},
        {"osc": "/c", "cc": 53, "nrpn_msb": 1, "nrpn_lsb": 60, "range": [0, 10]},
        {"osc": "/d", "nrpn_msb": 1, "nrpn_lsb": 60},
        {"osc": "/e", "cc": 108, "nrpn_msb": 2, "nrpn_lsb": 108},
        {"osc": "/f", "cc": 108, "nrpn_msb": 1, "nrpn_lsb": 108},
        {"osc": "/g", "cc": 106, "nrpn_msb": 1, "nrpn_lsb": 108},
        {"osc": "/h", "cc": 1, "cc_lsb": 33},
        {"osc": "/i", "cc": 33},
        {"osc": "/alone", "cc": 2, "range": [0, 5]}
    ]));
    let old = json!({"device": {"name": "T", "osc_prefix": "/t"}, "cc_params": {"entries": [{"osc": "/x", "cc": 3}, {"osc": "/y", "cc": 3}]}});
    let duplicate = d05(json!([{"osc": "/a", "cc": 1}, {"osc": "/a", "cc": 1}]));
    let lsb = d05(json!([{"osc": "/a", "cc": 4, "cc_lsb": 4}]));
    let (_guard, dir) = catalogue_of(&[("acme/groups", groups), ("acme/old", old), ("acme/duplicate", duplicate), ("acme/lsb", lsb)]);
    let found = check(&dir);
    report("controls lost or files refused", found.failures.clone());
    assert_eq!(found.controls, 12, "{found:?}");
    let ids = |list: &[String]| list.iter().map(|f| f.split(':').next().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(ids(&found.exact_duplicates), ["acme/duplicate"], "{found:?}");
    assert_eq!(ids(&found.cc_lsb_equal_to_cc), ["acme/lsb"], "{found:?}");
}

#[test]
fn the_catalogue_check_fails_on_any_other_refusal_of_a_claim() {
    let twice = json!({"$schema": "https://w3id.org/osd/0.6/device.schema.json", "device": {"name": "T", "osc_prefix": "/t"},
        "cc_params": {"entries": [{"osc": "/a", "cc": 1}, {"osc": "/b", "cc": 1}]}});
    let (_guard, dir) = catalogue_of(&[("acme/twice", twice)]);
    let found = check(&dir);
    assert_eq!(found.failures.len(), 1, "{found:?}");
    assert!(found.exact_duplicates.is_empty() && found.cc_lsb_equal_to_cc.is_empty(), "{found:?}");
}

#[test]
fn the_catalogue_check_names_a_control_the_output_does_not_say() {
    let input = [json!({"osc": "/a", "cc": 1, "range": [0, 3]}), json!({"osc": "/b", "cc": 1, "orientation": "centered"})];
    let output = [json!({"osc": "/cc/1", "ways": [{"ctrlType": "cc", "ctrlIndex": [1]}], "possible_meanings": [
        {"title": "/a", "_osc": "/a", "range": [0, 7]}, {"title": "/b", "_osc": "/b", "polarity": "bipolar"}]})];
    assert_eq!(lost(&input, &output).len(), 1);
}
