//! The category of a sound names its source (`spec/0.7.md`): `category_source` is the `id` of
//! one of the sound's `sources`; the type `inferred` is the eleventh term of evidence, a source a
//! service inferred; before 0.7 neither exists.

// @lit spec/0.7.md schemas/0.7/** conformance/VERSION conformance/0.6/read/** conformance/0.7/read/** conformance/0.7/convert/**

use crate::common;
use crate::common::credit::{address, descriptor, made_on, read, refused, warned, with, written_back, KINDS};
use crate::common::Schemas;

use osd::{Descriptor, FaultKind, Kind, Version};
use serde_json::{json, Value};

const AT: &str = "/category_source";

/// A source a service inferred, as a descriptor writer writes it.
fn inferred() -> Value {
    json!({"type": "inferred", "id": "guess", "provider": "electra-one", "notes": "from the name of the sound"})
}

fn manual() -> Value {
    json!({"type": "vendor-doc", "id": "manual"})
}

/// A sound of 0.7 with the keys of `extra`.
fn sound(extra: Value) -> Value {
    descriptor("0.7", Kind::Sound, extra)
}

/// A sound with the category `Pad` that names `source`, among the sources `inferred` and `manual`.
fn naming(source: Value) -> Value {
    sound(json!({"category": ["Pad"], "category_source": source, "sources": [manual(), inferred()]}))
}

#[track_caller]
fn refused_at_category_source(doc: &Value) {
    assert_eq!(refused(doc, Kind::Sound), (FaultKind::BadValue, AT.to_string()), "{doc}");
}

// ---- reading `category_source` ----

#[test]
fn a_sound_reads_a_category_source_that_names_one_of_its_sources_of_any_type_and_writes_it_back() {
    for kind in ["inferred", "vendor-doc", "contributed", "hardware-verified", "community-re", "x-acme-scraped"] {
        let doc = sound(json!({"category": ["Pad"], "category_source": "s", "sources": [manual(), {"type": kind, "id": "s"}]}));
        assert_eq!(written_back(&doc, Kind::Sound), doc, "{kind}");
    }
}

#[test]
fn the_reader_holds_the_category_source_of_a_sound_in_its_field() {
    let Descriptor::Sound(mut s) = read(&naming(json!("guess")), Kind::Sound) else { panic!("a sound") };
    assert_eq!(s.category_source, Some("guess".to_string()));
    s.category_source = Some("manual".to_string());
    let out: Value = serde_json::from_str(&osd::write(&Descriptor::Sound(s))).unwrap();
    assert_eq!(out, naming(json!("manual")));
    let Descriptor::Sound(s) = read(&sound(json!({"category": ["Pad"], "sources": [inferred()]})), Kind::Sound) else { panic!("a sound") };
    assert_eq!(s.category_source, None);
}

#[test]
fn a_category_without_category_source_is_the_descriptors_even_beside_an_inferred_source_alone() {
    for sources in [json!([inferred()]), json!([manual(), inferred()]), json!([manual()])] {
        let doc = sound(json!({"category": ["Pad"], "sources": sources}));
        assert_eq!(written_back(&doc, Kind::Sound), doc);
    }
    let doc = sound(json!({"category": ["Pad"]}));
    assert_eq!(written_back(&doc, Kind::Sound), doc);
}

// ---- refusals ----

#[test]
fn a_category_source_without_a_category_is_refused_at_its_place() {
    refused_at_category_source(&sound(json!({"category_source": "guess", "sources": [inferred()]})));
    refused_at_category_source(&sound(json!({"category_source": "guess"})));
}

#[test]
fn a_category_source_that_is_not_the_id_of_a_source_of_the_sound_is_refused_at_its_place() {
    // An `id` no source has, another case, the type or the provider of a source in place of its id.
    for word in ["other", "Guess", "guess ", "inferred", "electra-one", ""] {
        refused_at_category_source(&naming(json!(word)));
    }
}

#[test]
fn a_category_source_that_is_not_a_text_is_refused_at_its_place() {
    for value in [json!(1), json!(true), json!(null), json!(["guess"]), json!({"id": "guess"})] {
        refused_at_category_source(&naming(value));
    }
}

#[test]
fn a_category_source_of_a_sound_without_a_source_of_that_id_is_refused_at_its_place() {
    for sources in [None, Some(json!([])), Some(json!([{"type": "inferred"}]))] {
        let mut doc = sound(json!({"category": ["Pad"], "category_source": "guess"}));
        if let Some(s) = sources {
            doc["sources"] = s;
        }
        refused_at_category_source(&doc);
    }
}

#[test]
fn a_category_source_that_names_a_source_of_made_on_only_is_refused_at_its_place() {
    for own in [None, Some(json!([manual()]))] {
        let mut doc = sound(json!({"category": ["Pad"], "category_source": "guess", "made_on": made_on(json!({"sources": [inferred()]}))}));
        if let Some(s) = own {
            doc["sources"] = s;
        }
        refused_at_category_source(&doc);
    }
}

// ---- before 0.7 ----

