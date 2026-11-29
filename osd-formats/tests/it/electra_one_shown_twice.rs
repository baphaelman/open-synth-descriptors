//! One value a preset shows twice is one control or command; presentations of one message that
//! are not one value are told apart by their ranges, as slices, or the later is a named loss
//! (spec/0.7.md, "The one rule of claims").

use crate::common::electra::*;
use crate::common::fields::held;
use osd_formats::Loss;
use serde_json::{json, Value};

fn desk(tiles: Vec<Value>) -> Value {
    tiled(vec![preset_device(1, 1, 1), preset_device(2, 1, 1), preset_device(3, 2, 1)], tiles)
}

/// An envelope: four values on the CCs from `first`.
fn envelope(name: &str, device: u64, first: u64) -> Value {
    tile("adsr", name, device, (first..first + 4).map(|n| json!({"message": tile_message("cc7", n)})).collect())
}

fn places_under<'a>(lost: &'a [Loss], prefix: &str) -> Vec<&'a str> {
    lost.iter().map(|l| l.place.as_str()).filter(|p| p.starts_with(prefix) && p.ends_with("/message")).collect()
}

fn named_once_at(lost: &[Loss], place: &str) -> bool {
    lost.iter().filter(|l| l.place == place && !l.reason.is_empty()).count() == 1
}

/// Whether a loss at the message at `message`, or at its key `relative`, speaks of the direction.
fn direction_named(lost: &[Loss], message: &str) -> bool {
    let key = format!("{message}/relative");
    lost.iter().any(|l| (l.place == message || l.place == key) && l.reason.contains("relative"))
}

fn slices(d: &Value) -> Vec<Value> {
    entries_of(d).iter().map(|e| e["ways"][0]["slice"].clone()).collect()
}

// ---- one value shown twice --------------------------------------------------------------

#[test]
fn two_envelopes_on_the_same_messages_give_four_controls_of_the_first_title_and_one_loss() {
    let (d, lost) = imported(&desk(vec![envelope("ATTACK", 1, 10), envelope("DECAY", 1, 10)]));
    assert_eq!(titles(&entries_of(&d)), ["ATTACK", "ATTACK", "ATTACK", "ATTACK"]);
    assert!(named_once_at(&lost, "/tiles/1/name"), "{lost:?}");
    assert!(places_under(&lost, "/tiles").is_empty(), "no claim is lost: {lost:?}");
    assert!(slices(&d).iter().all(Value::is_null), "{d}");
}

#[test]
fn the_same_tile_shown_twice_gives_one_control_without_a_loss_of_claim_or_name() {
    for (kind, number) in [("cc7", 7), ("cc14", 3), ("nrpn", 400)] {
        let a = fader("Cutoff", 1, tile_message(kind, number));
        let b = tile("list", "Cutoff", 1, vec![json!({"message": tile_message(kind, number)})]);
        let (d, lost) = imported(&desk(vec![a, b]));
        assert_eq!(titles(&entries_of(&d)), ["Cutoff"], "{kind}");
        assert!(places_under(&lost, "/tiles").is_empty(), "{kind}: {lost:?}");
        assert!(!held(&lost, "/tiles/1/name"), "{kind}: {lost:?}");
    }
}

#[test]
fn names_that_differ_by_their_case_only_are_one_value_titled_as_the_first() {
    let (d, lost) = imported(&desk(vec![fader("Cutoff", 1, tile_message("cc7", 7)), fader("CUTOFF", 1, tile_message("cc7", 7))]));
    assert_eq!(titles(&entries_of(&d)), ["Cutoff"]);
    assert!(places_under(&lost, "/tiles").is_empty(), "{lost:?}");
}

#[test]
fn presentations_with_the_same_range_and_named_values_are_one_value() {
    let shown = json!({"message": ranged(7, 0, 1), "textValues": [{"value": 0, "label": "Off"}, {"value": 1, "label": "On"}]});
    let a = tile("list", "Filter", 1, vec![shown.clone()]);
    let (d, lost) = imported(&desk(vec![a.clone(), a]));
    assert_eq!(entries_of(&d).len(), 1, "{d}");
    assert!(places_under(&lost, "/tiles").is_empty(), "{lost:?}");
}

