//! The category of a sound is a list in 0.7 (`spec/0.7.md`), as the `category` of ProgramList
//! (M2-107-UM, section 2.2); before 0.7 it is one text.

// @lit spec/0.7.md schemas/0.7/** conformance/VERSION conformance/0.6/read/** conformance/0.7/read/** conformance/0.7/convert/** examples/0.4/** examples/0.5/** examples/0.6/**

use crate::common;
use crate::common::credit::{address, converted, descriptor, read, refused, written_back};
use crate::common::Schemas;

use osd::{Category, Descriptor, FaultKind, Kind, Sound, Version};
use serde_json::{json, Value};

const OLDER: [&str; 3] = ["0.4", "0.5", "0.6"];

/// A sound of 0.7 with the keys of `extra`.
fn sound(extra: Value) -> Value {
    descriptor("0.7", Kind::Sound, extra)
}

/// A sound of a version before 0.7 with the keys of `extra`; a 0.4 file names no `$schema`.
fn older(version: &str, extra: Value) -> Value {
    let mut doc = descriptor(if version == "0.4" { "0.5" } else { version }, Kind::Sound, extra);
    if version == "0.4" {
        doc.as_object_mut().unwrap().remove("$schema");
    }
    doc
}

fn read_sound(doc: &Value) -> Box<Sound> {
    let Descriptor::Sound(s) = read(doc, Kind::Sound) else { panic!("a sound") };
    s
}

fn list(names: &[&str]) -> Category {
    Category::List(names.iter().map(|n| n.to_string()).collect())
}

fn write(s: Box<Sound>) -> Value {
    serde_json::from_str(&osd::write(&Descriptor::Sound(s))).unwrap()
}

#[track_caller]
fn refused_at(doc: &Value, at: &str) {
    assert_eq!(refused(doc, Kind::Sound), (FaultKind::BadValue, at.to_string()), "{doc}");
}

// ---- reading a list in 0.7 ----

#[test]
fn a_0_7_sound_reads_its_categories_as_a_list_in_the_order_written_and_writes_them_back() {
    for names in [&["Pad"][..], &["Ensemble", "Strings"], &["Strings", "Ensemble"], &["x-own word", "Pad", "Bass"]] {
        let doc = sound(json!({"category": names}));
        assert_eq!(read_sound(&doc).category, Some(list(names)), "{doc}");
        assert_eq!(written_back(&doc, Kind::Sound), doc);
    }
    assert_eq!(read_sound(&sound(json!({}))).category, None);
    assert_eq!(written_back(&sound(json!({})), Kind::Sound), sound(json!({})));
}

#[test]
fn a_category_list_takes_any_text_the_empty_one_a_repeated_one_and_no_element_at_all() {
    for names in [&[][..], &[""], &["Pad", "Pad"], &["", ""], &["pad", "Pad", " Pad "]] {
        let doc = sound(json!({"category": names}));
        assert_eq!(read_sound(&doc).category, Some(list(names)), "{doc}");
        assert_eq!(written_back(&doc, Kind::Sound), doc);
    }
}

#[test]
fn one_category_source_stands_for_the_whole_list() {
    let doc = sound(json!({"category": ["Ensemble", "Strings"], "category_source": "guess", "sources": [{"type": "inferred", "id": "guess"}]}));
    let s = read_sound(&doc);
    assert_eq!((s.category.clone(), s.category_source.as_deref()), (Some(list(&["Ensemble", "Strings"])), Some("guess")));
    assert_eq!(write(s), doc);
}

// ---- refusals of 0.7 ----

#[test]
fn a_0_7_category_that_is_not_a_list_is_refused_at_its_place() {
    for value in [json!("Pad"), json!(""), json!(1), json!(true), json!(null), json!({"name": "Pad"})] {
        refused_at(&sound(json!({"category": value})), "/category");
    }
}

#[test]
fn a_0_7_category_element_that_is_not_a_text_is_refused_at_its_index() {
    for value in [json!(1), json!(true), json!(null), json!(["Pad"]), json!({"name": "Pad"})] {
        refused_at(&sound(json!({"category": [value.clone()]})), "/category/0");
        refused_at(&sound(json!({"category": ["Pad", "Bass", value]})), "/category/2");
    }
}

#[test]
fn a_category_source_beside_an_empty_category_list_is_refused_since_it_says_no_category() {
    let doc = sound(json!({"category": [], "category_source": "guess", "sources": [{"type": "inferred", "id": "guess"}]}));
    refused_at(&doc, "/category_source");
}

