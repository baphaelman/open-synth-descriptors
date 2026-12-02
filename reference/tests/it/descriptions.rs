// @lit schemas/0.7/** spec/0.7.md
//! The descriptions the schemas of 0.7 carry, read through `osd_reference::properties`.

use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

/// For each kind, the descriptions of its 0.7 schema that name no section of the text: those
/// written before every new description had to name one. The count never rises.
const WITHOUT_SECTION: [(&str, usize); 6] = [
    ("device", 312),
    ("profile", 3),
    ("sound", 49),
    ("fingerprint", 24),
    ("firmware", 34),
    ("assembly", 12),
];

fn schema(kind: &str) -> Value {
    let path = format!("{ROOT}/schemas/0.7/{kind}.schema.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn descriptions_of_properties(kind: &str) -> BTreeMap<String, Option<String>> {
    osd_reference::properties(&schema(kind))
        .into_iter()
        .map(|p| (p.pointer, p.description))
        .collect()
}

/// The numbers of the numbered headings of the text of 0.7.
fn sections() -> BTreeSet<String> {
    let text = std::fs::read_to_string(format!("{ROOT}/spec/0.7.md")).unwrap();
    text.lines()
        .filter(|l| l.starts_with("##"))
        .filter_map(|l| l.trim_start_matches('#').split_whitespace().next())
        .filter(|n| n.starts_with(|c: char| c.is_ascii_digit()))
        .map(str::to_string)
        .collect()
}

/// Whether a parenthesis of the description holds the number of a section.
fn names_a_section(description: &str, sections: &BTreeSet<String>) -> bool {
    description
        .split('(')
        .skip(1)
        .filter_map(|after| after.split_once(')'))
        .any(|(inside, _)| {
            inside
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '-'))
                .any(|word| sections.contains(word.trim_end_matches('.')))
        })
}

fn every_description<'a>(value: &'a Value, out: &mut Vec<&'a str>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(d)) = map.get("description") {
                out.push(d);
            }
            map.values().for_each(|v| every_description(v, out));
        }
        Value::Array(items) => items.iter().for_each(|v| every_description(v, out)),
        _ => {}
    }
}

fn assert_described_naming_a_section(kind: &str, pointer: &str) {
    let all = descriptions_of_properties(kind);
    let found = all
        .get(pointer)
        .unwrap_or_else(|| panic!("{kind} {pointer}: no such property"));
    let d = found
        .as_deref()
        .unwrap_or_else(|| panic!("{kind} {pointer}: no description"));
    assert!(
        names_a_section(d, &sections()),
        "{kind} {pointer} names no section of spec/0.7.md: {d}"
    );
}

#[test]
fn each_schema_property_of_0_7_names_the_address_of_its_0_7_schema_and_a_section() {
    for (kind, pointer) in [
        ("assembly", "#/$defs/assembly/properties/$schema"),
        ("device", "#/properties/$schema"),
        ("fingerprint", "#/properties/$schema"),
        ("firmware", "#/properties/$schema"),
        ("profile", "#/properties/$schema"),
        ("sound", "#/properties/$schema"),
    ] {
        assert_described_naming_a_section(kind, pointer);
        let d = descriptions_of_properties(kind)[pointer].clone().unwrap();
        let address = format!("https://w3id.org/osd/0.7/{kind}.schema.json");
        assert!(d.contains(&address), "{kind}: {d}");
        assert!(!d.contains("w3id.org/osd/0.6"), "{kind}: {d}");
    }
}

#[test]
fn the_elements_of_a_sound_transfer_are_described_from_their_section() {
    assert_described_naming_a_section("device", "#/$defs/sound_transfer/properties/elements");
    for element in [
        "data",
        "name",
        "channel",
        "device_number",
        "header",
        "checksum",
        "bank_number",
        "program_number",
    ] {
        assert_described_naming_a_section(
            "device",
            &format!("#/$defs/sound_elements/properties/{element}"),
        );
    }
}

#[test]
fn the_directions_of_a_way_are_described_from_their_section() {
    for way in ["cc_way", "sysex_way"] {
        for field in ["transmit", "recognize"] {
            assert_described_naming_a_section(
                "device",
                &format!("#/$defs/{way}/properties/{field}"),
            );
        }
    }
}

