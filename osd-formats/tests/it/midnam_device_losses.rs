//! The MIDNAM export credits `midi_of_sources` in its Author and names in its losses every block
//! of the device, every field of `device` and of a source that its document does not carry
//! (docs/CADRE.md R8, docs/CADRE.md R10, docs/midnam.md).

use crate::common::fields::{block_of, highest_device_schema, lost_once, not_lost, page, properties, row_of, source_value, under, BLOCKS};
use crate::common::midnam::{exported, parsed};
use crate::common::{device_from, resolved};
use serde_json::{json, Value};

/// A device of 0.7 of one source; each block given is laid over it.
fn device_with(blocks: Value) -> osd::Resolved {
    let mut doc = json!({
        "$schema": "https://w3id.org/osd/0.7/device.schema.json",
        "role_vocabulary": "1",
        "sources": [{"type": "community-re", "url": "https://example.org/d", "author": "Dee", "license": "CC-BY-4.0"}],
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
    });
    for (k, v) in blocks.as_object().expect("an object of blocks") {
        doc[k.as_str()] = v.clone();
    }
    resolved(device_from(&doc.to_string()))
}

fn own_sources() -> Value {
    json!([
        {"type": "vendor-doc", "url": "https://example.org/d", "author": "Dee", "license": "CC0-1.0"},
        {"type": "community-re", "attribution": "Thanks to Eve", "license": "MIT"},
    ])
}

fn shared_sources() -> Value {
    json!([
        {"type": "community-re", "provider": "pencilresearch", "url": "https://example.org/m", "author": "Zed", "attribution": "Zed's <table> & more", "license": "CC-BY-SA-4.0"},
        {"type": "vendor-doc", "author": "Abe", "license": "Apache-2.0"},
    ])
}

const OWN_CREDIT: &str = "Dee, https://example.org/d, CC0-1.0 (vendor-doc); Thanks to Eve, MIT (community-re)";
const SHARED_CREDIT: &str = "Zed, Zed's <table> & more, https://example.org/m, CC-BY-SA-4.0 (community-re) from pencilresearch; Abe, Apache-2.0 (vendor-doc)";

fn author(document: &str) -> String {
    parsed(document).kid("Author").expect("an Author").text.clone()
}

// ---- the credit of midi_of_sources ----------------------------------------------------------

#[test]
fn the_author_credits_the_midi_of_sources_after_the_sources_in_the_order_written() {
    let (document, lost) = exported(&device_with(json!({"sources": own_sources(), "midi_of_sources": shared_sources()})));
    assert_eq!(author(&document), format!("{OWN_CREDIT}; {SHARED_CREDIT}"));
    not_lost(&lost, "/midi_of_sources");

    let mut reversed = shared_sources();
    reversed.as_array_mut().unwrap().reverse();
    let document = exported(&device_with(json!({"midi_of_sources": reversed}))).0;
    let (first, second) = SHARED_CREDIT.split_once("; ").unwrap();
    assert_eq!(author(&document), format!("Dee, https://example.org/d, CC-BY-4.0 (community-re); {second}; {first}"));
}

#[test]
fn the_author_is_the_credit_the_oscquery_description_gives_after_source() {
    let device = device_with(json!({"sources": own_sources(), "midi_of_sources": shared_sources()}));
    let namespace = osd_formats::export(&device, osd_formats::Format::OscQuery).expect("the device exports").value;
    let namespace: Value = serde_json::from_str(&namespace).expect("a namespace is JSON");
    let description = namespace["CONTENTS"]["trundler"]["DESCRIPTION"].as_str().expect("a DESCRIPTION");
    let credit = description.split_once("Source: ").expect("a credit").1;
    assert_eq!(author(&exported(&device).0), credit);
}

#[test]
fn a_device_without_midi_of_sources_keeps_its_author_and_loses_nothing_there() {
    for blocks in [json!({"sources": own_sources()}), json!({"sources": own_sources(), "midi_of_sources": []})] {
        let (document, lost) = exported(&device_with(blocks.clone()));
        assert_eq!(author(&document), OWN_CREDIT);
        if blocks.get("midi_of_sources").is_none() {
            not_lost(&lost, "/midi_of_sources");
        }
    }
}

// ---- the fields of a midi_of_source ---------------------------------------------------------

/// The fields of a source the Author carries.
const CREDITED: [&str; 6] = ["type", "provider", "url", "author", "attribution", "license"];

