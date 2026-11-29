//! The possible meanings of a control of `cc_params` (0.7, proposal 0025): what its message may
//! mean when no source says what separates the meanings. A meaning is read after the whole list is
//! judged row by row, as the proposal orders the faults, and written back in the order of its text.

use crate::device::{NamedValues, NamedValuesCodec, Polarity, Way, WayOf};
use crate::json::{closed, keys, list, matching, object, obj, At, Codec, Object, Opt, Pair, Text};
use crate::role::Role;
use crate::{Fault, FaultKind};
use serde_json::{Map, Value};

const TITLE: Text = matching(|s| !s.is_empty(), "that is not empty");

object! {
    /// One of the meanings the message of a control may have (0.7). Every meaning is to be
    /// confirmed, from the sole fact that it stands in the list.
    PossibleMeaning {
        /// The name a person reads of this meaning; never empty.
        "title" title: String = TITLE,
        /// What the control does under this meaning.
        "role" role: Option<Role> = Opt(obj()),
        /// The named values of the control under this meaning.
        "values" values: Option<NamedValues> = Opt(NamedValuesCodec),
        /// Where its values start, when the meanings differ in it.
        "polarity" polarity: Option<Polarity> = Opt(closed()),
        /// Lowest and highest value under this meaning, in the reference scale of the control, when
        /// the meanings differ in it and the meaning has no ways of its own.
        "range" range: Option<[i64; 2]> = Opt(Pair),
        /// The messages that reach the control under this meaning, when the meanings differ in
        /// them: for it, they stand in place of the ways of the control.
        "ways" ways: Option<Vec<Way>> = Opt(list(WayOf { sysex: false })),
    }
    kept {
        /// The keys in the order the text writes them.
        #[doc(hidden)]
        order: Vec<String>
    }
}

/// The list `possible_meanings`: two meanings or more.
pub(crate) struct MeaningsCodec;

impl Codec for MeaningsCodec {
    type T = Vec<PossibleMeaning>;

    fn read(&self, v: &Value, at: &At) -> Result<Self::T, Fault> {
        let items = v.as_array().filter(|a| a.len() >= 2).ok_or_else(|| at.bad("a list of two meanings or more"))?;
        // Each row of the faults is judged on every meaning before the next one.
        let each = |judge: &dyn Fn(&Value, &At) -> Result<(), Fault>| items.iter().enumerate().try_for_each(|(i, m)| judge(m, &At::Index(at, i)));
        each(&|m, at| m.as_object().map(drop).ok_or_else(|| at.bad("an object")))?;
        each(&|m, at| keys(m, at, PossibleMeaning::KEYS).map(drop))?;
        each(&|m, at| match m.get("title") {
            Some(_) => Ok(()),
            None => Err(At::Key(at, "title").fault(FaultKind::Missing, "title is required")),
        })?;
        each(&|m, at| m.get("title").map_or(Ok(()), |t| TITLE.read(t, &At::Key(at, "title")).map(drop)))?;
        each(&|m, at| m.get("role").map_or(Ok(()), |r| Role::read(r, &At::Key(at, "role")).map(drop)))?;
        each(&|m, at| m.get("values").map_or(Ok(()), |l| NamedValuesCodec.read(l, &At::Key(at, "values")).map(drop)))?;
        items
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let mut meaning = PossibleMeaning::read(m, &At::Index(at, i))?;
                meaning.order = m.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
                Ok(meaning)
            })
            .collect()
    }

    fn write(&self, t: &Self::T) -> Option<Value> {
        let written = t.iter().map(|m| {
            let Value::Object(o) = m.write() else { return Value::Null };
            // The keys of the text first, in its order; a key written since follows.
            let mut ordered: Map<String, Value> = m.order.iter().filter_map(|k| o.get(k).map(|v| (k.clone(), v.clone()))).collect();
            for (k, v) in o {
                ordered.entry(k).or_insert(v);
            }
            Value::Object(ordered)
        });
        Some(Value::Array(written.collect()))
    }
}
