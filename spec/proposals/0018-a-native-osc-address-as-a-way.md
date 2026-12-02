# 0018 — A native OSC address as a way of a control

## Status

- State: `draft`
- Candidate since: —
- Under the trial: —

## What it changes

The text and the schemas of 0.8, the version that follows 0.7. In 0.8 the **osc way** is the one description of an OSC message, wherever the format describes one: a ninth kind of message of the ways of section 5.3.3 of 0.7 (`osc`, with `path` and `args`), and the same object in a command, in a subscription and in a reply. `commands[].forward`, `subscriptions[].forward`, `replies[].match_osc`, `replies[].match_args`, `replies[].emit_osc` and `replies[].emit_args` leave the format. A control claims an OSC address once on each side.

## Why

What this brings to the sharing of sounds on devices: a software that speaks OSC with no MIDI behind it is described, so whoever receives its descriptor can receive its messages and send them.

0.7 describes an OSC message in several places, each with its own form: `forward` (a command or a subscription sends it), `match_osc` and `match_args` (a reply recognises it), `emit_osc` and `emit_args` (a reply reports it to the tool). Its arguments are bare JSON values or names with a free text for their type, no object says both directions, and no rule says that a control's address is claimed once.

One object says a message wherever it is described: its address, its typed arguments and its direction. What a tool learns to read in one place it reads in all of them.

## The change

Everything of 0.7 that this section does not name stays as it is.

### The kind

`ctrlType` of a way gains a ninth word, `osc`. A way of that kind is a way of an entry of `cc_params`, beside the ways that are messages of MIDI, in the same list and in the same order of preference. The sentences of section 5.3.3 that say that a `cc_params` entry is reached by the kinds of MIDI, and that `ctrlType` is one of eight words, change accordingly. A `params` entry does not take it.

| Field of an `osc` way | Says |
|---|---|
| `path` | required: the OSC address of the message |
| `args` | required: the arguments of the message, a list of objects, in the order of the message; `[]` is a message with no argument |
| `range` | optional: lowest and highest value of the argument that carries the value of the control, two integers |
| `transmit`, `recognize` | the direction: `absolute` or `none` |
| `in`, `slice` | the contexts the way holds in, as on any way of `cc_params` |

An `osc` way holds no `ctrlIndex`, no `value_bits` and no `nrpn_lsb_range`. It ignores the channel of its control and of its table: OSC has no channel.

```json
{
  "osc": "/filter/cutoff",
  "ways": [
    { "ctrlType": "cc", "ctrlIndex": [74] },
    { "ctrlType": "osc", "path": "/synth/cut", "args": [{ "type": "int32", "control_value": true }], "range": [0, 1000] }
  ]
}
```

This table, the one of the next sections and the claims are those of a way of a control. The same object in a command, a subscription or a reply takes less ("The osc way outside a control").

### The address

`path` is the whole address as it travels on the wire. A reader and a sender never prefix it with `device.osc_prefix`. On a way of a control it is a string that starts with `/` and holds no space, no brace and no pattern character of OSC 1.0 (`?`, `*`, `[`, `]`, `{`, `}`). It is compared as written, character by character. It is a string only: it takes no segment and no capture. Outside a control it may also be written as segments and captures.

The field `osc` of the control stays required and keeps its meaning. The two differ:

| Field | Whose address | Prefix |
|---|---|---|
| `osc` of the control | the address of the control on the side of the tool, read alike from one device to the next | after `device.osc_prefix` |
| `path` of an `osc` way | the address the device or the software itself speaks | none: written whole |

### The arguments

Each element of `args` is an object. It has a `type`, from a closed list:

| `type` | OSC type tag | The argument |
|---|---|---|
| `int32` | `i` | a 32-bit integer |
| `float32` | `f` | a 32-bit floating-point number |
| `string` | `s` | a string |
| `blob` | `b` | a sequence of bytes |
| `bool` | `T` for true, `F` for false | a boolean, carried by the tag alone |

`i`, `f`, `s` and `b` are the types every implementation of OSC 1.0 supports. `T` and `F` are among the tags OSC 1.0 lists as nonstandard. One type, `bool`, names the two: which of the two tags travels is the value of the argument, which a free argument does not fix. `bool` is the word the arguments of a command already use (section 9 of 0.7). The other tags are open points.

Beside `type`, the object holds **exactly one** of three keys:

| Key | Form | The argument |
|---|---|---|
| `const` | a value of the type: `int32`, an integer from -2147483648 to 2147483647; `float32`, a number; `string`, a string; `blob`, a list of integers from 0 to 255, one per byte, empty for an empty blob; `bool`, `true` or `false` | a fixed value |
| `control_value` | `true` | carries the value of the control; `type` is `int32` or `float32`; at most one in a way, and none is admitted |
| `name` | `[A-Za-z_][A-Za-z0-9_]*`, the form of an argument name (section 9.1 of 0.7), unique in the list of a way of a control | a free argument |

The last argument of the list of a way of a control, when it is free, MAY carry `count`, `[low, high]`: two integers with 0 ≤ low ≤ high and high ≥ 1. It is then repeated from `low` to `high` times. Without `count` it appears once.

An argument object accepts notes (keys that start with `_`) and no other key.

### The schema

In `$defs/cc_way` of the device schema of 0.8, `ctrlType` gains `"osc"` in its `enum`, and `properties` gains:

```json
{
  "path": {
    "type": "string",
    "pattern": "^/[^ ?*\\[\\]{}]*$",
    "description": "For an osc way: the whole OSC address of the message, as it travels, never prefixed with device.osc_prefix."
  },
  "args": {
    "type": "array",
    "items": { "$ref": "#/$defs/osc_argument" },
    "contains": { "type": "object", "required": ["control_value"] },
    "minContains": 0,
    "maxContains": 1,
    "description": "For an osc way: the arguments of the message, in order. Names are unique and only a last free argument takes count (the reader refuses the rest)."
  }
}
```

`$defs` gains:

```json
{
  "osc_argument": {
    "type": "object",
    "properties": {
      "type": { "enum": ["int32", "float32", "string", "blob", "bool"] },
      "const": {},
      "control_value": { "const": true },
      "name": { "type": "string", "pattern": "^[A-Za-z_][A-Za-z0-9_]*$" },
      "count": {
        "type": "array",
        "prefixItems": [
          { "type": "integer", "minimum": 0 },
          { "type": "integer", "minimum": 1 }
        ],
        "minItems": 2,
        "maxItems": 2
      }
    },
    "patternProperties": { "^_": true },
    "additionalProperties": false,
    "required": ["type"],
    "oneOf": [
      { "required": ["const"] },
      { "required": ["control_value"] },
      { "required": ["name"] }
    ],
    "dependentRequired": { "count": ["name"] },
    "allOf": [
      {
        "if": { "required": ["type"], "properties": { "type": { "const": "int32" } } },
        "then": { "properties": { "const": { "type": "integer", "minimum": -2147483648, "maximum": 2147483647 } } }
      },
      {
        "if": { "required": ["type"], "properties": { "type": { "const": "float32" } } },
        "then": { "properties": { "const": { "type": "number" } } }
      },
      {
        "if": { "required": ["type"], "properties": { "type": { "const": "string" } } },
        "then": { "properties": { "const": { "type": "string" }, "control_value": false } }
      },
      {
        "if": { "required": ["type"], "properties": { "type": { "const": "blob" } } },
        "then": {
          "properties": {
            "const": { "type": "array", "items": { "type": "integer", "minimum": 0, "maximum": 255 } },
            "control_value": false
          }
        }
      },
      {
        "if": { "required": ["type"], "properties": { "type": { "const": "bool" } } },
        "then": { "properties": { "const": { "type": "boolean" }, "control_value": false } }
      }
    ]
  }
}
```

