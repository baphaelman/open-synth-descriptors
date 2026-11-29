# 0027 — A reading certifies the pieces of a control it writes, and cites its page

## Status

- State: `draft`
- Candidate since: —
- Under the trial: —

## What it changes

The text and the device schema of 0.7: a reading of a control (section 5.3.6) gains three optional keys, `ways`, `values` and `locator`, and its `state` judges only the pieces the reading writes.

## Why

What this brings to the sharing of sounds on devices: each piece of a control that a catalogue certifies (its title, its messages, its range, its named values) says whether it is unchecked, checked on the maker's documentation at a given page, or checked on the device, so whoever shares a sound knows what to trust.

What is wrong without it:

- **The message and the named values.** A reading of a control carries `state`, `firmware`, `source`, `title` and `range` (section 5.3.6 of [0.7](../0.7.md)). It carries neither the ways, which say the message, nor the named values. A catalogue that has checked that a control answers to CC 74, or that the value 2 is "Square", has no place to say it, nor to keep a second account of either beside the first.
- **The page.** A reading names its source by its `id`, and nothing says where in the document the fact stands. "Page 42" can only be written in a note for people, which no program reads. Whoever wants to check the fact searches the whole document.

The need comes from SyntHub, the catalogue service that serves descriptors, whose owner asks for three levels: not checked, checked on the maker's documentation, checked on a device.

## The change

This proposal extends [proposal 0006](0006-a-command-carries-its-readings-each-with-its-state-and-its-firmware.md), as section 5.3.6 of 0.7 states it for a control, and the sources it names (sections 6.6 to 6.8). It depends on no other draft. It changes nothing of a reading of a command.

### The keys of a reading of a control

A reading of a control (an entry of `cc_params` or of `params`) MAY carry, beside the keys of section 5.3.6:

| Key | Form | Says |
|---|---|---|
| `ways` | a list of ways of section 5.3.3, never empty, optional | messages of the control in this reading |
| `values` | a list of `{ value, title }`, never empty, optional | named values of the control in this reading |
| `locator` | an object with `page` or `section`, optional | the place in the document of the `source` where the pieces of this reading are read |

The **pieces** of a reading are `title`, `ways`, `range` and `values`.

**A way of a reading** is judged as a way of its entry: the kinds of MIDI on `cc_params` only, `sysex` on `params` only, `in` and `slice` refused on `params`, the same `ctrlIndex` and the same required `value_bits`, the same rules on `in` against the `contexts` of the device (a `midi_of` file read alone included).

**A named value of a reading** is judged as a named value of its entry: it lies inside the reference scale of the entry, bounds included, when that scale is known.

**What the ways of a reading do not do.** They claim no message: the rule of claims of section 5.3.3 compares them neither with one another nor with the ways of any entry. They change neither the reference scale of the control nor the ways a tool sends by or listens to, which stay those of the entry. An entry with `ways: []` admits a reading that carries ways: the reading gives an account of the message, the entry stays partial, and its reference scale stays its `scale`, else its `range`.

### A reading certifies the pieces it writes

The `state` of a reading judges the pieces the reading writes, and no other piece:

- `title` and `range` each as a whole;
- `ways` way by way;
- `values` value by value.

Writing part of a list says nothing of the rest of the list, nor that the list is complete.

**When a reading covers a piece of the entry.** A way or a named value of the entry is covered by a reading only when the reading writes one equal to it key for key, the notes (keys that start with `_`) aside. The order of the keys does not count; the value of each key is the same JSON value, a list element by element in its order. So a way that writes `"value_bits": 7` differs from the same way without `value_bits`. The `title` of a reading covers the `title` of the entry when the two texts are equal, and its `range` covers the range of the control when it equals the reference scale of the entry.

A written piece that differs is another account, which the `state` of the reading judges. The piece of the entry stays unchecked when no reading writes it. A piece that no reading writes is unchecked.

An example. The entry has two ways and ten named values; one reading is `valid` and writes one way and three values, two of them equal to those of the entry and one different:

