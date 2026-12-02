# 0006 — A command carries its readings, each with its firmware and its source

## Status

- State: `draft`
- Candidate since: —
- Under the trial: —

Amended on 2026-11-25 with the precisions the building of 0.7 brought to the `range` and the keys of a control's reading. This change of a `candidate` text puts it back to `draft` ([PROCESS.md](../PROCESS.md), section 2): the delay of 14 days starts again the day it enters `candidate` again.

Amended on 2026-11-28 to say which sources judge the `source` of a reading, as section 5.3.4 of 0.7 now says it, and that a `source` is never empty, refused in the file that writes it.

Amended on 2026-11-30: the owner decided that what is origin stays in the format and what is state belongs to the service. A reading holds no `state`: the three ranks, the closed list of words and the order they gave are gone, a reading reports what its `source` gives, and the reader gives the readings in the order written. The cases `reading-state-accepted`, `reading-state-outside-the-three-refused` and their two siblings on a control are renamed (below).

Amended with proposal 0008: the human name of a source is its `title`, as 0008 says of every source. Where this text writes `_sources`, 0008 renames it `sources`; the rest of this text is unchanged.

This proposal decides nothing until it is accepted. Every choice below is a recommendation; the questions that belong to the owner are listed apart, in the last section.

## What it changes

The version 0.7: the device schema (`schemas/0.7/device.schema.json`) and the text of 0.7 gain one optional field, `readings`, on a command (an entry of `commands`) and on a control (an entry of `cc_params` or of `params`), with the same form, and one field of an entry of `_sources`, `id`. The converter 0.6 to 0.7 gains no rule: it writes no `readings`. Nothing of 0.6 or 0.6.1 changes.

## Why

What this brings to the sharing of sounds on devices: a descriptor says which source reports each of its facts, and on which firmware; and it keeps two contradictory readings of one command or one control side by side, so that a tool knows where each comes from and nothing found is lost.

What is wrong without it: the text of 0.6 says "a device file describes one device from one source" and "a key that starts with `_` is a note for people" (`spec/0.6.md`, section 4). The only provenance (`_sources[]`, with its `firmware`) is a note a program does not read, and it covers the whole descriptor. No field says, for one command or one control, which source gave it and on which firmware. A catalogue that holds two accounts of one command or control (a title or a range that differ) must choose one and drop the other, or publish a second descriptor for the same device and firmware.

The need comes from SyntHub, the catalogue service that serves descriptors. Its owner decided there (2026-11-24) that two readings of one command go side by side in one descriptor, never a second descriptor for one device and firmware. What a service holds of a reading, and the threshold by which it judges one, stay with the service and are no part of the format.

## The change

### Where a reading lives

A command of `commands` and a control (an entry of `cc_params` or of `params`) MAY each carry `readings`, a non-empty array, with the same form on both. What a reading covers is a command or a control, never the descriptor as a whole. A reading is an object:

| Field | Type | Says |
|---|---|---|
| `firmware` | text, required | the firmware this reading holds for, written as `_sources[].firmware` is written; `unknown` when it is not known |
| `source` | text, optional | the `id` of an entry of `_sources` that gave the reading |
| `title` | text, optional | the title of the command or control in this reading (the field is `title`, as in proposal 0007) |
| `args` | array of `arg`, optional, on a command only | the arguments (with their ranges) of the command in this reading; a reading of a control has none |
| `range` | `[lowest, highest]`, two integers, optional, on a control | the range of the control in this reading |

A reading carries only what two accounts of one command or control can differ on (its title, its arguments or its range). What does not differ (the address of the message, the section) stays on the command or control, once. When a command or control has `readings`, a `title`, `args` or range of a reading replaces, for that reading, the one of the command or control; a reading that names none says it as it stands.

**The range of a reading of a control** is a pair `[lowest, highest]` of integers, the form of the `range` of 0.6. It is written in the reference scale of the control (proposal 0009): the control's `scale`, else the scale of its most precise way, or, for a control with no way, its `range`. It lies inside that scale, bounds included, its lowest not above its highest: a reader MUST refuse a range outside the scale, or with its lowest above its highest, as `BadValue` at the `range` of the reading. The range is compared with nothing when the reference scale is not known, as `default` is: a `params` entry whose ways give none, and an entry with no way that has neither `scale` nor `range`. A firmware that produces a wider range than the scale is written by making the control's `scale` that wide, never by a range outside it.

`args` is a key of a command's reading: on a reading of a control a reader MUST refuse it, as `UnknownField`.

`readings` is a field read by a program, on a command and on a control: it does not start with `_` and is not a `notes`. A reader MUST refuse an unknown key of a reading, as `UnknownField`.

### What a reading says

A reading reports, for its `firmware`, what its `source` gives: the pieces it writes (its title, its arguments or its range), at the place its `locator` names when it has one ([proposal 0027](0027-a-reading-certifies-the-pieces-it-writes-and-cites-its-page.md)). A reading that writes no piece says that its source, or without a `source` the descriptor, reports the command or control on that firmware.