In `allOf` of `cc_way`, two conditions of 0.7 gain `"osc"`: the one that forbids `ctrlIndex` (and requires it of every other kind), whose `enum` becomes `["chPress", "pBend", "osc"]`, and the one that forbids `value_bits`, whose `enum` becomes `["chPress", "pPress", "note", "osc"]`. The condition on `nrpn_lsb_range` stays and already forbids it on an `osc` way. These three conditions join the list:

```json
[
  {
    "if": { "required": ["ctrlType"], "properties": { "ctrlType": { "const": "osc" } } },
    "then": {
      "required": ["path", "args"],
      "properties": {
        "transmit": { "enum": ["absolute", "none"] },
        "recognize": { "enum": ["absolute", "none"] }
      }
    }
  },
  {
    "if": { "required": ["ctrlType"], "properties": { "ctrlType": { "not": { "const": "osc" } } } },
    "then": { "properties": { "path": false, "args": false } }
  },
  {
    "if": {
      "required": ["ctrlType", "args"],
      "properties": {
        "ctrlType": { "const": "osc" },
        "args": { "not": { "contains": { "type": "object", "required": ["control_value"] } } }
      }
    },
    "then": { "properties": { "range": false, "slice": false } }
  }
]
```

`sysex_way`, the way of a `params` entry, does not change.

Outside a control, `$defs` gains the object and its three places:

```json
{
  "message_argument": {
    "allOf": [
      { "$ref": "#/$defs/osc_argument" },
      { "properties": { "control_value": false, "count": false } }
    ]
  },
  "message_way": {
    "type": "object",
    "properties": {
      "ctrlType": { "const": "osc" },
      "path": {},
      "args": { "type": "array", "items": { "$ref": "#/$defs/message_argument" } },
      "transmit": {},
      "recognize": {}
    },
    "patternProperties": { "^_": true },
    "additionalProperties": false,
    "required": ["ctrlType", "path", "args"]
  },
  "path_text": { "type": "string", "pattern": "^[^ ?*\\[\\]{}]*$" },
  "emitted_path": {
    "oneOf": [
      { "type": "string", "pattern": "^/[^ ?*\\[\\]{}]*$" },
      {
        "allOf": [
          { "$ref": "#/$defs/emitted_segments" },
          {
            "prefixItems": [{ "type": "string", "pattern": "^/[^ ?*\\[\\]{}]*$" }],
            "items": { "anyOf": [{ "$ref": "#/$defs/path_text" }, { "$ref": "#/$defs/capture_segment" }] }
          }
        ]
      }
    ]
  },
  "recognised_path": {
    "allOf": [
      { "$ref": "#/$defs/emitted_path" },
      { "if": { "type": "array" }, "then": { "$ref": "#/$defs/recognised_segments" } }
    ]
  },
  "sent_way": {
    "allOf": [
      { "$ref": "#/$defs/message_way" },
      {
        "properties": {
          "path": { "$ref": "#/$defs/emitted_path" },
          "transmit": { "const": "none" },
          "recognize": { "const": "absolute" }
        }
      }
    ]
  },
  "reply_way": {
    "allOf": [
      { "$ref": "#/$defs/message_way" },
      {
        "properties": {
          "path": { "$ref": "#/$defs/recognised_path" },
          "transmit": { "const": "absolute" },
          "recognize": { "const": "none" }
        }
      }
    ]
  },
  "emitted_message": {
    "allOf": [
      { "$ref": "#/$defs/message_way" },
      { "properties": { "path": { "$ref": "#/$defs/emitted_path" }, "transmit": false, "recognize": false } }
    ]
  }
}
```

| Definition of 0.8 | Properties removed | Properties added | `required` |
|---|---|---|---|
| `command` | `forward` | `ways`: a list of `sent_way` | `osc`, as in 0.7 |
| `subscriptions`, its items | `forward` | `ways`: a list of `sent_way` | nothing |
| `reply` | `match_osc`, `match_args`, `emit_osc`, `emit_args` | `ways`: a list of `reply_way`; `emit`: an `emitted_message` | nothing |

`$defs/forward`, `$defs/reported_address`, `$defs/recognised_address` and `$defs/osc_value`, which no property uses any more, leave the schema.

### The value and the scale

The value of an `osc` way is that of its argument with `control_value`. `range`, optional, bounds that argument. `range` or `slice` on a way with no such argument is refused.

**With a `range`**, the way follows section 5.3.3 as any way does: it counts in the choice of the reference scale (the most precise way, when the control gives no `scale`), and a tool converts between the reference scale and the `range` by the affine scaling of that section. The bounds are integers. A `float32` value received is scaled by that formula and then rounded to the nearest integer, the half upward.

**Without a `range`**, the way implies no extent. It does not count in the choice of the reference scale. The integer of the reference scale passes as it is, with no conversion and no clamping: it is sent as it is, in an `int32` or a `float32` argument, and an `int32` received is the value. A `float32` received is rounded to the nearest integer, the half upward.

A control carried only by `osc` ways without `range`, and with no `scale`, has **no known scale**: `default`, `values` and the `range` of the readings are compared to nothing. With `scale`, they are compared to `scale`, and the value on the wire still passes as it is.

A way with no `control_value` argument carries no value. A control none of whose ways carries a value (`osc` ways only, none with `control_value`) is not a setting: a tool offers no value for it.

On an invented device, "Pip". Each line is one control.

| Control | Reference scale | Integers sent and received |
|---|---|---|
| a `cc` way `[7]`, then an `osc` way with `range: [0, 100]`, no `scale` | 0 to 127 (the highest maximum) | the value 64 is sent 64 on the CC and 50 on the `osc` way; 50 received on the `osc` way is the value 64 |
| a `cc` way `[7]`, then an `osc` way with `range: [0, 1000]`, no `scale` | 0 to 1000 (the `osc` way) | the value 500 is sent 500 on the `osc` way and 64 on the CC; 64 received on the CC is the value 504 |
| a `cc` way `[7]`, then an `osc` way without `range`, no `scale` | 0 to 127 (the CC alone counts) | the value 100 is sent 100 and 100 received is the value 100 on the `osc` way; 200 received on it is the value 200, not clamped |
| one `osc` way without `range`, no `scale`, `default: 5000` | none known | admitted; the value 5000 is sent 5000, and -3 received is the value -3 |
| one `osc` way without `range`, `scale: [0, 10]`, `default: 10` | 0 to 10 | the value 10 is sent 10; 42 received is the value 42, not clamped |
| one `osc` way without `range`, `scale: [0, 10]`, `default: 11` | 0 to 10 | refused: `BadValue` at the `default` |
| one `float32` way with `range: [0, 1]`, `scale: [0, 10]` | 0 to 10 | the value 10 is sent 1.0; 0.45 received on it is 4.5, rounded to the value 5 |
| one `float32` way without `range`, `scale: [0, 10]` | 0 to 10 | the value 7 is sent 7.0; 6.5 received is the value 7 |

### The direction

An `osc` way says its direction by `transmit` and `recognize` and by no other field, from the point of view of the device or the software described: `transmit`, it sends the message; `recognize`, it receives it. A way with neither works on both sides. Only `none` removes a side.