```json
{
  "osc": "/oscillator/wave",
  "title": "Wave",
  "ways": [
    { "ctrlType": "cc", "ctrlIndex": [70] },
    { "ctrlType": "nrpn", "ctrlIndex": [1, 32], "value_bits": 14 }
  ],
  "values": [
    { "value": 0, "title": "Sine" },
    { "value": 1, "title": "Triangle" },
    { "value": 2, "title": "Pulse" },
    { "value": 3, "title": "Saw" },
    { "value": 4, "title": "Noise" },
    { "value": 5, "title": "Organ" },
    { "value": 6, "title": "Bell" },
    { "value": 7, "title": "Voice" },
    { "value": 8, "title": "Digital" },
    { "value": 9, "title": "User" }
  ],
  "readings": [
    {
      "state": "valid",
      "firmware": "1.1",
      "source": "bench",
      "ways": [{ "ctrlType": "cc", "ctrlIndex": [70] }],
      "values": [
        { "value": 0, "title": "Sine" },
        { "value": 1, "title": "Triangle" },
        { "value": 2, "title": "Square" }
      ]
    }
  ]
}
```

On firmware 1.1 a tool reads:

| Piece | What the tool reads |
|---|---|
| the CC way of the entry | covered: `valid`, from `bench` |
| the NRPN way of the entry | unchecked |
| the values 0 and 1 of the entry | covered: `valid`, from `bench` |
| the value 2 of the entry, "Pulse" | unchecked |
| the value 2 of the reading, "Square" | another account: `valid`, from `bench` |
| the values 3 to 9 of the entry | unchecked |
| the title and the range of the control | unchecked |
| whether the two lists are complete | not said |

### A reading that writes no piece

A reading that writes none of `title`, `ways`, `range` and `values` stays admitted. It judges the control itself on its firmware and certifies no piece: `valid` or `to-confirm` say what the existence of the control is worth; `refuted` says the control is held as contradicted, and the reading is not offered by default, as in proposal 0006.

On a reading that writes pieces, `refuted` contradicts those pieces only.

**Where this departs from proposal 0006.** Proposal 0006 says of a command or a control: "a reading that names none says it as it stands". It has a reading carry only what two accounts can differ on, and keeps the address of the message on the control. For a control, this proposal changes the three: a reading that names no piece says nothing of the pieces of the entry; a reading may write a piece equal to that of the entry, to certify it; and a reading may write ways. Reason: each piece has to say its own level. Under the sentence of 0006, one reading of three keys would certify the title, the message, the range and the values at once, and a page cited for it would cover pieces nobody read there. A reading of a command says what 0006 and section 5.3.4 say, unchanged.

### What a reader gives

A reader gives the `ways`, the `values` and the `locator` of a reading as written, never merged with those of the entry, and writes them back key for key. For a firmware asked, it chooses the readings by the rule of section 5.3.4. It computes no level.

Only the readings whose `firmware` is the text asked say the level of a piece on that firmware: a piece that none of them writes is unchecked there. The readings that section 5.3.4 gives as a fallback, each with its own firmware, certify nothing on the firmware asked. A `refuted` reading is given only when asked for, so a tool that wants to know what is contradicted asks for the `refuted` readings too.

An example: a range checked on 1.1, and a reading of 1.2 that writes `title` alone.

```json
{
  "osc": "/filter/cutoff",
  "title": "Cutoff",
  "ways": [{ "ctrlType": "cc", "ctrlIndex": [74] }],
  "readings": [
    { "state": "valid", "firmware": "1.1", "source": "bench", "range": [0, 127] },
    { "state": "valid", "firmware": "1.2", "source": "bench", "title": "Cutoff" }
  ]
}
```

On 1.1 the range reads `valid`. On 1.2 the reader gives the second reading alone: the title reads `valid` and the range reads unchecked. On 1.3 it gives both as a fallback, and neither the title nor the range is checked on 1.3.