#[test]
fn no_further_description_of_0_7_goes_without_a_section_of_the_text() {
    let sections = sections();
    for (kind, most) in WITHOUT_SECTION {
        let schema = schema(kind);
        let mut all = Vec::new();
        every_description(&schema, &mut all);
        let without: Vec<_> = all
            .into_iter()
            .filter(|d| !names_a_section(d, &sections))
            .collect();
        assert!(
            without.len() <= most,
            "{kind}: {} descriptions name no section of spec/0.7.md, {most} before: {without:#?}",
            without.len()
        );
    }
}

/// The five fields of the sound, the firmware and the command that the text of 0.7 defines, each
/// with its section and the words of its definition.
const DEFINED: [(&str, &str, &str, &[&str]); 5] = [
    ("device", "#/$defs/command/properties/notes", "5.3.10", &["reserve", "history"]),
    ("firmware", "#/properties/description", "5.3.14", &["firmware", "CommonMark"]),
    ("firmware", "#/properties/release/properties/date", "5.3.14", &["day", "publish", "author", "download"]),
    ("sound", "#/properties/description", "5.3.15", &["sound", "CommonMark"]),
    ("sound", "#/properties/tags", "5.3.15", &["keyword", "author", "genres"]),
];

#[test]
fn the_notes_of_a_command_the_descriptions_and_the_tags_are_described_with_their_meaning_and_section() {
    for (kind, pointer, section, words) in DEFINED {
        let d = descriptions_of_properties(kind)
            .get(pointer)
            .unwrap_or_else(|| panic!("{kind} {pointer}: no such property"))
            .clone()
            .unwrap_or_else(|| panic!("{kind} {pointer}: no description"));
        assert!(
            names_a_section(&d, &BTreeSet::from([section.to_string()])),
            "{kind} {pointer} names no section {section} in parentheses: {d}"
        );
        for word in words {
            assert!(d.contains(word), "{kind} {pointer} does not say {word:?}: {d}");
        }
    }
}

#[test]
fn the_name_of_a_sound_is_described_as_the_name_its_author_gives_it_naming_5_3_15() {
    let d = descriptions_of_properties("sound")
        .get("#/properties/name")
        .expect("sound #/properties/name: no such property")
        .clone()
        .expect("sound #/properties/name: no description");
    assert!(
        names_a_section(&d, &BTreeSet::from(["5.3.15".to_string()])),
        "sound #/properties/name names no section 5.3.15 in parentheses: {d}"
    );
    for word in ["name", "author", "sound"] {
        assert!(d.contains(word), "sound #/properties/name does not say {word:?}: {d}");
    }
    assert!(
        ["shown", "displayed"].iter().any(|w| d.contains(w)),
        "sound #/properties/name does not say the name is shown: {d}"
    );
}

#[test]
fn the_name_of_a_sound_admits_a_text_of_at_most_80_characters_and_stays_required() {
    let schema = schema("sound");
    let name = schema.pointer("/properties/name").expect("sound /properties/name");
    assert_eq!(undescribed_shape(name), json!({ "type": "string", "maxLength": 80 }));
    let required = schema["required"].as_array().expect("sound: required");
    assert!(required.contains(&json!("name")), "sound: name is not required: {required:?}");
}

#[test]
fn the_described_notes_description_date_and_tags_admit_the_values_they_admitted() {
    for (kind, pointer, shape) in [
        ("device", "/$defs/command/properties/notes", json!({ "type": "string" })),
        ("firmware", "/properties/description", json!({ "type": "string" })),
        ("firmware", "/properties/release/properties/date", json!({ "type": "string", "format": "date" })),
        ("sound", "/properties/description", json!({ "type": "string", "maxLength": 500 })),
        ("sound", "/properties/tags", json!({ "type": "array", "items": { "type": "string" } })),
    ] {
        let schema = schema(kind);
        let mut property = schema
            .pointer(pointer)
            .and_then(Value::as_object)
            .unwrap_or_else(|| panic!("{kind} {pointer}: no such property"))
            .clone();
        property.remove("description");
        assert_eq!(Value::Object(property), shape, "{kind} {pointer}");
    }
}

