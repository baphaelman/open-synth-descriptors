//! Toward 0.7, the controls of `cc_params` of 0.4 or 0.5 that claim one message with nothing to
//! separate them become one control with its possible meanings (`spec/0.7.md`, proposal 0025).
//! 0.4 and 0.5 separate controls by their channel alone: no context and no slice exists there.

use crate::convert::free_key;
use crate::device::{claims, known_scale, Claim, Way};
use crate::json::{At, Object};
use crate::{Fault, FaultKind};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

type Entry = Map<String, Value>;

/// Groups the controls of `v`, a device in the form of 0.7 converted entry for entry from the
/// controls `given` of the text given. Two controls that claim a same message on a same side and
/// channel are of one group, as are those a third one joins. Returns, for each control of the
/// result, the place in `given` of the control, or of the first control of its group.
///
/// Refused as `NotConvertible`: a way that claims one number twice (a `cc_lsb` that is the `cc`),
/// and in a group the later of two controls equal in every key and value.
pub(crate) fn group(v: &mut Entry, given: &[Value]) -> Result<Vec<usize>, Fault> {
    let mut taken = other_addresses(v);
    let Some(Value::Object(table)) = v.get_mut("cc_params") else { return Ok(Vec::new()) };
    let channel = table.get("channel").and_then(Value::as_u64);
    let Some(Value::Array(entries)) = table.get_mut("entries") else { return Ok(Vec::new()) };
    let groups = groups_of(entries, channel)?;
    refuse_duplicates(&groups, given)?;
    // The addresses the controls that stay hold, in the table and out of it.
    let grouped: HashSet<usize> = groups.iter().flatten().copied().collect();
    taken.extend(entries.iter().enumerate().filter(|(n, _)| !grouped.contains(n)).filter_map(|(_, e)| address(e)));
    let mut old: Vec<Option<Value>> = std::mem::take(entries).into_iter().map(Some).collect();
    let first_of: HashMap<usize, &Vec<usize>> = groups.iter().filter_map(|g| Some((*g.first()?, g))).collect();
    let mut origin = Vec::new();
    for n in 0..old.len() {
        let entry = match first_of.get(&n) {
            Some(group) => {
                let members = group.iter().filter_map(|m| match old.get_mut(*m)?.take()? {
                    Value::Object(o) => Some(o),
                    _ => None,
                });
                Some(Value::Object(one_control(members.collect(), &mut taken)))
            }
            None => old.get_mut(n).and_then(Option::take),
        };
        if let Some(entry) = entry {
            entries.push(entry);
            origin.push(n);
        }
    }
    Ok(origin)
}

fn address(entry: &Value) -> Option<String> {
    entry.get("osc").and_then(Value::as_str).map(str::to_string)
}

/// The addresses of the routes of the other tables of a device.
fn other_addresses(v: &Entry) -> HashSet<String> {
    let tables = ["params", "triggers"].iter().filter_map(|t| v.get(*t)?.get("entries")?.as_array());
    let commands = v.get("commands").and_then(Value::as_array);
    tables.chain(commands).flatten().filter_map(address).collect()
}

