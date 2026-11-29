//! The MIDNAM export names in its losses the `id` of a source, which its Author does not carry
//! (docs/CADRE.md R8, docs/midnam.md).

use crate::common::fields::{lost_once, not_lost, page};
use crate::common::midnam::{device_with, exported};
use serde_json::json;

fn source(n: usize, id: Option<&str>) -> serde_json::Value {
    let mut s = json!({"type": "vendor-doc", "url": format!("https://example.org/{n}"), "license": "CC0-1.0"});
    if let Some(id) = id {
        s["id"] = json!(id);
    }
    s
}

#[test]
fn the_id_of_each_source_that_gives_one_is_lost_once_at_its_index() {
    for ids in [[Some("s1"), None], [None, Some("s2")], [Some("s1"), Some("s2")], [None, None]] {
        let sources: Vec<_> = ids.iter().enumerate().map(|(n, id)| source(n, *id)).collect();
        let lost = exported(&device_with(json!({"sources": sources}))).1;
        for (n, id) in ids.iter().enumerate() {
            let place = format!("/sources/{n}/id");
            if id.is_some() {
                lost_once(&lost, &place);
            } else {
                not_lost(&lost, &place);
            }
        }
    }
}

#[test]
fn the_page_says_the_id_of_a_source_is_lost() {
    let text = page("midnam");
    assert!(
        text.split(['\n']).flat_map(|line| line.split(". ")).any(|s| s.contains("`id`") && s.contains("source") && s.contains("los")),
        "docs/midnam.md does not say the `id` of a source is lost"
    );
}
