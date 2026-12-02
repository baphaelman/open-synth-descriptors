# 0025 — A control carries its possible meanings

## Status

- State: `draft`
- Candidate since: —
- Under the trial: —

Amended on 2026-11-30: a reading and the role of a meaning hold no state of confirmation (the owner: origin stays in the format, state belongs to the service), so no text or example here writes one. The meanings stay to be confirmed, from the sole fact that they stand in the list.

## What it changes

The text and the schemas of 0.7: an entry of `cc_params` gains an optional key, `possible_meanings`, the list of what its message may mean when no source says what separates the meanings. Each meaning says its own (a) `polarity` and `range` and (b) `ways` when they differ. The conversion from 0.4 or 0.5 to 0.7 gathers into one such control the controls that claim one message with nothing to separate them. The text of 0.7 gives it in its section 5.3.9.

## Why

What this brings to the sharing of sounds on devices: a device whose documentation gives one message several meanings is described as it is, without inventing a context and without losing a meaning, so whoever shares a sound or a gesture on it knows what the message may do and that none of it is confirmed.

The documentation of the Sledge gives CC 100 as "Filter release" and as "Amplifier attack". That of the Roland SP-404mkII gives CC 7 to three volumes. In both, nothing says what separates the meanings. About 160 sheets of the catalogue of SyntHub wait for a way to write such a message.

In 0.7 a message is claimed once (section 5.3.3 of [0.7](../0.7.md)): two controls on one message are admitted only when a context separates them. So an author has three writings, and each is wrong: two controls with an invented `in` or `slice`; one control with one of the meanings, the others lost; one control whose `title` holds two names, a text that no program reads as two meanings.

## The change

One message stays one control. The rule of claims of section 5.3.3 of 0.7 does not change and gets no exception. The control carries the list of its possible meanings. When a source later says what separates them, the control splits into ordinary controls.

This proposal depends on no other draft: it stands whether each of them is accepted or refused.

### The key `possible_meanings`

An entry of `cc_params` MAY give `possible_meanings`, a list of two objects or more. Each object is one meaning the message may have:

| Key of a meaning | Form | Says |
|---|---|---|
| `title` | string, required, never empty | the name a person reads of this meaning |
| `role` | a role of 0.7 (`parts`, `setting`), optional | what the control does under this meaning, in the words every device shares |
| `values` | a list of named values of 0.7 (`value`, `title`), optional | the named values of the control under this meaning |
| `polarity` | `unipolar` or `bipolar`, the words of a control, optional | (a) where the values start under this meaning, when the meanings differ in it |
| `range` | `[lowest, highest]`, two integers, optional | (a) the lowest and highest value under this meaning, in the reference scale of the entry, as the `range` of a reading, when the meanings differ in it |
| `ways` | a list of ways of `cc_params`, with `in` and `slice`, optional | (b) the messages that reach the control under this meaning, when the meanings differ in them: for it, they stand in place of the ways of the entry |

A key that starts with `_` is a note for people, as elsewhere. A meaning defines no other key.

A publisher MUST NOT invent a role: a meaning whose role is not known has none. A publisher MUST NOT write two names in one text: two names are two meanings. A reader judges neither rule, since it draws no structure from a string.

The key is named `possible_meanings` and not `meanings`: [draft 0023, a number of a SysEx way](0023-a-sysex-number-carries-its-meaning.md), gives `meanings` to a `sysex` way with another sense, what each number of an address designates.

### A meaning is to be confirmed

Every meaning of the list is to be confirmed, from the sole fact that it stands in the list. No key of state is added to a meaning. A meaning that is established is written as an ordinary control, with its own `title` and `role`.

A meaning carries no `source` key. The sources of the descriptor carry the credit, and the format attributes no meaning to one of them, but through the key of draft 0022 on the role of the meaning, below.