The format gives a reading no rank and no degree of confidence. Two readings of one firmware that contradict each other are two accounts, and the format says neither of them is right: the order they are written in carries no preference and no confidence, the first given is not the best, and a tool that shows them shows each with its source. The format does not mark a reading as contradicted: what a service holds of it, and whether to publish it, stay with that service. A note (a key that starts with `_`) is read by no program.

### How a reading names its firmware and its source

`firmware` is a copy of the text of `_sources[].firmware`, not a reference to it: a reading holds for a firmware, and the source that gave it may document another. `source` names the entry of `_sources` that gave the reading, by its `id` and not by its place, so that reordering `_sources` breaks nothing and the credit and the licence (`_sources[].license`) stay where the format already puts them. Each entry of `_sources` gains a short field `id`, an identifier the reader checks. The `id`s are unique across the union of the sources of a file with `midi_of` and those of its target (the union of `spec/0.6.md`, section 23, "A file with `midi_of`"); a reader MUST refuse a duplicate, as `BadValue`, the error this text already gives to an unknown `source`. The `source` of a reading MUST name one of these `id`s, in the set that depends on how the file is read (the rule below). The two fields of a reading have two meanings: `firmware` says where the reading holds, `source` says where it comes from. `source` stays optional: a reading without `source` is the statement of the descriptor itself, credited by the `_sources` of the descriptor taken together and attributed to none of them.

**Which sources judge the `source`** (section 5.3.4 of 0.7, where `_sources` is written `sources` and the credit of the targets `midi_of_sources`). In a resolution, a file without `midi_of`, the end of a `midi_of` chain included, is first judged on its own text: the `source` of each of its readings, kept or discarded, names an `id` of its own `sources` or `midi_of_sources`, else a reader refuses it, as `BadValue`, in that file. For the readings of the files with `midi_of`, a reader judges the non-empty `source` of each such reading the joined device keeps against the `id`s of the `sources` and `midi_of_sources` written in the file asked for and its targets, without the sources the resolution adds from profiles, and refuses one that names none, as `BadValue`, in the file asked for; one the join discards is not judged. In a file without `midi_of` read without being resolved, the `source` MUST be an `id` of an entry of its `sources` or `midi_of_sources`, an entry that carries `profile` included. A reader MUST NOT refuse a `midi_of` file read alone for a non-empty `source` of a reading: the resolution judges it.

**A `source` is never empty** (sections 5.3.4 and 5.3.6 of 0.7). A reader refuses an empty `source` of a reading, of a command or of a control, as `BadValue`, in the file that writes it, at the pointer of that `source` in that file, in reading it and so before any join, a `midi_of` file included, whether a join would have kept or discarded the reading.

**No reserved `id`.** The format reserves no `id` for a source. A publisher that does not reveal where it took a fact cites itself: the entry of `_sources` that a reading names is the publisher (its title, its type, its licence). The provenance upstream stays with the publisher, outside the descriptor, as an editor keeps their notes; the format never carries it.

The rule of credit ("every descriptor names its sources and their licence") holds as it is: attribution is said per reading of a command or of a control, and every reading is either credited by the entry of `_sources` it names, or is the statement of the descriptor, credited by its `_sources`. No reading is left uncredited, and the rule has no exception.

`readings` leaves the notes: it is the first field of a command or a control that a program reads and that holds provenance. `_sources` itself stays a note for people, except its `id`, which a program reads; the rest of a source is not read by a program.

### Two readings of one command, side by side

```json
{
  "title": "Filter cutoff",
  "section": "Filter",
  "readings": [
    { "firmware": "1.2", "source": "manual", "title": "Filter cutoff", "args": [{ "name": "value", "type": "int", "min": 0, "max": 127 }] },
    { "firmware": "1.3", "source": "synthhub", "title": "Cutoff",       "args": [{ "name": "value", "type": "int", "min": 0, "max": 255 }] }
  ]
}
```

with, in `_sources`, the entries `{ "id": "manual", … }` and `{ "id": "synthhub", "title": "SyntHub collection", "type": "community-re", "license": "CC-BY-SA-4.0", "firmware": "1.3" }`: the second reading cites the publisher itself, which does not say where it took the fact.

There is one command, one descriptor, one device; the two readings sit in it, each with its firmware and its source. A control of `cc_params` or `params` carries its readings the same way, with its range in place of `args`. Two readings may share a firmware (two accounts on the same firmware that disagree); the format keeps both.

### How a reader picks a reading

The reader picks by firmware only; beyond that the choice is the tool's. The rule: for a firmware asked, the readings whose `firmware` is the same text, in the order written. When there is none, the reader returns all the readings of the command, in the order written, none chosen, each with its firmware and its source: the format does not say a reading of 1.2 holds on 1.3, since firmwares are free text (`spec/0.6.md` section 14: a reader MUST NOT refuse the `version` of a firmware for its form).

Reason: choosing between two contradictory readings is a judgement on the data, and the data is the catalogue's.

A figure: a command with the two readings above. A tool on firmware 1.2 receives the first. On 1.3 it receives the second. On 1.4, a firmware with no reading, it receives both, neither chosen, each with its firmware and source. On `unknown` it receives the readings whose `firmware` is `unknown`, and if none, both again.