Only `absolute` and `none` are admitted. `relative` and `both` designate the relative controllers of MIDI 2.0 (section 22.3 of 0.7) and are refused on an `osc` way.

The nearest correspondence with the mask `ACCESS` of OSCQuery:

| `ACCESS` | What OSCQuery says of the value | `transmit` | `recognize` |
|---|---|---|---|
| 0 | no value is associated with the address | `none` | `none` |
| 1 | the value may only be retrieved | `absolute` or absent | `none` |
| 2 | the value may only be set | `none` | `absolute` or absent |
| 3 | the value may be retrieved and set | `absolute` or absent | `absolute` or absent |

The meanings differ. `ACCESS` says whether a client may read or set a value held at an address. The two fields of a way say who sends the message. A value that may be retrieved by a query is not for that a message the device sends of its own, and an address with no value may still receive a message: a way with no `control_value` argument that is recognised is such a case, and a way with `none` on both sides claims nothing.

### What a way claims

An `osc` way claims its `path`, compared exactly, on each side where it works, with its coordinates `in` and `slice`. The rule is the one rule of claims of section 5.3.3, with no channel, with one exception: two ways of one `path` do not claim the same message when they write, at one same position of their lists, two `const` of the same `type` and of different values (a `float32` is compared as the 32-bit number it travels as). Any other difference of their arguments does not separate two claims. `slice` bounds the value of the `control_value` argument, as it is on the wire.

A reader MUST refuse the later way, as `BadValue` at that way (`/cc_params/entries/N/ways/M`), and the rule MUST name the earlier way by the same form of pointer, within one control as between two. Two ways with no side in common, or whose contexts cannot hold together, are admitted.

A `path` claims nothing against a message of MIDI, nor against the `osc` field of a control or `commands[].osc`. The ways of a command, of a subscription and of a reply claim nothing.

**A file with `midi_of`.** Read alone, the file is judged on its own entries only: a way of the file whose `path` a way of its target claims is read, since the target is not in the file, and a coordinate of a dimension the file does not know separates nothing. Joined to its target (section 23 of 0.7), the claims are those of the joined descriptor. A route of the file replaces the route of the target at the same `osc` address (section 23.7), with its ways; two routes at two `osc` addresses that claim one `path` on one side, in contexts that can hold together, are refused.

On "Pip". Each line gives the `osc` ways of a descriptor of 0.8 that is otherwise valid. Where a line says `in`, the device declares the dimension `mode` with the values `a` and `b`. `V` stands for `[{"type": "int32", "control_value": true}]`.

| Ways written | Verdict |
|---|---|
| two controls, each with path `/pip/level` and `args` `V` | refused: `BadValue` at `/cc_params/entries/1/ways/0` |
| two controls on `/pip/level`, the first with `recognize: "none"`, the second with `transmit: "none"` | admitted: no side in common |
| two controls on `/pip/level`, the first with `in: {"mode": "a"}`, the second with `in: {"mode": "b"}` | admitted: the contexts cannot hold together |
| two controls on `/pip/level` with `args` `V`, `slice: [0, 63]` and `slice: [63, 127]` | refused: `BadValue` at `/cc_params/entries/1/ways/0`; with `[64, 127]` for the second, admitted |
| one control, two ways on `/pip/level`, with `args` `V` and `[]` | refused: `BadValue` at `/cc_params/entries/0/ways/1` |
| two controls on `/pip/do`, each with one `string` argument, the constants `"start"` and `"stop"` | admitted: two constants of one type, of different values, at one position |
| two controls on `/pip/do`, both with the `string` constant `"start"` | refused: `BadValue` at `/cc_params/entries/1/ways/0` |
| two controls on `/pip/do`, the first with the constants `"start"` then `1`, the second with `1` then `"stop"` | refused: `BadValue` at `/cc_params/entries/1/ways/0`: at neither position do two constants of one type differ |
| two controls on `/pip/do`, the `int32` constant `1` and the `float32` constant `2` at position 0 | refused: `BadValue` at `/cc_params/entries/1/ways/0`: two types |
| two controls on `/pip/do`, a `bool` constant `true` and a `bool` constant `false` | admitted |
| two controls on `/pip/do`, a `string` constant `"start"` and `args` `V` | refused: `BadValue` at `/cc_params/entries/1/ways/0`: one side has no constant |
| one control on `/pip/level`, and a control whose `osc` is `/pip/level` | admitted |
| paths `/pip/level` and `/pip/Level` | admitted: two addresses |

### What a receiver and a sender do with a message

**A receiver.** A message at the `path` of a way is the message of that way only when its arguments follow the list: their types, their number and the constants. The number is that of the list, but for a last argument with `count`, which appears from `low` to `high` times. The value of the control is that of the `control_value` argument. With no such argument, the message reaches the control and neither gives it a value nor changes it: a trigger. The receiver gives its caller the free arguments by their `name`, in order, each repetition included.

**A sender.** It sends the constants as written and the value of the control at its place. For each `name`, it takes the values from its caller: one, or from `low` to `high` with `count`. When a required value is not there, it passes to the next way and invents nothing. How the caller passes these values is the business of the tool.

### The osc way outside a control

A command, a subscription and a reply carry the same object: `ctrlType: "osc"`, `path`, `args`, with the types and the notes said above. A message in these places belongs to no control, so it holds no value of a control: `control_value`, `count`, `range`, `in` and `slice` are not taken, nor are the numbers of MIDI. `transmit` and `recognize` keep their point of view, the one of the device or the software described, and the place fixes them: written, each takes the one value below; absent, it is read as that value.

| Place | The message | `transmit` | `recognize` | Where `path` and a free argument take their values |
|---|---|---|---|---|
| `commands[].ways` | the device receives it: it carries out the command | `none` | `absolute` | from the `args` of the command and the captures of `commands[].osc` |
| `subscriptions[].ways` | the device receives it, at start | `none` | `absolute` | nowhere: constants only |
| `replies[].ways` | the device sends it: the reply is recognised by it, as by `match_frame` | `absolute` | `none` | it gives them: each capture of its `path` and each free argument is a field captured under its name |
| `replies[].emit` | the tool receives it: how the reply is reported | not taken | not taken | from the fields captured by `match_frame` and by `ways` |

`ways` is a list. A sender of a command or of a subscription takes the first way it can write, as for a control. Each way of a reply recognises the reply on its own. `emit` is one object, not a list. It is no message of the device, so it holds no direction. Its `path` is the address on the side of the tool, written whole: a sender never prefixes it, as `emit_osc` in 0.7.

**The path.** It is a string as on a way of a control, or an array of segments and captures (section 9.1 of 0.7) whose first segment is a string starting with `/` and whose strings hold none of the excluded characters. In `replies[].ways` the address is recognised: two captures side by side are refused, as in `match_osc` of 0.7. Elsewhere it is emitted and they are admitted.

**A captured number.** In an emitted address, in `commands[].ways` and in `replies[].emit`, a capture of a number writes a JSON number (RFC 8259, section 6). A negative number takes a minus sign; no number takes a leading plus sign or a leading zero (the `+` of an exponent stays). Zero, negative zero included, is written `0`, with no sign.

The rule holds wherever the number comes from: an argument of a command, of type `u7`, `u14`, `s32`, `int`, `enum` (written as its integer), `float` or any other integer type that an accepted draft adds; or a field a reply captures, by `match_frame` or by a numeric free argument.

**A captured float.** A float is written by the steps of ECMAScript Number::toString, the form RFC 8785, section 3.2.2.3, gives a double. Its digits are the shortest that read back to the same value. So the float `1.0` is written `1`, and exponent notation starts at the same thresholds as there: from 10^21 upwards (`1e+21`) and below 10^-6 (`1e-7`).

