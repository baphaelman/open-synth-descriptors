//! A control with possible meanings in the exports and in the imports that add to a base: written
//! as a control with no name and no role of its own, its meanings named in the losses, and the
//! messages of their ways held.

use crate::common::{csv, device_from, entries, resolved, row, source};
use osd_formats::{export, import_into, Format, Loss};
use serde_json::{json, Value};

/// The formats that write the controls of a device.
const WRITING_CONTROLS: [Format; 6] =
    [Format::MidiCsv, Format::ElectraOne, Format::Midnam, Format::OscQuery, Format::Midi2Controllers, Format::Deluge];

const AT: &str = "/cc_params/entries/0/possible_meanings";

fn device(control: &Value) -> osd::Device {
    device_from(
        &json!({
            "$schema": "https://w3id.org/osd/0.7/device.schema.json",
            "role_vocabulary": "1",
            "sources": [{"type": "community-re", "url": "https://example.org/x", "license": "CC0-1.0"}],
            "device": {"name": "Trundler", "vendor": "Lofty", "osc_prefix": "/trundler"},
            "cc_params": {"entries": [control, {"osc": "/volume", "title": "Volume", "ways": [{"ctrlType": "cc", "ctrlIndex": [7]}]}]},
        })
        .to_string(),
    )
}

/// A control with its own values or none, and the meanings given.
fn control(section: Option<&str>, values: Option<Value>, meanings: Value) -> Value {
    let mut c = json!({"osc": "/cc/100", "ways": [{"ctrlType": "cc", "ctrlIndex": [100]}], "possible_meanings": meanings});
    if let Some(s) = section {
        c["section"] = json!(s);
    }
    if let Some(v) = values {
        c["values"] = v;
    }
    c
}

fn meanings() -> Value {
    json!([
        {"title": "Zedalpha", "role": {"parts": [{"part": "filter"}], "setting": "cutoff"}},
        {"title": "Zedbeta", "values": [{"value": 3, "title": "Zedgamma"}], "polarity": "bipolar", "range": [0, 3],
         "ways": [{"ctrlType": "cc", "ctrlIndex": [100]}, {"ctrlType": "nrpn", "ctrlIndex": [1, 99], "value_bits": 14}]}
    ])
}

/// The export of the grouped control against that of the same control without its meanings.
#[track_caller]
fn written_as_the_control_alone(format: Format, section: Option<&str>, values: Option<Value>) {
    let grouped = control(section, values, meanings());
    let mut alone = grouped.clone();
    alone.as_object_mut().unwrap().remove("possible_meanings");
    let got = export(&resolved(device(&grouped)), format).unwrap_or_else(|f| panic!("{format:?}: {f}"));
    let want = export(&resolved(device(&alone)), format).unwrap_or_else(|f| panic!("{format:?}: {f}"));
    assert_eq!(got.value, want.value, "{format:?}");
    for word in ["Zedalpha", "Zedbeta", "Zedgamma"] {
        assert!(!got.value.contains(word), "{format:?} writes {word}:\n{}", got.value);
    }
    let (named, others): (Vec<&Loss>, Vec<&Loss>) = got.lost.iter().partition(|l| l.place == AT);
    assert_eq!(named.len(), 1, "{format:?}: one loss at {AT}: {:?}", got.lost);
    assert!(!named[0].reason.is_empty(), "{format:?}");
    assert_eq!(others, want.lost.iter().collect::<Vec<_>>(), "{format:?}");
}

#[test]
fn each_export_names_a_control_with_possible_meanings_from_its_address_and_loses_the_meanings() {
    for format in WRITING_CONTROLS {
        written_as_the_control_alone(format, None, None);
    }
}

#[test]
fn each_export_writes_the_values_of_the_entry_and_none_of_a_meaning() {
    for format in WRITING_CONTROLS {
        let control = json!([{"value": 0, "title": "Off"}, {"value": 127, "title": "On"}]);
        let mut shared = meanings();
        shared[1].as_object_mut().unwrap().remove("values");
        let grouped = self::control(Some("Filter"), Some(control.clone()), shared);
        let mut alone = grouped.clone();
        alone.as_object_mut().unwrap().remove("possible_meanings");
        let got = export(&resolved(device(&grouped)), format).unwrap_or_else(|f| panic!("{format:?}: {f}"));
        let want = export(&resolved(device(&alone)), format).unwrap_or_else(|f| panic!("{format:?}: {f}"));
        assert_eq!(got.value, want.value, "{format:?}");
        assert!(got.lost.iter().any(|l| l.place == AT), "{format:?}: {:?}", got.lost);
    }
}