### What becomes of a 0.6 descriptor read as 0.7

The converter writes a 0.6 command as it is, with no `readings`: a command without `readings` is one reading, its own. This keeps every 0.6 descriptor readable and valid as 0.7 without inventing a fact the descriptor never held. The converter writes no reading it does not find.

### The cases of conformance, as they would be written

Under `conformance/0.7/read/`, each with its input and its expected verdict:

1. `reading-accepted` — a device descriptor of 0.7 with a command whose `readings` has one entry `{firmware: "1.2"}`. Verdict: accepted; the reader returns the firmware `1.2`.
2. `reading-state-refused` — the same descriptor with a key `state`, whatever its value. Verdict: refused as `UnknownField`, at the pointer of that key.
3. `readings-of-one-command-on-two-firmwares-accepted` — one command with two readings, `{1.2, title "Filter cutoff", max 127}` and `{1.3, title "Cutoff", max 255}`. Verdict: accepted; the reader returns both, each with its firmware, in the order written.
4. `source-id-duplicated-refused` — an `id` of source written twice, in one file or between a file with `midi_of` and its target. Verdict: refused as `BadValue`.

For the readings of a control, under `conformance/0.7/read/`: `control-reading-accepted`, `control-reading-state-refused` (refused as `UnknownField`), `control-reading-args-refused` (refused as `UnknownField`) and `control-reading-range-outside-the-scale-refused` (refused as `BadValue`).

And, in `conformance/0.7/convert/`: `command-without-readings-stays-as-it-is` — a 0.6 device with one command. Verdict: converted without a `readings`.

## The tensions with the intentions of OSD

- **One meaning per field.** `firmware` repeats the text of `_sources[].firmware`: two fields with one text, but not one meaning (where the reading holds, against what the source documents). The proposal keeps both and says so; the alternative (a reading referring to a source only, the firmware taken from it) gives one meaning to the pair but ties a reading to the one firmware its source documents, which is false for a source that documents none (`unknown`).
- **Names reused from MIDI, MIDNAM and OSCQuery.** The proposal reuses no name from them: none of the three carries alternative values (see "What a reference does"). `readings` and `id` are new names.
- **No reader privileged.** The rules are stated from the side of the descriptor; no reader's behaviour is the reference, and a tool that picks otherwise (the format leaves the choice, above) stays a conforming reader.
- **Origin in the format, confidence in the service.** The format keeps where a reading comes from (its source, its firmware) and writes nothing on what it is worth: a judgement on the quality of data belongs to whoever holds the data (owner, 2026-11-30).
- **Credit.** The rule holds as it is, with no uncredited reading and no exception. A publisher that does not reveal where it took a fact cites itself as the source (its title, type and licence in `_sources`) and keeps the provenance upstream outside the descriptor, so that a fact can be withdrawn on request. A reading without `source` is the statement of the descriptor, credited by its `_sources` taken together and attributed to none of them.

## What a reference does

- **Wikidata** (read at its source, 2026-11-24). Several values of one property sit side by side on one item, each statement with its own qualifiers and references. https://www.wikidata.org/wiki/Help:Qualifiers: qualifiers "constrain the validity of the value". https://www.wikidata.org/wiki/Help:Sources: "references are used to point to specific sources that back up the data provided in a statement." https://www.wikidata.org/wiki/Help:Ranking: "The default rank is the "normal" rank; statements-value pairs may also be marked with "preferred" or "deprecated" ranks."
  - What the proposal takes: several readings sit side by side with no limit; a reading points to its source; the firmware is the qualifier that bounds where a reading holds.
  - Where it departs: Wikidata ranks its statements; OSD ranks none. A rank is a judgement of the quality of data, which the format leaves to the service (owner, 2026-11-30).
- **MIDI 2.0 Property Exchange**, controller resources (M2-117-UM v1.0), not copied here. The device itself answers with the list of its controllers (keys such as `title`, `ctrlType`, `ctrlIndex`, `default`, `minMax`, `priority`). It has no alternative values: what a device says of itself is the fact.
- **MIDNAM** (MIDINameDocument10.dtd, version 1.0 of 2003-01-19), read likewise, not copied here. Its elements are Author, MasterDeviceNames, ExtendingDeviceNames, Manufacturer, Model, Device, PatchBank, PatchNameList, Patch, NoteNameList, Note, ControlNameList, Control, ValueNameList, Value, MIDICommands and the device modes. One Author for the whole document; no alternative values.
- **OSCQuery** (the proposal of Vidvox), read likewise. A node has required attributes (TYPE, …) and optional ones (ACCESS, VALUE, RANGE, UNIT, TAGS, EXTENDED_TYPE, CRITICAL, CLIPMODE); an optional attribute not given is "not relevant". No alternative values.

None of the three carries alternative values; the form follows Wikidata.

## Objections

None yet.

## Questions for the owner

What was searched: the text of 0.6 (sections 4, 6.6, 14), the device schema of 0.6 (`command`, `source`), the proposals 0001 to 0005, Wikidata's help pages and the three references as quoted above.

The owner answered the questions of the draft (2026-11-24); their answers are written in the text above. None remains open.
