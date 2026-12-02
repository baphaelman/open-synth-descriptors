//! The text an osc way (proposal 0018) writes in an emitted address for a capture of a number:
//! the draft says it under "The osc way outside a control", with its examples on "Pip".

// @lit spec/proposals/0018-a-native-osc-address-as-a-way.md

use crate::common;

const OSC: &str = "spec/proposals/0018-a-native-osc-address-as-a-way.md";
const PART: &str = "### The osc way outside a control";

/// The lines of the part of "The change" that holds the paragraph "The path": one paragraph or
/// one row of a table per line, the minus sign read as a hyphen.
#[track_caller]
fn part() -> Vec<String> {
    let text = std::fs::read_to_string(common::repo().join(OSC))
        .unwrap_or_else(|e| panic!("{OSC}: {e}"))
        .replace('\u{2212}', "-");
    let part: Vec<String> = text
        .lines()
        .skip_while(|l| *l != "## The change")
        .skip_while(|l| *l != PART)
        .enumerate()
        .take_while(|(i, l)| *i == 0 || !(l.starts_with("## ") || l.starts_with("### ")))
        .map(|(_, l)| l.to_string())
        .collect();
    assert!(
        !part.is_empty(),
        "{OSC}: no part {PART:?} in \"## The change\""
    );
    part
}

/// One line of the part holds every one of `all`, and one word of each group of `any`, the case
/// of the letters aside.
#[track_caller]
fn one_line_says(all: &[&str], any: &[&[&str]]) {
    let part = part();
    assert!(
        part.iter().any(|line| {
            let line = line.to_lowercase();
            let holds = |w: &&str| line.contains(&w.to_lowercase());
            all.iter().all(holds) && any.iter().all(|group| group.iter().any(holds))
        }),
        "no paragraph says {all:?} and one of each of {any:?}:\n{}",
        part.join("\n")
    );
}

const POINTERS: &[&str] = &[
    "/commands/",
    "/subscriptions/",
    "/replies/",
    "/cc_params/",
    "/params/",
];

/// The addresses a line writes: its code spans that start with `/`, the JSON pointers to a
/// fault in a descriptor left out.
fn addresses(line: &str) -> impl Iterator<Item = &str> {
    line.split('`')
        .skip(1)
        .step_by(2)
        .filter(|span| span.starts_with('/') && !POINTERS.iter().any(|root| span.starts_with(root)))
}

/// One line holds every one of `words` and writes an address one part of which is `number`.
#[track_caller]
fn one_line_writes_the_address(words: &[&str], number: &str) {
    let part = part();
    assert!(
        part.iter().any(|line| {
            words.iter().all(|w| line.contains(w))
                && addresses(line).any(|a| a.split('/').any(|s| s == number))
        }),
        "no line with {words:?} writes an address with the part {number:?}:\n{}",
        part.join("\n")
    );
}

const NOT_FINITE: &[&str] = &["infinite", "not finite", "non-finite"];
const NOT_DEFINED: &[&str] = &["does not define", "not defined"];

#[test]
fn a_capture_of_a_number_in_an_emitted_address_writes_a_json_number_of_rfc_8259() {
    one_line_says(
        &[
            "capture",
            "number",
            "JSON number",
            "RFC 8259",
            "section 6",
            "`commands[].ways`",
            "`replies[].emit`",
        ],
        &[],
    );
}

#[test]
fn a_captured_number_takes_a_minus_sign_no_leading_plus_and_no_leading_zero() {
    one_line_says(&["minus", "negative", "plus", "leading zero"], &[]);
}

#[test]
fn a_captured_zero_negative_zero_included_is_written_0_without_a_sign() {
    one_line_says(&["negative zero"], &[&["`0`"], &["sign"]]);
}

#[test]
fn the_writing_of_a_number_holds_for_every_numeric_argument_of_a_command() {
    one_line_says(
        &[
            "argument",
            "command",
            "`u7`",
            "`u14`",
            "`s32`",
            "`int`",
            "`enum`",
            "`float`",
            "integer type",
            "accepted",
        ],
        &[],
    );
}

#[test]
fn the_writing_of_a_number_holds_for_the_numeric_fields_a_reply_captures() {
    one_line_says(
        &["`match_frame`", "free argument", "reply", "number"],
        &[&["field"]],
    );
}

#[test]
fn a_captured_float_is_written_by_the_steps_of_ecmascript_number_tostring() {
    one_line_says(
        &[
            "float",
            "ECMAScript",
            "Number::toString",
            "RFC 8785",
            "3.2.2.3",
        ],
        &[],
    );
}