#[test]
fn each_field_of_a_midi_of_source_that_the_author_does_not_carry_is_lost_once_at_its_index() {
    let schema = highest_device_schema();
    // The schema forbids `imported_at`.
    let all: Vec<String> = properties(&schema, "/$defs/source/properties").into_iter().filter(|p| p != "imported_at").collect();
    let mut full: serde_json::Map<String, Value> = all.iter().map(|p| (p.clone(), source_value("midi_of_sources", p))).collect();
    full.insert("_page".into(), json!("12"));
    let credit_alone = json!({"type": "vendor-doc", "url": "https://example.org/e", "license": "MIT"});
    // The full entry at each index, the other giving its credit alone.
    for at in [0, 1] {
        let mut list = vec![credit_alone.clone()];
        list.insert(at, Value::Object(full.clone()));
        let lost = exported(&device_with(json!({"midi_of_sources": list}))).1;
        for p in all.iter().map(String::as_str).chain(["_page"]) {
            let place = format!("/midi_of_sources/{at}/{p}");
            if CREDITED.contains(&p) {
                not_lost(&lost, &place);
            } else {
                lost_once(&lost, &place);
            }
            not_lost(&lost, &format!("/midi_of_sources/{}/{p}", 1 - at));
        }
        assert!(!lost.iter().any(|l| l.place == "/midi_of_sources"), "/midi_of_sources is not lost whole: {lost:?}");
    }
}

// ---- the blocks of the device ---------------------------------------------------------------

#[test]
fn the_contexts_sound_transfers_and_resources_of_a_device_are_each_lost_once() {
    let mut blocks = json!({});
    for block in BLOCKS {
        blocks[block] = block_of(block);
    }
    let lost = exported(&device_with(blocks)).1;
    for block in BLOCKS {
        lost_once(&lost, &format!("/{block}"));
    }
}

#[test]
fn a_device_loses_only_the_contexts_sound_transfers_and_resources_it_gives() {
    for given in [None, Some("contexts"), Some("sound_transfers"), Some("resources")] {
        let mut blocks = json!({});
        if let Some(name) = given {
            blocks[name] = block_of(name);
        }
        let lost = exported(&device_with(blocks)).1;
        for block in BLOCKS {
            let place = format!("/{block}");
            if given == Some(block) {
                lost_once(&lost, &place);
            } else {
                not_lost(&lost, &place);
            }
        }
    }
}

// ---- the virtual instrument -----------------------------------------------------------------

fn identity(fields: Value) -> Value {
    let mut device = json!({"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler", "kind": "software"});
    device.as_object_mut().unwrap().extend(fields.as_object().expect("an object").clone());
    device
}

#[test]
fn the_stands_for_and_fidelity_of_a_software_device_are_lost_only_when_given() {
    let cases: [(Value, &[&str]); 3] = [
        (json!({"stands_for": "acme/box", "fidelity": "modelled"}), &["stands_for", "fidelity"]),
        (json!({"stands_for": "acme/box"}), &["stands_for"]),
        (json!({}), &[]),
    ];
    for (fields, given) in cases {
        let lost = exported(&device_with(json!({"device": identity(fields)}))).1;
        for field in ["stands_for", "fidelity"] {
            let place = format!("/device/{field}");
            if given.contains(&field) {
                lost_once(&lost, &place);
            } else {
                not_lost(&lost, &place);
            }
        }
    }
}

// ---- every property of the device schema ----------------------------------------------------

/// A device that fills every property of the root and of `device`.
fn full() -> Value {
    json!({
        "$schema": "https://w3id.org/osd/0.7/device.schema.json",
        "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler", "revision": "firmware 2.1", "sysex_product_id": [16], "rate_limit_hz": 10, "kind": "software", "stands_for": "acme/box", "fidelity": "modelled", "transport": {"kind": "midi"}},
        "capabilities": ["lua"],
        "role_vocabulary": "1",
        "midi_of": "acme/base",
        "contexts": block_of("contexts"),
        "loads_sounds_of": ["acme/other"],
        "sound_transfers": block_of("sound_transfers"),
        "resources": block_of("resources"),
        "identity": {"manufacturerId": [0, 32, 41]},
        "programs": {"banks": [{"name": "A", "size": 64}]},
        "sysex": {"header": [240]},
        "cc_params": {"entries": [{"osc": "/cutoff", "ways": [{"ctrlType": "cc", "ctrlIndex": [74]}]}]},
        "params": {"get_frame": [240, 247], "set_frame": [240, 247], "value_type": "u7", "entries": [{"osc": "/p", "ways": [{"ctrlType": "sysex", "id": 5}]}]},
        "commands": [{"osc": "/dump", "frame": [240, 247]}],
        "triggers": {"entries": [{"osc": "/kick", "sound": "Kick", "note_range": [36, 36]}]},
        "midi_out": {"default_channel": 1},
        "midi_in": ["cc"],
        "replies": [{"match_osc": "/y", "emit_osc": "/x"}],
        "subscriptions": [{"forward": {"path": "/x"}}],
        "custom_commands": [{"osc": "/c", "script": "x"}],
        "sources": [{"type": "vendor-doc", "url": "https://example.org/d", "license": "CC0-1.0"}],
        "midi_of_sources": [{"type": "vendor-doc", "url": "https://example.org/m", "license": "MIT"}],
        "_coverage": {"controls": 1},
    })
}

