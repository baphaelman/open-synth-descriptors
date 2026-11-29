# 0026 — A value of context names its port

## Status

- State: `draft`
- Candidate since: —
- Under the trial: —

## What it changes

The text and the schemas of 0.8, the version that follows 0.7: a value of context (`contexts.<dimension>.values`) gains an optional key, `port`, the number of the connection of the device its messages pass through.

## Why

What this brings to the sharing of sounds on devices: a device driven through one of several ports is reached through the right one. An Electra One preset may hold two devices on one MIDI channel, separated by their port alone. With the port in a field a program reads, a tool sends each control to the right port, and a control shared from such a preset acts on the device it was written for.

No field of 0.7 says it to a program. A value of context holds `id`, `channel` and notes (section 5.3.3 of [0.7](../0.7.md)), and the schema admits no other key. A file of 0.7 can carry the port only in a note for people, such as `_port`, which a reader keeps and never reads. A tool then sends both sets of controls through one connection, or asks its user what the source already said.

## The change

This proposal depends on no other draft: it stands whether each of them is accepted or refused.

### What a port is

A port is a connection of a device through which MIDI messages pass, apart from its other connections. The sources name it by a number or by a name: a UMP Endpoint numbers its Groups and numbers and names its Function Blocks; a preset of the Electra One numbers a bus of the controller (see "What a reference does").

### The key `port`

A value of a dimension of `contexts` MAY carry `port`, an integer of 1 or more, beside `id` and `channel`. It has one meaning: **the number, counted from 1, of the connection of the device the descriptor describes through which the messages of this value pass.** That device is the one from whose point of view section 5.3.3 of 0.7 reads `transmit` and `recognize`.

Two examples of this one meaning:

- A synthesizer with two sockets is described. `"port": 2` is its second connection.
- A preset of the Electra One is imported, and the device the descriptor describes is the setup of the preset. `"port": 2` is the bus 2 by which the controller that plays the preset sends. A tool that plays it in the controller's place sends through the connection wired as that bus is.

The format sets no upper bound: the bound of 2 is that of one controller.

A value without `port` leaves the port to the user's setting. A reader MUST NOT guess one: an absent `port` is not 1.

A reader gives `port` as written and writes it back.

**What it is not.** `identity.ports` is the list of rules on the names a system gives the ports of a device, by which a tool recognises it (section 5.3.7 of 0.7). `device.transport.port` is the port a software listens on for OSC (section 5.3.8 of 0.7). Neither changes, and neither is read against `contexts.<dimension>.values[].port`.

### Two values separated by channel and port together

**The one rule of claims of section 5.3.3 of 0.7 does not change.** Neither the `port` nor the `channel` of a value is a coordinate of a claim. The channel a way claims stays that of its entry, else of its table (section 22.5 of 0.7). Two ways of one message and one claimed channel are separated by their disjoint ids in `in`.

The rule on the values of a dimension changes. In 0.7, two values of one dimension that both write a `channel` MUST NOT write the same one. In 0.8:

> Two values of one dimension that write the same `channel` are admitted only if both write a `port` and the two ports differ.

A reader MUST refuse any other pair of one channel. Values are judged in the order of the list: the refused value is the later one, and the rule names the earliest value it conflicts with. Values of two different dimensions are never compared.

| Two values of one dimension | Verdict |
|---|---|
| same `channel`, different `port` | admitted |
| same `channel`, same `port` | refused |
| same `channel`, `port` written on one only | refused, as in 0.7 |
| same `channel`, no `port` | refused, as in 0.7 |
| same `port`, no `channel` | admitted |
| same `port`, `channel` written on one only | admitted |
| different `channel`, same `port` | admitted |

### An example

A whole file, on an invented setup: two devices on MIDI channel 1 (`channel` 0), one on each port, both driven by CC 74.

```json
{
  "$schema": "https://w3id.org/osd/0.8/device.schema.json",
  "device": { "name": "Two Lamps", "osc_prefix": "/two_lamps" },
  "contexts": {
    "device": {
      "values": [
        { "id": "1", "channel": 0, "port": 1 },
        { "id": "2", "channel": 0, "port": 2 }
      ]
    }
  },
  "cc_params": {
    "entries": [
      { "osc": "/first/cutoff", "channel": 0,
        "ways": [{ "ctrlType": "cc", "ctrlIndex": [74], "in": { "device": "1" } }] },
      { "osc": "/second/cutoff", "channel": 0,
        "ways": [{ "ctrlType": "cc", "ctrlIndex": [74], "in": { "device": "2" } }] }
    ]
  }
}
```

The way of `/first/cutoff` claims CC 74 on channel 0, the channel of its entry, with the coordinate `device` = {"1"}. The way of `/second/cutoff` claims CC 74 on channel 0, with `device` = {"2"}. The two sets have nothing in common, so both claims are admitted. The two values write one channel and two ports, so 0.8 admits them. In 0.7 the same file without its two `port` keys is refused at the second value, `/contexts/device/values/1/channel`.