#[test]
fn a_captured_float_takes_the_shortest_digits_that_read_back_to_the_same_value() {
    one_line_says(&["shortest", "same value"], &[&["read back", "reads back"]]);
}

#[test]
fn a_captured_float_of_value_1_is_written_1_and_exponents_start_at_the_same_thresholds() {
    one_line_says(&["`1.0`", "`1`"], &[]);
    one_line_says(&["exponent", "threshold"], &[]);
}

#[test]
fn the_same_value_is_judged_in_binary32_for_a_float32_field_and_in_binary64_otherwise() {
    one_line_says(
        &["same value", "`float32`", "binary32", "binary64", "command"],
        &[],
    );
}

#[test]
fn captures_of_one_name_in_a_reply_take_the_precision_of_the_capture_that_recognised() {
    one_line_says(
        &["name", "precision", "capture", "message"],
        &[&["recognised"]],
    );
}

#[test]
fn a_tenth_received_in_float32_is_written_as_the_tenth() {
    one_line_says(&["`float32`", "`0.1`", "0.10000000149011612"], &[]);
}

#[test]
fn a_command_does_not_write_a_way_whose_path_captures_a_float_that_is_not_finite() {
    one_line_says(
        &["float", "path", "`commands[].ways`", "next"],
        &[NOT_FINITE],
    );
}

#[test]
fn an_emit_whose_path_captures_a_float_that_is_not_finite_is_not_emitted() {
    one_line_says(
        &["float", "path", "`replies[].emit`"],
        &[
            NOT_FINITE,
            &["not emitted", "emits nothing", "nothing is emitted"],
        ],
    );
}

#[test]
fn on_pip_a_reply_emits_nothing_when_the_float32_of_its_path_is_infinite_or_not_a_number() {
    assert!(part().iter().any(|l| l.contains("Pip")));
    one_line_says(
        &[
            r#"["/pip/vol/", {"capture": "v"}]"#,
            "float32",
            "infinite",
            "not a number",
        ],
        &[&["not emitted", "emits nothing", "nothing is emitted"]],
    );
}

#[test]
fn a_float_that_is_not_finite_in_a_float32_argument_stays_an_open_point() {
    one_line_says(&["`float32`", "argument", "open point"], &[NOT_FINITE]);
}

#[test]
fn on_pip_commands_capture_an_int_of_negative_range_and_a_float_in_the_path_of_an_osc_way() {
    one_line_says(&[r#"{"capture":"#, r#""int""#], &[&["[-"]]);
    one_line_says(&[r#"{"capture":"#, r#""float""#], &[]);
}

#[test]
fn on_pip_an_int_of_negative_range_valued_minus_5_is_written_minus_5() {
    one_line_writes_the_address(&["int"], "-5");
}

#[test]
fn on_pip_a_captured_zero_is_written_0() {
    one_line_writes_the_address(&["int"], "0");
}

#[test]
fn on_pip_a_float_of_a_half_is_written_with_one_decimal_and_its_leading_zero() {
    one_line_writes_the_address(&["float"], "0.5");
    for line in part() {
        for address in addresses(&line) {
            assert!(
                !address.split('/').any(|s| s == "0.50" || s == ".5"),
                "an address is written {address}"
            );
        }
    }
}

#[test]
fn on_pip_a_float_of_value_1_is_written_1_in_the_address() {
    one_line_writes_the_address(&["float"], "1");
}

#[test]
fn literal_segments_and_captures_of_a_text_are_written_as_they_are() {
    one_line_says(
        &[
            "literal",
            "capture",
            "`string`",
            "`commands[].osc`",
            "received",
        ],
        &[&["as they are", "as it is", "as written"]],
    );
}

#[test]
fn an_address_with_no_capture_of_a_number_is_written_as_before() {
    let part = part();
    assert!(
        part.iter().any(|line| {
            addresses(line).next().is_some()
                && line.contains("number")
                && ["as before", "as written", "as it is", "unchanged"]
                    .iter()
                    .any(|w| line.contains(w))
        }),
        "no example of an address with no capture of a number, written as before:\n{}",
        part.join("\n")
    );
}

#[test]
fn what_a_captured_bool_or_blob_writes_is_not_defined_and_not_refused() {
    one_line_says(
        &["capture", "`bool`", "`blob`"],
        &[
            NOT_DEFINED,
            &["not refused", "does not refuse", "without refusing"],
        ],
    );
}