**With [draft 0022, the origin of a role](0022-a-role-says-where-it-comes-from-and-whether-it-is-confirmed.md), if it is accepted.** The `role` of a meaning is then the role of a control of that draft: it takes `origin` and `source`, judged as that draft judges them, given as written and written back. A `source` there credits the role to a source. Neither key confirms the meaning: whatever its role says, the meaning stays to be confirmed. Without that draft, the two keys in the role of a meaning are `UnknownField`.

### One fact in one place

| Field | On an entry that carries `possible_meanings` |
|---|---|
| `title`, `role` | not written: each meaning has its own |
| `title` of a reading | not written: a reading keeps `firmware`, `source` and `range` |
| `values` | the named values common to all the meanings; none when they differ |
| `polarity` | on the entry when it holds for all the meanings; when it differs, in the meanings, and the entry has none |
| `range` | on the ways of the entry when it holds for all the meanings; when it differs, in the meanings, the ways of the entry having none; a meaning with ways of its own writes its range on them |
| `ways` | on the entry, the messages every meaning shares; a meaning whose messages differ writes all its own |
| `osc` and every other field | written on the entry, as on any control, and say what holds for the message whatever its meaning |

**Named values.** Values common to all the meanings are written in `values` of the entry. When they differ, they are written in the meanings, and the entry has none. A meaning without `values`, when another meaning has some, has unknown values, not an absence of values. Each named value of a meaning lies in the reference scale of the entry, bounds included, when that scale is known, as a value of the entry does.

**The ways of a meaning (b).** The messages of the ways of a meaning are claimed as those of the entry. A message that two lists of ways of one control reach (those of the entry, those of a meaning) counts once; within one list, a message is claimed once, as in any control. The rule of claims between two controls does not change: a second control on a message that the ways of the entry or of a meaning reach, with no `in` and no `slice` to separate them, is refused.

**The range of a meaning (a).** A `range` of a meaning is written in the reference scale of the entry, which `scale` or else its ways give: when a meaning needs a value that the width of the ways does not hold, the entry writes `scale`.

**What holds for one meaning only.** A `default`, `value_description`, `step_count`, `expects` or `section` that a source gives for one meaning only, or that differs from one meaning to another, is not written as a field: what a meaning does is said by its `role`. The publisher MAY say it in `notes`, or in a `_` note of the meaning, which no reader draws anything from.

**The address.** `osc` stays required. A publisher MUST write there an address that names none of the meanings; the examples of this draft draw it from the message (`/cc/100`). A reader does not judge this rule.

### An example

The members of a descriptor of an invented device, "Lande", that the key touches:

```json
{
  "role_vocabulary": "1",
  "cc_params": {
    "entries": [
      { "osc": "/cc/100",
        "ways": [{ "ctrlType": "cc", "ctrlIndex": [100] }],
        "notes": "The chart gives a default of 0 under the name Filter release alone.",
        "possible_meanings": [
          { "title": "Filter release",
            "role": { "parts": [{ "part": "filter" }, { "part": "envelope" }], "setting": "release-time" } },
          { "title": "Amplifier attack" }
        ] },
      { "osc": "/cc/20",
        "ways": [{ "ctrlType": "cc", "ctrlIndex": [20] }],
        "possible_meanings": [
          { "title": "Wave", "values": [{ "value": 0, "title": "Saw" }, { "value": 1, "title": "Square" }] },
          { "title": "Octave" }
        ] }
    ]
  }
}
```

The first entry has no `default`: the source gives one under one meaning only. The role of "Amplifier attack" is not written: nothing here establishes it. In the second entry the named values differ: those of "Wave" are in the meaning, the entry has none, and those of "Octave" are unknown.

### The schema

The fragment shows what changes in the device schema of 0.7. It adds the key to `cc_entry`, adds the definitions `possible_meaning` and `meaning_values`, and adds to the `allOf` of the root one condition that requires `role_vocabulary`; what the root held stays. `role` and `cc_way` are the definitions of 0.7. `meaning_values` is the form of `named_values` of 0.7, written apart so that a key another draft adds to `named_values` does not enter a meaning. The definition of an entry of `params` does not change.

