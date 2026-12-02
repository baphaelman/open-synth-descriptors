# 0029 — The OSC ways of a trigger

## Status

- State: `draft`
- Candidate since: —
- Under the trial: —

## What it changes

The text and the schemas of 0.8, the version that follows 0.7: an entry of `triggers` gains the optional field `ways`, a list of osc ways, each a message the device receives and that fires the sound.

This draft supposes [draft 0018, a native OSC address as a way](0018-a-native-osc-address-as-a-way.md), which defines the object of an osc way, and no other draft.

It fixes the meaning of fields, for the owner to decide:

| Meaning to decide | What the text of 0.7 writes | What the schemas of 0.7 write | What [proposal 0005](0005-the-meaning-of-the-fields-the-text-of-0-6-leaves-undefined.md), `accepted`, writes | What is new here |
|---|---|---|---|---|
| `note` of a trigger | "the note the sound of the trigger is played on; when a trigger gives no `note`, it is the natural note of the entry" (section 5.3.10) | an integer from 0 to 127, "The note the sound of the trigger is played on; when a trigger gives no note, it is the natural note of the entry" | "the note the sound is played on, the entry's natural note when it is not given" | it gives the argument `note` when the caller gives none, and only when it lies in `note_range` |
| `note_range` of a trigger | no definition | two integers, "Lowest and highest value.", with no bound and no order | no definition | the notes a sender may write: the integers from 0 to 127 between the two bounds; a range of one such note gives that note |
| `channel` of a trigger | `channel_mode` says how the device takes the channel of the note that fires a trigger, `fixed` meaning "the channel given only" (section 21.1) | "MIDI channel, 0-15 (channel 1 is 0)." | no definition | it gives the argument `channel` when the caller gives none, and under `fixed` no other channel is written |
| `midi_out.default_channel` as a fallback of a trigger | nothing | "MIDI channel, 0-15 (channel 1 is 0)." | no definition | it gives the argument `channel` when neither the caller nor the entry does |

## Why

What this brings to the sharing of sounds on devices: whoever receives the descriptor of a software that takes OSC can fire its sounds.

Without this text, a second tool does not know how to send to such a software the message that fires a sound, with the meaning of each of its arguments. 0.7 gives a trigger a sound, a note or a range of notes, a channel and an address on the side of the tool, and says nothing of an OSC message the software receives.

A device reached by MIDI alone writes no `ways` on a trigger; what a tool accepts at its own address for such a device, as `osc-bridge` accepts arguments at the address made of `device.osc_prefix` and the `osc` of the trigger, is the configuration of that tool and not a meaning of the format.

## The change

Everything of 0.7 and of draft 0018 that this section does not name stays as it is.

### The field

An entry of `triggers` MAY carry `ways`, a list of osc ways. Each way is the object of draft 0018 outside a control, unchanged (`$defs/sent_way`): `ctrlType` `osc`, `path`, `args`, `transmit` `none` and `recognize` `absolute`, each direction read as that value when it is absent. No key, no type and no `count` is added to the object, and the entry takes no `args` list of its own.

| Place | The message | `transmit` | `recognize` | Where `path` and a free argument take their values |
|---|---|---|---|---|
| `triggers.entries[].ways` | the device receives it: it fires the sound | `none` | `absolute` | from the caller, and for `note` and `channel` from the fields said below |

Each way is a message the device or the software described receives. `path` is its whole address, never prefixed with `device.osc_prefix`. The field `osc` of the entry stays required and keeps its meaning: the address on the side of the tool, after the prefix.

A trigger with no `ways`, or with an empty list, has no OSC message described. The other fields of the entry keep their meaning: they describe the Note On that fires the sound.

### The schema

`$defs/trigger` of the device schema of 0.8 gains one property, and nothing else changes in it:

```json
{
  "ways": {
    "type": "array",
    "items": { "$ref": "#/$defs/sent_way" },
    "description": "For a trigger: the OSC messages the device receives that fire the sound, the preferred one first."
  }
}
```

### The names

A free argument of a way of a trigger, and a capture of its `path`, carry one of three words, those of MIDI: `velocity`, `note` or `channel`. A free argument is `int32`. A constant is admitted as draft 0018 admits it. One name may be used several times: it takes one value.

The meaning of an argument comes from its name. The text fixes no order: a way writes its arguments in the order the device expects them.

| Name | The value | Values admitted |
|---|---|---|
| `velocity` | the velocity of the Note On | the integers from 1 to 127 |
| `note` | the note that plays the sound | the admitted notes of the entry (below) |
| `channel` | the MIDI channel, channel 1 being 0 | the integers from 0 to 15; under `channel_mode` `fixed` on an entry with a `channel`, that channel alone |

