//! A free argument of an osc way (proposal 0018) that names a signed argument of a command
//! (proposal 0012): the draft of the signed values says which type agrees with `s7` and `s14`,
//! what the `int32` carries, and shows the cases of form.

// @lit spec/proposals/0012-signed-values.md spec/proposals/0018-a-native-osc-address-as-a-way.md

use crate::common;

const SIGNED: &str = "spec/proposals/0012-signed-values.md";
const OSC: &str = "spec/proposals/0018-a-native-osc-address-as-a-way.md";
const FAULT_AT: &str = "`/commands/0/ways/0/args/0`";

/// The text of `path`, the minus sign of the drafts read as a hyphen.
fn text_of(path: &str) -> String {
    std::fs::read_to_string(common::repo().join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace('\u{2212}', "-")
}

/// The lines of the part of "The change" of the signed values that holds with proposal 0018:
/// one paragraph or one row of a table per line.
#[track_caller]
fn part_with_the_osc_way() -> Vec<String> {
    let text = text_of(SIGNED);
    let change = text
        .lines()
        .skip_while(|l| *l != "## The change")
        .skip(1)
        .take_while(|l| !l.starts_with("## "));
    let part: Vec<String> = change
        .skip_while(|l| !(l.starts_with("### ") && l.contains("0018")))
        .enumerate()
        .take_while(|(i, l)| *i == 0 || !l.starts_with("### "))
        .map(|(_, l)| l.to_string())
        .collect();
    assert!(
        !part.is_empty(),
        "{SIGNED}: no part of \"## The change\" has a heading that names proposal 0018"
    );
    part
}

/// One line of the part holds every one of `words`.
#[track_caller]
fn one_line_says(words: &[&str]) {
    let part = part_with_the_osc_way();
    assert!(
        part.iter().any(|l| words.iter().all(|w| l.contains(w))),
        "no paragraph says {words:?}:\n{}",
        part.join("\n")
    );
}

#[test]
fn the_part_on_the_osc_way_holds_only_if_proposal_0018_is_accepted() {
    let heading = &part_with_the_osc_way()[0];
    assert!(
        heading.contains("accepted"),
        "the heading does not say the condition: {heading}"
    );
    one_line_says(&[
        "only if",
        "[proposal 0018](0018-a-native-osc-address-as-a-way.md)",
        "accepted",
    ]);
}

#[test]
fn a_free_argument_naming_an_s7_or_s14_argument_agrees_with_int32_as_the_other_integers_of_0018() {
    one_line_says(&[
        "free argument",
        "osc",
        "`s7`",
        "`s14`",
        "agree",
        "`int32`",
        "`u7`",
        "`u14`",
        "`s32`",
        "`int`",
        "`enum`",
        "The names of a command",
    ]);
}

#[test]
fn a_free_argument_naming_a_signed_argument_agrees_with_no_other_type_than_int32() {
    one_line_says(&["`s7`", "`s14`", "`int32`", "no other"]);
}

#[test]
fn the_int32_of_a_signed_argument_carries_its_value_with_its_sign() {
    one_line_says(&["`int32`", "value", "sign"]);
}

#[test]
fn the_twos_complement_the_two_bytes_and_add_hold_for_the_elements_of_a_frame_only() {
    one_line_says(&["two's complement", "two bytes", "`add`", "frame", "only"]);
}

#[test]
fn the_int32_does_not_widen_the_values_of_the_argument_bounded_by_its_range() {
    one_line_says(&["`int32`", "-64 to 63", "-8192 to 8191", "`range`"]);
}

#[test]
fn a_value_outside_the_type_is_no_value_of_an_s7_argument_without_range() {
    one_line_says(&["-100", "`s7`", "`range`", "not a value"]);
}

#[test]
fn the_draft_leaves_undefined_what_a_tool_does_with_a_value_outside_those_of_the_argument() {
    let part = part_with_the_osc_way();
    assert!(
        part.iter().any(
            |l| (l.contains("does not define") || l.contains("not defined"))
                && l.contains("tool")
                && l.contains("outside")
        ),
        "nothing says the draft does not define what a tool does with a value outside:\n{}",
        part.join("\n")
    );
}

#[test]
fn the_cases_of_form_admit_an_int32_free_argument_for_an_s14_and_for_an_s7_argument() {
    let part = part_with_the_osc_way();
    let text = part.join("\n");
    assert!(
        text.contains("Orbe"),
        "the cases are not on the invented device Orbe:\n{text}"
    );
    for signed in ["s14", "s7"] {
        assert!(
            part.iter().any(|l| l.contains(signed)
                && l.contains("int32")
                && l.contains("admitted")
                && !l.contains("refused")),
            "no case admits an int32 free argument naming an {signed} argument:\n{text}"
        );
    }
}

#[test]
fn the_cases_of_form_refuse_a_float32_free_argument_that_names_a_signed_argument() {
    one_line_says(&["float32", "refused", "`BadValue`", FAULT_AT]);
}

#[test]
fn the_example_of_the_transpose_gives_the_shifted_byte_by_the_frame_and_the_signed_int32_by_the_osc_way(
) {
    let part = part_with_the_osc_way();
    let text = part.join("\n");
    assert!(
        text.contains("/transpose"),
        "no example on /transpose:\n{text}"
    );
    assert!(
        text.contains("`add: 64`") || text.contains("\"add\": 64"),
        "the frame of the example does not shift by 64:\n{text}"
    );
    one_line_says(&["-5", "`F0 7D 10 08 3B F7`", "frame", "`int32`", "osc"]);
}

#[test]
fn the_drafts_of_the_signed_values_and_of_the_osc_way_are_both_drafts() {
    for path in [SIGNED, OSC] {
        assert!(
            text_of(path).lines().any(|l| l == "- State: `draft`"),
            "{path} is no longer a draft"
        );
    }
}