#[test]
fn a_category_source_beside_a_list_of_one_empty_text_is_accepted() {
    let doc = sound(json!({"category": [""], "category_source": "guess", "sources": [{"type": "inferred", "id": "guess"}]}));
    assert_eq!(written_back(&doc, Kind::Sound), doc);
}

// ---- before 0.7 ----

#[test]
fn before_0_7_a_category_is_read_as_one_text_and_written_back() {
    for version in OLDER {
        for text in ["Pad", "", "Ensemble, Strings"] {
            let doc = older(version, json!({"category": text}));
            assert_eq!(read_sound(&doc).category, Some(Category::Text(text.to_string())), "{doc}");
            assert_eq!(written_back(&doc, Kind::Sound), doc);
        }
    }
}

#[test]
fn before_0_7_a_category_list_is_refused_at_its_place() {
    for version in OLDER {
        for value in [json!(["Pad"]), json!([]), json!(["Ensemble", "Strings"])] {
            refused_at(&older(version, json!({"category": value})), "/category");
        }
    }
}

#[test]
fn a_category_is_written_whole_in_the_form_the_field_holds_and_read_refuses_the_form_of_another_version() {
    for version in OLDER {
        for names in [&[][..], &["Pad"], &["Ensemble", "Strings"]] {
            let mut s = read_sound(&older(version, json!({"category": "Pad"})));
            s.category = Some(list(names));
            let out = write(s);
            assert_eq!(out, older(version, json!({"category": names})), "{version}");
            refused_at(&out, "/category");
        }
    }
    let mut s = read_sound(&sound(json!({"category": ["Pad"]})));
    s.category = Some(Category::Text("Strings".to_string()));
    let out = write(s);
    assert_eq!(out, sound(json!({"category": "Strings"})));
    refused_at(&out, "/category");
}

// ---- conversion to 0.7 ----

#[test]
fn the_conversion_to_0_7_writes_the_category_of_an_older_sound_as_a_list_of_one_and_no_category_source() {
    let schemas = Schemas::load("0.7");
    for version in OLDER {
        for text in ["Pad", "", "Ensemble, Strings"] {
            let extra = json!({"category": text, "tags": ["warm"], "_why": {"category": "kept"}, "_sources": [{"type": "vendor-doc", "id": "manual"}]});
            let out = converted(&older(version, extra), Kind::Sound, &schemas);
            let want = sound(json!({"category": [text], "tags": ["warm"], "_why": {"category": "kept"}, "sources": [{"type": "vendor-doc", "id": "manual"}]}));
            assert_eq!(out, want, "{version}");
        }
    }
}

#[test]
fn the_conversion_to_0_7_adds_no_category_to_a_sound_that_has_none() {
    let schemas = Schemas::load("0.7");
    for version in OLDER {
        let out = converted(&older(version, json!({})), Kind::Sound, &schemas);
        assert_eq!(out, sound(json!({})), "{version}");
    }
}

#[test]
fn the_conversion_to_a_version_before_0_7_keeps_the_category_as_one_text() {
    for (version, target) in [("0.4", Version::V0_5), ("0.4", Version::V0_6), ("0.5", Version::V0_6)] {
        let doc = older(version, json!({"category": "Pad"}));
        let out = osd::convert_to(&doc.to_string(), Kind::Sound, target).unwrap_or_else(|f| panic!("{f}"));
        let out: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(out["category"], json!("Pad"), "{version} to {}", target.name());
    }
}

#[test]
fn the_sound_examples_reach_0_7_with_their_category_in_a_list() {
    let schemas = Schemas::load("0.7");
    for version in OLDER {
        let path = format!("examples/{version}/warm-pad.sound.json");
        let doc: Value = serde_json::from_str(&std::fs::read_to_string(common::repo().join(&path)).unwrap()).unwrap();
        let had = doc["category"].as_str().expect("the example has a category").to_string();
        let out = converted(&doc, Kind::Sound, &schemas);
        assert_eq!(out["$schema"], json!(address("0.7", Kind::Sound)));
        assert_eq!(out["category"], json!([had]), "{path}");
    }
}

// ---- the schema ----