### Several readings of one piece

Several readings of one firmware may write one piece. The format draws from them no rank and no single level: each says its own by its `state`, the `type` of its source and its `locator`, and a tool shows them all.

- Two `valid` readings, one from the documentation and one from the device: the piece has both levels.
- A `valid` reading and a `refuted` one: the piece is contradicted by one and confirmed by the other. A tool that wants to know it asks for the `refuted` readings too.

A tool does not offer by default the account of a `refuted` reading. A way or a named value of the entry that such a reading writes stays in the entry, and a tool shows it as contradicted.

### The three levels

The three levels are read from `state` and `sources[].type` (section 6.6), with no new term. A level is read piece by piece and firmware by firmware.

| Level | What is read |
|---|---|
| not checked | no reading of the firmware writes the piece, or the reading that writes it is `to-confirm` |
| checked on the maker's documentation | a reading writes the piece, `state` is `valid`, its source is of `type` `vendor-doc`; its `locator` says where |
| checked on the device | a reading writes the piece, `state` is `valid`, its source is of `type` `hardware-verified` |

Other readings add no level. A `valid` reading whose source has another `type` (`hardware-observed`, `contributed`, `community-re`, an extension, any other) says that the service holds the piece as confirmed, on evidence of that kind. A `valid` reading without `source` is the statement of the descriptor itself, with no kind of evidence for the piece. A `refuted` reading says that the piece is held as contradicted. A tool shows each as what it says.

**Not checked.** The only reading is `to-confirm`: the way is not checked, and no reading writes the named value.

```json
{
  "$schema": "https://w3id.org/osd/0.7/device.schema.json",
  "device": { "name": "Example Synth", "osc_prefix": "/example" },
  "sources": [
    { "id": "collection", "type": "contributed", "title": "A collection of controls", "license": "CC0-1.0" }
  ],
  "cc_params": {
    "entries": [
      {
        "osc": "/filter/type",
        "ways": [{ "ctrlType": "cc", "ctrlIndex": [75] }],
        "values": [{ "value": 0, "title": "Low pass" }],
        "readings": [
          {
            "state": "to-confirm",
            "firmware": "unknown",
            "source": "collection",
            "ways": [{ "ctrlType": "cc", "ctrlIndex": [75] }]
          }
        ]
      }
    ]
  }
}
```

**Checked on the maker's documentation.** The way and the value are read at page 42.

```json
{
  "$schema": "https://w3id.org/osd/0.7/device.schema.json",
  "device": { "name": "Example Synth", "osc_prefix": "/example" },
  "sources": [
    { "id": "midi-guide", "type": "vendor-doc", "title": "MIDI implementation", "version": "1.2", "license": "NOASSERTION" }
  ],
  "cc_params": {
    "entries": [
      {
        "osc": "/filter/type",
        "ways": [{ "ctrlType": "cc", "ctrlIndex": [75] }],
        "values": [{ "value": 0, "title": "Low pass" }],
        "readings": [
          {
            "state": "valid",
            "firmware": "1.2",
            "source": "midi-guide",
            "locator": { "page": "42" },
            "ways": [{ "ctrlType": "cc", "ctrlIndex": [75] }],
            "values": [{ "value": 0, "title": "Low pass" }]
          }
        ]
      }
    ]
  }
}
```

**Checked on the device.** The way was tried on the device; the named value is still unchecked.

```json
{
  "$schema": "https://w3id.org/osd/0.7/device.schema.json",
  "device": { "name": "Example Synth", "osc_prefix": "/example" },
  "sources": [
    { "id": "bench", "type": "hardware-verified", "title": "Tests on a unit", "license": "CC0-1.0" }
  ],
  "cc_params": {
    "entries": [
      {
        "osc": "/filter/type",
        "ways": [{ "ctrlType": "cc", "ctrlIndex": [75] }],
        "values": [{ "value": 0, "title": "Low pass" }],
        "readings": [
          {
            "state": "valid",
            "firmware": "1.2",
            "source": "bench",
            "ways": [{ "ctrlType": "cc", "ctrlIndex": [75] }]
          }
        ]
      }
    ]
  }
}
```

