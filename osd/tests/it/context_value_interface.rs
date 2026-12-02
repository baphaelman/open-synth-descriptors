//! The row of `Device.contexts` in `osd/docs/INTERFACE.md` names the keys `ContextValue` declares.

// @lit osd/docs/INTERFACE.md

use crate::common;

use std::collections::BTreeSet;

/// The fields of `ContextValue` other than its notes `remarks`. The pattern names every field, with
/// no `..`: a field added, removed or renamed stops this file from compiling.
macro_rules! fields_of_context_value {
    ($($field:ident),*) => {{
        let _ = |value: osd::ContextValue| {
            let osd::ContextValue { $($field: _,)* remarks: _ } = value;
        };
        BTreeSet::from([$(stringify!($field)),*])
    }};
}

#[test]
fn the_interface_names_between_the_braces_of_context_value_exactly_the_fields_it_declares() {
    let text = std::fs::read_to_string(common::repo().join("osd/docs/INTERFACE.md")).unwrap();
    let row = text.lines().find(|l| l.starts_with("| `Device.contexts`, ")).expect("the row of Device.contexts");
    let (_, after) = row.split_once("ContextValue {").expect("the braces of ContextValue in the row");
    let (between, _) = after.split_once('}').expect("the closing brace of ContextValue");
    let named: BTreeSet<&str> = between.split(',').map(str::trim).collect();

    assert_eq!(named, fields_of_context_value!(id, channel));
}

#[test]
fn the_interface_names_no_channel_setting() {
    let text = std::fs::read_to_string(common::repo().join("osd/docs/INTERFACE.md")).unwrap();

    assert!(!text.contains("channel_setting"), "ContextValue has no field channel_setting");
}