#[test]
fn no_block_of_the_device_nor_field_of_its_identity_is_lost_in_silence() {
    let schema = highest_device_schema();
    let given = full();
    // Each object of the schema the case fills, with the properties that need no loss: judged by
    // their fields, credited in the Author or written by the document.
    let objects: [(&str, &str, &[&str]); 2] = [
        ("", "/properties", &["$schema", "device", "cc_params", "programs", "triggers", "sources", "midi_of_sources"]),
        ("/device", "/$defs/device/properties", &["name", "vendor"]),
    ];
    let lost = exported(&resolved(device_from(&given.to_string()))).1;
    let mut silent = Vec::new();
    for (at, in_schema, written) in objects {
        for p in properties(&schema, in_schema) {
            let place = format!("{at}/{p}");
            assert!(given.pointer(&place).is_some(), "the case does not fill `{place}`, a property of the schema");
            if !written.contains(&p.as_str()) && !lost.iter().any(|l| under(&l.place, &place) && !l.reason.is_empty()) {
                silent.push(place);
            }
        }
    }
    assert!(silent.is_empty(), "not in the losses: {silent:?}\n{lost:?}");
}

// ---- the document ----------------------------------------------------------------------------

#[test]
fn the_blocks_and_fields_the_losses_name_change_nothing_of_the_document() {
    let document = |with: bool| {
        let mut blocks = json!({"device": identity(json!({}))});
        if with {
            blocks["device"] = identity(json!({"stands_for": "acme/box", "fidelity": "modelled"}));
            for block in BLOCKS {
                blocks[block] = block_of(block);
            }
        }
        exported(&device_with(blocks)).0
    };
    assert_eq!(document(true), document(false));
}

#[test]
fn the_midi_of_sources_change_nothing_of_the_document_but_its_author() {
    let without_author = |blocks: Value| {
        let document = exported(&device_with(blocks)).0;
        let (author, others): (Vec<&str>, Vec<&str>) = document.lines().partition(|l| l.trim_start().starts_with("<Author>"));
        assert_eq!(author.len(), 1, "one line of Author: {document}");
        others.join("\n")
    };
    assert_eq!(without_author(json!({"midi_of_sources": shared_sources()})), without_author(json!({})));
}

// ---- the page -------------------------------------------------------------------------------

/// Whether a text names both `sources` and `midi_of_sources`.
fn names_both_lists(text: &str) -> bool {
    text.contains("midi_of_sources") && text.replace("midi_of_sources", "").contains("sources")
}

#[test]
fn the_page_says_the_author_credits_the_sources_and_midi_of_sources_and_names_what_is_lost() {
    let text = page("midnam");
    let section = text.split_once("\n## What the export writes\n").expect("the section").1;
    let section = section.split("\n## ").next().unwrap();
    let sentences: Vec<&str> = section.split(['\n']).flat_map(|line| line.split(". ")).collect();
    assert!(
        sentences.iter().any(|s| s.contains("`Author`") && s.contains("credit") && s.contains("licence") && names_both_lists(s)),
        "no sentence says the Author holds the credit and the licence of `sources` and `midi_of_sources`"
    );
    for field in ["contexts", "sound_transfers", "resources", "device.stands_for", "device.fidelity"] {
        assert!(section.contains(&format!("`{field}`")), "« What the export writes » does not name `{field}`");
    }
    assert!(
        sentences.iter().any(|s| s.contains("field") && s.contains("source") && s.contains("Author") && s.contains("loss")),
        "no sentence says the fields of a source the Author does not carry are named in the losses"
    );
    let row = row_of("midnam", "Element", "Author").join(" | ");
    assert!(row.contains("credit") && row.contains("licence") && names_both_lists(&row), "the row of `Author`: {row}");
}