### The place in the document: `locator`

`locator` is an optional key of a reading of a control: an object that holds exactly one of the keys `page` and `section`, beside any note.

| Key | Form | Says |
|---|---|---|
| `page` | text, never empty | one page, by the number or the label the document prints on it |
| `section` | text, never empty | one section, as the document prints its number or its heading |

- The text names **one** page or **one** section. A range or a list is not written in it. A reader does not parse the text and does not judge this rule.
- `section` is used only for a document that has no pages. A reader does not judge this rule either.
- A reading that carries `locator` carries `source`: a place is a place in a document.
- The `locator` holds for every piece of the reading. Pieces read on different pages (the message on page 42, the values on page 57, a table that runs over two pages) are written as several readings of the same `state`, `firmware` and `source`, each with its page and the pieces read there. A piece that runs over two pages may be written in both.
- A source gains no key: the document is the source, the place is on the reading that cites it.

```json
{
  "osc": "/amplifier/mode",
  "ways": [{ "ctrlType": "cc", "ctrlIndex": [80] }],
  "values": [
    { "value": 0, "title": "Gate" },
    { "value": 1, "title": "Envelope" },
    { "value": 2, "title": "Drone" }
  ],
  "readings": [
    {
      "state": "valid", "firmware": "1.2", "source": "midi-guide", "locator": { "page": "42" },
      "ways": [{ "ctrlType": "cc", "ctrlIndex": [80] }]
    },
    {
      "state": "valid", "firmware": "1.2", "source": "manual", "locator": { "page": "57" },
      "values": [{ "value": 0, "title": "Gate" }, { "value": 1, "title": "Envelope" }]
    },
    {
      "state": "valid", "firmware": "1.2", "source": "manual", "locator": { "page": "58" },
      "values": [{ "value": 1, "title": "Envelope" }, { "value": 2, "title": "Drone" }]
    }
  ]
}
```

### Four needs of a catalogue

These come from a survey of three instruments of a catalogue (an Elektron Digitakt, an Elektron Octatrack, a Korg microKORG), as the catalogue reported it. Their documents were not read for this draft.

**A fact the source does not give.** A documentation lists control changes and gives no range. No new form is needed: the reading writes no `range`, so it certifies none, and the range reads unchecked. The `range` of a way is optional (section 5.3.3), so the entry writes none either, rather than a `[0, 127]` the documentation does not say. The scale a way without `range` implies by its width stays a rule of the format, not a fact of the source. The format does not tell "nobody checked" from "the source was read and says nothing": see the open points.

**A named value that is received, or transmitted.** A documentation gives, for one control change, the values the device recognises and other values it transmits. No new key is needed on a named value: 0.7 says the direction on a way, with `transmit` and `recognize` (section 5.3.3), and its rule of claims admits two entries on one message when each works on its own side. So the catalogue writes two controls, each with its values and its readings:

```json
{
  "entries": [
    {
      "osc": "/oscillator/wave/sent",
      "ways": [{ "ctrlType": "cc", "ctrlIndex": [77], "transmit": "absolute", "recognize": "none" }],
      "values": [{ "value": 0, "title": "Saw" }, { "value": 64, "title": "Square" }]
    },
    {
      "osc": "/oscillator/wave/received",
      "ways": [{ "ctrlType": "cc", "ctrlIndex": [77], "transmit": "none", "recognize": "absolute" }],
      "values": [{ "value": 0, "title": "Saw" }]
    }
  ]
}
```

A key `transmit` or `recognize` on a named value would give those words a second meaning: on a way they take the words `absolute`, `relative`, `both` and `none`, which say how a value travels and on which side the message is claimed, and a name claims no message. A named value holds one number: an interval of received values ("0 to 42: Saw") has no form in 0.7, and this proposal adds none (open points).