### What a reader refuses

`M` stands for `/triggers/entries/N/ways/M`, `A` for `M/args/K`. Rows 14 to 18 of draft 0018, on the keys and the forms of a message outside a control, hold for `M`. A reader reports one fault: first those rows, each way judged entirely before the next in the written order, then the names, in the same order.

| Fault | At | Kind | Seen by |
|---|---|---|---|
| `count` on an argument | `A/count` | `BadValue` | the schema and the reader |
| `control_value` on an argument | `A/control_value` | `BadValue` | the schema and the reader |
| `transmit` other than `none`, `recognize` other than `absolute` | `M/transmit`, `M/recognize` | `BadValue` | the schema and the reader |
| a key the place does not take (`range`, `in`, `slice` and the others of row 15) | `M/<key>` | `UnknownField` | the schema (at `M`) and the reader |
| a free argument named otherwise than `velocity`, `note` or `channel` | `A` | `BadValue` | the reader alone |
| a free argument of one of the three names whose `type` is not `int32` | `A` | `BadValue` | the reader alone |
| a capture of `path` named otherwise than `velocity`, `note` or `channel` | `M/path/S`, the segment | `BadValue` | the reader alone |
| `ways` on a trigger in a descriptor of 0.7 | `/triggers/entries/N/ways` | `UnknownField` | the schema of 0.7 (at the entry) and the reader |

### Cases of form

On an invented software, "Pip". Each line is the only way of `/triggers/entries/0` in a descriptor of 0.8 that is otherwise valid, unless the line says another version. Every way has `"ctrlType": "osc"`.

| Written beside `ctrlType` | Verdict |
|---|---|
| `"path": "/hit", "args": [{"type": "int32", "name": "velocity"}, {"type": "int32", "name": "note"}, {"type": "int32", "name": "channel"}]` | admitted |
| `"path": ["/hit/", {"capture": "note"}], "args": [{"type": "string", "const": "on"}, {"type": "int32", "name": "velocity"}]` | admitted: a capture and a constant |
| `"path": "/hit", "args": [{"type": "int32", "name": "gain"}]` | refused: `BadValue` at `/triggers/entries/0/ways/0/args/0` |
| `"path": "/hit", "args": [{"type": "float32", "name": "velocity"}]` | refused: `BadValue` at `/triggers/entries/0/ways/0/args/0` |
| `"path": ["/hit/", {"capture": "pad"}], "args": []` | refused: `BadValue` at `/triggers/entries/0/ways/0/path/1` |
| `"path": "/hit", "args": [{"type": "int32", "name": "velocity", "count": [0, 1]}]` | refused: `BadValue` at `/triggers/entries/0/ways/0/args/0/count` |
| `"path": "/hit", "args": [{"type": "int32", "control_value": true}]` | refused: `BadValue` at `/triggers/entries/0/ways/0/args/0/control_value` |
| `"path": "/hit", "args": [], "transmit": "absolute"` | refused: `BadValue` at `/triggers/entries/0/ways/0/transmit` |
| `"path": "/hit", "args": [], "recognize": "none"` | refused: `BadValue` at `/triggers/entries/0/ways/0/recognize` |
| `"path": "/hit", "args": []` in a descriptor of 0.7 | refused: `UnknownField` at `/triggers/entries/0/ways` |

### One trigger, four ways

A software that takes its arguments one by one from the end writes one way per form:

```json
{
  "osc": "/tom",
  "sound": "Tom",
  "note_range": [41, 45],
  "note": 43,
  "ways": [
    { "ctrlType": "osc", "path": "/hit", "args": [{ "type": "int32", "name": "velocity" }, { "type": "int32", "name": "note" }, { "type": "int32", "name": "channel" }] },
    { "ctrlType": "osc", "path": "/hit", "args": [{ "type": "int32", "name": "velocity" }, { "type": "int32", "name": "note" }] },
    { "ctrlType": "osc", "path": "/hit", "args": [{ "type": "int32", "name": "velocity" }] },
    { "ctrlType": "osc", "path": "/hit", "args": [] }
  ]
}
```

The rules of draft 0018 apply as they are. **A sender** takes the first way it can write; when a value a way names is not there, it passes to the next and invents nothing. **A receiver** recognises a message by the number, the types and the constants of its arguments. The order of the ways is the preference of the author, who writes only the forms the device receives: a device that needs a velocity writes no way without it.

On the entry above, in a descriptor with no `midi_out.default_channel`:

| The caller gives | Message sent |
|---|---|
| velocity 100, channel 2 | `/hit 100 43 2` |
| velocity 100 | `/hit 100 43` |
| velocity 100, on an entry with no value for `note` | `/hit 100` |
| nothing | `/hit`, with no argument |
| note 44 and channel 2, no velocity | `/hit`, with no argument: the note and the channel do not leave (open point) |