```json
{
  "allOf": [
    {
      "if": {
        "required": ["cc_params"],
        "properties": { "cc_params": {
          "type": "object",
          "required": ["entries"],
          "properties": { "entries": { "type": "array", "contains": {
            "type": "object",
            "required": ["possible_meanings"],
            "properties": { "possible_meanings": { "type": "array", "contains": { "type": "object", "required": ["role"] } } }
          } } }
        } }
      },
      "then": { "required": ["role_vocabulary"] }
    }
  ],
  "$defs": {
    "cc_entry": {
      "properties": {
        "possible_meanings": { "type": "array", "minItems": 2, "items": { "$ref": "#/$defs/possible_meaning" } }
      },
      "allOf": [
        {
          "if": { "required": ["possible_meanings"] },
          "then": { "properties": {
            "title": false,
            "role": false,
            "readings": { "items": { "properties": { "title": false } } }
          } }
        },
        {
          "if": {
            "required": ["possible_meanings"],
            "properties": { "possible_meanings": { "type": "array", "contains": { "type": "object", "required": ["values"] } } }
          },
          "then": { "properties": { "values": false } }
        }
      ]
    },
    "possible_meaning": {
      "type": "object",
      "required": ["title"],
      "additionalProperties": false,
      "patternProperties": { "^_": true },
      "properties": {
        "title": { "type": "string", "minLength": 1 },
        "role": { "$ref": "#/$defs/role" },
        "values": { "$ref": "#/$defs/meaning_values" },
        "polarity": { "enum": ["unipolar", "bipolar"] },
        "range": { "type": "array", "items": { "type": "integer" }, "minItems": 2, "maxItems": 2 },
        "ways": { "type": "array", "items": { "$ref": "#/$defs/cc_way" } }
      }
    },
    "meaning_values": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["value", "title"],
        "additionalProperties": false,
        "patternProperties": { "^_": true },
        "properties": { "value": { "type": "integer" }, "title": { "type": "string" } }
      }
    }
  }
}
```

### The role of a meaning and the vocabulary

The `role` of a meaning requires `role_vocabulary` as the role of a control does, even when it is the only role of the descriptor: without it, `Missing` at `/role_vocabulary`. Its terms are judged against that state as those of the role of a control are, with the same kind of fault, under the pointer of the role of the meaning. A file with `midi_of` follows the rules of the roles of 0.7: it may name the state its own roles are written with (23.9), the roles of its meanings included, and a state other than its target's is refused (23.35).

### What a reader and a tool do

A reader gives `possible_meanings` in the order written and writes it back. It draws no rank from that order and chooses no meaning. It never gives the `title` or the `role` of a meaning as that of the control.

| Matter | What happens to a control that carries `possible_meanings` |
|---|---|
| its `paramPath` | none, whatever the roles of its meanings |
| the settings of a sound and their comparison (section 12.2 of 0.7) | it is left out, since it has no role of its own |
| a tool that shows it | shows every meaning, and says that none is confirmed |
| its messages | claimed and ordered as those of any control; a tool sends and listens by its ways |
| a place of a sound transfer that names it | admitted, judged and kept as any place (sections 12.1 and 12.2 of 0.7); it gives no setting |
| a value that a sound writes at its address (`content.settings`) | kept as written; it is a value of the message under no one meaning |
| a file with `midi_of` | may write such a control, judged as one of its own routes |
| a file with `midi_of` that writes a route at its address | its route wins and replaces the entry whole, meanings included (23.7): an ordinary control may replace it, and it may replace an ordinary control; no meaning is merged |