For a field received from a `float32` argument, "the same value" is judged in binary32, with the same formatting; for any other float, an argument of a command included, it is judged in binary64. When several captures of a reply bear one name, the precision is that of the capture that recognised the received message. So 0.1 received as a `float32` is written `0.1`, and not 0.10000000149011612.

**A float that is not finite.** An infinite float, or one that is not a number, has no writing in a path. In `commands[].ways`, a sender does not write a way whose path captures such a float, and takes the next one. In `replies[].emit`, which is one object, a path that captures such a float means the message is not emitted. The rule stops at the capture of a path: a float that is not finite carried by a `float32` argument stays an open point of this draft.

**What the rule leaves alone.** It touches only the capture of a number. Literal segments, and the capture of a text field (a capture of `commands[].osc`, a capture of a received path, a `string` argument), are written as they are. An address with no capture of a number, such as `/pip/go`, is written as before. This draft does not define what a capture of a `bool` or of a `blob` writes in an address, and does not refuse it.

**The names of a command.** A capture of the `path` and a free argument name an argument of the command (`args`) or a capture of `commands[].osc`. The `type` of a free argument agrees with the argument of that name: `u7`, `u14`, `s32`, `int` and `enum` with `int32`, `float` with `float32`, `string` with `string`, `bool` with `bool`, and `blob` with none. A name that is only a capture of `osc` is a piece of an address: its free argument is a `string`. One name may be used several times. The bounds and the named values of a free argument are those the command writes in its `args`.

**The names of a reply.** In one way of a reply, a name is captured once, by its `path` or by one free argument. A capture of the `path` of `emit` and a free argument of `emit` name a field captured by `match_frame` or by a way. The `type` of a free argument of `emit` is that of at least one capture of that name: `int32` for a capture of `match_frame`, `string` for a capture of a `path`, the `type` of the free argument for the others. One name may be used several times.

**What is sent.** A command with no `frame` and no way is admitted and sends nothing, as far as this draft goes. A sender writes only what it has a value for, and otherwise takes the next way.

**The translation.** A reply says what the tool receives (`emit`) from what the device sends. Any other translation between an address of the device and one of a tool is the configuration of the tool.

On "Pip", the address written for a captured number. `o` stands for `"ctrlType": "osc"`.

| Written | The value | The address written |
|---|---|---|
| command `{"osc": "/pip/shift", "args": [{"name": "n", "type": "int", "range": [-12, 12]}], "ways": [{o, "path": ["/pip/shift/", {"capture": "n"}], "args": []}]}` | the `int` `n` is -5 | `/pip/shift/-5` |
| the same command | the `int` `n` is 0 | `/pip/shift/0` |
| command `{"osc": "/pip/gain", "args": [{"name": "g", "type": "float", "range": [0, 1]}], "ways": [{o, "path": ["/pip/gain/", {"capture": "g"}], "args": []}]}` | the `float` `g` is 0.5 | `/pip/gain/0.5` |
| the same command | the `float` `g` is 1.0 | `/pip/gain/1` |
| reply `{"ways": [{o, "path": "/vol", "args": [{"type": "float32", "name": "v"}]}], "emit": {o, "path": ["/pip/vol/", {"capture": "v"}], "args": []}}` | the `float32` `v` is infinite or not a number | none: the reply emits nothing |

On "Pip". Each line is the only element of its list, in a descriptor of 0.8 that is otherwise valid. `o` stands for `"ctrlType": "osc"`.

| Written | Verdict |
|---|---|
| command `{"osc": "/pip/go", "ways": [{o, "path": "/go", "args": []}]}` | admitted |
| command `{"osc": "/pip/rest"}` | admitted: sends nothing |
| command `{"osc": ["/pip/t/", {"capture": "n"}], "ways": [{o, "path": ["/t/", {"capture": "n"}], "args": [{"type": "string", "name": "n"}]}]}` | admitted: `n` is a capture of `osc` |
| command `{"osc": "/pip/vol", "args": [{"name": "v", "type": "u7"}], "ways": [{o, "path": "/vol", "args": [{"type": "int32", "name": "v"}]}]}` | admitted |
| the same command, its argument in the way `{"type": "float32", "name": "v"}` | refused: `BadValue` at `/commands/0/ways/0/args/0` |
| command `{"osc": "/pip/vol", "ways": [{o, "path": "/vol", "args": [{"type": "int32", "name": "v"}]}]}` | refused: `BadValue` at `/commands/0/ways/0/args/0`: no `v` |
| command `{"osc": "/pip/t", "ways": [{o, "path": ["/t/", {"capture": "n"}], "args": []}]}` | refused: `BadValue` at `/commands/0/ways/0/path/1` |
| command `{"osc": ["/pip/t/", {"capture": "n"}], "ways": [{o, "path": ["/t x/", {"capture": "n"}], "args": []}]}` | refused: `BadValue` at `/commands/0/ways/0/path`: an excluded character in the first segment |
| command `{"osc": "/pip/vol", "ways": [{o, "path": "/vol", "args": [{"type": "int32", "control_value": true}]}]}` | refused: `BadValue` at `/commands/0/ways/0/args/0/control_value` |
| command `{"osc": "/pip/go", "ways": [{o, "path": "/go", "args": [], "transmit": "absolute"}]}` | refused: `BadValue` at `/commands/0/ways/0/transmit` |
| command `{"osc": "/pip/go", "forward": {"path": "/go"}}` | refused: `UnknownField` at `/commands/0/forward` |
| subscription `{"on": "startup", "ways": [{o, "path": "/listen", "args": [{"type": "bool", "const": true}]}]}` | admitted |
| subscription `{"ways": [{o, "path": "/listen", "args": [{"type": "int32", "name": "x"}]}]}` | refused: `BadValue` at `/subscriptions/0/ways/0/args/0` |
| subscription `{"forward": {"path": "/listen"}}` | refused: `UnknownField` at `/subscriptions/0/forward` |
| reply `{"match_frame": [240, 125, 3, {"capture": "v"}, 247], "emit": {o, "path": "/pip/vol", "args": [{"type": "int32", "name": "v"}]}}` | admitted |
| reply `{"ways": [{o, "path": "/vol", "args": [{"type": "float32", "name": "v"}]}], "emit": {o, "path": "/pip/vol", "args": [{"type": "float32", "name": "v"}]}}` | admitted |
| the same reply, its argument in `emit` `{"type": "int32", "name": "v"}` | refused: `BadValue` at `/replies/0/emit/args/0` |
| reply `{"emit": {o, "path": "/pip/vol", "args": [{"type": "int32", "name": "v"}]}}` | refused: `BadValue` at `/replies/0/emit/args/0`: nothing captures `v` |
| reply `{"ways": [{o, "path": ["/t/", {"capture": "a"}, {"capture": "b"}], "args": []}]}` | refused: `BadValue` at `/replies/0/ways/0/path` |
| reply `{"ways": [{o, "path": ["/t?/", {"capture": "n"}], "args": []}]}` | refused: `BadValue` at `/replies/0/ways/0/path`: the same in a recognised address |
| reply `{"emit": {o, "path": ["/pip/*/", {"capture": "n"}], "args": []}}` | refused: `BadValue` at `/replies/0/emit/path`: the form is judged before the names |
| reply `{"emit": {o, "path": "/pip/x", "args": [], "recognize": "none"}}` | refused: `UnknownField` at `/replies/0/emit/recognize` |
| reply `{"match_osc": "/vol", "emit_osc": "/pip/vol"}` | refused: `UnknownField` at `/replies/0/match_osc` |