**Two documents of one device.** A MIDI implementation document and an owner's manual are two entries of `sources`, each with its `id`, its `type`, its `title` and, in the key `version` a source of 0.7 keeps, its version. Each reading cites the one it was read in, with its `locator`. The existing mechanism is enough.

```json
{
  "sources": [
    { "id": "midi-guide", "type": "vendor-doc", "title": "MIDI implementation", "version": "1.2", "license": "NOASSERTION" },
    { "id": "manual", "type": "vendor-doc", "title": "Owner's manual", "version": "E2", "license": "NOASSERTION" }
  ]
}
```

**The printed page and the page of the file.** The two may differ (the survey reports a shift of 6 in one manual). `page` is always the number or label **printed** on the page, never the position of the page in a file. It stays the same from one copy of a version of a document to another, while the position depends on the file. So the citation gives one of the two, always the same one, and needs no word to say which.

### The schema

The fragment shows what changes in the device schema of 0.7. `control_reading` gains `ways`, `values`, `locator` and the dependency of `locator` on `source`; a definition `locator` is added; the `readings` of each kind of entry say which ways they take. What 0.7 holds otherwise stays.

```json
{
  "$defs": {
    "locator": {
      "type": "object",
      "description": "The place in the document of the source: one page or one section, as the document prints it.",
      "if": { "type": "object" },
      "then": { "oneOf": [{ "required": ["page"] }, { "required": ["section"] }] },
      "properties": {
        "page": { "type": "string", "minLength": 1 },
        "section": { "type": "string", "minLength": 1 }
      },
      "patternProperties": { "^_": { "description": "A note for people." } },
      "additionalProperties": false
    },
    "control_reading": {
      "properties": {
        "ways": { "type": "array", "minItems": 1 },
        "values": { "$ref": "#/$defs/named_values", "minItems": 1 },
        "locator": { "$ref": "#/$defs/locator" }
      },
      "dependentRequired": { "locator": ["source"] }
    },
    "cc_entry": {
      "properties": {
        "readings": {
          "items": {
            "$ref": "#/$defs/control_reading",
            "properties": { "ways": { "items": { "$ref": "#/$defs/cc_way" } } }
          }
        }
      }
    },
    "param_entry": {
      "properties": {
        "readings": {
          "items": {
            "$ref": "#/$defs/control_reading",
            "properties": { "ways": { "items": { "$ref": "#/$defs/sysex_way" } } }
          }
        }
      }
    }
  }
}
```

If [proposal 0025](0025-a-control-carries-its-possible-meanings.md) enters 0.7, a reading of an entry one of whose meanings has `values` carries no `values`: a reader refuses it, as `UnknownField` at the `values` of the reading. Nothing else of this proposal depends on it.

### What a reader refuses

`R` stands for a reading of a control, `/cc_params/entries/N/readings/K` or `/params/entries/N/readings/K`. The faults of section 5.3.6 stay.

| Fault | At | Kind | Seen by |
|---|---|---|---|
| `ways` that is empty or no list | `R/ways` | `BadValue` | the schema and the reader |
| a way of a wrong form (no object, a `ctrlType` its table does not take, a key its kind does not hold, a missing or wrong number or `value_bits`, `in` or `slice` on `params`) | where the same fault stands in a way of the entry, under `R/ways/J` | as there | the schema and the reader, where the schema judges that fault in a way of an entry |
| a fault of a way that only the reader sees in an entry (a `slice` whose lowest is above its highest, a dimension or a value of `in` the device does not declare) | the same place, under `R/ways/J` | as there | the reader alone |
| `values` that is empty or no list | `R/values` | `BadValue` | the schema and the reader |
| a named value of a wrong form (no object, no `value` or no `title`, a wrong type, an unknown key) | where the same fault stands in the `values` of an entry, under `R/values/J` | as there | the schema and the reader |
| a named value outside the reference scale of the entry | `R/values/J/value` | `BadValue` | the reader alone |
| a `locator` that is no object | `R/locator` | `BadValue` | the schema and the reader |
| a key a `locator` does not define | the key | `UnknownField` | the schema and the reader |
| a `locator` with neither `page` nor `section`, or with both | `R/locator` | `BadValue` | the schema and the reader |
| a `page` or a `section` that is empty or no text | `R/locator/page`, `R/locator/section` | `BadValue` | the schema and the reader |
| `locator` without `source` | `R/source` | `Missing` | the schema and the reader |
| `ways`, `values` or `locator` on a reading of a command | `/commands/N/readings/K/<key>` | `UnknownField` | the schema and the reader |
| these keys in a descriptor of 0.4 to 0.6, in the reading of a control | `/cc_params/entries/N/readings` or `/params/entries/N/readings` | `UnknownField` | the schema of the version and the reader |