The same setup may be written with no `channel` on the values, the channel on the entries alone. The rule of 0.7 already admits that form, which needs only the field `port`. The widened rule serves the value that says itself the pair of channel and port of a device.

### What a tool sends

A tool that sends by a way takes the port of the value that the way's `in` names for the context it targets: among several ids of one dimension, the one of that context. A value without `port`, and a way without `in`, leave the port to the user's setting.

Two dimensions of one `in` may give different ports. This is an open point, below: a reader does not judge it.

### The schema

The fragment shows what changes in the device schema: the key `port` among the properties of a value, and the description of `contexts`. What 0.7 holds otherwise stays: `id` required, the notes, no other property.

```json
{
  "properties": {
    "contexts": {
      "description": "The dimensions the device holds its controls in: a mode, a set of parts. Each key names a dimension, its values list the values it takes. A value with a channel says its messages arrive on that channel, one with a port says the connection of the device they pass through; an absent channel or port is the user's setting. Two values of one dimension write the same channel only if both write a port and the ports differ (the reader refuses the later one).",
      "additionalProperties": {
        "properties": {
          "values": {
            "items": {
              "properties": {
                "port": {
                  "type": "integer",
                  "minimum": 1,
                  "description": "The number, counted from 1, of the connection of the device the descriptor describes through which the messages of this value pass; absent when the user sets it."
                }
              }
            }
          }
        }
      }
    }
  }
}
```

### What a reader refuses

`V` stands for `/contexts/<dimension>/values/N`.

| Fault | At | Kind | Seen by |
|---|---|---|---|
| a `port` that is not an integer of 1 or more: 0, a negative number, a number that is not whole, a text, `null`, a boolean, a list, an object | `V/port` | `BadValue` | the schema and the reader |
| the later of two values of one dimension that write the same `channel`, unless both write a `port` and the ports differ; the rule names the earlier value | `V/channel` | `BadValue` | the reader alone: the schema does not judge the pair |
| `port` in a value of context of a file of 0.7 | `V/port` | `UnknownField` | the schema of 0.7 and the reader |

A file of 0.6 or before has no `contexts`: it is refused as its version refuses it, as `UnknownField`, and 0.8 changes nothing there.

### Cases

To be written at the acceptance. Each reading case is a descriptor of 0.8 with one dimension `device`, unless the row says otherwise. The names are under `0.8/read/` and `0.8/convert/`.

| Case | Content | Verdict |
|---|---|---|
| `context-same-channel-two-ports-accepted` | the file of the example | admitted, `port` given and written back |
| `context-same-port-without-channel-accepted` | two values of `port` 1, no `channel` | admitted |
| `context-same-port-one-channel-accepted` | two values of `port` 1, `channel` 0 on one | admitted |
| `context-two-channels-one-port-accepted` | `channel` 0 and 1, both `port` 1 | admitted |
| `context-port-without-channel-accepted` | `port` 1 and 2, no `channel`, `channel` on the entries | admitted |
| `context-port-above-two-accepted` | `"port": 17` | admitted |
| `context-same-channel-two-dimensions-accepted` | two dimensions, one value each of `channel` 0 and `port` 1 | admitted |
| `context-same-channel-same-port-refused` | two values of `channel` 0 and `port` 1 | `BadValue` at `/contexts/device/values/1/channel` |
| `context-same-channel-one-port-refused` | two values of `channel` 0, `port` 2 on the second only | the same |
| `context-same-channel-first-port-only-refused` | two values of `channel` 0, `port` 2 on the first only | the same |
| `context-same-channel-no-port-refused` | two values of `channel` 0 | the same |
| `context-third-value-repeats-a-pair-refused` | `channel` 0 with `port` 1, 2, 1 | `BadValue` at `/contexts/device/values/2/channel`, naming the first value |
| `context-port-zero-refused` | `"port": 0` | `BadValue` at `/contexts/device/values/0/port` |
| `context-port-negative-refused` | `"port": -1` | the same |
| `context-port-not-whole-refused` | `"port": 1.5` | the same |
| `context-port-text-refused` | `"port": "2"` | the same |
| `context-port-null-refused` | `"port": null` | the same |
| `context-port-boolean-refused` | `"port": true` | the same |
| `context-port-list-refused` | `"port": [2]` | the same |
| `context-port-object-refused` | `"port": {}` | the same |
| `0.7/read/context-port-refused` | a descriptor of 0.7 with `"port": 2` | `UnknownField` at `/contexts/device/values/0/port` |
| `context-port-note-becomes-port` | 0.7, `"_port": 2` on values of two dimensions | `port` 2, no `_port` |
| `context-port-note-beyond-two-becomes-port` | 0.7, `"_port": 5` | `port` 5, no `_port` |
| `context-port-note-of-another-form-kept` | 0.7, `_port` as `"2"`, 0, 1.5 and an object | each note kept, no `port` |
| `port-note-elsewhere-kept` | 0.7, `_port` on a dimension, an entry and the device block | each note kept, no `port` |
| `context-without-port-note-gains-no-port` | 0.7, values without `_port` | no `port` |

### The converter from 0.7