### Where velocity and note come from

Draft 0018 takes the value of each name from the caller. This draft adds, for `note` and `channel` of a trigger, a fallback on the fields of the descriptor. Reason: those fields describe the device, which note plays this sound and on which channel; a caller that names a sound by its address does not know them, and since the descriptor writes them, the sender invents nothing.

**`velocity`** comes from the caller alone, from 1 to 127. It has no default value.

**The admitted notes** of an entry are the integers from 0 to 127 between the two bounds of its `note_range`, bounds included. A range whose low bound is above its high bound, or that lies outside 0 to 127, has none.

**`note`** is that of the caller; else the field `note`; else, when the field `note` is absent, the only admitted note when there is exactly one. A note that is not admitted, from the caller or from the field, is never sent, and no other note replaces it. A way with no argument and no capture `note` asks for none. With no value for `note`, no way that names it is written, and no Note On is sent. None of these descriptors is refused.

The four ways above, the caller giving no note and no channel being known:

| The entry | Caller gives velocity 100 | Caller gives no velocity |
|---|---|---|
| `note_range` [49, 49], no `note` | `/hit 100 49` | `/hit` |
| `note_range` [60, 72], no `note` | `/hit 100` | `/hit` |
| `note_range` [50, 40], no admitted note | `/hit 100` | `/hit` |
| `note_range` [200, 210], no admitted note | `/hit 100` | `/hit` |
| `note_range` [36, 40], `note` 50, outside the range | `/hit 100` | `/hit` |

### Where the channel comes from

**`channel`**, from 0 to 15, is that of the caller; else the `channel` of the entry; else `midi_out.default_channel`; else it has no value. This fallback is the same under `channel_mode` `basic`, `omni`, `auto`, with no mode, and under `fixed` on an entry with no `channel`. Under `fixed` on an entry with a `channel`, no other channel is written.

A value of the caller that is not admitted, a note, a channel or a velocity, is never written, and no other value replaces it. Whether the sender then sends nothing, or takes a way that does not name it, is an open point, as draft 0018 leaves open a value that is not of the type.

The fallback chooses the channel that is sent. It does not say that `default_channel` is the basic channel of the device, nor that the sound plays on it (open point).

The four ways above, the caller giving velocity 100 and the note being 43:

| The entry | The caller's channel | `midi_out.default_channel` | Message sent |
|---|---|---|---|
| `channel_mode` `basic`, no `channel` | none | 3 | `/hit 100 43 3` |
| `channel_mode` `basic`, no `channel` | none | none | `/hit 100 43` |
| `channel` 9, no mode | none | 3 | `/hit 100 43 9` |
| `channel_mode` `fixed`, `channel` 9 | none | 3 | `/hit 100 43 9` |
| `channel_mode` `fixed`, `channel` 9 | 2 | 3 | no message that holds the channel 2 is written (open point: nothing, or `/hit 100 43`) |

### What a way claims

The ways of a trigger claim nothing, like those of a command. Two ways of one `path` and one shape that only their names tell apart are admitted, within one trigger or in two.

| Ways written | Verdict |
|---|---|
| one trigger, two ways on `/hit`, one `int32` argument named `velocity`, then one named `note` | admitted |
| one trigger, two ways on `/hit`, `velocity` then `note`, and `note` then `velocity` | admitted |
| two triggers, "Kick" and "Snare", each with one way on `/hit` with the argument `velocity` | admitted |

In each line, the names do not tell these messages apart for whoever receives them: a software that receives `/hit 100` or `/hit 100 43` reads arguments of the same number and types. The format then says neither the meaning of the arguments nor which sound is fired.

### What a converter does

A converter from 0.7 writes nothing on a trigger: 0.7 describes no OSC message of it. A descriptor admitted in 0.7 stays admitted in 0.8, as far as this draft goes.

## What a reference does

The need: to say which OSC message fires a sound, and what each of its arguments means.