#[test]
fn presentations_that_differ_in_name_range_named_values_or_type_are_not_one_value() {
    let base = json!({"message": ranged(7, 0, 100), "textValues": [{"value": 0, "label": "Off"}]});
    let first = tile("list", "Filter ON", 1, vec![base.clone()]);
    let with = |name: &str, value: Value| tile("list", name, 1, vec![value]);
    let others = [
        with("Convo Reverb", base.clone()),
        with("Filter ON", json!({"message": ranged(7, 0, 99), "textValues": [{"value": 0, "label": "Off"}]})),
        with("Filter ON", json!({"message": ranged(7, 0, 100), "textValues": [{"value": 0, "label": "Dry"}]})),
        with("Filter ON", json!({"message": ranged(7, 0, 100)})),
        with("Filter ON", json!({"message": {"type": "relcc", "parameterNumber": 7, "min": 0, "max": 100}, "textValues": [{"value": 0, "label": "Off"}]})),
    ];
    for other in others {
        let (d, lost) = imported(&desk(vec![first.clone(), other.clone()]));
        assert_eq!(titles(&entries_of(&d)), ["Filter ON"], "{other}");
        assert_eq!(places_under(&lost, "/tiles"), ["/tiles/1/values/0/message"], "{other}: {lost:?}");
    }
}

#[test]
fn the_direction_of_a_second_presentation_that_differs_from_the_first_is_named() {
    let relative = |kind: &str| json!({"type": kind, "parameterNumber": 7, "relative": true});
    for kind in ["cc7", "cc14", "nrpn", "rpn"] {
        let absolute = [tile_message(kind, 7), json!({"type": kind, "parameterNumber": 7, "relative": false})];
        for absolute in absolute {
            for (first, second, kept) in [(absolute.clone(), relative(kind), Value::Null), (relative(kind), absolute.clone(), json!("relative"))] {
                let (d, lost) = imported(&desk(vec![fader("Cutoff", 1, first.clone()), fader("Cutoff", 1, second.clone())]));
                let entries = entries_of(&d);
                assert_eq!(titles(&entries), ["Cutoff"], "{first} {second}");
                for direction in ["transmit", "recognize"] {
                    assert_eq!(entries[0]["ways"][0][direction], kept, "{first} {second}: {d}");
                }
                assert!(direction_named(&lost, "/tiles/1/values/0/message"), "{first} {second}: {lost:?}");
            }
        }
    }
}

#[test]
fn the_direction_is_named_in_the_form_of_controls_too() {
    let mut relative = cc7(7);
    relative["relative"] = json!(true);
    for (first, second) in [(cc7(7), relative.clone()), (relative.clone(), cc7(7))] {
        let controls = vec![control(1, "Cutoff", None, first.clone(), None), control(2, "Cutoff", None, second.clone(), None)];
        let (d, lost) = imported(&preset(&[], controls));
        assert_eq!(titles(&entries_of(&d)), ["Cutoff"], "{first} {second}");
        assert!(direction_named(&lost, "/controls/1/values/0/message"), "{first} {second}: {lost:?}");
    }
}

#[test]
fn two_presentations_of_the_same_direction_lose_no_direction() {
    let relative = json!({"type": "cc7", "parameterNumber": 7, "relative": true});
    let explicit = json!({"type": "cc7", "parameterNumber": 7, "relative": false});
    for (first, second) in [(relative.clone(), relative), (tile_message("cc7", 7), explicit)] {
        let (d, lost) = imported(&desk(vec![fader("Cutoff", 1, first.clone()), fader("Cutoff", 1, second.clone())]));
        assert_eq!(titles(&entries_of(&d)), ["Cutoff"], "{first} {second}");
        assert!(!lost.iter().any(|l| l.place.starts_with("/tiles/1/values/0/message")), "{first} {second}: {lost:?}");
    }
}

#[test]
fn a_value_of_a_tile_of_several_values_is_known_by_its_position_in_the_tile() {
    let two = |name: &str, a: u64, b: u64| tile("adsr", name, 1, vec![json!({"message": tile_message("cc7", a)}), json!({"message": tile_message("cc7", b)})]);
    let (d, lost) = imported(&desk(vec![two("A", 1, 2), two("B", 2, 1)]));
    assert_eq!(entries_of(&d).len(), 2, "{d}");
    assert_eq!(places_under(&lost, "/tiles"), ["/tiles/1/values/0/message", "/tiles/1/values/1/message"], "{lost:?}");
}