#[test]
fn before_0_7_category_source_is_no_field_of_a_sound() {
    for version in ["0.5", "0.6"] {
        let doc = descriptor(version, Kind::Sound, json!({"category": "Pad", "category_source": "guess"}));
        assert_eq!(refused(&doc, Kind::Sound), (FaultKind::UnknownField, AT.to_string()), "{version}");
    }
    let mut doc = descriptor("0.6", Kind::Sound, json!({"category": "Pad", "category_source": "guess"}));
    doc.as_object_mut().unwrap().remove("$schema");
    assert_eq!(refused(&doc, Kind::Sound), (FaultKind::UnknownField, AT.to_string()), "0.4");
}

#[test]
fn before_0_7_inferred_is_no_source_type() {
    for version in ["0.5", "0.6"] {
        let doc = descriptor(version, Kind::Device, json!({"_sources": [{"type": "vendor-doc"}, {"type": "inferred"}]}));
        assert_eq!(refused(&doc, Kind::Device), (FaultKind::BadValue, "/_sources/1/type".to_string()), "{version}");
    }
}

// ---- the type `inferred` in every kind ----

#[test]
fn every_kind_of_0_7_accepts_an_inferred_source_and_writes_it_back() {
    for kind in KINDS.into_iter().chain([Kind::Device]) {
        let doc = descriptor("0.7", kind, json!({"sources": [inferred()]}));
        assert_eq!(written_back(&doc, kind), doc, "{kind:?}");
    }
    let doc = descriptor("0.7", Kind::Device, json!({"midi_of_sources": [inferred()]}));
    assert_eq!(written_back(&doc, Kind::Device), doc);
    let doc = sound(json!({"made_on": made_on(json!({"sources": [inferred()]}))}));
    assert_eq!(written_back(&doc, Kind::Sound), doc);
}

#[test]
fn an_inferred_source_without_provider_or_notes_is_not_refused() {
    for kind in KINDS.into_iter().chain([Kind::Device]) {
        for source in [json!({"type": "inferred"}), json!({"type": "inferred", "provider": "electra-one"}), json!({"type": "inferred", "notes": "n"})] {
            let doc = descriptor("0.7", kind, json!({"sources": [source]}));
            assert_eq!(written_back(&doc, kind), doc, "{kind:?}");
        }
    }
}

#[test]
fn an_inferred_source_of_a_well_formed_provider_outside_the_table_is_accepted_and_warned() {
    for kind in KINDS.into_iter().chain([Kind::Device]) {
        let doc = descriptor("0.7", kind, json!({"sources": [{"type": "inferred", "provider": "acme-guesser"}]}));
        assert_eq!(warned(&doc, kind), [("UnknownProvider".to_string(), "/sources/0/provider".to_string())], "{kind:?}");
    }
}

#[test]
fn a_reading_of_a_command_or_a_control_that_names_an_inferred_source_is_read_and_written_back() {
    let readings = json!([{"firmware": "1", "source": "guess"}]);
    for list in ["sources", "midi_of_sources"] {
        let mut doc = descriptor(
            "0.7",
            Kind::Device,
            json!({
                "commands": [{"osc": "/dump", "readings": readings}],
                "cc_params": {"entries": [{"osc": "/cutoff", "readings": readings, "ways": [{"ctrlType": "cc", "ctrlIndex": [74]}]}]},
            }),
        );
        doc[list] = json!([inferred()]);
        assert_eq!(written_back(&doc, Kind::Device), doc, "{list}");
    }
}

// ---- the schema ----

#[test]
fn the_sound_schema_of_0_7_takes_a_non_empty_category_source_beside_a_category_alone() {
    let schemas = Schemas::load("0.7");
    // The schema does not judge whether the `id` is among the sources.
    for doc in [naming(json!("guess")), naming(json!("nobody")), sound(json!({"category": ["Pad"], "category_source": "x"}))] {
        assert_eq!(schemas.check(Kind::Sound, &doc), None, "{doc}");
    }
    for doc in [naming(json!("")), naming(json!(1)), naming(json!(null))] {
        let errors = schemas.errors(Kind::Sound, &doc);
        assert!(errors.iter().any(|(at, _)| at == AT), "{doc}: {errors:?}");
    }
    let alone = sound(json!({"category_source": "guess", "sources": [inferred()]}));
    assert!(schemas.check(Kind::Sound, &alone).is_some(), "{alone}");
}

#[test]
fn the_schemas_of_0_7_take_an_inferred_source_in_every_kind_and_describe_eleven_terms() {
    let schemas = Schemas::load("0.7");
    for kind in KINDS.into_iter().chain([Kind::Device]) {
        let doc = descriptor("0.7", kind, json!({"sources": [{"type": "inferred"}]}));
        assert_eq!(schemas.check(kind, &doc), None, "{doc}");
    }
    let doc = descriptor("0.7", Kind::Device, json!({"midi_of_sources": [inferred()]}));
    assert_eq!(schemas.check(Kind::Device, &doc), None, "{doc}");
    let text = std::fs::read_to_string(common::repo().join("schemas/0.7/device.schema.json")).unwrap();
    let schema: Value = serde_json::from_str(&text).unwrap();
    let of_type = schema["$defs"]["source"]["properties"]["type"].to_string();
    assert!(of_type.contains("\"inferred\"") && of_type.contains("11 terms") && !of_type.contains("10 terms"), "{of_type}");
}