#[test]
fn the_controller_list_writes_no_param_path_for_a_control_with_possible_meanings_with_a_path_as_section() {
    let d = device(&control(Some("/Filter/Cutoff"), None, meanings()));
    let out = export(&resolved(d), Format::Midi2Controllers).unwrap();
    let doc: Value = serde_json::from_str(&out.value).unwrap();
    fn controls<'v>(v: &'v Value, out: &mut Vec<&'v Value>) {
        match v {
            Value::Object(o) => {
                if o.contains_key("ctrlType") {
                    out.push(v);
                }
                o.values().for_each(|x| controls(x, out));
            }
            Value::Array(l) => l.iter().for_each(|x| controls(x, out)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    controls(&doc, &mut found);
    let grouped: Vec<&&Value> = found.iter().filter(|c| c["ctrlIndex"] == json!([100])).collect();
    assert!(!grouped.is_empty(), "{}", out.value);
    for c in grouped {
        assert!(c.get("paramPath").is_none(), "{c}");
        assert_eq!(c["title"], "/cc/100", "{c}");
    }
    assert!(out.lost.iter().any(|l| l.place == AT), "{:?}", out.lost);
}

// ---- adding to a base

/// A base with one control whose second meaning reaches an NRPN no way of the control reaches.
fn base(slices: Option<[[i64; 2]; 2]>) -> osd::Device {
    let mut cc = json!({"ctrlType": "cc", "ctrlIndex": [5]});
    let mut nrpn = json!({"ctrlType": "nrpn", "ctrlIndex": [1, 2], "value_bits": 14});
    if let Some([a, b]) = slices {
        cc["slice"] = json!(a);
        nrpn["slice"] = json!(b);
    }
    device(&json!({"osc": "/cc/5", "ways": [cc.clone()], "possible_meanings": [{"title": "A"}, {"title": "B", "ways": [cc, nrpn]}]}))
}

/// The base with one row added: the controls added and the losses; the control of the base keeps
/// its possible meanings.
fn joined(base: osd::Device, cells: &[(&str, &str)]) -> (Vec<osd::CcEntry>, Vec<Loss>) {
    let before = entries(&base);
    let mut all = vec![("manufacturer", "Lofty"), ("device", "Trundler"), ("parameter_name", "Added")];
    all.extend_from_slice(cells);
    let t = import_into(base, &csv(&[row(&all)]), Format::MidiCsv, &source()).unwrap_or_else(|f| panic!("refused: {f:?}"));
    let after = entries(&t.value);
    assert_eq!(after[..before.len()], before[..], "the controls of the base are changed");
    let text = osd::write(&osd::Descriptor::Device(Box::new(t.value.clone())));
    osd::read(&text, osd::Kind::Device).unwrap_or_else(|f| panic!("the reader refuses the result: {f}\n{text}"));
    (after[before.len()..].to_vec(), t.lost)
}

#[test]
fn a_row_on_a_message_of_a_meaning_of_the_base_adds_no_control_and_names_that_way() {
    let (added, lost) = joined(base(None), &[("nrpn_msb", "1"), ("nrpn_lsb", "2")]);
    assert!(added.iter().all(|c| c.ways().is_empty()), "{added:?}");
    let at = lost.iter().find(|l| l.place == "line 2, column nrpn_msb").unwrap_or_else(|| panic!("{lost:?}"));
    assert!(at.reason.contains("/cc_params/entries/0/possible_meanings/1/ways/1"), "{}", at.reason);
}

#[test]
fn a_row_keeps_its_free_message_and_loses_the_one_a_meaning_of_the_base_holds() {
    let (added, lost) = joined(base(None), &[("cc_msb", "74"), ("nrpn_msb", "1"), ("nrpn_lsb", "2")]);
    assert_eq!(added.len(), 1);
    let kinds: Vec<String> = added[0].ways().iter().map(|w| w.ctrl_type.clone()).collect();
    assert_eq!(kinds, ["cc"]);
    assert!(lost.iter().any(|l| l.place == "line 2, column nrpn_msb"), "{lost:?}");
}

#[test]
fn a_row_disjoint_from_the_slice_of_a_way_of_a_meaning_is_added_sliced() {
    let (added, lost) = joined(
        base(Some([[0, 31], [0, 99]])),
        &[("nrpn_msb", "1"), ("nrpn_lsb", "2"), ("nrpn_min_value", "100"), ("nrpn_max_value", "200")],
    );
    assert!(lost.is_empty(), "{lost:?}");
    assert_eq!(added[0].ways()[0].slice, Some([100, 200]));
}
