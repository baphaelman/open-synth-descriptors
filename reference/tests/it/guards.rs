//! The guards: the floor of each kind and the committed list of the properties without description.

use super::build::{run, SCHEMAS};
use std::collections::{BTreeMap, BTreeSet};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const KINDS: [&str; 6] = ["device", "profile", "sound", "fingerprint", "firmware", "assembly"];

fn counts(schemas: &str) -> BTreeMap<String, usize> {
    let res = run(&["count", schemas]);
    String::from_utf8(res.stdout)
        .unwrap()
        .lines()
        .map(|l| {
            let (k, rest) = l.split_once(": ").unwrap();
            let d: usize = rest.split(" of ").next().unwrap().parse().unwrap();
            (k.to_string(), d)
        })
        .collect()
}

fn floors() -> BTreeMap<String, usize> {
    let text = std::fs::read_to_string(format!("{ROOT}/reference/floors.json")).expect("floors.json committed");
    serde_json::from_str(&text).unwrap()
}

const SCHEMAS_0_7: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../schemas/0.7");

#[test]
fn the_floor_of_each_kind_is_exactly_the_count_of_described_properties_of_0_7() {
    let res = run(&["count", SCHEMAS_0_7]);
    assert_eq!(res.status.code(), Some(0), "{}", String::from_utf8_lossy(&res.stderr));
    let floors = floors();
    assert_eq!(
        floors.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        BTreeSet::from(KINDS),
        "one floor per kind, no global floor"
    );
    assert_eq!(floors, counts(SCHEMAS_0_7));
}

#[test]
fn the_generator_builds_one_page_per_kind_from_the_0_7_schemas_beside_the_0_6_ones() {
    let (six, seven) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    assert_eq!(run(&["build", SCHEMAS, six.path().to_str().unwrap()]).status.code(), Some(0));
    let res = run(&["build", SCHEMAS_0_7, seven.path().to_str().unwrap()]);
    assert_eq!(res.status.code(), Some(0), "{}", String::from_utf8_lossy(&res.stderr));
    for k in KINDS {
        let page = std::fs::read_to_string(seven.path().join(format!("{k}.md"))).unwrap_or_else(|e| panic!("{k}.md: {e}"));
        assert!(!page.is_empty(), "{k}.md");
        assert!(std::fs::metadata(six.path().join(format!("{k}.md"))).is_ok(), "{k}.md of 0.6 is still built");
    }
}

#[test]
fn the_committed_list_of_undescribed_properties_of_0_7_is_what_the_generator_writes_now() {
    let committed = std::fs::read_to_string(format!("{ROOT}/reference/undescribed-0.7.txt")).expect("undescribed-0.7.txt committed");
    let now = String::from_utf8(run(&["undescribed", SCHEMAS_0_7]).stdout).unwrap();
    assert!(!now.is_empty());
    assert_eq!(committed, now);
}

#[test]
fn the_committed_list_of_undescribed_properties_is_what_the_generator_writes_now() {
    let committed = std::fs::read_to_string(format!("{ROOT}/reference/undescribed-0.6.txt"))
        .expect("undescribed-0.6.txt committed");
    let now = String::from_utf8(run(&["undescribed", SCHEMAS]).stdout).unwrap();
    assert_eq!(committed, now);
}