#[test]
fn the_sound_schema_of_0_7_takes_any_list_of_texts_as_category() {
    let schemas = Schemas::load("0.7");
    for names in [json!([]), json!([""]), json!(["Pad", "Pad"]), json!(["Ensemble", "Strings"])] {
        let doc = sound(json!({"category": names}));
        assert_eq!(schemas.check(Kind::Sound, &doc), None, "{doc}");
    }
    let doc = sound(json!({"category": ["Ensemble", "Strings"], "category_source": "guess"}));
    assert_eq!(schemas.check(Kind::Sound, &doc), None, "{doc}");
}

#[test]
fn the_sound_schema_of_0_7_refuses_a_category_text_and_an_element_that_is_not_a_text() {
    let schemas = Schemas::load("0.7");
    for (value, at) in [(json!("Pad"), "/category"), (json!(1), "/category"), (json!(null), "/category"), (json!(["Pad", 1]), "/category/1")] {
        let doc = sound(json!({"category": value}));
        let errors = schemas.errors(Kind::Sound, &doc);
        assert!(errors.iter().any(|(found, _)| found == at), "{doc}: {errors:?}");
    }
}

#[test]
fn the_sound_schema_of_0_7_refuses_a_category_source_beside_an_empty_category_list() {
    let schemas = Schemas::load("0.7");
    let doc = sound(json!({"category": [], "category_source": "guess"}));
    let errors = schemas.errors(Kind::Sound, &doc);
    assert!(errors.iter().any(|(found, _)| found == "/category_source"), "{doc}: {errors:?}");
    // A list of one empty text says one category: the source stands for it.
    let doc = sound(json!({"category": [""], "category_source": "guess"}));
    assert_eq!(schemas.check(Kind::Sound, &doc), None, "{doc}");
}

// ---- the text of 0.7 ----

/// One paragraph of the text, no line of cases, holds every one of `words`, whatever the case.
#[track_caller]
fn one_paragraph_says(words: &[&str]) {
    let spec = std::fs::read_to_string(common::repo().join("spec/0.7.md")).unwrap();
    let found = spec.lines().filter(|l| !l.starts_with("Cases:")).map(str::to_lowercase).any(|l| words.iter().all(|w| l.contains(&w.to_lowercase())));
    assert!(found, "no paragraph of spec/0.7.md says {words:?}");
}

#[test]
fn the_text_defines_the_category_as_a_list_citing_program_list() {
    one_paragraph_says(&["`category`", "list", "ProgramList"]);
}

#[test]
fn the_text_says_the_order_of_the_categories_has_no_meaning() {
    one_paragraph_says(&["`category`", "order", "meaning"]);
}

#[test]
fn the_text_says_an_empty_category_says_what_its_absence_says() {
    one_paragraph_says(&["`category`", "empty", "absence", "no category"]);
}

#[test]
fn the_text_says_category_source_holds_for_each_category_and_without_it_each_is_the_descriptors() {
    one_paragraph_says(&["`category_source`", "each", "`inferred`", "deduc"]);
    one_paragraph_says(&["without", "`category_source`", "each", "given by the descriptor"]);
}

// ---- the cases ----

const CASES: [&str; 8] = [
    "0.7/read/sound-category-several-read",
    "0.7/read/sound-category-empty-list-read",
    "0.7/read/sound-category-empty-and-repeated-names-read",
    "0.7/read/sound-category-text-refused",
    "0.7/read/sound-category-element-not-text-refused",
    "0.7/read/sound-category-source-beside-empty-list-refused",
    "0.6/read/sound-category-list-refused",
    "0.7/convert/sound-without-category-gets-none",
];

#[test]
fn the_text_names_the_cases_of_the_category_list() {
    let spec = std::fs::read_to_string(common::repo().join("spec/0.7.md")).unwrap();
    let cases: String = spec.lines().filter(|l| l.starts_with("Cases:")).collect::<Vec<_>>().join(" ");
    for case in CASES {
        assert!(common::repo().join("conformance").join(case).join("case.json").is_file(), "{case}");
        assert!(cases.contains(&format!("`{case}`")), "no Cases line of spec/0.7.md names {case}");
    }
}

#[test]
fn the_version_of_the_suite_that_holds_the_cases_of_the_category_list_is_at_least_1_27() {
    let text = std::fs::read_to_string(common::repo().join("conformance/VERSION")).unwrap();
    let mut parts = text.trim().split('.').map(|p| p.parse::<u32>().unwrap());
    assert!((parts.next().unwrap(), parts.next().unwrap()) >= (1, 27), "{text}");
}