#[test]
fn one_value_shown_twice_in_the_form_of_controls_is_known_by_the_ids_of_its_values() {
    let env = |id: u64, name: &str, ids: [&str; 2]| {
        let mut c = control(id, name, None, cc7(1), None);
        c["values"] = json!([{"id": ids[0], "message": cc7(1)}, {"id": ids[1], "message": cc7(2)}]);
        c
    };
    let (d, lost) = imported(&preset(&[], vec![env(1, "ATTACK", ["attack", "decay"]), env(2, "DECAY", ["Attack", "DECAY"])]));
    assert_eq!(titles(&entries_of(&d)), ["ATTACK", "ATTACK"]);
    assert!(named_once_at(&lost, "/controls/1/name"), "{lost:?}");
    assert!(places_under(&lost, "/controls").is_empty(), "{lost:?}");
    // The one value of a control is known by the name of its control.
    let single = control(2, "Attack", None, cc7(1), None);
    let (d, lost) = imported(&preset(&[], vec![env(1, "ENV", ["attack", "decay"]), single]));
    assert_eq!(titles(&entries_of(&d)), ["ENV", "ENV"]);
    assert!(named_once_at(&lost, "/controls/1/name"), "{lost:?}");
    // Other ids, other values.
    let (d, lost) = imported(&preset(&[], vec![env(1, "ENV", ["attack", "decay"]), env(2, "ENV", ["hold", "release"])]));
    assert_eq!(entries_of(&d).len(), 2, "{d}");
    assert_eq!(places_under(&lost, "/controls"), ["/controls/1/values/0/message", "/controls/1/values/1/message"]);
}

#[test]
fn the_same_value_on_two_devices_is_two_controls() {
    for other in [2, 3] {
        let (d, lost) = imported(&desk(vec![fader("Cutoff", 1, tile_message("cc7", 7)), fader("Cutoff", other, tile_message("cc7", 7))]));
        assert_eq!(entries_of(&d).len(), 2, "device {other}: {d}");
        assert!(places_under(&lost, "/tiles").is_empty(), "{lost:?}");
        assert!(slices(&d).iter().all(Value::is_null), "{d}");
    }
}

// ---- one SysEx value shown twice --------------------------------------------------------

/// A tile of two SysEx values, the second changed by `edit`.
fn dumps(name: &str, device: u64, first: Value, second: Value) -> Value {
    tile("adsr", name, device, vec![json!({"message": first}), json!({"message": second})])
}

fn dump(parameter: u64, byte: u64, max: u64) -> Value {
    json!({"type": "sysex", "parameterNumber": parameter, "min": 0, "max": max, "data": [byte, {"type": "value"}]})
}

#[test]
fn one_sysex_value_shown_twice_is_one_command_and_the_second_title_is_named() {
    let pair = |name: &str| dumps(name, 1, dump(1, 10, 100), dump(2, 11, 100));
    let (d, lost) = imported(&desk(vec![pair("ATTACK"), pair("DECAY")]));
    assert_eq!(titles(&commands_of(&d)), ["ATTACK", "ATTACK"]);
    assert!(named_once_at(&lost, "/tiles/1/name"), "{lost:?}");
    assert!(places_under(&lost, "/tiles").is_empty(), "{lost:?}");
    let single = |name: &str| fader(name, 1, dump(1, 10, 100));
    let (d, _) = imported(&desk(vec![single("Level"), single("LEVEL")]));
    assert_eq!(titles(&commands_of(&d)), ["Level"]);
}

#[test]
fn sysex_values_of_another_device_template_range_parameter_or_name_stay_two_commands() {
    let first = fader("Level", 1, dump(1, 10, 100));
    let others = [
        fader("Level", 2, dump(1, 10, 100)),
        fader("Level", 1, dump(1, 12, 100)),
        fader("Level", 1, dump(1, 10, 99)),
        fader("Level", 1, dump(2, 10, 100)),
        fader("Pan", 1, dump(1, 10, 100)),
    ];
    for other in others {
        // The first tile twice shows that what is the same is merged beside what is not.
        let (d, _) = imported(&desk(vec![first.clone(), first.clone(), other.clone()]));
        assert_eq!(commands_of(&d).len(), 2, "{other}: {d}");
    }
}

// ---- one message told apart by its ranges -----------------------------------------------