/// The pointers the text of 0.7 defines for proposal 0005, each with the section that writes its
/// definition and the words of that definition.
const OF_0005: [(&str, &str, &str, &[&str]); 61] = [
    (
        "device",
        "#/$defs/arg/properties/type",
        "9.2",
        &[
            "kind of value",
            "argument",
            "u7",
            "u14",
            "s32",
            "int",
            "float",
            "bool",
            "string",
            "enum",
        ],
    ),
    (
        "device",
        "#/$defs/arg/properties/values",
        "9.2",
        &["named values", "enum", "label", "integer"],
    ),
    (
        "device",
        "#/$defs/arg/properties/default",
        "9.2",
        &["argument", "message", "none", "type"],
    ),
    (
        "device",
        "#/$defs/command/properties/section",
        "5.3.10",
        &["part of the device", "command", "dataset"],
    ),
    (
        "device",
        "#/$defs/command/properties/pre/items/properties/bind",
        "5.3.10",
        &["intermediate value", "expr", "arguments", "arithmetic", "before"],
    ),
    (
        "device",
        "#/$defs/reply/properties/match_args",
        "5.3.10",
        &["osc message", "matched", "named", "typed", "surface"],
    ),
    (
        "device",
        "#/$defs/reply/properties/match_args/items/properties/name",
        "5.3.10",
        &["name", "value", "emitted message", "capture"],
    ),
    (
        "device",
        "#/$defs/reply/properties/match_args/items/properties/type",
        "5.3.10",
        &["received argument", "int", "float", "string", "bool"],
    ),
    (
        "device",
        "#/$defs/trigger/properties/section",
        "5.3.10",
        &["part of the device", "trigger", "listed"],
    ),
    (
        "device",
        "#/$defs/trigger/properties/sound",
        "5.3.10",
        &["name of the sound", "fires"],
    ),
    (
        "device",
        "#/$defs/trigger/properties/note",
        "5.3.10",
        &["note", "sound", "played", "natural note", "entry"],
    ),
    (
        "device",
        "#/$defs/trigger/properties/velocity_usage",
        "5.3.10",
        &["free text", "velocity", "sound"],
    ),
    (
        "device",
        "#/$defs/trigger/properties/comments",
        "5.3.10",
        &["free", "remark", "trigger", "people"],
    ),
    (
        "device",
        "#/properties/subscriptions/items/properties/on",
        "5.3.11",
        &["when", "one-shot message", "sent", "startup"],
    ),
    (
        "device",
        "#/properties/custom_commands/items/properties/wrap_sysex",
        "5.3.11",
        &["true", "bytes", "script", "wrapped", "f0", "f7"],
    ),
    (
        "device",
        "#/$defs/identity/properties/device_id/properties/min",
        "5.3.11",
        &["lowest", "unit number", "set to"],
    ),
    (
        "device",
        "#/$defs/identity/properties/device_id/properties/max",
        "5.3.11",
        &["highest", "unit number", "set to"],
    ),
    (
        "device",
        "#/$defs/identity/properties/reply_text",
        "5.3.11",
        &["text", "identity reply", "also", "condition"],
    ),
    (
        "device",
        "#/$defs/usb_id/properties/vendor_id",
        "5.3.11",
        &["usb vendor id", "device"],
    ),
    (
        "device",
        "#/$defs/usb_id/properties/product_id",
        "5.3.11",
        &["usb product id", "device"],
    ),
    (
        "device",
        "#/properties/params/properties/value_type",
        "5.3.11",
        &["encoding", "value", "parameters", "set", "u7", "u14", "s32"],
    ),
    (
        "device",
        "#/properties/programs/properties/banks",
        "5.3.12",
        &["banks of programs", "device"],
    ),
    (
        "device",
        "#/properties/programs/properties/program_change",
        "5.3.12",
        &["false", "no program change", "recall", "before", "after"],
    ),
    (
        "device",
        "#/properties/programs/properties/notes",
        "5.3.12",
        &["free text", "programs", "people"],
    ),
    ("device", "#/$defs/bank/properties/name", "5.3.12", &["name", "bank"]),
    (
        "device",
        "#/$defs/bank/properties/msb",
        "5.3.12",
        &["bank select msb", "control 0", "selects", "sent"],
    ),
    (
        "device",
        "#/$defs/bank/properties/lsb",
        "5.3.12",
        &["bank select lsb", "control 32", "selects", "sent"],
    ),
    (
        "device",
        "#/$defs/bank/properties/first_pc",
        "5.3.12",
        &["program change number", "first program", "plus", "place"],
    ),
    (
        "device",
        "#/$defs/bank/properties/size",
        "5.3.12",
        &["number of programs", "bank"],
    ),
    (
        "device",
        "#/$defs/bank/properties/first_number",
        "5.3.12",
        &["device shows", "first program", "is 1", "gives no"],
    ),
    (
        "device",
        "#/$defs/cc_entry/properties/section",
        "5.3.3",
        &["part of the device", "control", "dataset"],
    ),
    (
        "device",
        "#/$defs/param_entry/properties/section",
        "5.3.3",
        &["part of the device", "parameter", "dataset"],
    ),
    ("device", "#/$defs/source/properties/url", "5.3", &["address", "source"]),
    (
        "device",
        "#/$defs/source/properties/author",
        "5.3",
        &["who made", "source"],
    ),
    (
        "device",
        "#/$defs/source/properties/attribution",
        "5.3",
        &["credit text", "source", "kept", "reused"],
    ),
    (
        "device",
        "#/$defs/source/properties/commit",
        "5.3",
        &["commit", "repository", "url", "data", "taken"],
    ),
    (
        "device",
        "#/$defs/source/properties/notes",
        "5.3",
        &["free text", "source", "people"],
    ),
    (
        "fingerprint",
        "#/properties/maker_replies/items/properties/request",
        "5.3.13",
        &["read-only request", "maker", "sent", "device", "hex", "f0", "f7"],
    ),
    (
        "fingerprint",
        "#/properties/names/items/properties/name",
        "5.3.13",
        &["name", "person", "control", "60"],
    ),
    (
        "fingerprint",
        "#/properties/sends",
        "5.3.13",
        &["device sent", "by itself", "unasked", "observed"],
    ),
    ("firmware", "#/properties/name", "5.3.14", &["name", "firmware"]),
    (
        "firmware",
        "#/properties/homepage",
        "5.3.14",
        &["address", "web page", "firmware"],
    ),
    (
        "sound",
        "#/properties/genres",
        "5.3.15",
        &["musical genres", "preset", "author", "new version"],
    ),
    ("sound", "#/properties/key", "5.3.15", &["musical key", "sound"]),
    (
        "sound",
        "#/properties/version",
        "5.3.15",
        &["number", "version", "from 1", "author", "new version"],
    ),
    ("sound", "#/properties/published", "5.3.15", &["date", "time", "shared"]),
    (
        "sound",
        "#/properties/updated",
        "5.3.15",
        &["date", "time", "last version"],
    ),
    (
        "sound",
        "#/properties/origin/properties/source",
        "5.3.15",
        &["site", "first published", "short name"],
    ),
    (
        "sound",
        "#/properties/origin/properties/url",
        "5.3.15",
        &["page of the sound", "first published"],
    ),
    (
        "sound",
        "#/properties/origin/properties/author",
        "5.3.15",
        &["name of the author", "first published"],
    ),
    (
        "sound",
        "#/properties/origin/properties/author_url",
        "5.3.15",
        &["page of the author", "first published", "code", "claim"],
    ),
    (
        "sound",
        "#/properties/links",
        "5.3.15",
        &["named links", "sound", "name", "address"],
    ),
    (
        "sound",
        "#/properties/links/items/properties/name",
        "5.3.15",
        &["name of the link", "shown"],
    ),
    (
        "sound",
        "#/properties/links/items/properties/url",
        "5.3.15",
        &["address", "link"],
    ),
    (
        "sound",
        "#/properties/preview",
        "5.3.15",
        &["hear", "see", "audio", "image"],
    ),
    (
        "sound",
        "#/properties/preview/properties/audio",
        "5.3.15",
        &["audio file", "hear", "sound"],
    ),
    (
        "sound",
        "#/properties/preview/properties/image",
        "5.3.15",
        &["image", "sound"],
    ),
    (
        "sound",
        "#/properties/preview/properties/audio/oneOf/0/properties/url",
        "5.3.15",
        &["address", "file", "fetched"],
    ),
    (
        "sound",
        "#/properties/preview/properties/audio/oneOf/0/properties/sha256",
        "5.3.15",
        &["sha-256", "bytes", "file", "64", "lowercase", "hexadecimal"],
    ),
    (
        "sound",
        "#/properties/preview/properties/image/oneOf/0/properties/url",
        "5.3.15",
        &["address", "file", "fetched"],
    ),
    (
        "sound",
        "#/properties/preview/properties/image/oneOf/0/properties/sha256",
        "5.3.15",
        &["sha-256", "bytes", "file", "64", "lowercase", "hexadecimal"],
    ),
];