| Reference | What it does of this need | Read at its source for this draft |
|---|---|---|
| OSC 1.0 (`opensoundcontrol.stanford.edu/spec-1_0.html`) | A message is an address pattern, a type tag string and zero or more arguments. The tags `i`, `f`, `s` and `b` are required; `T`, `F`, `N` and `I` ("Infinitum") are among the nonstandard ones. It declares no name, no meaning and no optional argument. | Yes, on 2026-11-29. |
| OSC 1.1 (A. Freed and A. Schmeder, NIME 2009, `opensoundcontrol.stanford.edu/files/2009-NIME-OSC-1.1.pdf`) | `T`, `F`, `N` and `I` become required. `I` is "Impulse: (aka “bang”), used for event triggers", with no data. It names no argument of a trigger. The page of 1.1 on the same site says no specification of 1.1 was published and points to this paper. | Yes, on 2026-11-29. |
| OSCQuery (`github.com/Vidvox/OSCQueryProposal`, `README.md`) | `TYPE` is the one type tag string of a method; `OVERLOADS` lists objects, each the same method with another type tag string and its own attributes. `EXTENDED_TYPE` names each argument, `RANGE` bounds it. `N` and `I` are a momentary button. Several ways of one `path` correspond to one method: `TYPE` for one of them, `OVERLOADS` for the others. | Yes: branch `master`, on 2026-11-29. |
| MIDI 2.0 Property Exchange (M2-117-UM v1.0, controller resources) | `ctrlType` lists control change, pressure, pitch bend, registered, assignable and per-note controllers. No type is a note that fires a sound, and no property is an OSC message. | In part, on 2026-11-29: the two lists of `ctrlType` of M2-117-UM, and a search of its text for OSC. The other resources were not read. |
| MIDNAM (`MIDINameDocument10.dtd`, `MIDIEvents10.dtd`) | `NoteNameList` names notes by number; the event `NoteOn` has `Channel`, `Note` and `Velocity`. Neither file declares anything for OSC. | Yes: the two DTD files kept in `osd-formats/tests/data/`, on 2026-11-29. |
| `midi_in` of 0.7 (`spec/0.7.md`, 9.3) | A note the device sends is reported as `/note/on {note} {velocity} {channel}`: arguments with a meaning, in an order the text fixes. | Yes. |
| [Draft 0018](0018-a-native-osc-address-as-a-way.md) | One object for an OSC message, with typed and named arguments, a sender that takes the first way it can write and a receiver that recognises a message by its arguments. A command carries a list of ways. | Yes, as on main. |
| `osc-bridge`, revision `146c855`, `crates/osc-bridge/src/runtime.rs`, `trigger_note_on` | At the address of the trigger with the prefix, it takes the positional arguments velocity, note and channel, all optional, and sends a Note On. A velocity not given is 100, clamped to 1 to 127. A note not given is the field `note`; with none, the call is refused, even for a range of one note. A channel not given is that of the entry, else `midi_out.default_channel`, else 0. A channel given wins over that of the entry, and `channel_mode` is not read. | Yes, on 2026-11-29. Only facts are cited; no code is copied. |
| The former OSCQuery exporter of the service of SyntHub | It wrote velocity, note and channel arguments for a trigger, with `OVERLOADS`. | No: not readable from this repository. Taken from `osd-formats/docs/oscquery.md`, "Differences from the service". |

Where the draft departs, and why:

- **From OSCQuery**: a list of ways rather than `TYPE` and `OVERLOADS`. Each way is a whole message in the one object of the format, and the order of the list says which one a sender prefers.
- **From OSC 1.1**: no `I`. The message with no argument is `args: []`; `I` is no type of the osc way (open point).
- **From `midi_in`**: no fixed order. `midi_in` is a report whose form the format chooses; a way of a trigger describes the order a device expects.
- **From `osc-bridge`**: no value of it is taken. No velocity 100, no channel 0, no mode read as another, no clamping: the format writes what the descriptor says and nothing else. Meaning comes from names, not positions, and a caller's channel does not override a `fixed` one, which the descriptor says is the only one the device takes. A range of one admitted note gives that note, since the descriptor leaves no other. The address is the whole `path`: it describes what the device receives, where `osc-bridge` describes its own address.

## Open points

- **The tag `I` of OSC 1.1** and the other types: whether a message of a trigger may carry them.
- **A value out of bounds received**: what a receiver does with it.
- **A value of the caller that is not admitted**: whether a sender sends nothing or takes a way that does not name it.
- **A value silenced by the way taken**: an admitted value the caller gives and the way does not name, such as a note and a channel given with no velocity.
- **Two ways of one `path` and one shape**, in one trigger or in two.
- **Velocity 0** and **the velocity of MIDI 2.0**: this draft admits 1 to 127 only. Neither norm was read for this draft.
- **The Note On or the ways**: how a tool chooses between them, for one trigger, according to the transport.
- **`default_channel`**: whether it is the basic channel of the device, and whether the sound plays on it.
- **An integer in a captured segment**: how it is written as text, which neither 0.7 nor draft 0018 says.
- **The export and the import of OSCQuery in 0.8**: what is written for the ways of a trigger, and what is read back.
- **A version that would bound `note_range`** from 0 to 127, low at most high: it would refuse descriptors this draft admits.

## Objections

None yet.