On a value of context, of any dimension, the converter from 0.7 to 0.8 reads the form of a note `_port`:

- a `_port` that is an integer of 1 or more becomes `port`, its value unchanged, and the note is removed;
- any other form (a text, 0, a negative number, a number that is not whole, an object, and any other) stays a note: no value changes and nothing is refused.

A `_port` anywhere else than on a value of context stays a note. A note under another key, `_port_2` included, stays a note. The converter invents no port. The rule rests on the form of the note alone, whatever tool wrote it.

Every result of the conversion of a valid file of 0.7 is valid. A value of 0.7 holds no `port`, so the new key replaces nothing. The converter writes only a `port` of the admitted form. No two values of a dimension of a valid file of 0.7 write the same `channel`, so no `port` added can make a pair that 0.8 refuses. No claim changes, since a port is no coordinate.

`_port` is a note a file of 0.7 may carry to copy the port of a device of an Electra One preset. At the time of this draft (2026-11-28), the Electra One import of `osd-formats` writes no `contexts` and no `_port`: it names `/devices/N/port` in its losses. The export writes one device, of id 1, on port 1 and channel 1.

With the field, an import that writes a value of context for a device of a preset would write there as `port` the bus the controller reads for that device. An export would write one device of the preset for each pair of channel and port, and give it that port. The preset holds the ports 1 and 2: a `port` beyond 2 would be a loss of the export, named at its place.

### Open points

The owner decides them at the acceptance.

- **A descriptor of a controller's setup.** No field of 0.7 tells a program that a descriptor describes the setup of a controller, as the second example does, and not a device that receives. This draft adds none.
- **The named form.** A port written by its name. No source writes one on a value of context today.
- **A UMP device.** Whether a Group or a Function Block is what `port` counts, and how its number (from 0 in the messages) or its name maps to `port`. A Function Block may span several Groups, several may share one Group, and an Endpoint that does not declare them static may change them.
- **Connections the maker does not number.** Which one is 1.
- **Two dimensions of one `in` with different ports.** What a tool sends, and whether a reader refuses it.
- **Commands.** 0.7 gives `in` to the ways of `cc_params` only, so no command and no entry of `params` names a port.

## What a reference does

Read for this draft on 2026-11-28, at the source. The documents of the MIDI Association and the DTDs are those of the corpus of MIDI standards `midi-norms`, the PDF files read as text extracts.

| Reference | What it names | Read |
|---|---|---|
| Electra One, [Preset format description](https://docs.electra.one/developers/presetformat.html), documentation 5.0.0, section "Device" | A device of a preset has `port`, "a MIDI bus inside the Electra One", minimum 1, maximum 2, default 1; each bus joins a port of the MIDI IO interface, of USB Host and of USB Device. The attribute is a number or the text `port1`, `port2` or `ctrl`; a number outside 1 to 2 is constrained into it, and `ctrl` and any other text read as port 1. The device also has `channel` (1 to 16) and `interfaces`, those it is wired to. | At the source, the web page. |
| UMP Format and MIDI 2.0 Protocol (M2-104-UM v1.1.2) | A Group field addresses one of 16 Groups (values 0 to 15, presented as 1 to 16), each with its own 16 channels. A UMP Endpoint declares up to 32 Function Blocks, each a set of one to 16 Groups, with a number and a name of at most 91 bytes. Blocks may overlap. A Function Block that represents a MIDI 1.0 port spans one Group. | At the source: sections on the Group field, 6.1, 6.2 and 7.1. |
| MIDI-CI Property Exchange, ChannelList (M2-105-UM v1.1.1) | An object of the list has `channel`, 1 to 256: "Channel numbering starts on the first channel on the first Group in the Function Block and continues across Groups in the Function Block." The table of the object has no property for a port. | At the source, section 4. |
| MIDI-CI Property Exchange, controller resources (M2-117-UM v1.0 and v1.0.1) | The `channel` of a controller is numbered in the same way, 1 to 256 across the Groups of a Function Block. No property for a port was found in the text. | At the source: the table of the controller object, and a search of the text of both versions for the word "port". |
| MIDNAM (`MIDINameDocument10.dtd`, `MIDIEvents10.dtd`) | Neither DTD declares an element or an attribute for a port. | At the source, the two DTDs, searched for the word "port". No other text of MIDNAM was read. |

**What OSD takes**: from the Electra One, the name `port`, an integer beside the channel of a device; from UMP, that the 16 channels of one connection are apart from those of another.

**Where the draft departs, and why.**

- **A port beside a channel of 0 to 15, not a channel carried further.** Property Exchange numbers channels from 1 to 256 across the Groups of a Function Block. The `channel` of OSD means one of 16 channels, 0 to 15, in 0.7 and before, and a field keeps one meaning. A source such as the Electra One says the connection apart from the channel, and a user may set one of the two and not the other. How a Group or a Function Block corresponds to `port` is an open point.
- **No bound of 2.** It is the number of buses of one controller.
- **No default.** The Electra One reads a missing port as 1. In OSD an absent `port` is the user's setting, as an absent `channel` of a value is.

## Objections

None yet.