**With [draft 0020, a term on a named value](0020-a-named-value-carries-a-term-of-the-vocabulary.md), and [draft 0021, the meaning of a source or destination of modulation](0021-a-source-or-destination-of-modulation-carries-its-meaning.md), where either is accepted.** Their fields `term`, `source` and `destination` on a named value are read against the role of the control, which this control has not. On a value of the entry, each draws the fault its draft gives a control with no role: `Missing` at the `role` of the entry. On a value of a meaning, each is `UnknownField` at its key. A tool takes the control neither for a selector nor for a part of a route, whatever the roles of its meanings. This proposal depends on neither draft.

### What a reader refuses

`E` stands for `/cc_params/entries/N`, `M` for `E/possible_meanings/I` and `R` for `M/role`. The faults of an entry under 0.7 stay. Those below are judged in the order of the table, and within a row at the earliest meaning.

| Fault | At | Kind | Seen by |
|---|---|---|---|
| `possible_meanings` that is no list, or holds fewer than two meanings | `E/possible_meanings` | `BadValue` | the schema and the reader |
| a meaning that is no object | `M` | `BadValue` | the schema and the reader |
| a key a meaning does not define (`state`, `source`, `default`, `expects`, `value_description`, `section`) | the key | `UnknownField` | the schema and the reader |
| a meaning without `title` | `M/title` | `Missing` | the schema and the reader |
| a `title` that is empty or no string | `M/title` | `BadValue` | the schema and the reader |
| a role of a wrong form | where 0.7 places the same fault in the role of a control, under `R` | as in 0.7 | the schema and the reader |
| `values` of a meaning of a wrong form | where 0.7 places the same fault in the `values` of an entry, under `M/values` | as in 0.7 | the schema and the reader |
| `polarity`, `range` or `ways` of a meaning of a wrong form | where 0.7 places the same fault in the same field of a control or of a way, under `M` | as in 0.7 | the schema and the reader |
| a role in a meaning, in a descriptor without `role_vocabulary` | `/role_vocabulary` | `Missing` | the schema and the reader |
| a part that the state does not hold | `R/parts/J/part` | `BadValue` | the reader |
| a part that does not stand where it is written | `R/parts/J` | `BadValue` | the reader |
| a setting that the state does not hold | `R/setting` | `BadValue` | the reader |
| a setting that does not apply to the last part | `R` | `BadValue` | the reader |
| a named value of a meaning outside the reference scale | `M/values/J/value` | `BadValue` | the reader |
| a bound of the `range` of a meaning outside the reference scale | `M/range` | `BadValue` | the reader |
| `title` on the entry beside the list | `E/title` | `UnknownField` | the schema and the reader |
| `role` on the entry beside the list | `E/role` | `UnknownField` | the schema and the reader |
| `title` in a reading of the entry | `E/readings/K/title` | `UnknownField` | the schema and the reader |
| `values` on the entry, an empty list included, when a meaning has `values` | `E/values` | `UnknownField` | the schema and the reader |
| `possible_meanings` on an entry of `params` | `/params/entries/N/possible_meanings` | `UnknownField` | the schema and the reader |
| `possible_meanings` in a descriptor of 0.6 or earlier | the key, in `cc_params` or `params` | `UnknownField` | the schema of that version and the reader |
| a second claim of a message between two controls, one with a list, that nothing separates | the later way, `E/ways/J` or `M/ways/J` | `BadValue` | the reader |

The schema does not judge the terms against the vocabulary, a value against the scale or the claims of the messages: those are the reader's alone. No one judges the rules on the address, on two names in one text and on an invented role.

### Cases

Each row is a descriptor of 0.7 that names `"role_vocabulary": "1"`, has no `midi_of`, and has one entry of `cc_params`, at `/cc/100`, with the way `{ "ctrlType": "cc", "ctrlIndex": [100] }` and the members of the row, unless the row says otherwise. `A` stands for `{ "title": "Filter release" }`, `B` for `{ "title": "Amplifier attack" }`, `P` for `"possible_meanings": [A, B]`, `F` for `"parts": [{ "part": "filter" }], "setting": "cutoff"`, and `E` for `/cc_params/entries/0`.