/// The groups of two controls or more, each in the order of the text.
fn groups_of(entries: &[Value], table_channel: Option<u64>) -> Result<Vec<Vec<usize>>, Fault> {
    // Union-find over the controls: each claim, by side, joins its control to the first that made it.
    fn root(parent: &mut [usize], mut n: usize) -> usize {
        while parent[n] != n {
            parent[n] = parent[parent[n]];
            n = parent[n];
        }
        n
    }
    let mut parent: Vec<usize> = (0..entries.len()).collect();
    let mut first: HashMap<(usize, Claim), usize> = HashMap::new();
    for (n, entry) in entries.iter().enumerate() {
        let channel = entry.get("channel").and_then(Value::as_u64).or(table_channel).and_then(|c| u8::try_from(c).ok());
        for way in entry.get("ways").and_then(Value::as_array).into_iter().flatten() {
            let (sides, numbers) = claims(&Way::read(way, &At::Root)?, channel);
            if numbers.iter().enumerate().any(|(i, c)| numbers[..i].contains(c)) {
                let rule = "a way of the control claims one number twice: its cc_lsb is its cc".into();
                return Err(Fault { kind: FaultKind::NotConvertible, file: None, pointer: format!("/cc_params/entries/{n}"), rule });
            }
            for side in (0..2).filter(|s| sides[*s]) {
                for claim in &numbers {
                    let earlier = *first.entry((side, *claim)).or_insert(n);
                    let (a, b) = (root(&mut parent, earlier), root(&mut parent, n));
                    parent[a.max(b)] = a.min(b);
                }
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for n in 0..entries.len() {
        groups.entry(root(&mut parent, n)).or_default().push(n);
    }
    Ok(groups.into_values().filter(|g| g.len() > 1).collect())
}

/// Two controls of a group whose every key and value are equal are no two meanings.
fn refuse_duplicates(groups: &[Vec<usize>], given: &[Value]) -> Result<(), Fault> {
    let duplicates = groups.iter().filter_map(|g| {
        // The first control written a second time, with the control it repeats.
        let mut seen: HashMap<String, usize> = HashMap::new();
        g.iter().find_map(|n| {
            let mut written = given.get(*n)?.clone();
            written.sort_all_objects();
            let earlier = *seen.entry(written.to_string()).or_insert(*n);
            (earlier != *n).then_some((*n, earlier))
        })
    });
    match duplicates.min() {
        Some((later, earlier)) => Err(Fault {
            kind: FaultKind::NotConvertible,
            file: None,
            pointer: format!("/cc_params/entries/{later}"),
            rule: format!(
                "the message is already claimed, as the one the control sends or receives, at /cc_params/entries/{earlier}: the two controls are equal in every key and value, no two meanings"
            ),
        }),
        None => Ok(()),
    }
}

fn ways_of(e: &Entry) -> &[Value] {
    e.get("ways").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default()
}

/// The message of a way: its kind and its numbers.
fn message(way: &Value) -> (Option<&Value>, Option<&Value>) {
    (way.get("ctrlType"), way.get("ctrlIndex"))
}

fn without_range(way: &Value) -> Value {
    let mut way = way.clone();
    if let Some(o) = way.as_object_mut() {
        o.remove("range");
    }
    way
}

/// Whether two lists of ways say the same ways, their ranges aside.
fn same_ways(a: &[Value], b: &[Value]) -> bool {
    a.len() == b.len() && a.iter().all(|w| b.iter().any(|o| without_range(o) == without_range(w)))
}

/// The range of a control: before 0.6 each of its ways holds the same.
fn range_of(e: &Entry) -> Option<&Value> {
    ways_of(e).first().and_then(|w| w.get("range"))
}

/// The one control of the members of a group, in the order of the text. Its ways are the messages
/// every member claims, those of the first member when none is common to all; a meaning whose ways
/// differ writes all its own, as every meaning does when no message is common. A key equal on all
/// members stays on the control, but the role; the others go to each meaning, as the field of that
/// name when a meaning has one, else as a `_` note.
fn one_control(members: Vec<Entry>, taken: &mut HashSet<String>) -> Entry {
    let first = members.first().cloned().unwrap_or_default();
    let shared: Vec<Value> = ways_of(&first).iter().filter(|w| members.iter().all(|m| ways_of(m).iter().any(|o| message(o) == message(w)))).cloned().collect();
    let none_shared = shared.is_empty();
    let mut ways = if none_shared { ways_of(&first).to_vec() } else { shared };
    let ranges_differ = members.iter().any(|m| range_of(m) != range_of(&first));
    if ranges_differ {
        ways = ways.iter().map(without_range).collect();
    }

    // The keys of the members, in the order first met.
    let mut keys: Vec<&str> = Vec::new();
    for key in members.iter().flat_map(Map::keys) {
        if !matches!(key.as_str(), "osc" | "ways" | "title") && !keys.contains(&key.as_str()) {
            keys.push(key);
        }
    }
    let (common, differing): (Vec<&str>, Vec<&str>) = keys.into_iter().partition(|k| *k != "role" && members.iter().all(|m| m.get(*k) == first.get(*k)));

    let mut control = Entry::new();
    control.insert("osc".into(), Value::from(new_address(ways.first(), taken)));
    control.extend(common.iter().filter_map(|k| first.get(*k).map(|v| ((*k).to_string(), v.clone()))));
    let meanings: Vec<Value> = members
        .iter()
        .map(|member| {
            let mut meaning = Entry::new();
            let title = member.get("title").or_else(|| member.get("osc")).cloned().unwrap_or_default();
            meaning.insert("title".into(), title);
            if let Some(osc) = member.get("osc") {
                meaning.insert("_osc".into(), osc.clone());
            }
            if none_shared || !same_ways(ways_of(member), &ways) {
                meaning.insert("ways".into(), Value::Array(ways_of(member).to_vec()));
            } else if let Some(range) = range_of(member).filter(|_| ranges_differ) {
                meaning.insert("range".into(), range.clone());
            }
            for key in &differing {
                let Some(value) = member.get(*key) else { continue };
                let name = match *key {
                    "polarity" | "values" | "role" => (*key).to_string(),
                    note if note.starts_with('_') => free_key(&meaning, note),
                    field => free_key(&meaning, &format!("_{field}")),
                };
                meaning.insert(name, value.clone());
            }
            Value::Object(meaning)
        })
        .collect();
    if let Some(scale) = envelope(&ways, &meanings) {
        control.insert("scale".into(), Value::from(scale.to_vec()));
    }
    control.insert("ways".into(), Value::Array(ways));
    control.insert("possible_meanings".into(), Value::Array(meanings));
    control
}

/// The scale of a control whose meanings write a range the width of its ways does not hold: from
/// the lowest to the highest value of the meanings that have no ways of their own, one without a
/// range counting for that width. `None` when the width holds every range.
fn envelope(ways: &[Value], meanings: &[Value]) -> Option<[i64; 2]> {
    let read: Vec<Way> = ways.iter().filter_map(|w| Way::read(w, &At::Root).ok()).collect();
    let [lo, hi] = known_scale(None, &read)?;
    let bounds = |m: &Value| {
        let range = m.get("range")?.as_array()?;
        let (a, b) = (range.first()?.as_i64()?, range.get(1)?.as_i64()?);
        Some([a.min(b), a.max(b)])
    };
    if meanings.iter().filter_map(bounds).all(|[a, b]| a >= lo && b <= hi) {
        return None;
    }
    let all = meanings.iter().filter(|m| m.get("ways").is_none()).map(|m| bounds(m).unwrap_or([lo, hi]));
    all.reduce(|[a, b], [c, d]| [a.min(c), b.max(d)])
}

/// An address that names no meaning, drawn from the message of `way` (`/cc/100`, `/nrpn/1/60`),
/// numbered from 2 when taken.
fn new_address(way: Option<&Value>, taken: &mut HashSet<String>) -> String {
    let kind = way.and_then(|w| w.get("ctrlType")).and_then(Value::as_str).unwrap_or_default();
    let numbers = way.and_then(|w| w.get("ctrlIndex")).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    // A cc of 14 bits is named by its first number.
    let named = if kind == "cc" { 1 } else { numbers.len() };
    let base = numbers.iter().take(named).fold(format!("/{kind}"), |at, n| format!("{at}/{n}"));
    let mut free = base.clone();
    let mut n = 2;
    while !taken.insert(free.clone()) {
        free = format!("{base}_{n}");
        n += 1;
    }
    free
}