/// What a description lacks to give a meaning and name its sections, one line per lack. The words
/// are matched whatever their case.
fn lacks(kind: &str, pointer: &str, sections: &[&str], words: &[&str]) -> Vec<String> {
    let all = descriptions_of_properties(kind);
    let found = all
        .get(pointer)
        .unwrap_or_else(|| panic!("{kind} {pointer}: no such property"));
    let Some(d) = found else {
        return vec![format!("{kind} {pointer}: no description")];
    };
    let lower = d.to_lowercase();
    let unnamed = sections
        .iter()
        .filter(|s| !names_a_section(d, &BTreeSet::from([s.to_string()])))
        .map(|s| format!("{kind} {pointer} names no section {s} in parentheses: {d}"));
    let unsaid = words
        .iter()
        .filter(|w| !lower.contains(&w.to_lowercase()))
        .map(|w| format!("{kind} {pointer} does not say {w:?}: {d}"));
    unnamed.chain(unsaid).collect()
}

#[test]
fn each_property_proposal_0005_defines_is_described_with_its_meaning_and_section() {
    let lacking: Vec<String> = OF_0005
        .iter()
        .flat_map(|(kind, pointer, section, words)| lacks(kind, pointer, &[section], words))
        .collect();
    assert!(lacking.is_empty(), "{}", lacking.join("\n"));
}