| Case | Members of the entry | Verdict |
|---|---|---|
| two meanings, no `role_vocabulary` | `P`, in a descriptor without `role_vocabulary` | admitted |
| a role on one meaning | `"possible_meanings": [{ "title": "Cutoff", "role": { F } }, B]` | admitted |
| common values | `P`, `"values": [{ "value": 0, "title": "Off" }]` | admitted |
| values in one meaning | `"possible_meanings": [{ "title": "Wave", "values": [{ "value": 0, "title": "Saw" }] }, B]` | admitted |
| a reading without title | `P`, `"readings": [{ "firmware": "1.0" }]` | admitted |
| no way | `P`, `"ways": []` | admitted, warned as any entry with no way |
| one meaning | `"possible_meanings": [A]` | `BadValue` at `E/possible_meanings` |
| a string | `"possible_meanings": "Filter release"` | `BadValue` at `E/possible_meanings` |
| a meaning that is a string | `"possible_meanings": [A, "Amplifier attack"]` | `BadValue` at `E/possible_meanings/1` |
| a state on a meaning | `"possible_meanings": [A, { "title": "Amplifier attack", "state": "valid" }]` | `UnknownField` at `E/possible_meanings/1/state` |
| no title | `"possible_meanings": [A, {}]` | `Missing` at `E/possible_meanings/1/title` |
| an empty title | `"possible_meanings": [A, { "title": "" }]` | `BadValue` at `E/possible_meanings/1/title` |
| a role without setting | `"possible_meanings": [{ "title": "Cutoff", "role": { "parts": [{ "part": "filter" }] } }, B]` | `Missing` at `E/possible_meanings/0/role/setting` |
| a value without title | `"possible_meanings": [{ "title": "Wave", "values": [{ "value": 0 }] }, B]` | `Missing` at `E/possible_meanings/0/values/0/title` |
| the only role, no `role_vocabulary` | `"possible_meanings": [{ "title": "Cutoff", "role": { F } }, B]`, in a descriptor without `role_vocabulary` | `Missing` at `/role_vocabulary` |
| an unknown part | `"possible_meanings": [{ "title": "Cutoff", "role": { "parts": [{ "part": "nowhere" }], "setting": "cutoff" } }, B]` | `BadValue` at `E/possible_meanings/0/role/parts/0/part` |
| a value outside the scale | `"possible_meanings": [{ "title": "Wave", "values": [{ "value": 200, "title": "Saw" }] }, B]` | `BadValue` at `E/possible_meanings/0/values/0/value` |
| a title on the entry | `P`, `"title": "Release"` | `UnknownField` at `E/title` |
| a role on the entry | `P`, `"role": { F }` | `UnknownField` at `E/role` |
| a title in a reading | `P`, `"readings": [{ "firmware": "1.0", "title": "Release" }]` | `UnknownField` at `E/readings/0/title` |
| values in both places | `"values": []`, `"possible_meanings": [{ "title": "Wave", "values": [] }, B]` | `UnknownField` at `E/values` |
| the key on `params`, an entry otherwise valid | `P` | `UnknownField` at `/params/entries/0/possible_meanings` |
| a descriptor of 0.6 | `P` | `UnknownField` at `E/possible_meanings` |
| meanings that differ in polarity | `"possible_meanings": [{ "title": "Filter release", "polarity": "unipolar" }, { "title": "Amplifier attack", "polarity": "bipolar" }]` | admitted |
| meanings that differ in range | `"possible_meanings": [{ "title": "Filter release", "range": [0, 63] }, { "title": "Amplifier attack", "range": [0, 127] }]` | admitted |
| a meaning with ways of its own | `"possible_meanings": [{ "title": "Filter release", "ways": [{ "ctrlType": "cc", "ctrlIndex": [100] }, { "ctrlType": "nrpn", "ctrlIndex": [1, 60], "value_bits": 14 }] }, B]` | admitted |
| a polarity of another word | `"possible_meanings": [A, { "title": "Amplifier attack", "polarity": "centered" }]` | `BadValue` at `E/possible_meanings/1/polarity` |
| a range of one number | `"possible_meanings": [A, { "title": "Amplifier attack", "range": [0] }]` | `BadValue` at `E/possible_meanings/1/range` |
| ways that are no list | `"possible_meanings": [A, { "title": "Amplifier attack", "ways": "cc" }]` | `BadValue` at `E/possible_meanings/1/ways` |
| a second entry, at another address, on the same way, with no `in` and no `slice`; the first has `P` | the second has a `title` | `BadValue` at `/cc_params/entries/1/ways/0` |
| the same two entries, the second with `P` too | `P` | `BadValue` at `/cc_params/entries/1/ways/0` |