A `locator` with several of these faults is refused for the first in the order of the table. A range or a list of pages in `page`, and a `section` cited in a document that has pages, are seen by neither.

### The converter from 0.6

The converter writes no reading, as today, and so no `ways`, `values` or `locator` of a reading. The case `0.7/convert/control-without-readings-stays-as-it-is` holds it; no conversion case is added.

### Cases

To be written at the acceptance, under `conformance/0.7/read/`.

| Case | Content | Verdict |
|---|---|---|
| `control-reading-ways-and-values-accepted` | the entry with two ways and ten values, and its reading | admitted, given and written back as written |
| `control-reading-ways-repeating-another-entry-accepted` | a reading whose way is the message of another entry | admitted: no claim |
| `control-reading-ways-repeated-between-readings-accepted` | two readings that write one way | admitted |
| `control-reading-ways-on-a-control-without-a-way-accepted` | `ways: []` on the entry, a way in the reading | admitted, the entry warned as partial |
| `params-entry-reading-sysex-way-accepted` | a `sysex` way in a reading of `params` | admitted |
| `control-reading-locator-page-accepted` | `locator` with `page`, and a note | admitted |
| `control-reading-locator-section-accepted` | `locator` with `section` | admitted |
| `control-reading-without-a-piece-accepted` | `state`, `firmware`, `source`, `locator` | admitted |
| `control-reading-ways-empty-refused` | `"ways": []` | `BadValue` at `R/ways` |
| `control-reading-ways-not-a-list-refused` | `"ways": {}` | `BadValue` at `R/ways` |
| `control-reading-sysex-way-on-a-control-refused` | `{ "ctrlType": "sysex", "ctrlIndex": [1] }` on `cc_params` | `BadValue` at `R/ways/0/ctrlType` |
| `params-reading-way-with-in-refused` | `in` on a way of a reading of `params` | `UnknownField` at `R/ways/0/in` |
| `control-reading-way-without-value-bits-refused` | an `nrpn` way without `value_bits` | `Missing` at `R/ways/0/value_bits` |
| `control-reading-way-slice-reversed-refused` | `"slice": [9, 1]` | `BadValue` at `R/ways/0/slice`, admitted by the schema |
| `control-reading-values-empty-refused` | `"values": []` | `BadValue` at `R/values` |
| `control-reading-values-not-a-list-refused` | `"values": {}` | `BadValue` at `R/values` |
| `control-reading-value-without-title-refused` | a value without `title` | `Missing` at `R/values/0/title` |
| `control-reading-value-outside-the-scale-refused` | 200 on a 7-bit control | `BadValue` at `R/values/0/value`, admitted by the schema |
| `control-reading-locator-not-an-object-refused` | `"locator": "42"` | `BadValue` at `R/locator` |
| `control-reading-locator-empty-object-refused` | `"locator": {}` | `BadValue` at `R/locator` |
| `control-reading-locator-page-and-section-refused` | both keys | `BadValue` at `R/locator` |
| `control-reading-locator-page-empty-refused` | `"page": ""` | `BadValue` at `R/locator/page` |
| `control-reading-locator-unknown-key-refused` | `page` and `line` | `UnknownField` at `R/locator/line` |
| `control-reading-locator-without-source-refused` | `locator`, no `source` | `Missing` at `R/source` |
| `command-reading-ways-refused` | `ways` on a reading of a command | `UnknownField` at `/commands/0/readings/0/ways` |
| `command-reading-values-refused` | `values` there | `UnknownField` at `/commands/0/readings/0/values` |
| `command-reading-locator-refused` | `locator` there | `UnknownField` at `/commands/0/readings/0/locator` |
| `0.6/read/control-reading-locator-refused` | a descriptor of 0.6 with a reading that has `locator` | `UnknownField` at `/cc_params/entries/0/readings` |