#[test]
fn presentations_of_a_message_whose_ranges_do_not_touch_are_controls_each_with_its_slice() {
    let tiles = vec![
        fader("Low", 1, ranged(7, 0, 40)),
        fader("Other", 1, ranged(8, 0, 40)),
        fader("High", 1, ranged(7, 90, 127)),
        fader("Middle", 1, ranged(7, 41, 89)),
    ];
    let (d, lost) = imported(&desk(tiles));
    assert_eq!(titles(&entries_of(&d)), ["Low", "Other", "High", "Middle"]);
    assert_eq!(slices(&d), [json!([0, 40]), Value::Null, json!([90, 127]), json!([41, 89])]);
    for e in entries_of(&d) {
        if !e["ways"][0]["slice"].is_null() {
            assert_eq!(e["ways"][0]["slice"], e["ways"][0]["range"], "{d}");
        }
    }
    assert!(places_under(&lost, "/tiles").is_empty(), "{lost:?}");
}

#[test]
fn a_ranged_control_alone_on_its_message_has_no_slice() {
    let (d, _) = imported(&desk(vec![fader("Alone", 1, ranged(7, 0, 40)), fader("Beside", 3, ranged(7, 0, 40))]));
    assert_eq!(slices(&d), [Value::Null, Value::Null]);
}

#[test]
fn a_range_that_touches_that_of_a_kept_control_is_not_written_and_the_loss_names_both_tiles() {
    for (low, high) in [(63, 127), (0, 63), (10, 20), (0, 127)] {
        let (d, lost) = imported(&desk(vec![fader("Filter ON", 1, ranged(60, 0, 63)), fader("Convo Reverb", 1, ranged(60, low, high))]));
        assert_eq!(titles(&entries_of(&d)), ["Filter ON"], "{low}..{high}");
        assert_eq!(slices(&d), [Value::Null], "{low}..{high}");
        let loss = lost.iter().find(|l| l.place == "/tiles/1/values/0/message").unwrap_or_else(|| panic!("{lost:?}"));
        for part in ["/tiles/0", "/tiles/1", "Filter ON", "Convo Reverb"] {
            assert!(loss.reason.contains(part), "{part} is not in: {}", loss.reason);
        }
    }
}

#[test]
fn a_presentation_without_a_range_or_with_a_reversed_one_is_not_written() {
    let cases = [
        (ranged(60, 0, 10), tile_message("cc7", 60)),
        (tile_message("cc7", 60), ranged(60, 64, 127)),
        (ranged(60, 0, 10), ranged(60, 100, 50)),
    ];
    for (first, second) in cases {
        let (d, lost) = imported(&desk(vec![fader("One", 1, first.clone()), fader("Two", 1, second.clone())]));
        assert_eq!(titles(&entries_of(&d)), ["One"], "{first} {second}");
        assert_eq!(slices(&d), [Value::Null], "{first} {second}");
        assert_eq!(places_under(&lost, "/tiles"), ["/tiles/1/values/0/message"], "{first} {second}");
    }
}

#[test]
fn a_range_is_judged_against_the_kept_controls_only() {
    let tiles = vec![fader("A", 1, ranged(60, 0, 10)), fader("B", 1, ranged(60, 5, 20)), fader("C", 1, ranged(60, 15, 30))];
    let (d, lost) = imported(&desk(tiles));
    assert_eq!(titles(&entries_of(&d)), ["A", "C"]);
    assert_eq!(slices(&d), [json!([0, 10]), json!([15, 30])]);
    assert_eq!(places_under(&lost, "/tiles"), ["/tiles/1/values/0/message"]);
}

#[test]
fn the_slices_and_the_losses_of_the_form_of_controls_name_its_controls() {
    let controls = vec![
        control(1, "Low", None, cc7(60), Some((0, 63))),
        control(2, "High", None, cc7(60), Some((64, 127))),
        control(3, "Across", None, cc7(60), Some((60, 70))),
    ];
    let (d, lost) = imported(&preset(&[], controls));
    assert_eq!(titles(&entries_of(&d)), ["Low", "High"]);
    assert_eq!(slices(&d), [json!([0, 63]), json!([64, 127])]);
    let loss = lost.iter().find(|l| l.place == "/controls/2/values/0/message").unwrap_or_else(|| panic!("{lost:?}"));
    for part in ["/controls/0", "/controls/2", "Low", "Across"] {
        assert!(loss.reason.contains(part), "{part} is not in: {}", loss.reason);
    }
}