### What a reader refuses

#### On a way of a control

`W` stands for `/cc_params/entries/N/ways/M`, `A` for `W/args/K`.

A reader reports one fault. For a way of kind `osc` of a descriptor of 0.8, it is the first met in this order:

1. A key of the way that its version does not define, then the form of the fields that 0.7 defines on a way, in this order: `ctrlType`, `ctrlIndex`, `value_bits`, `range`, `transmit`, `recognize`, `nrpn_lsb_range`, `in`, `slice` (a value of another type, a word outside its list). Both are judged as in 0.7.
2. Rows 1 and 2 of the table.
3. The arguments, one after the other in the written order, the one entirely before the next: rows 3 to 7, applied to that argument. A second `control_value` and a `name` written twice are faults of the later argument. Whether an argument is the last is known from the length of the list, at its turn.
4. Rows 8 and 9.

Inside one step, and for one argument, the lines of the table are taken from top to bottom.

| | Fault | At | Kind | Seen by |
|---|---|---|---|---|
| 1 | `path` absent, then `args` absent | `W/path`, `W/args` | `Missing` | the schema (at `W`) and the reader |
| 2 | a `path` that is not a string, does not start with `/`, or holds a space or one of `? * [ ] { }` | `W/path` | `BadValue` | the schema and the reader |
| 2 | an `args` that is not a list | `W/args` | `BadValue` | the schema and the reader |
| 3 | an argument that is not an object | `A` | `BadValue` | the schema and the reader |
| 3 | a key that is none of `type`, `const`, `control_value`, `name`, `count` or a note | `A/<key>` | `UnknownField` | the schema (at `A`) and the reader |
| 3 | an argument with no `type` | `A/type` | `Missing` | the schema (at `A`) and the reader |
| 3 | a `type` outside `int32`, `float32`, `string`, `blob` and `bool` | `A/type` | `BadValue` | the schema and the reader |
| 3 | none, or more than one, of `const`, `control_value` and `name` | `A` | `BadValue` | the schema and the reader |
| 4 | a `const` that is not of the `type`: for `int32`, an integer outside 32 bits too; for `blob`, anything but a list of integers from 0 to 255 | `A/const` | `BadValue` | the schema and the reader |
| 5 | a `control_value` that is not `true`, or on a `type` other than `int32` and `float32` | `A/control_value` | `BadValue` | the schema and the reader |
| 5 | a second `control_value` | `A/control_value`, the second | `BadValue` | the schema (at `W/args`) and the reader |
| 6 | a `name` that is not of the form | `A/name` | `BadValue` | the schema and the reader |
| 6 | a `name` written twice | `A/name`, the second | `BadValue` | the reader alone |
| 7 | `count` on an argument that is not free | `A/count` | `BadValue` | the schema (at `A`) and the reader |
| 7 | `count` on a free argument that is not the last | `A/count` | `BadValue` | the reader alone |
| 7 | a `count` that is not a list of two | `A/count` | `BadValue` | the schema and the reader |
| 7 | a `low` that is not an integer of 0 or more, then a `high` that is not an integer of 1 or more | `A/count/0`, `A/count/1` | `BadValue` | the schema and the reader |
| 7 | `low` above `high` | `A/count` | `BadValue` | the reader alone |
| 8 | `ctrlIndex`, then `value_bits`, then `nrpn_lsb_range` on an `osc` way | that field | `BadValue` | the schema and the reader |
| 8 | `transmit`, then `recognize`, `relative` or `both` | that field | `BadValue` | the schema and the reader |
| 9 | `range`, then `slice`, on a way with no `control_value` argument | that field | `BadValue` | the schema and the reader |
| 10 | `path`, then `args`, on a way of `cc_params` of another `ctrlType`; reported before the other faults of the fields of that kind | `W/path`, `W/args` | `BadValue` | the schema and the reader |
| 10 | `path`, then `args`, on a `sysex` way of a `params` entry | `/params/entries/N/ways/M/path` or `/args` | `UnknownField` | the schema (at the way) and the reader |
| 11 | an `osc` way in `params`; its own faults of rows 1 to 9 come first | `/params/entries/N/ways/M/ctrlType` | `BadValue` | the schema and the reader |
| 12 | an address claimed twice | the later way, `W` | `BadValue` | the reader alone |
| 13 | `ctrlType: "osc"` in a descriptor of 0.7 | `W/ctrlType`, or the same place under `/params` | `BadValue` | the schema of 0.7 and the reader |
| 13 | `path` or `args` on a way in a descriptor of 0.7; reported before `ctrlType` | `W/path`, `W/args`, or the same place under `/params` | `UnknownField` | the schema of 0.7 (at the way) and the reader |

A descriptor of 0.7 that writes `ways` on a command, a subscription or a reply, or `emit` on a reply, is refused as `UnknownField` at that field, as its schema says. A descriptor of 0.4 to 0.6 gets the fault of its version: one that holds `ways` is refused at `ways`, and `path` or `args` on a control is `UnknownField` at that field. A file with `midi_of` is judged on its own text, in its own version, before it is joined, as for any field.

#### On a command, a subscription or a reply

`M` stands for a message: `/commands/N/ways/M`, `/subscriptions/N/ways/M`, `/replies/N/ways/M` or `/replies/N/emit`; `A` for `M/args/K`. A reader reports one fault: first the keys and the forms, each message judged entirely before the next in the written order (in a reply, `ways` before `emit`), by rows 14 to 18; then the names, in the same order, by rows 19 to 21.

| | Fault | At | Kind | Seen by |
|---|---|---|---|---|
| 14 | `forward` on a command or a subscription; `match_osc`, `match_args`, `emit_osc` or `emit_args` on a reply, in a descriptor of 0.8 | that field | `UnknownField` | the schema (at the object) and the reader |
| 14 | a `ways` that is not a list; a message that is not an object | `ways`, `M` | `BadValue` | the schema and the reader |
| 15 | a key that the place does not take: `ctrlIndex`, `value_bits`, `nrpn_lsb_range`, `range`, `in`, `slice`, and on `emit` `transmit` and `recognize`; any other key that is not a note | `M/<key>` | `UnknownField` | the schema (at `M`) and the reader |
| 15 | `ctrlType`, then `path`, then `args` absent | that field | `Missing` | the schema (at `M`) and the reader |
| 15 | a `ctrlType` other than `osc` | `M/ctrlType` | `BadValue` | the schema and the reader |
| 16 | a `path` that is neither a string nor segments of the form above, captures side by side in `replies[].ways` included | `M/path` | `BadValue` | the schema and the reader |
| 17 | an `args` that is not a list; an argument: rows 3, 4, the form of `name` (row 6) | as in those rows | as in those rows | the schema and the reader |
| 17 | `control_value`, then `count` | `A/control_value`, `A/count` | `BadValue` | the schema and the reader |
| 18 | `transmit`, then `recognize`, with another value than the place fixes | that field | `BadValue` | the schema and the reader |
| 19 | a capture of a `path` of a command that names no argument and no capture of `osc`; any capture of a `path` of a subscription | `M/path/S`, the segment | `BadValue` | the reader alone |
| 19 | a free argument of a command that names no argument and no capture of `osc`, or whose `type` does not agree; any free argument of a subscription | `A` | `BadValue` | the reader alone |
| 20 | a name captured twice in one way of a reply | the later `M/path/S` or `A/name` | `BadValue` | the reader alone |
| 21 | a capture or a free argument of `emit` that no capture of the reply gives, or whose `type` is that of none | `M/path/S`, `A` | `BadValue` | the reader alone |