### Before and after the source gives the context

Before, on "Lande", one control:

```json
{ "cc_params": { "entries": [
  { "osc": "/cc/100",
    "ways": [{ "ctrlType": "cc", "ctrlIndex": [100] }],
    "possible_meanings": [{ "title": "Filter release" }, { "title": "Amplifier attack" }] }
] } }
```

After, a source says that the mode of the device separates them: two ordinary controls, each with its address, its `title` and its `role`, admitted by the rule of claims because the two sets of `mode` have nothing in common.

```json
{ "role_vocabulary": "1",
  "contexts": { "mode": { "values": [{ "id": "filter" }, { "id": "amp" }] } },
  "cc_params": { "entries": [
    { "osc": "/filter/envelope/release", "title": "Filter release",
      "role": { "parts": [{ "part": "filter" }, { "part": "envelope" }], "setting": "release-time" },
      "ways": [{ "ctrlType": "cc", "ctrlIndex": [100], "in": { "mode": "filter" } }] },
    { "osc": "/amplifier/envelope/attack", "title": "Amplifier attack",
      "role": { "parts": [{ "part": "amplifier" }, { "part": "envelope" }], "setting": "attack-time" },
      "ways": [{ "ctrlType": "cc", "ctrlIndex": [100], "in": { "mode": "amp" } }] }
  ] } }
```

A source that says the value separates them is written the same way with `slice`, as `[0, 63]` and `[64, 127]`.

**The replaced address.** The format ties `/cc/100` to neither new control, and no reader rewrites what names it:

- a value that a sound writes at `/cc/100` stays as written, and names no control of the new description;
- a place of a sound transfer names an entry by its JSON pointer, so the publisher rewrites every pointer that the split moves, and writes the places it knows for each new control;
- a file with `midi_of` that wrote a route at `/cc/100` no longer replaces a route of its target: its route is added, and is refused when it claims the message together with one of the new controls (section 5.3.3 of 0.7);
- a file with `midi_of` that splits a control of its target cannot remove the target's route: it replaces it only by writing one of its new controls at `/cc/100` (23.7). It declares no `contexts` of its own in a resolution (23.9), so it separates by `slice` or by the dimensions of its target.

### The converters

**From 0.4 or 0.5 to 0.7.** A source of 0.4 or 0.5 separates two controls by their channel alone, and its reader admits two controls on one message, which 0.7 refuses. The converter writes them as one control with possible meanings, at the place of the first, as section 5.3.9 of 0.7 says: its ways are the messages every control claims, its address is drawn from the first of them, each control is one meaning, in the order of the text, and no key of a source is lost, one that a meaning has no field for being kept in a `_` note. Two controls equal in every key and value are no two meanings and stay refused.

**From 0.6.** A converter from 0.6 adds nothing: a text of 0.6 claims each message once. No converter cuts a `title` into several meanings.

**What names a source address** is not rewritten, as when a control splits (above): a value a sound writes there names no control, and a route of a file with `midi_of` there is added beside the new control.