/// Five properties of the device already described, whose description also gives the definition:
/// the pointer, the sections it names, the words the definition adds and those it already says.
struct Completed {
    pointer: &'static str,
    named_before: &'static [&'static str],
    named_anew: &'static [&'static str],
    added: &'static [&'static str],
    kept: &'static [&'static str],
}

const COMPLETED: [Completed; 5] = [
    Completed {
        pointer: "#/$defs/command/properties/args",
        named_before: &["8.1", "8.2", "9.2"],
        named_anew: &[],
        added: &["ordered list", "named", "typed"],
        kept: &["frame", "expression", "OSC message", "by name"],
    },
    Completed {
        pointer: "#/$defs/command/properties/forward",
        named_before: &["5.3.8"],
        named_anew: &["9.2"],
        added: &["OSC message", "path", "args", "writes"],
        kept: &["sent", "transport is osc"],
    },
    Completed {
        pointer: "#/$defs/identity/properties/family",
        named_before: &["8.1"],
        named_anew: &[],
        added: &["model", "identity reply", "carr"],
        kept: &["{\"identity\": \"family\"}", "all", "writes", "frame"],
    },
    Completed {
        pointer: "#/$defs/identity/properties/member",
        named_before: &["8.1"],
        named_anew: &[],
        added: &["model", "within its family"],
        kept: &["{\"identity\": \"member\"}", "all", "writes", "frame"],
    },
    Completed {
        pointer: "#/$defs/identity/properties/firmware/properties/at",
        named_before: &["6.3"],
        named_anew: &[],
        added: &["byte offsets", "F0", "identity reply", "firmware version"],
        kept: &["decode", "reads"],
    },
];

#[test]
fn the_args_and_forward_of_a_command_and_the_identity_family_member_and_offsets_give_their_definition() {
    let lacking: Vec<String> = COMPLETED
        .iter()
        .flat_map(|c| lacks("device", c.pointer, c.named_anew, c.added))
        .collect();
    assert!(lacking.is_empty(), "{}", lacking.join("\n"));
}