A command carries, with its `osc` and its `args`, everything row 19 reads: a file with `midi_of` is judged on its own commands, and a route of the file replaces the route of its target whole (section 23.7 of 0.7).

The schema says that a text is refused, and may report several errors for one text. The kind and the address of a fault are those of the reader.

### Cases of form

On "Pip". Each line is the only way of the control `/cc_params/entries/0` of a descriptor of 0.8 that is otherwise valid, unless the line says another version. Every way has `"ctrlType": "osc"` unless the line writes another.

| Written beside `ctrlType` | Verdict |
|---|---|
| `"path": "/pip/go", "args": []` | admitted: a message with no argument |
| `"path": "/pip/note", "args": [{"type": "string", "const": "on"}, {"type": "int32", "control_value": true}]` | admitted |
| `"path": "/pip/say", "args": [{"type": "string", "name": "word", "count": [0, 4]}]` | admitted |
| `"args": []` | refused: `Missing` at `W/path` |
| `"path": "pip/go", "args": []` | refused: `BadValue` at `W/path` |
| `"path": "/pip/*", "args": []` | refused: `BadValue` at `W/path` |
| `"path": "/pip/go", "args": "i"` | refused: `BadValue` at `W/args` |
| `"path": "/pip/go", "args": [{"type": "int", "name": "x"}]` | refused: `BadValue` at `W/args/0/type` |
| `"path": "/pip/go", "args": [{"type": "int32", "const": -2147483648}]` | admitted |
| `"path": "/pip/go", "args": [{"type": "int32", "const": 2147483648}]` | refused: `BadValue` at `W/args/0/const` |
| `"path": "/pip/go", "args": [{"type": "float32", "const": 0.5}]` | admitted |
| `"path": "/pip/go", "args": [{"type": "float32", "control_value": true}], "range": [0, 1]` | admitted |
| `"path": "/pip/go", "args": [{"type": "float32", "const": "0.5"}]` | refused: `BadValue` at `W/args/0/const` |
| `"path": "/pip/go", "args": [{"type": "string", "const": 1}]` | refused: `BadValue` at `W/args/0/const` |
| `"path": "/pip/go", "args": [{"type": "string", "control_value": true}]` | refused: `BadValue` at `W/args/0/control_value` |
| `"path": "/pip/go", "args": [{"type": "blob", "const": [0, 255]}]` | admitted |
| `"path": "/pip/go", "args": [{"type": "blob", "name": "data"}]` | admitted |
| `"path": "/pip/go", "args": [{"type": "blob", "const": [256]}]` | refused: `BadValue` at `W/args/0/const` |
| `"path": "/pip/go", "args": [{"type": "blob", "control_value": true}]` | refused: `BadValue` at `W/args/0/control_value` |
| `"path": "/pip/go", "args": [{"type": "bool", "const": false}]` | admitted: the tag `F` |
| `"path": "/pip/go", "args": [{"type": "bool", "const": 0}]` | refused: `BadValue` at `W/args/0/const` |
| `"path": "/pip/go", "args": [{"type": "bool", "control_value": true}]` | refused: `BadValue` at `W/args/0/control_value` |
| `"path": "/pip/go", "args": [{"type": "int32"}]` | refused: `BadValue` at `W/args/0` |
| `"path": "/pip/go", "args": [{"type": "int32", "const": 1, "name": "x"}]` | refused: `BadValue` at `W/args/0` |
| `"path": "/pip/go", "args": [{"type": "int32", "const": "1"}]` | refused: `BadValue` at `W/args/0/const` |
| `"path": "/pip/go", "args": [{"type": "int32", "control_value": true}, {"type": "int32", "control_value": true}]` | refused: `BadValue` at `W/args/1/control_value` |
| `"path": "/pip/go", "args": [{"type": "int32", "name": "x"}, {"type": "int32", "name": "x"}]` | refused: `BadValue` at `W/args/1/name` |
| `"path": "/pip/go", "args": [{"type": "int32", "name": "x", "count": [1, 2]}, {"type": "int32", "name": "y"}]` | refused: `BadValue` at `W/args/0/count` |
| `"path": "/pip/go", "args": [{"type": "int32", "name": "x", "count": [0, 0]}]` | refused: `BadValue` at `W/args/0/count/1` |
| `"path": "/pip/go", "args": [{"type": "int32", "name": "x", "count": [3, 2]}]` | refused: `BadValue` at `W/args/0/count` |
| `"path": "/pip/go", "args": [], "ctrlIndex": [1]` | refused: `BadValue` at `W/ctrlIndex` |
| `"path": "/pip/go", "args": [], "recognize": "both"` | refused: `BadValue` at `W/recognize` |
| `"path": "/pip/go", "args": [], "range": [0, 1]` | refused: `BadValue` at `W/range` |
| `"path": "/pip/go", "args": [{"type": "int32", "const": "1"}, {"name": "y"}]` | refused: `BadValue` at `W/args/0/const`: the first argument before the second |
| `"path": "/pip/go", "args": [{"type": "int32", "name": "x", "count": [1, 2]}, {"type": "double", "name": "y"}]` | refused: `BadValue` at `W/args/0/count`: the first argument before the second |
| `"path": "/pip/go", "args": [{"type": "double", "name": "x", "unit": "Hz"}]` | refused: `UnknownField` at `W/args/0/unit`: the key before the `type` |
| `"path": "pip/go", "args": [], "recognize": "twice"` | refused: `BadValue` at `W/recognize`: the form of a field of 0.7 before `path` |
| `"ctrlType": "cc", "ctrlIndex": [7], "path": "/pip/go"` | refused: `BadValue` at `W/path` |
| `"path": "/pip/go", "args": []` in a descriptor of 0.7 | refused: `UnknownField` at `W/path` |
| nothing, in a descriptor of 0.7 | refused: `BadValue` at `W/ctrlType` |

### What a converter does

Each way of 0.7 is a way of 0.8 with the same meaning. A converter from 0.7 writes each OSC message of 0.7 as an osc way where it stood. It writes no way in `cc_params`, creates no control, and writes no `control_value`, `range`, `role` or `expects`.

| In 0.7 | Written in 0.8 |
|---|---|
| `forward` of a command or of a subscription | one way in `ways` of the same object, `transmit: "none"`, `recognize: "absolute"`; `args: []` when `forward.args` is absent |
| `match_osc` with `match_args` of a reply | one way in `ways` of the reply, `transmit: "absolute"`, `recognize: "none"`; `path` from `match_osc`, one free argument per element of `match_args`, in order |
| `emit_osc` with `emit_args` of a reply | `emit`: `path` from `emit_osc`, `args` from `emit_args`; `args: []` when `emit_args` is absent |

A path is taken as written, segments included. The arguments, in order:

| In 0.7 | `type` and the rest |
|---|---|
| a literal integer, written with no fraction and no exponent | `int32`, `const` |
| any other literal number | `float32`, `const` |
| a literal string | `string`, `const` |
| a literal boolean | `bool`, `const` |
| `{"arg": name}` or `{"capture": name}` in a `forward` | the free argument `name`, its type from the argument of the command of that name: `u7`, `u14`, `s32`, `int` and `enum` give `int32`, `float` gives `float32`, `string` `string`, `bool` `bool` |
| an element of `match_args` | the free argument of that name: `int` gives `int32`, `float` `float32`, `string` `string`, `bool` `bool` |
| `{"capture": name}` in `emit_args` | the free argument `name`, its type that of what captures the name: `int32` from `match_frame`, `string` from a capture of `match_osc`, the converted type from `match_args` |