The last name is under `conformance/0.6/read/`, the version of the descriptor it reads.

Where the schema signals a fault at another place than the reader (the object that holds a key it refuses or misses), the case names that place as `schema_pointer`.

### Open points

The owner decides them at the acceptance.

- **Several places in one reading.** A compact form for pieces read in several places. This draft writes one reading per place.
- **A place on a reading of a command.** This draft gives `locator` to the readings of controls only.
- **"The source says nothing".** Whether a reading should say that a source was read and gives no value for a piece, as Wikidata distinguishes a statement of no value from a missing one.
- **An interval of named values.** A name that holds for several values received.
- **A file with pages and no printed number.** What `page` holds then.

## What a reference does

Read for this draft on 2026-11-29, except where the table says otherwise.

| Reference | What it does | Read |
|---|---|---|
| Wikidata, [Help:Sources](https://www.wikidata.org/wiki/Help:Sources) | A reference of a statement names where it is stated and, to help verification, the place: "page(s) (P304), column(s) (P3903), chapter (P792), section, verse, paragraph, or clause (P958)". | At the source, the web page. |
| Wikidata, [Property:P304](https://www.wikidata.org/wiki/Property:P304) | "page(s)", "page number of source referenced for statement", a string. Its format constraint allows a number, a range, a list of numbers and ranges, and words ("cover", "appendix p. B2"). It names "file page" and "file page offset" among its related properties. | At the source, the property page. The two related properties were not read. |
| Wikidata, ranks | A statement is preferred, normal or deprecated; several statements of one property sit side by side. | Not read again: as proposal 0006 reports it, read at the source on 2026-11-24. |
| Citation Style Language, [citation schema](https://raw.githubusercontent.com/citation-style-language/schema/master/schemas/input/csl-citation.json) and [specification](https://docs.citationstyles.org/en/stable/specification.html) | A cited item has `locator`, a text, and `label`, one word of a closed list that includes `page` and `section`. `locator` is "A cite-specific pinpointer within the item", which "Must be accompanied in the input data by a label". `page` is another variable, the range of pages an item covers. | At the source, both. |
| BibTeX, [btxdoc](https://mirrors.ctan.org/biblio/bibtex/base/btxdoc.pdf), version 0.99b | `pages` is a field of the database entry, that is of the work cited: "One or more page numbers or range of numbers, such as 42--111 or 7,41,73--97". It is not a place kept on one citation. | At the source. How LaTeX writes a place on one citation was not read. |

**What OSD takes**: from Wikidata, the place written on the reference of a statement, not on the work, and the page and the section as the two kinds of place; from CSL, the name `locator`, kept on the citation.

**Where the draft departs, and why.**

- **One object, the key naming the kind.** CSL writes a text and a label beside it; Wikidata writes one property per kind. OSD writes `{ "page": … }` or `{ "section": … }`: one structure a schema checks, where the kind cannot be left out.
- **Two kinds only.** A page, or a section for a document without pages, covers the documents asked about. A further kind is a further key.
- **One place per citation.** Wikidata and BibTeX admit a range or a list in the text. Such a text is a small language inside a string, which OSD refuses: one reading cites one place, and several places are several readings.
- **No `pages` on the source.** The field of BibTeX describes the work. A source of OSD is the document; the place belongs to the reading that cites it.

## Objections

None yet.