#[test]
fn the_args_forward_family_member_and_offsets_keep_what_their_description_said() {
    let lacking: Vec<String> = COMPLETED
        .iter()
        .flat_map(|c| lacks("device", c.pointer, c.named_before, c.kept))
        .collect();
    assert!(lacking.is_empty(), "{}", lacking.join("\n"));
}

#[test]
fn the_category_of_a_sound_and_the_sysex_product_id_keep_the_description_decided_later() {
    for (kind, pointer, description) in [
        ("sound", "#/properties/category", "The musical categories of the sound, as the category of ProgramList (M2-107-UM, section 2.2). Their order has no meaning; an empty list says no category."),
        ("device", "#/$defs/device/properties/sysex_product_id", "The bytes that name the product in the SysEx header of the device, after the maker's id (identity.manufacturerId), not necessarily right after it. Not the unit number of MIDI (identity.device_id), and neither deduced from sysex.header nor composing it (5.3.5)."),
    ] {
        let all = descriptions_of_properties(kind);
        assert_eq!(all[pointer].as_deref(), Some(description), "{kind} {pointer}");
    }
}

/// The value without its descriptions.
fn undescribed_shape(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(key, v)| !(*key == "description" && v.is_string()))
                .map(|(key, v)| (key.clone(), undescribed_shape(v)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(undescribed_shape).collect()),
        other => other.clone(),
    }
}