**What it cannot carry.** A message is written whole or not at all. When one element of a message cannot be carried, the converter writes no part of that message, names the element at its pointer, and keeps its fields of 0.7 unchanged as notes on their object: `_forward`; `_match_osc` and `_match_args`; `_emit_osc` and `_emit_args` (when a key is taken, `_forward_2`, `_forward_3` and so on, the first free, as in section 5.3.3 of 0.7). The object stays, admitted in 0.8, with what could be carried. These cannot be carried:

- the messages of an object that has a `script`, since the script may change or read what is written (the `script` stays);
- a type of `match_args` other than `int`, `float`, `string` and `bool`;
- a name with no declared type, or with two types that contradict each other (two arguments of one name, or one name captured with two types);
- an integer outside 32 bits;
- `{"arg": name}` in `emit_args`, which names an argument no reply has, and any name in a subscription;
- a name in a path or in the arguments that nothing gives, and a name captured twice by `match_osc` and `match_args`;
- a `match_osc` with no `match_args`, since 0.7 does not say that the message has no argument;
- a `match_args` with no `match_osc`;
- an address that the `path` of 0.8 refuses (no leading `/`, a space or a pattern character), and a name that is not of the form of an argument name;
- an `emit_osc` with a capture or an argument that only a message which could not be carried gives.

On "Pip". Commands, replies and a subscription of 0.7, then what the converter writes:

```json
{
  "commands": [
    {
      "osc": ["/pip/track/", { "capture": "n" }, "/mute"],
      "args": [{ "name": "n", "type": "u7" }, { "name": "on", "type": "bool" }],
      "forward": { "path": ["/track/", { "capture": "n" }], "args": ["mute", 2, 0.5, { "arg": "on" }, { "capture": "n" }] }
    }
  ],
  "replies": [
    {
      "match_osc": ["/track/", { "capture": "n" }, "/name"],
      "match_args": [{ "name": "label", "type": "string" }],
      "emit_osc": ["/pip/track/", { "capture": "n" }, "/name"],
      "emit_args": [{ "capture": "label" }, { "capture": "n" }, true]
    },
    { "match_frame": [240, 125, 3, { "capture": "v" }, 247], "emit_osc": "/pip/volume", "emit_args": [{ "capture": "v" }] }
  ],
  "subscriptions": [{ "on": "startup", "forward": { "path": "/listen", "args": [9000] } }]
}
```

```json
{
  "commands": [
    {
      "osc": ["/pip/track/", { "capture": "n" }, "/mute"],
      "args": [{ "name": "n", "type": "u7" }, { "name": "on", "type": "bool" }],
      "ways": [
        {
          "ctrlType": "osc",
          "path": ["/track/", { "capture": "n" }],
          "args": [
            { "type": "string", "const": "mute" },
            { "type": "int32", "const": 2 },
            { "type": "float32", "const": 0.5 },
            { "type": "bool", "name": "on" },
            { "type": "int32", "name": "n" }
          ],
          "transmit": "none",
          "recognize": "absolute"
        }
      ]
    }
  ],
  "replies": [
    {
      "ways": [
        {
          "ctrlType": "osc",
          "path": ["/track/", { "capture": "n" }, "/name"],
          "args": [{ "type": "string", "name": "label" }],
          "transmit": "absolute",
          "recognize": "none"
        }
      ],
      "emit": {
        "ctrlType": "osc",
        "path": ["/pip/track/", { "capture": "n" }, "/name"],
        "args": [{ "type": "string", "name": "label" }, { "type": "string", "name": "n" }, { "type": "bool", "const": true }]
      }
    },
    {
      "match_frame": [240, 125, 3, { "capture": "v" }, 247],
      "emit": { "ctrlType": "osc", "path": "/pip/volume", "args": [{ "type": "int32", "name": "v" }] }
    }
  ],
  "subscriptions": [
    {
      "on": "startup",
      "ways": [
        { "ctrlType": "osc", "path": "/listen", "args": [{ "type": "int32", "const": 9000 }], "transmit": "none", "recognize": "absolute" }
      ]
    }
  ]
}
```

What is not carried, one object per line. `E` stands for `{"ctrlType": "osc", "path": "/pip/x", "args": []}`, and `…` for the value of 0.7, unchanged.

| Object of 0.7 | Written in 0.8 | Named |
|---|---|---|
| command `{"osc": "/pip/a", "script": "return nil", "forward": {"path": "/a"}}` | `{"osc": "/pip/a", "script": "return nil", "_forward": …}` | `/commands/0/script` |
| command `{"osc": "/pip/b", "forward": {"path": "/b", "args": [{"arg": "x"}]}}` | `{"osc": "/pip/b", "_forward": …}` | `/commands/0/forward/args/0`: no type |
| command whose `args` declare `x` twice, `u7` and `string`, with `"forward": {"path": "/b", "args": [{"arg": "x"}]}` | the command with `_forward` | `/commands/0/forward/args/0`: two types |
| command `{"osc": "/pip/c", "forward": {"path": "/c", "args": [3000000000]}}` | `{"osc": "/pip/c", "_forward": …}` | `/commands/0/forward/args/0`: outside 32 bits |
| command `{"osc": "/pip/d", "forward": {"path": "d"}}` | `{"osc": "/pip/d", "_forward": …}` | `/commands/0/forward/path` |
| subscription `{"forward": {"path": "/s", "args": [{"arg": "x"}]}}` | `{"_forward": …}` | `/subscriptions/0/forward/args/0` |
| reply `{"match_osc": "/e", "match_args": [{"name": "x", "type": "double"}], "emit_osc": "/pip/x"}` | `{"_match_osc": …, "_match_args": …, "emit": E}` | `/replies/0/match_args/0/type` |
| reply `{"match_osc": "/e", "emit_osc": "/pip/x"}` | `{"_match_osc": …, "emit": E}` | `/replies/0/match_osc`: no `match_args` |
| reply `{"match_frame": [240, 125, 4, 247], "emit_osc": "/pip/x", "emit_args": [{"arg": "x"}]}` | `{"match_frame": …, "_emit_osc": …, "_emit_args": …}` | `/replies/0/emit_args/0` |
| reply `{"match_osc": "/e", "emit_osc": "/pip/x", "emit_args": [{"capture": "x"}]}` | `{"_match_osc": …, "_emit_osc": …, "_emit_args": …}` | `/replies/0/match_osc`, then `/replies/0/emit_args/0` |

A descriptor admitted in 0.7 converts to a descriptor admitted in 0.8, as far as this draft goes.

### The example: cybermidi

cybermidi is a software that carries MIDI between hosts in OSC messages: `dstroud/cybermidi` at revision `5d8bc68`, file `lib/mod.lua`, read on 2026-11-27. Only facts are cited here; no code is copied.