// ---- conversion from 0.6 ----

#[test]
fn the_conversion_from_0_6_writes_no_category_source_and_keeps_the_rest_of_the_sound() {
    let old = descriptor("0.6", Kind::Sound, json!({"category": "Pad", "tags": ["warm"], "_sources": [{"type": "vendor-doc", "id": "manual"}]}));
    let out = osd::convert_to(&old.to_string(), Kind::Sound, Version::V0_7).unwrap_or_else(|f| panic!("{f}"));
    let mut expected = old.clone();
    expected["$schema"] = json!(address("0.7", Kind::Sound));
    let object = expected.as_object_mut().unwrap();
    let sources = object.remove("_sources").unwrap();
    expected = with(expected, json!({"sources": sources, "category": ["Pad"]}));
    assert_eq!(serde_json::from_str::<Value>(&out).unwrap(), expected);
}

// ---- the text of 0.7 ----

fn spec() -> String {
    std::fs::read_to_string(common::repo().join("spec/0.7.md")).unwrap()
}

/// One paragraph of the text, no line of cases, holds every one of `words`, whatever the case.
#[track_caller]
fn one_paragraph_says(words: &[&str]) {
    let found = spec().lines().filter(|l| !l.starts_with("Cases:")).map(str::to_lowercase).any(|l| words.iter().all(|w| l.contains(&w.to_lowercase())));
    assert!(found, "no paragraph of spec/0.7.md says {words:?}");
}

#[test]
fn the_text_says_category_source_is_the_id_of_a_source_of_the_sound_and_what_a_reader_refuses() {
    one_paragraph_says(&["`category_source`", "`id`", "`sources`"]);
    one_paragraph_says(&["`category_source`", "`category`", "MUST", "refuse", "`BadValue`", "`/category_source`"]);
}

#[test]
fn the_text_gives_eleven_terms_of_evidence_with_inferred_among_them() {
    let text = spec();
    let section: Vec<&str> = text.lines().skip_while(|l| !l.starts_with("### 6.6 ")).skip(1).take_while(|l| !l.starts_with("### ")).collect();
    assert!(section.iter().any(|l| l.starts_with("| `inferred` |") && l.contains("service")), "6.6 has no row for `inferred` that names a service");
    let joined = section.join("\n");
    assert!(joined.contains("eleven terms") && !joined.contains("ten terms"), "{joined}");
}

#[test]
fn the_text_asks_the_writer_of_an_inferred_source_for_its_provider_and_its_rule_in_notes() {
    one_paragraph_says(&["`inferred`", "`provider`", "`notes`", "MUST"]);
}

#[test]
fn the_text_says_what_an_inferred_source_supports_is_a_deduction_not_a_claim_of_the_descriptor() {
    one_paragraph_says(&["`inferred`", "service", "deduc", "descriptor"]);
}

#[test]
fn the_text_says_a_value_is_a_deduction_only_by_the_reference_to_an_inferred_source() {
    one_paragraph_says(&["`category_source`", "`source`", "`inferred`", "deduc"]);
    one_paragraph_says(&["`category`", "without", "`category_source`", "taken together", "attributed to none", "`inferred`"]);
}

#[test]
fn the_text_gives_no_rank_to_the_term_inferred() {
    one_paragraph_says(&["`inferred`", "rank"]);
}

// ---- the cases ----

const CASES: [&str; 9] = [
    "0.7/read/sound-category-source-read",
    "0.7/read/sound-category-without-source-beside-inferred-read",
    "0.7/read/sound-category-source-without-category-refused",
    "0.7/read/sound-category-source-unknown-refused",
    "0.7/read/sound-category-source-of-made-on-refused",
    "0.7/read/source-inferred-of-both-lists-read",
    "0.6/read/sound-category-source-refused",
    "0.6/read/source-type-inferred-refused",
    "0.7/convert/sound-category-gets-no-source",
];

#[test]
fn the_text_names_the_cases_of_the_category_source_and_of_the_inferred_source() {
    let cases: String = spec().lines().filter(|l| l.starts_with("Cases:")).collect::<Vec<_>>().join(" ");
    for case in CASES {
        assert!(common::repo().join("conformance").join(case).join("case.json").is_file(), "{case}");
        assert!(cases.contains(&format!("`{case}`")), "no Cases line of spec/0.7.md names {case}");
    }
}

#[test]
fn the_version_of_the_suite_that_holds_these_cases_is_at_least_1_26() {
    let text = std::fs::read_to_string(common::repo().join("conformance/VERSION")).unwrap();
    let mut parts = text.trim().split('.').map(|p| p.parse::<u32>().unwrap());
    assert!((parts.next().unwrap(), parts.next().unwrap()) >= (1, 26), "{text}");
}