A converter to a format without the key (0.6 and earlier, the controller list of MIDI 2.0 Property Exchange, MIDNAM, OSCQuery) writes such a control, where it writes controls, with no `paramPath` and no role. This draft does not lift the rule of section 7 of 0.7 that a converter of OSD carries a descriptor forward only: what is said of 0.6 and earlier binds a tool that writes them all the same.

- Where the format names a control, the name comes from the address of the entry, never from the title of a meaning nor from the union of the titles. The address is taken, and not the section, because only the address is under a rule that it names no meaning. A `section` is written only where the format carries it as a section, never as a `paramPath`.
- The `values` of the entry are written as those of any control. The `values` of a meaning are not written.
- It names in its losses each `possible_meanings`, at its pointer.

### Open points

The owner decides them at the acceptance.

- The key on an entry of `params`. 0.7 gives `in`, `slice` and its rule of claims to `cc_params` only, so a control of `params` with several meanings could not split into controls separated by a context. The extension waits for contexts there.
- A refuted meaning: no key says that a source contradicts one. Its publisher can remove it, which does not keep it from being proposed again; a list left with one meaning is no list, and that meaning is then written as an ordinary control only if it is established.
- A source per meaning.
- A `default`, `value_description`, `step_count`, `expects` or `scale` per meaning.
- A field of another draft on a named value of a meaning, such as the `term` of draft 0020.
- A link from the address of a split control to the controls that replace it.

## What a reference does

Both references were read for this draft on 2026-11-28, at their source, in the corpus of MIDI standards `midi-norms`: the documents of the MIDI Association and the DTD.

| Reference | What it does of the need | Read |
|---|---|---|
| MIDI 2.0 Property Exchange, controller resources (M2-117-UM v1.0, 2023-06-15, and v1.0.1, 2024-11-15), `AllCtrlList` and `ChCtrlList` | "Supported Active Controller Messages shall not be listed more than once, even if the controller is routed to multiple destinations except where the transmit and recognize Active Controller Message differs." The object of a controller has one `title`, required, "pertaining to the effect of recognized messages or the physical interface generating messages", and at most one `paramPath`, a JSON Pointer for "the grouping and display". The two objects that one message may have say what the device transmits and what it recognises (sections 2.1.3 and 3.1.3). The table of the object, as read, has no property for a second meaning. | At the source: the sentence in both versions; the table and the section 2.1.3 in a text extract of v1.0 and the layout text of v1.0.1. |
| MIDNAM (`MIDINameDocument10.dtd`, version 1.0, 19 January 2003) | A `ControlNameList` holds `Control` elements, each with a `Type`, a `Number` and one `Name`. A `ChannelNameSet` and a `Patch` each may hold such a list or refer to one by name (`UsesControlNameList`), and name sets are assigned to channels (`ChannelNameSetAssignments`, in a device mode or in a patch). So one number takes two names through two lists chosen by a name set or by a patch, that is by a context. The DTD does not say whether two `Control` of one list may share a type and a number, nor what a reader would do then. | At the source, the DTD. No other text of MIDNAM was read. |

**What OSD takes**: from Property Exchange, one message listed once, which is the rule of claims of 0.7; from MIDNAM, that two names of one number are told apart by a context, which `in` and `slice` write once a source gives it.

**Where the draft departs, and why.**

- **One control with several meanings.** Property Exchange gives a listed message one `title` and at most one `paramPath`, and the DTD gives a `Control` one `Name`. A device that describes itself, or the author of its list, knows what its message does in the state it is in. OSD describes devices from documents, which may give several meanings and not say what separates them. Choosing one loses the others, and inventing a context states what no source says. So the control keeps them all, each to be confirmed.
- **No `paramPath` for it.** Neither reference says what such a control is called. A path drawn from one meaning would assert it.

## Objections

None yet.