```json
{
  "$schema": "https://w3id.org/osd/0.8/device.schema.json",
  "device": {
    "name": "cybermidi",
    "osc_prefix": "/cybermidi",
    "kind": "software",
    "transport": { "kind": "osc", "port": 10111 }
  },
  "cc_params": {
    "entries": [
      {
        "osc": "/midi_message",
        "expects": "trigger",
        "ways": [
          { "ctrlType": "osc", "path": "/cybermidi_msg", "args": [{ "type": "int32", "name": "byte", "count": [1, 3] }] }
        ]
      },
      {
        "osc": "/ping",
        "expects": "trigger",
        "ways": [
          { "ctrlType": "osc", "path": "/cybermidi_ping", "args": [{ "type": "string", "const": "ping" }] }
        ]
      },
      {
        "osc": "/register",
        "expects": "trigger",
        "ways": [
          {
            "ctrlType": "osc",
            "path": "/cybermidi_reg",
            "args": [
              { "type": "string", "const": "reg" },
              { "type": "string", "name": "ip" },
              { "type": "string", "name": "host_name" }
            ]
          }
        ]
      }
    ]
  },
  "sources": [
    {
      "type": "contributed",
      "author": "dstroud",
      "url": "https://github.com/dstroud/cybermidi/blob/5d8bc68/lib/mod.lua",
      "commit": "5d8bc68",
      "license": "GPL-3.0",
      "notes": "Facts read from the code. The licence is to be confirmed in the LICENSE file."
    }
  ]
}
```

Each way works on both sides: the software sends and receives each of the three messages.

| `path` | In `lib/mod.lua` | A caller that sends it gives | A caller that receives it gets |
|---|---|---|---|
| `/cybermidi_msg` | sent, lines 147–195; received, lines 203–205 | from 1 to 3 integers for `byte` | the values of `byte`, 1 to 3, in order |
| `/cybermidi_ping` | sent, line 400; received, line 208 | nothing: the constant `"ping"` is written | nothing: the control is reached |
| `/cybermidi_reg` | sent, line 213; received, lines 216–227 | a string for `ip` and one for `host_name`, after the constant `"reg"` | `ip`, then `host_name` |

- The types of the arguments are read from the Lua code. No message was captured.
- The licence is reported as GPL-3.0. It is to be confirmed in the `LICENSE` file of the repository before the proposal is a candidate.
- The `osc` addresses of the controls (`/midi_message`, `/ping`, `/register`) and the prefix are chosen for this draft. No role and no title is given to a control.

What the example does not say is listed under "Open points".

## What a reference does

The need: to describe an OSC message that a device or a software sends or receives, with its address and its arguments.

| Reference | What it does of this need | Read at its source for this draft |
|---|---|---|
| OSCQuery (`github.com/Vidvox/OSCQueryProposal`, `README.md`) | `FULL_PATH` is the full address of a node. `TYPE` is the OSC type tag string of the method, one character per argument, and the arrays of values and ranges follow it. `OVERLOADS` gives the other type tag strings a method answers. `RANGE` gives for each argument `MIN`, `MAX` or `VALS`, the list of the only values accepted. `ACCESS` is an integer mask from 0 to 3: no value, retrieve, set, both. No attribute read there repeats an argument a variable number of times. | Yes: branch `master`, on 2026-11-27. |
| OSC 1.0 (`opensoundcontrol.stanford.edu/spec-1_0.html`) | A message is an address pattern, a type tag string and the arguments. An address starts with `/`; the names in it exclude the space and `# * , / ? [ ] { }`; a pattern matches addresses with `?`, `*`, `[]` and `{}`. The required tags are `i`, `f`, `s` and `b`, with others listed as nonstandard. It declares no direction, no range and no meaning of an argument. | Yes: on 2026-11-27. |
| MIDI 2.0 Property Exchange | A controller is said by `ctrlType` and `ctrlIndex`, with `transmit` and `recognize` (M2-117-UM, as section 22.1 of 0.7 lists them). The properties listed there hold no OSC address and no OSC argument. | No. Taken from the text of 0.7. M2-117-UM and the other resources are to be read before the proposal is a candidate. |
| MIDNAM (`MIDINameDocument10.dtd`, `MIDIEvents10.dtd`) | It names MIDI messages and their values. Neither file declares an element or an attribute for OSC. | Yes: the two DTD files kept in `osd-formats/tests/data/`. |

### Correspondence with OSCQuery

| OSCQuery | In an osc way | The departure, and its reason |
|---|---|---|
| `FULL_PATH`: the full address of a node | `path` | The name: `path` is the one `forward` of 0.7 writes for an OSC address. The form: outside a control it may hold captures, where one description stands for a family of addresses, which a server that lists its nodes does not need. |
| `TYPE`: the type tag string, one character per argument | the `type` of each element of `args`, in order: `int32` for `i`, `float32` for `f`, `string` for `s`, `blob` for `b`, `bool` for `T` and `F` | The name and the form: a list of typed objects, since a string of tags would hide a structure in a string, and the constant, the value of the control and the name of an argument would stand in other arrays matched by position. Words for letters, read without the table of tags. `bool` for two tags: the tag is the value. |
| `RANGE`: for each argument `MIN`, `MAX` or `VALS` | `range`, the same word, `[lowest, highest]` on the way: `MIN` and `MAX` of the argument with `control_value`. The named values of the control are its `values` (`VALS`). The bounds of a free argument of a command are the `range` and `values` of the `args` of the command. `const` is `VALS` of one value. | A list of two for two named keys, the form every range of OSD takes. One argument of a way has a scale, which the control converts from; the others are described where their argument is declared, once. The bounds are integers, as the reference scale is. A free argument of a way of a control or of a reply has no bounds. |
| `ACCESS`: a mask, 0 to 3 | `transmit` and `recognize` (table of "The direction") | Two fields for the two sides, those of Property Exchange, which the ways of a control already use: they say who sends the message, and `ACCESS` says who may read or set a value. |

Where the draft departs further:

- **A constant argument** is part of the message, which a receiver compares and a sender writes with no choice, so it has its own key, `const`.
- **A repeated argument**, with `count`, where `TYPE` is a string of a fixed number of arguments and other lengths are other strings in `OVERLOADS`. Reason: one message of a variable length is one way.
- **The message a tool receives** (`replies[].emit`), which OSCQuery does not have. Reason: 0.7 describes it, and it is kept in the same object rather than in a second form.

## Open points

- **The bytes of the tunnel of cybermidi.** The draft does not say what MIDI meaning the integers of `/cybermidi_msg` carry, nor their extent.
- **The destination of the messages of cybermidi**: the broadcast of `/cybermidi_ping` on the subnet, and where each message is sent.
- **The reply of cybermidi**: that a `/cybermidi_reg` answers a `/cybermidi_ping`.
- **The other addresses cybermidi receives**, which it passes to the current script (lines 233–234).
- **The other type tags of OSC** (`h`, `t`, `d`, `N`, `I` and the others).
- **A float that is not a number**: what a receiver does with a `float32` that is infinite or not a number.
- **A `match_osc` with no `match_args`** in 0.7: whether the message has no argument or arguments left unsaid. The converter does not carry it.
- **The arguments of a reading.** The names of a way of a command are checked against the `args` of the command, not against those of a reading (section 5.3.4 of 0.7).
- **One message in two places.** The draft does not say what a receiver does with a message that both a way of a control and a way of a reply recognise.
- **The names `emit` and `replies[].ways`** are chosen by this draft.
- **The characters of a `path` and of a string.** OSC 1.0 also excludes `#` and `,` from the names of an address, and writes strings in non-null ASCII. This draft refuses neither.
- **More values than `high`.** The draft does not say what a sender does when its caller gives more values than `count` admits, or a value that is not of the type.
- **The licence of cybermidi** is to be confirmed in its `LICENSE` file, and its types by a capture.
- **The references** marked as not read are to be read at their source.

## Objections

None yet.