#[test]
fn the_properties_proposal_0005_defines_admit_the_values_they_admitted() {
    for (kind, pointer, shape) in [
        (
            "device",
            "#/$defs/arg/properties/type",
            r#"{"enum":["u7","u14","s32","int","float","bool","string","enum"]}"#,
        ),
        (
            "device",
            "#/$defs/arg/properties/values",
            r#"{"type":"object","additionalProperties":{"type":"integer"}}"#,
        ),
        ("device", "#/$defs/arg/properties/default", r#"{}"#),
        ("device", "#/$defs/command/properties/section", r#"{"type":"string"}"#),
        (
            "device",
            "#/$defs/command/properties/pre/items/properties/bind",
            r#"{"type":"string"}"#,
        ),
        (
            "device",
            "#/$defs/reply/properties/match_args",
            r#"{"type":"array","items":{"type":"object","properties":{"name":{"type":"string"},"type":{"type":"string"}},"patternProperties":{"^_":{}},"additionalProperties":false,"required":["name","type"]}}"#,
        ),
        (
            "device",
            "#/$defs/reply/properties/match_args/items/properties/name",
            r#"{"type":"string"}"#,
        ),
        (
            "device",
            "#/$defs/reply/properties/match_args/items/properties/type",
            r#"{"type":"string"}"#,
        ),
        ("device", "#/$defs/trigger/properties/section", r#"{"type":"string"}"#),
        ("device", "#/$defs/trigger/properties/sound", r#"{"type":"string"}"#),
        (
            "device",
            "#/$defs/trigger/properties/note",
            r#"{"type":"integer","minimum":0,"maximum":127}"#,
        ),
        (
            "device",
            "#/$defs/trigger/properties/velocity_usage",
            r#"{"type":"string"}"#,
        ),
        ("device", "#/$defs/trigger/properties/comments", r#"{"type":"string"}"#),
        (
            "device",
            "#/properties/subscriptions/items/properties/on",
            r#"{"enum":["startup"]}"#,
        ),
        (
            "device",
            "#/properties/custom_commands/items/properties/wrap_sysex",
            r#"{"type":"boolean"}"#,
        ),
        (
            "device",
            "#/$defs/identity/properties/device_id/properties/min",
            r#"{"type":"integer"}"#,
        ),
        (
            "device",
            "#/$defs/identity/properties/device_id/properties/max",
            r#"{"type":"integer"}"#,
        ),
        (
            "device",
            "#/$defs/identity/properties/reply_text",
            r#"{"type":["string","null"]}"#,
        ),
        (
            "device",
            "#/$defs/usb_id/properties/vendor_id",
            r#"{"type":"integer","minimum":0,"maximum":65535}"#,
        ),
        (
            "device",
            "#/$defs/usb_id/properties/product_id",
            r#"{"type":"integer","minimum":0,"maximum":65535}"#,
        ),
        (
            "device",
            "#/properties/params/properties/value_type",
            r#"{"enum":["u7","u14","s32"]}"#,
        ),
        (
            "device",
            "#/properties/programs/properties/banks",
            r##"{"type":["array","null"],"items":{"$ref":"#/$defs/bank"}}"##,
        ),
        (
            "device",
            "#/properties/programs/properties/program_change",
            r#"{"type":["boolean","null"]}"#,
        ),
        (
            "device",
            "#/properties/programs/properties/notes",
            r#"{"type":["string","null"]}"#,
        ),
        ("device", "#/$defs/bank/properties/name", r#"{"type":"string"}"#),
        (
            "device",
            "#/$defs/bank/properties/msb",
            r#"{"type":"integer","minimum":0,"maximum":127}"#,
        ),
        (
            "device",
            "#/$defs/bank/properties/lsb",
            r#"{"type":"integer","minimum":0,"maximum":127}"#,
        ),
        (
            "device",
            "#/$defs/bank/properties/first_pc",
            r#"{"type":"integer","minimum":0,"maximum":127}"#,
        ),
        (
            "device",
            "#/$defs/bank/properties/size",
            r#"{"type":"integer","minimum":1}"#,
        ),
        (
            "device",
            "#/$defs/bank/properties/first_number",
            r#"{"type":"integer"}"#,
        ),
        ("device", "#/$defs/cc_entry/properties/section", r#"{"type":"string"}"#),
        (
            "device",
            "#/$defs/param_entry/properties/section",
            r#"{"type":"string"}"#,
        ),
        ("device", "#/$defs/source/properties/url", r#"{"type":"string"}"#),
        ("device", "#/$defs/source/properties/author", r#"{"type":"string"}"#),
        (
            "device",
            "#/$defs/source/properties/attribution",
            r#"{"type":"string"}"#,
        ),
        ("device", "#/$defs/source/properties/commit", r#"{"type":"string"}"#),
        ("device", "#/$defs/source/properties/notes", r#"{"type":"string"}"#),
        (
            "fingerprint",
            "#/properties/maker_replies/items/properties/request",
            r#"{"type":"string"}"#,
        ),
        (
            "fingerprint",
            "#/properties/names/items/properties/name",
            r#"{"type":"string","maxLength":60}"#,
        ),
        (
            "fingerprint",
            "#/properties/sends",
            r#"{"$ref":"device.schema.json#/$defs/sends"}"#,
        ),
        ("firmware", "#/properties/name", r#"{"type":"string"}"#),
        (
            "firmware",
            "#/properties/homepage",
            r#"{"type":"string","format":"uri"}"#,
        ),
        (
            "sound",
            "#/properties/genres",
            r#"{"type":"array","items":{"type":"string"}}"#,
        ),
        (
            "sound",
            "#/properties/key",
            r#"{"type":"string","examples":["A minor"]}"#,
        ),
        ("sound", "#/properties/version", r#"{"type":"integer","minimum":1}"#),
        (
            "sound",
            "#/properties/published",
            r#"{"type":"string","format":"date-time"}"#,
        ),
        (
            "sound",
            "#/properties/updated",
            r#"{"type":"string","format":"date-time"}"#,
        ),
        ("sound", "#/properties/origin/properties/source", r#"{"type":"string"}"#),
        (
            "sound",
            "#/properties/origin/properties/url",
            r#"{"type":"string","format":"uri"}"#,
        ),
        ("sound", "#/properties/origin/properties/author", r#"{"type":"string"}"#),
        (
            "sound",
            "#/properties/origin/properties/author_url",
            r#"{"type":"string","format":"uri"}"#,
        ),
        (
            "sound",
            "#/properties/links",
            r#"{"type":"array","items":{"type":"object","properties":{"name":{"type":"string"},"url":{"type":"string","format":"uri"}},"patternProperties":{"^_":{}},"additionalProperties":false,"required":["url"]}}"#,
        ),
        (
            "sound",
            "#/properties/links/items/properties/name",
            r#"{"type":"string"}"#,
        ),
        (
            "sound",
            "#/properties/links/items/properties/url",
            r#"{"type":"string","format":"uri"}"#,
        ),
        (
            "sound",
            "#/properties/preview",
            r#"{"type":"object","properties":{"audio":{"oneOf":[{"type":"object","properties":{"path":{"type":"string"},"url":{"type":"string","format":"uri"},"sha256":{"type":"string","pattern":"^[0-9a-f]{64}$"}},"patternProperties":{"^_":{}},"additionalProperties":false},{"type":"string","format":"uri"}]},"image":{"oneOf":[{"type":"object","properties":{"path":{"type":"string"},"url":{"type":"string","format":"uri"},"sha256":{"type":"string","pattern":"^[0-9a-f]{64}$"}},"patternProperties":{"^_":{}},"additionalProperties":false},{"type":"string","format":"uri"}]}},"patternProperties":{"^_":{}},"additionalProperties":false}"#,
        ),
        (
            "sound",
            "#/properties/preview/properties/audio",
            r#"{"oneOf":[{"type":"object","properties":{"path":{"type":"string"},"url":{"type":"string","format":"uri"},"sha256":{"type":"string","pattern":"^[0-9a-f]{64}$"}},"patternProperties":{"^_":{}},"additionalProperties":false},{"type":"string","format":"uri"}]}"#,
        ),
        (
            "sound",
            "#/properties/preview/properties/image",
            r#"{"oneOf":[{"type":"object","properties":{"path":{"type":"string"},"url":{"type":"string","format":"uri"},"sha256":{"type":"string","pattern":"^[0-9a-f]{64}$"}},"patternProperties":{"^_":{}},"additionalProperties":false},{"type":"string","format":"uri"}]}"#,
        ),
        (
            "sound",
            "#/properties/preview/properties/audio/oneOf/0/properties/url",
            r#"{"type":"string","format":"uri"}"#,
        ),
        (
            "sound",
            "#/properties/preview/properties/audio/oneOf/0/properties/sha256",
            r#"{"type":"string","pattern":"^[0-9a-f]{64}$"}"#,
        ),
        (
            "sound",
            "#/properties/preview/properties/image/oneOf/0/properties/url",
            r#"{"type":"string","format":"uri"}"#,
        ),
        (
            "sound",
            "#/properties/preview/properties/image/oneOf/0/properties/sha256",
            r#"{"type":"string","pattern":"^[0-9a-f]{64}$"}"#,
        ),
        (
            "device",
            "#/$defs/command/properties/args",
            r##"{"type":"array","items":{"$ref":"#/$defs/arg"}}"##,
        ),
        (
            "device",
            "#/$defs/command/properties/forward",
            r##"{"$ref":"#/$defs/forward"}"##,
        ),
        (
            "device",
            "#/$defs/identity/properties/family",
            r#"{"type":["array","null"],"items":{"type":"integer","minimum":0,"maximum":255}}"#,
        ),
        (
            "device",
            "#/$defs/identity/properties/member",
            r#"{"type":["array","null"],"items":{"type":"integer","minimum":0,"maximum":255}}"#,
        ),
        (
            "device",
            "#/$defs/identity/properties/firmware/properties/at",
            r#"{"type":"array","items":{"type":"integer"}}"#,
        ),
    ] {
        let schema = schema(kind);
        let property = schema
            .pointer(&pointer[1..])
            .unwrap_or_else(|| panic!("{kind} {pointer}: no such property"));
        let expected: Value = serde_json::from_str(shape).unwrap();
        assert_eq!(undescribed_shape(property), expected, "{kind} {pointer}");
    }
}

#[test]
fn only_the_boolean_schemas_stay_undescribed() {
    let mut undescribed = Vec::new();
    for (kind, _) in WITHOUT_SECTION {
        for (pointer, description) in descriptions_of_properties(kind) {
            if description.is_none() {
                undescribed.push(format!("{kind} {pointer}"));
            }
        }
    }
    undescribed.sort();
    assert_eq!(
        undescribed,
        [
            "device #/$defs/cc_way/allOf/0/then/properties/ctrlIndex",
            "device #/$defs/cc_way/allOf/3/then/properties/value_bits",
            "device #/$defs/identity/properties/sends",
            "device #/$defs/resource/$defs/file_write_step/else/properties/chunk_bytes",
            "device #/$defs/resource/$defs/file_write_step/else/properties/coding",
            "device #/$defs/source/properties/imported_at",
            "sound #/then/properties/category_source",
        ]
    );
}
