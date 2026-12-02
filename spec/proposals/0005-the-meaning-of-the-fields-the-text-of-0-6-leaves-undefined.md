# 0005 — The meaning of the fields the text of 0.7 leaves undefined

## Status

- State: `accepted`
- Candidate since: —
- Under the trial: yes, accepted under the trial of [PROCESS.md](../PROCESS.md)

Accepted by the owner on 2026-12-01: « je valide ta proposition pour la 0005 », to: « Tu acceptes 0005 une fois réécrite […], sans attendre le délai de candidature ; les références sont lues avant ; chaque tension que la 0.7 peut résoudre devient une question qui t'est posée pour la 0.7. » The owner lifted for 0005 the delay of candidacy ([PROCESS.md](../PROCESS.md), section 3): 0005 waited no 14 days.

What is accepted: the definitions, under the rule the owner decided on 2026-11-24 after reading the first draft: the definition of a field is the intention it was created with, not the plain sense of its name and not what one descriptor happens to hold. What is not decided by this acceptance: the questions for 0.7 (section "Tensions with the intentions of OSD") and the 5 pointers of the section "Questions for the owner", which stay open.

A published version never changes and an accepted proposal enters the text of the next one ([PROCESS.md](../PROCESS.md), section 1): the publication of 0.7 waited for this acceptance, and the definitions enter 0.7 before it is published. An answer of the owner that changes a field, a value or a rule is written in a new proposal that targets 0.7 ([PROCESS.md](../PROCESS.md), sections 1 and 2, as a PEP is replaced by another PEP); the accepted 0005 keeps its text.

Amended on 2026-12-01, before the acceptance: the owner decided that this proposal targets 0.7 ("oui pour faire viser la 0.7", to the question whether proposal 0005 targets 0.7), the patch version 0.6.1 it was written for being cancelled. The target, the pointers, the count, the definitions and the tensions are set against 0.7 (section "What changed with the target 0.7").

## What it changes

The text of 0.7 (`spec/0.7.md`) and the descriptions of its schemas (`schemas/0.7/`): descriptions only, no field, no value and no rule changes, and every 0.7 descriptor stays valid. Neither `spec/0.7.md` nor the descriptions of `schemas/0.7/` carry the accepted definitions yet: they enter 0.7 before its publication.

## Why

This follows the cycle of proposals because it states a meaning that the text of 0.7 does not give, which is not a restatement of that text.

What this brings to the sharing of sounds on devices: a third party who reads the text of OSD alone knows what every field is, so that the format can be implemented from its text. What is wrong without it: of the 258 properties of `schemas/0.7` with no description, 86 are given no meaning by the text of 0.7: this proposal defines 75, leaves 5 to the owner, and 6 are the boolean schema `false`, which forbids a key (below). Annex A of 0.7 ("What 0.6 changes") still says that the fifteen fields of 0.5 that had no case, `first_pc`, `first_number` and `wrap_sysex` among them, are "each defined in this text and shown by a case"; nowhere else does `spec/0.7.md` name these three.

## What changed with the target 0.7

Removed from the definitions of the draft of 2026-11-24:

| Field | Why |
|---|---|
| `transport.kind`, `host`, `port`, `reply_port`, `passthrough_prefix` | section 5.3.8 of `spec/0.7.md` says what each is, and `schemas/0.7` describes them |
| `transport.rate_limit_hz` | no field of 0.7 (section 5.3.2) |
| `identity.sends` | no field of 0.7 (section 5.3.2) |
| `sources[].imported_at` | forbidden in every source of 0.7 (section 5.3.2): its schema is `false`, counted with the other schemas `false` |

`command.forward` stays defined: section 5.3.8 says when it is sent, not what it carries.

Rewritten from the text of 0.7, which contradicts a detail of the earlier definition; the original words stay quoted as they were:

| Field | Detail left out, and what 0.7 says |
|---|---|
| `command.forward` | "in place of a frame": a command may write both `frame` and `forward` (section 5.3.8). "`{name}`": an argument is a literal, `{"arg": name}` or `{"capture": name}` (section 9.2) |
| `device.device_id` | the maker's id it follows is the field `identity.manufacturerId` (section 5.3.5) |
| `identity.family`, `identity.member` | "`{family}`", "`{member}`": a frame writes the elements `{"identity": "family"}` and `{"identity": "member"}` (section 8.1) |
| `reply.match_args[].name` | "`{bpm}`": the emitted message takes a value as `{"capture": name}` (section 9.2) |

The fields that 0.7 moves onto the ways of a control, adds to its readings (which hold no `state`), to its possible meanings and to the contexts of a device had no definition in the earlier draft: sections 5.3.3, 5.3.6 and 5.3.9 say what they are (last section).

## The count and the list

The list of the properties without a description in `schemas/0.7` was replayed with the command `osd-reference undescribed schemas/0.7` of the reference part: 258 lines, identical to the committed list (`reference/undescribed-0.7.txt`). Each line, a kind and a pointer, is counted once below.

| What the 258 are | Count | Where |
|---|---|---|
| Defined by this proposal | 75 | section "The definitions" |
| Left to the owner | 5 | section "Questions for the owner" |
| The boolean schema `false`, defining nothing | 6 | below |
| Meaning already given by `spec/0.7.md` | 172 | section "The lines whose meaning the text of 0.7 gives" |
| Total | 258 | |

A field is held as given by the text of 0.7 when a text that 0.7 adds to `spec/0.6.md` says what it is, and not only when it serves; the judgement already made on the text inherited from 0.6 stands.

The six schemas `false` forbid a key where they stand; they hold no description and this proposal defines nothing for them:

- `device #/$defs/cc_way/allOf/0/then/properties/ctrlIndex`
- `device #/$defs/cc_way/allOf/3/then/properties/value_bits`
- `device #/$defs/resource/$defs/file_write_step/else/properties/chunk_bytes`
- `device #/$defs/resource/$defs/file_write_step/else/properties/coding`
- `device #/$defs/source/properties/imported_at`
- `sound #/then/properties/category_source`

The first two forbid `ctrlIndex` and `value_bits` on some kinds of way (section 5.3.3); the next two forbid, on a step that is not a write, two keys that are described where they are properties (`schemas/0.7/device.schema.json:559-560, 565`); the fifth is the removed key of section 5.3.2; the last forbids `category_source` in a sound without `category` (`spec/0.7.md:219`).

## What a proof is

The rule of the owner: a field is what it was created as. The kinds of evidence, in this order:

- **intention d'origine** (original intention): words written when the field was created, quoted. Three sources: **A**, osc-bridge, `docs/DEVICE_JSON_SCHEMA.md` (2026-05-14 to 2026-11-16), where the format was born; **B**, the schemas of OSD 0.1 (`schemas/0.1`, commit 3983e0b), also an older example when the field did not change; **C**, SyntHub, preset model and public API documentation, where sounds and firmwares were born. Each quotation of A names the project, a commit of its public repository that holds the words, and the line of the file at that commit (the file is no longer in the latest tree of osc-bridge). Each quotation of C names the public page of SyntHub (documentation of the API, or blog) where the words are read, pages read on 2026-12-01; where they were found on no such page (searched: the home page, the API documentation, the blog and its posts, `llms.txt`, `llms-full.txt`, and the pages `osd`, `build`, `changelog`, `describe-device`, `getting-started`, `credits`, `connect` and `MCP`), the line says "source non publique (SyntHub)".
- **lecteur**: what the reader does or says, as `file:line` of `osd/src` (or of `osd-formats/src`, which reads and writes descriptors too);
- **cas**: a conformance case of `conformance/`;
- **exemple**: a descriptor of `examples/`, or the `examples` of a schema;
- **sens du nom**: the ordinary sense of the name, last, said as such, used only where the name, the type of the schema and at least one example or case describe the same thing without ambiguity.

Every definition is one sentence, says what the field is, and was set against each occurrence of the field in the 0.6 descriptors of the repository (examples and cases), against `schemas/0.7`, `spec/0.7.md` and the cases of `conformance/0.7`: none contradicts it. Where 0.7 contradicted the earlier definition, it is rewritten from the text of 0.7 (section "What changed with the target 0.7"). Where an original intention does contradict a descriptor or the text of 0.7, the definition leaves the contradicted detail out and the contradiction is listed in the tensions or in that section. The line numbers of a `lecteur` are those of the tree of the first draft (commit 7ce84ea); the section numbers of the text are those of `spec/0.7.md`. Where no original words were found, the line says "no original words found". A definition about a transport is worded from the side of the software that is reached and names no reader.

## The definitions

A pointer is a line of `reference/undescribed-0.7.txt`, of the kind that its heading names.

### Device: arguments, commands, triggers

- `#/$defs/arg/properties/default` — the value the argument takes when a message gives none, of the type of the argument. Original: A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:43`), `{"name":"mode","type":"enum","values":{"user":0,"arturia":1,"daw":2},"default":"user"}`; lecteur `osd/src/device.rs:1288-1289`.
- `#/$defs/arg/properties/type` — the kind of value the argument carries, one of `u7` (0..127, one byte), `u14` (0..16383), `s32` (signed), `int`, `float`, `bool`, `string`, `enum`. Original: the table "Arg types": A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:173-181`) for u7 0..127 one byte, u14 0..16383, enum "see `values`" "integer after lookup", string, bool 0/1; A (osc-bridge `7ac1aff`, `docs/DEVICE_JSON_SCHEMA.md:264`) for s32, its `range`, signed; lecteur `osd/src/device.rs:1274-1277, 1285`.
- `#/$defs/arg/properties/values` — the named values of an `enum` argument, each label with its integer. Original: A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:43`), `"values":{"user":0,"arturia":1,"daw":2}`; A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:179`), "integer after lookup"; lecteur `osd/src/device.rs:1264, 1175`, cas `conformance/0.6/read/values-given`.
- `#/$defs/command/properties/args` — the ordered list of the arguments the command takes, each named and typed. Original: A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:38`), `"args": [ // ordered list of OSC arguments`; lecteur `osd/src/device.rs:1406`, cas `conformance/0.6/read/args-forms`.
- `#/$defs/command/properties/forward` — the OSC message, with its `path` and its `args` (section 9.2), that the command writes to be sent when the software is reached by OSC; the command may write a `frame` too (section 5.3.8). Original: A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:212`), "When transport.kind = osc, commands use forward instead of frame"; A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:219`), `"path": "/live/song/set/tempo", // OSC path emitted to target`; A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:220`), `"args": ["{bpm}"] // typed literals or {name}`; cas `conformance/0.6/read/args-forms/descriptor.json:5`.
- `#/$defs/command/properties/pre/items/properties/bind` — the name of an intermediate value that the `expr` beside it computes from the arguments, by simple arithmetic, before the message is built. Original: A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:48`), `"pre": [ // optional — derive intermediate vars`; A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:49`), `{"bind":"pad_id","expr":"pad + 4"} // simple arithmetic on bound args`; cas `conformance/0.5/convert/pre-tree/descriptor.json:4-6`, lecteur `osd/src/device.rs:1393-1397`.
- `#/$defs/command/properties/section` — the part of the device the command belongs to (for example "General", "Filter"), as the dataset the entry came from names it. Original: A (osc-bridge `73aaca2`, `docs/DEVICE_JSON_SCHEMA.md:182`), example only (`"section": "General"`, on a trigger), no sentence; it is the "section" column of the MIDI Guide dataset the entries were imported from. No example of a command in the 0.6 descriptors contradicts it.
- `#/$defs/cc_entry/properties/section` — the part of the device the control belongs to, as above. Original: A (osc-bridge `73aaca2`, `docs/DEVICE_JSON_SCHEMA.md:182`), as above.
- `#/$defs/param_entry/properties/section` — the part of the device the parameter belongs to, as above. Original: A (osc-bridge `73aaca2`, `docs/DEVICE_JSON_SCHEMA.md:182`), as above.
- `#/$defs/trigger/properties/section` — the part of the device the trigger is listed under (`"Drums"`, `"General"`). Original: A (osc-bridge `73aaca2`, `docs/DEVICE_JSON_SCHEMA.md:182`), `"section": "General"`; A (osc-bridge `73aaca2`, `docs/DEVICE_JSON_SCHEMA.md:207-208`), "Drivers imported from MIDI Guide carry the device's drum map here, adapted from its <Device>.triggers.csv"; exemple `examples/0.5/synth.device.json:97`, lecteur `osd-formats/docs/midi-triggers-csv.md:9`.
- `#/$defs/trigger/properties/sound` — the name of the sound the trigger fires. Original: A (osc-bridge `73aaca2`, `docs/DEVICE_JSON_SCHEMA.md:175-176`), "A triggers block names each sound"; A (osc-bridge `73aaca2`, `docs/DEVICE_JSON_SCHEMA.md:182`), `"sound": "Kick"`; lecteur `osd/src/device.rs:1422`.
- `#/$defs/trigger/properties/note` — the note the sound is played on, the entry's natural note when it is not given. Original: A (osc-bridge `73aaca2`, `docs/DEVICE_JSON_SCHEMA.md:199`), "note defaults to the entry's natural note"; A (osc-bridge `73aaca2`, `docs/DEVICE_JSON_SCHEMA.md:184`), `"note": 36`; exemple `examples/0.5/synth.device.json:103`, lecteur `osd-formats/docs/midi-triggers-csv.md:15`.
- `#/$defs/trigger/properties/velocity_usage` — what the velocity of the note does to the sound, as a free text. Original: A (osc-bridge `73aaca2`, `docs/DEVICE_JSON_SCHEMA.md:185`), `"velocity_usage": "1~127: Accent level"`; exemple `osd-formats/tests/it/midi_triggers_csv_import.rs:31, 55` (`"Soft: damped; hard: open"`).
- `#/$defs/trigger/properties/comments` — a free remark about the trigger, written for people. No original words found; exemple `osd-formats/tests/it/midi_triggers_csv_import.rs:30, 54` (`"Choke group 1"`), lecteur `osd-formats/docs/midi-triggers-csv.md:16`.
- `#/$defs/reply/properties/match_args` — the arguments of the OSC message that the reply is matched on, each named and typed, so that the message maps back to the device's named surface. Original: A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:253-254`), "When the target pushes an OSC message back ..., the replies table maps it back into the device's named surface"; A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:260-262`), `"match_osc": "/live/song/get/tempo", "match_args": [{"name": "bpm", "type": "float"}], "emit_osc": "/transport/tempo {bpm}"`; lecteur `osd/src/device.rs:1437-1440, 1449`.
- `#/$defs/reply/properties/match_args/items/properties/name` — the name the value of the argument takes in the emitted message (`{"capture": name}`, section 9.2). Original: A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:260-262`), as above.
- `#/$defs/reply/properties/match_args/items/properties/type` — the kind of the received argument: `int`, `float`, `string` or `bool`. Original: A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:283`), "int, float, string, bool".

### Device: the product, subscriptions and custom commands

- `#/$defs/device/properties/device_id` — the product bytes that follow the manufacturer ID (`identity.manufacturerId`, section 5.3.5) in the device's SysEx header, 0 to n bytes. Original: A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:16`), `"device_id": [0x7F,0x42], // product bytes following MID (0..n bytes)`, beside A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:15`), `"manufacturer_id":[0x00,0x20,0x6B], // SysEx MID (may be 1 or 3 bytes)`, and A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:19-20`), `"sysex": {"header": [0xF0, 0x00, 0x20, 0x6B, 0x7F, 0x42]}`; the 0.4 and 0.5 examples hold `[]` (`examples/0.4/test_synth.json:18`), which is 0 bytes. It is not the unit number of MIDI; see the tensions.
- `#/properties/subscriptions/items/properties/on` — when the one-shot message of the subscription is sent; `startup` is the only moment of 0.7. Original: A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:234-235`), "One-shot OSC messages emitted to the target at startup, typically to subscribe to remote state changes"; A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:248`), "Only on: startup is supported today."; lecteur `osd/src/device.rs:212-219`, cas `conformance/0.5/convert/address-segments/descriptor.json:11`.
- `#/properties/custom_commands/items/properties/wrap_sysex` — when true, the bytes the script returns are wrapped in `F0 … F7`. No original words found; cas `conformance/0.6/read/custom-command-wrap-sysex-and-profile` (its note).

### Device: identity

- `#/$defs/identity/properties/device_id/properties/min` — the lowest unit number the device can be set to. Original: A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:87`), `"device_id": { "default": 0x10, "min": 0x10, "max": 0x1F }, // the byte {dev} stands for`; the Roland profile, A (osc-bridge `f0e4bd8`, `docs/DEVICE_JSON_SCHEMA.md:88`), `"device_id": { "default": 16, "min": 16, "max": 31 }`.
- `#/$defs/identity/properties/device_id/properties/max` — the highest unit number the device can be set to. Original: A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:87`), as above.
- `#/$defs/identity/properties/family` — the bytes of the model, as its identity reply carries them, that the element `{"identity": "family"}` of a frame stands for (section 8.1). Original: A (osc-bridge `f0e4bd8`, `docs/DEVICE_JSON_SCHEMA.md:131`), `"family": [0x59, 0x01], // the model's bytes, for {family} / {member}`; A (osc-bridge `f0e4bd8`, `docs/DEVICE_JSON_SCHEMA.md:109`), "the maker's pattern, the model's bytes"; lecteur `osd/src/frame.rs:404-410`, `spec/0.7.md` section 8.1, cas `conformance/0.4/resolve/profile-of-a-family`.
- `#/$defs/identity/properties/member` — the bytes of the model within its family, that the element `{"identity": "member"}` of a frame stands for (section 8.1). Original: A (osc-bridge `f0e4bd8`, `docs/DEVICE_JSON_SCHEMA.md:131-132`), as above.
- `#/$defs/identity/properties/reply_text` — a text that the identity reply must also hold. Original: A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:90`), `"reply_text": "FM-1_9", // text the reply must also hold`; the values of the cases (`"acme"`, `"p6"`, `"keys"`) are texts.
- `#/$defs/identity/properties/firmware/properties/at` — the byte offsets, counted from the `F0` of the reply, that `decode` reads to give the firmware version. Original: A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:111`), "firmware.at gives byte offsets from F0; decode reads them"; the number of offsets A gives per `decode` (`ascii` 1, `lua` none) is left out: see the tensions.
- `#/$defs/identity/properties/firmware/allOf/0/if/properties/decode` — the case where `decode` is `json`, which requires `field`. No original words found; `spec/0.7.md` section 6.3, cas `conformance/0.6/read/capabilities-decode-lua-missing-refused` (the twin case for `lua`).
- `#/$defs/identity/properties/firmware/allOf/1/if/properties/decode` — the case where `decode` is `lua`, which requires `script`. No original words found; `spec/0.7.md` section 6.3, cas as above.
- `#/$defs/usb_id/properties/vendor_id` — the USB vendor id of the device, 0 to 65535. No original words found; cas `conformance/0.6/read/device-identity-without-midi-first/descriptor.json:4`, exemple `examples/0.6/minilogue.fingerprint.json:15`; sens du nom.
- `#/$defs/usb_id/properties/product_id` — the USB product id of the device, 0 to 65535. As `vendor_id`.

### Device: controls and roles

- `#/if/anyOf/0/properties/cc_params` — the test, in the condition that makes `role_vocabulary` required, of the block `cc_params`. No original words found; `spec/0.7.md` section 5.1, cas `conformance/0.6/read/role-without-vocabulary-refused`.
- `#/if/anyOf/0/properties/cc_params/properties/entries` — the test that one entry of `cc_params` carries a `role`; then `role_vocabulary` is required. As above.
- `#/if/anyOf/1/properties/params` — the same test for the block `params`. As above.
- `#/if/anyOf/1/properties/params/properties/entries` — the test that one entry of `params` carries a `role`. As above.
- `#/properties/params/properties/value_type` — the encoding of the value of the parameters of the block when it is set: `u7`, `u14` or `s32`. Original: A (osc-bridge `7ac1aff`, `docs/DEVICE_JSON_SCHEMA.md:72`), `"value_type": "u14", // for SET value encoding: u7, u14 or s32`; lecteur `osd/src/device.rs:104, 115`, cas `conformance/0.5/convert/frame-params/descriptor.json:6`.

### Device: programs and banks

- `#/properties/programs/properties/banks` — the banks of programs of the device. Original: A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:147-149`), "A bank sends CC 0 when it has msb, CC 32 when it has lsb (none, one or both), then the program change first_pc + the program's place in the bank."; lecteur `osd/src/device.rs:1079, 1106`.
- `#/$defs/bank/properties/name` — the name of the bank. No original words found; cas `conformance/0.6/read/bank-first-pc-and-first-number/descriptor.json:6`, lecteur `osd-formats/src/midnam.rs:115-116, 161`.
- `#/$defs/bank/properties/msb` — the value of the Bank Select MSB (control 0) that selects the bank, sent when the bank has one. Original: A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:147`), "A bank sends CC 0 when it has msb"; lecteur `osd-formats/src/midnam.rs:100, 163`.
- `#/$defs/bank/properties/lsb` — the value of the Bank Select LSB (control 32) that selects the bank, sent when the bank has one. Original: A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:147-148`), "CC 32 when it has lsb (none, one or both)"; lecteur `osd-formats/src/midnam.rs:101, 166`.
- `#/$defs/bank/properties/first_pc` — the Program Change number of the first program of the bank; the program change sent for a program is `first_pc` plus its place in the bank. Original: A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:148-149`), "then the program change first_pc + the program's place in the bank"; cas `conformance/0.6/read/bank-first-pc-and-first-number`.
- `#/$defs/bank/properties/size` — the number of programs of the bank. Original: A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:149`), "size programs"; lecteur `osd-formats/src/midnam.rs:168`.
- `#/$defs/bank/properties/first_number` — the number the device shows for the first program of the bank, 1 when it is not given. Original: A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:149-150`), "numbered from first_number (1 by default) as the device shows them"; cas as above.
- `#/properties/programs/properties/program_change` — when false, no program change is sent to recall a program: `before` and `after` do the recall on their own (a SysEx scene change, Song Select). Original: A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:155-157`), "With \"program_change\": false no program change is sent: before and after recall on their own (a SysEx scene change, Song Select)"; cas `conformance/0.6/read/programs-after/descriptor.json:8`.
- `#/properties/programs/properties/notes` — a free text about the programs, for people. Original: A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:142`), `"notes": "free text"`.

### Device: where the data comes from

- `#/$defs/source/properties/url` — the address of the source. No original words found; lecteur `osd-formats/src/credit.rs:6-8`, cas `conformance/0.6/read/resource-deluge-definition/descriptor.json:16`.
- `#/$defs/source/properties/author` — who made the source. No original words found; lecteur `osd-formats/src/credit.rs:6-8` ("who made it").
- `#/$defs/source/properties/attribution` — the credit text the source asks to be kept whenever its data is reused. Original: C, `"attribution": "MIDI Guide (https://midi.guide) by Pencil Research and contributors"` and "Every such file records the licence, the attribution, the upstream CSV and the commit it came from" (SyntHub blog, <https://synthub.roomi-fields.com/blog/midi-cc-nrpn-map-963-synths/>); "keep the attribution when you reuse them" (SyntHub API documentation, <https://synthub.roomi-fields.com/api/>, about CC BY-SA 4.0 data); no sentence defines the field, this is its only use.
- `#/$defs/source/properties/commit` — the commit of the repository at `url` that the data was taken at. No original words found (the SyntHub blog, <https://synthub.roomi-fields.com/blog/midi-cc-nrpn-map-963-synths/>, names "the commit it came from"); cas `conformance/0.6/read/resource-deluge-definition/descriptor.json:16-18`.
- `#/$defs/source/properties/notes` — a free text about the source, for people. No original words found; exemple `examples/0.6/minilogue.device.json:7`, cas `conformance/0.6/read/resource-deluge-definition/descriptor.json:20`.

### Fingerprint

- `#/properties/maker_replies/items/properties/request` — a read-only request of the maker that was sent to the device, in hex, as `F0 … F7`. No original words found; lecteur `osd/src/fingerprint.rs:28, 58`, exemple `examples/0.6/minilogue.fingerprint.json:21`.
- `#/properties/names/items/properties/name` — the name the person gave to the control, at most 60 characters. No original words found; lecteur `osd/src/fingerprint.rs:151-155`, and the description of `names` of the schema.
- `#/properties/sends` — what the device sent by itself, unasked, while it was observed. No original words found; lecteur `osd/src/device.rs:1539`, exemple `examples/0.6/minilogue.fingerprint.json:25-28`.

### Firmware

- `#/properties/name` — the name of the firmware. No original words found; exemple `examples/0.6/tribe-0.3-beta.firmware.json:3`, lecteur `osd/src/firmware.rs:21-25`; sens du nom. A firmware is "a firmware, mod or script a device can run: who makes it, where it lives, its licence, what it changes to the device's MIDI, and how it is installed. It points to the author's own release; it never carries the firmware itself." (B, `schemas/0.1/firmware.schema.json`).
- `#/properties/homepage` — the address of the web page where the firmware lives. Original: B, "where it lives" (the sentence above); exemple `examples/0.6/tribe-0.3-beta.firmware.json:27`, lecteur `osd/src/firmware.rs:40`.
- `#/properties/install` — how the firmware is installed: a method, its steps, and how to go back to the maker's firmware. Original: B, "how it is installed", and for `revert` "How to go back to the maker's firmware." (`schemas/0.1/firmware.schema.json:204`); lecteur `osd/src/firmware.rs:253-254`, cas `conformance/0.6/read/firmware-builder`.

### Sound

- `#/properties/category` — the musical category of the sound (bass, lead, pad…), one of the ways a preset is described, which its author may change with a new version. Original: C, "How a preset is described; its author may change it with a new version." (source non publique (SyntHub); the API documentation, <https://synthub.roomi-fields.com/api/>, lists "category (…), genres, tags, tempo, key" under "Description"); exemple `examples/0.6/warm-pad.sound.json:11` (`"pad"`).
- `#/properties/genres` — the musical genres of the sound, described in the same way. Original: C, as above (source non publique (SyntHub)); exemple `examples/0.6/warm-pad.sound.json:12`.
- `#/properties/key` — the musical key of the sound. Original: C, `Musical key, e.g. "A minor"` (source non publique (SyntHub)).
- `#/properties/version` — the number of the version of the sound, from 1; its author changes its description with a new version. Original: C, "its author may change it with a new version" (source non publique (SyntHub)); B, example 0.1 `"version": 1`; lecteur `osd/src/sound.rs:100`.
- `#/properties/published` — the date and time the sound was shared. No original words found; its use: SyntHub writes it from the date the sound was shared (source non publique (SyntHub)); B, example 0.1 `"published": "2026-10-27T12:00:00Z"`.
- `#/properties/updated` — the date and time of the last version of the sound. Original: C, "When the last new version was made, or when an import last rewrote the credit, licence, description, category or its origin." (source non publique (SyntHub)). The definition and these words differ: in C, an import that rewrites one of these also moves the date, without a new version. The definition keeps its text; question 8 of the tensions asks it.
- `#/properties/origin/properties/source` — the site the sound was first published on, as a short name (for example `patchstorage`). Original: C, "Where an imported preset was published first, and under which licence.": source "The site it comes from, e.g. \"patchstorage\"." (source non publique (SyntHub); the API documentation, <https://synthub.roomi-fields.com/api/>, says imported presets carry "their author's name, a link to their page there and their own licence (license, origin)"); and B, "Where it was first published, when not here." for `origin`.
- `#/properties/origin/properties/url` — the page of the sound on that site. Original: C, url "Its page there" (source non publique (SyntHub)); lecteur `osd/src/sound.rs:333-336` (`url` is required there).
- `#/properties/origin/properties/author` — the name of the author of the sound on that site. Original: C, author "Its author's name there" (source non publique (SyntHub)).
- `#/properties/origin/properties/author_url` — the page of the author on that site, where a claim's code is looked for. Original: C, author_url "The author's page there, where a claim's code is looked for." (source non publique (SyntHub); the API documentation, <https://synthub.roomi-fields.com/api/>, says an author claims imported presets with "a code to add to their author page at the source").
- `#/properties/links` — the named links about the sound, each with a name and an address. No original words found; no sentence in C; its use: SyntHub writes one link, `{ "name": "SyntHub", "url": "<page of the sound>" }` (source non publique (SyntHub)); lecteur `osd/src/sound.rs:343` ("A named link").
- `#/properties/links/items/properties/name` — the name of the link, as it is shown. As above.
- `#/properties/links/items/properties/url` — the address of the link. As above.
- `#/properties/preview` — what lets one hear and see the sound: an audio file, an image. No original words found; lecteur `osd/src/sound.rs:351-353`.
- `#/properties/preview/properties/audio` — an audio file that lets one hear the sound. As above.
- `#/properties/preview/properties/image` — an image of the sound (a picture of its settings, a cover). As above.
- `#/properties/preview/properties/audio/oneOf/0/properties/url`, `#/properties/preview/properties/image/oneOf/0/properties/url` — the address the file can be fetched from. No original words found; the description of the same object in `content.sysex` of the schema ("A file, beside the descriptor or online"), lecteur `osd/src/sound.rs:353`.
- `#/properties/preview/properties/audio/oneOf/0/properties/sha256`, `#/properties/preview/properties/image/oneOf/0/properties/sha256` — the SHA-256 of the bytes of the file, as 64 lower-case hexadecimal digits. No original words found; lecteur `osd/src/sound.rs:281-291`, `spec/0.7.md` section 10.3.

## Questions for the owner

Fields with no evidence of any kind: no original words, no case, no example, and a reader that only carries the value. What was searched for each: the reader (`osd/src`, `osd-formats/src`), the texts `spec/0.6.md` and `spec/0.7.md`, the schemas, `examples/` and `conformance/` of every version, the docs of `osd-formats`; the birth documents were searched by the supervisor (A, B, C).

1. `device #/$defs/command/properties/notes` — section 5.3.1 of 0.7 says what the `notes` of a control are, not those of a command; no original words; no example or case; the schema has `_`-keys for remarks, whether `notes` is another thing is not shown.
2. `firmware #/properties/description`, `sound #/properties/description` — section 5.3.1 of 0.7 says what the `description` of a control, a command or a trigger is, not these; no original words (C gives "How a preset is described", source non publique (SyntHub), for the group, not this field); no example or case carries one.
3. `firmware #/properties/release/properties/date` — no original words (B says only "Where this version is downloaded, from its author."); no example; the date could be of the release or of the download.
4. `sound #/properties/tags` — no original words (the same group sentence of C, source non publique (SyntHub)), no example or case (unlike `genres`); whether tags differ from genres is not shown.

The count: 5 pointers, in 4 questions: device 1, firmware 2 (the description and `release.date`), sound 2 (the description and `tags`).

## Tensions with the intentions of OSD

The definitions above state what each field was created as; this proposal changes no field. Each original intention was set against the intentions of OSD (one meaning per field; names reused from MIDI, MIDNAM and OSCQuery; no reader privileged). Where they conflict, the definition keeps the original unless 0.7 contradicts it. Each conflict ends in one of three states: a question to the owner for 0.7; already resolved by 0.7; out of reach of 0.7, for a tension that no change of the text or of the schemas of 0.7 would lift. None of the eight is out of reach: tension 6 is resolved, and the seven others are questions. One more question comes from a reference (section "What a reference does"). None of these questions is decided by the acceptance of this proposal.

### 1 `device.device_id`: one name, two meanings

`device.device_id` is named like MIDI's "device ID" (the unit number, which `identity.device_id` carries) but holds the product bytes after the manufacturer ID, against "one meaning per field" and "names reused from MIDI"; its bytes are also in `sysex.header`. In 0.7: unchanged; `manufacturer_id` moves to `identity.manufacturerId` and `device.device_id` stays in `device` (section 5.3.5). [Proposal 0008](0008-what-0-7-removes-and-what-changes-form.md) says the original intention was not found, in section 2 (line 119: "its original intention was not found (proposal 0005)") and in answer 4 (line 226: "its original intention not having been found (proposal 0005)"). It is found: A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:16`), `"device_id": [0x7F,0x42], // product bytes following MID (0..n bytes)`. 0008 keeps its text.

State: **question for the owner, for 0.7**.

- Context: 0008 kept the field where it is for want of its original intention, which is known.
- Example: one descriptor writes `device.device_id: [127, 66]` (product bytes) and `identity.device_id: { "min": 16, "max": 31 }` (unit number).
- Reference: MIDNAM's `SysExDeviceID` is a byte "as a function of user-visible Device ID" (`MIDIEvents10.dtd`, lines 145-150); Property Exchange names the facts of identity `familyId` and `modelId` (M2-105-UM, section 3.2) and has no name for product bytes of a header.
- Recommendation: in 0.7, give the field a name that says product bytes of the SysEx header (for example `device.sysex_product_id`), the converter from 0.6 renaming it; "device ID" then keeps the one meaning MIDI gives it.

### 2 The transport of a software seen from one reader

`transport.host`, `port`, `reply_port` and `passthrough_prefix` were written from the standpoint of one reader (A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:198`), "bridge → target"); `passthrough_prefix` describes a behaviour of a reader rather than a fact of the software. In 0.7: the standpoint is lifted, section 5.3.8 saying the fields from the software's side and naming no reader; `passthrough_prefix` still says what is done with messages (they go to the software "as it is").

State: **question for the owner, for 0.7**.

- Context: only the standpoint is resolved by 0.7.
- Example: `passthrough_prefix: "live"`: everything under `/live/…` goes to the software as it is.
- Reference: OSCQuery describes the addresses a software offers (`CONTENTS`, `oscquery-proposal.md`, line 80) and says nothing of what a client forwards.
- Recommendation: in 0.7, keep the field and word section 5.3.8 as a fact of the software: the first segment under which it offers addresses that the descriptor does not model command by command.

### 3 `sound.origin`: the keys and the claim of one catalogue

`sound.origin.source` holds a site key of one catalogue (`patchstorage`), with no list of values; `origin.author_url` was created for one catalogue's claim mechanism: the definition keeps "the author's page on that site". In 0.7: unchanged.

State: **question for the owner, for 0.7**.

- Context: the two fields came from one catalogue.
- Example: `"origin": { "source": "patchstorage", "url": "…", "author_url": "…" }`.
- Reference: Property Exchange (ProgramList, M2-107-UM; StateList, M2-111-UM), MIDNAM and OSCQuery have no origin of a sound.
- Recommendation: in 0.7, say in the text that `source` is a short name of the site, free text with no closed list, and that `author_url` is the page of the author there, with no claim mechanism.

### 4 `section`

`section` (command, control, parameter, trigger) has no definition of its own and no list of values: it came with an import of one dataset. In 0.7: unchanged; section 5.3.3 says that `section` stays on the control, not what it is.

State: **question for the owner, for 0.7**.

- Context: this proposal gives the definition; whether the values are listed or nested stays open.
- Example: `"section": "General"`.
- Reference: Controller Resources give `paramPath`, a JSON Pointer that groups controls, "e.g. /Oscillator/A/Envelope/Attack" (M2-117-UM, section 2.1.1); MIDNAM has `NoteGroup@Name` (`MIDINameDocument10.dtd`, lines 104-106); OSCQuery nests nodes in `CONTENTS` (line 80).
- Recommendation: in 0.7, keep one free text with no list of values and no hierarchy: the dataset it comes from holds one level, and a path would be a mini-language in a string.

### 5 `identity.firmware.at`: how many offsets

A gives the number of offsets per `decode` (A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:118`), `ascii` 1; A (osc-bridge `f0e4bd8`, `docs/DEVICE_JSON_SCHEMA.md:163`), `lua` none), but 0.6 cases write two offsets with `ascii` (`conformance/0.5/resolve/profile-own-keys-win/case.json:10`, `"at": [12, 15]`) and one with `lua` (`conformance/0.6/read/capabilities-lua-fields/descriptor.json:21`); the definition says no count. In 0.7: unchanged; section 6.3 says no count for `ascii` and `lua`, and a case writes one offset with `lua` (`conformance/0.7/convert/script-text-unchanged/descriptor.json:9`).

State: **question for the owner, for 0.7**.

- Context: a third party cannot read `at` from the text alone for every `decode`; section 6.3 also says two bytes for `korg_minor_major`, where A says four (A (osc-bridge `7dbf520`, `docs/DEVICE_JSON_SCHEMA.md:116`): "minor LSB, minor MSB, major LSB, major MSB").
- Example: `"firmware": { "decode": "ascii", "at": [12, 15] }`.
- Reference: DeviceInfo carries the version as four bytes `versionId` and a text `version` (M2-105-UM, section 3.2): it has no offsets to read.
- Recommendation: in 0.7, state in section 6.3 how many offsets each `decode` reads and what they bound, from the descriptors of the catalogue, and settle the two or four bytes of `korg_minor_major`.

### 6 `transport.rate_limit_hz`

`transport.rate_limit_hz` was created as a "MIDI-out throttle" (A (osc-bridge `0c90731`, `docs/DEVICE_JSON_SCHEMA.md:17`), on `device.rate_limit_hz`) but the field also sat on an OSC transport.

State: **already resolved by 0.7**: the field is removed (section 5.3.2); `device.rate_limit_hz` stays.

### 7 `command.forward` and `reply.match_args`: one block, two ways of being reached

`command.forward` and `reply.match_args` were created for OSC only, in a block (`command`) that has `frame` for MIDI: one block holds two ways of being reached, the way is chosen by `transport.kind` outside the block. In 0.7: stated and still so; section 5.3.8 says that `kind` chooses, that a command may write both, and defines nothing for a command that writes only the form of the other transport.

State: **question for the owner, for 0.7**.

- Context: a case of section 5.3.8 is left undefined.
- Example: a command with a `forward` alone on a software reached by MIDI.
- Reference: MIDNAM writes MIDI messages only (`MIDICommands`, `MIDINameDocument10.dtd`, line 156) and OSCQuery OSC methods only (`TYPE`, line 81): neither mixes the two.
- Recommendation: in 0.7, say that such a command sends nothing and that a reader reports it, and keep the two keys.

### 8 `sound.published` and `sound.updated`

`sound.published` and `sound.updated` are written by one catalogue from its own dates; the format does not say they are the author's. In 0.7: unchanged.

State: **question for the owner, for 0.7**.

- Context: the text of 0.7 does not say whose dates they are. For `updated`, C also counts an import that rewrites the credit, the licence, the description, the category or the origin (the words quoted under "Sound" in "The definitions"), where the definition names only the last version of the sound.
- Example: `"published": "2026-10-27T12:00:00Z"`.
- Reference: the `timestamp` of StateList is "the Responder's concept of Unix time of the last update" (M2-111-UM, section 2): the date is that of who holds the data.
- Recommendation: in 0.7, say that they are the dates of the place where the sound is shared, written by who shares it, and that `updated` is the date of the last new version or of the last import that rewrote the credit, the licence, the description, the category or the origin.

### A question from a reference: `sound.category`

This question comes from a reference, not from the tensions above: Property Exchange gives a program an array of categories, "the top level categories that best describe this program" (ProgramList, M2-107-UM, section 2.2), where the definition says one category. The definition keeps its text.

State: **question for the owner, for 0.7**.

- Context: following the reference changes the form of the field and the meaning of the definition.
- Example: `"category": "pad"` against `"category": ["Ensemble","Strings"]`.
- Reference: ProgramList, `category`, array of strings (M2-107-UM, section 2.2, and the suggested names of its appendix A).
- Recommendation: in 0.7, take the list of the reference, the converter writing the one category of 0.6 as a list of one.

## What a reference does

The references are read at their source, in these documents. MIDI 2.0 Property Exchange, of the MIDI Association: Common Rules (M2-103-UM, version 1.2), Foundational Resources: DeviceInfo, ChannelList, JSONSchema (M2-105-UM, 1.1.1), Mode Resources (M2-106-UM), ProgramList (M2-107-UM, 1.01), Channel Resources (M2-108-UM), LocalOn (M2-109-UM), StateList and State (M2-111-UM), ExternalSync (M2-112-UM), Controller Resources (M2-117-UM, 1.0.1). MIDNAM: `MIDINameDocument10.dtd` and the `MIDIEvents10.dtd` it includes. OSCQuery: the OSCQuery Proposal (`oscquery-proposal.md`). "Nothing" below means that the words of the group's fields were searched in these documents and in both DTD, and that no property, element, attribute or key says the same fact. The resources Mode, Channel, LocalOn and ExternalSync have nothing for any group.

### Device: arguments, commands, triggers

- Property Exchange: a controller has a `default`, "The default value if entry is reset" (M2-117-UM, section 2.1.1, Table 5), where `arg.default` is the value taken when a message gives none; `paramPath` groups controls (same table), as `section` does; a CtrlMapList entry pairs a `value` with a `title` (section 4.1.1, Table 19), as the `values` of an `enum` pair a label with an integer. Nothing for an argument, its type, a command, `forward`, `pre`, a trigger or a reply mapping (searched: command, argument, forward, note, drum, velocity).
- MIDNAM: `MIDICommands` holds the messages of a command, with no argument (`MIDINameDocument10.dtd`, line 156); `Note@Number` and `Note@Name` name a note (lines 108-111), as `trigger.note` and `trigger.sound`; `NoteGroup@Name` groups notes (lines 104-106), as `trigger.section`. Nothing for argument types, `pre`, velocity usage, comments of a note or replies.
- OSCQuery: `TYPE` is the OSC type tag string of a method (`oscquery-proposal.md`, line 81), the nearest of `arg.type`, with no `u7` or `u14`; `RANGE` with `VALS` lists acceptable values (lines 103-106), with no label per integer; `CONTENTS` nests the addresses (line 80); `DESCRIPTION` is a text for people (line 107); `LISTEN` returns the messages of an address (line 149), with no mapping to another surface. Nothing for a command's `pre`, a default, a trigger's note or velocity.
- The trigger table of pencilresearch is outside the three references and outside the local corpus of standards, being a data file of a community dataset: read at its source, `template.triggers.csv` of `github.com/pencilresearch/midi`, commit `215c64e8d3b3`, line 1, the columns `manufacturer,device,section,sound_name,sound_description,midi_channel,note_number_min_value,note_number_max_value,note_number_default_value,comments,velocity_usage`. Its `README.md` presents the file as the way "to document the MIDI notes of a new device" and defines no column. `section`, `sound_name`, `note_number_default_value`, `comments` and `velocity_usage` are the columns of `section`, `sound`, `note`, `comments` and `velocity_usage` (`osd-formats/docs/midi-triggers-csv.md`).

### Device: the product, subscriptions and custom commands

- Property Exchange: DeviceInfo gives `manufacturerId`, `familyId` and `modelId` (M2-105-UM, section 3.2, Table 5), no product bytes of a SysEx header; a subscription is asked by the Initiator to be told when a Resource changes (M2-103-UM, section 11), not a message sent at startup; a maker's own Resource is prefixed "X-" (section 8.4), with no script and no wrapping of bytes.
- MIDNAM: `Device@UniqueID` identifies a device in the document (`MIDINameDocument10.dtd`, lines 39-42), not by header bytes; a `SysEx` element writes the whole message, `F0` and `F7` included in its example (`MIDIEvents10.dtd`, lines 140-143). Nothing for a subscription or a script.
- OSCQuery: `LISTEN` is asked by the client (`oscquery-proposal.md`, line 149). Nothing for product bytes or custom commands.

### Device: identity

- Property Exchange: DeviceInfo gives `familyId` and `modelId`, two bytes each, as in the MIDI-CI Discovery message (M2-105-UM, section 3.2), the counterparts of `family` and `member`; `versionId` and `version` give the version as bytes and text (same table), with no offset into a reply. Nothing for the bounds of a unit number, a reply text, `decode` or a USB id.
- MIDNAM: `SysExDeviceID` is a "Byte as a function of user-visible Device ID, e.g. 17 as the default on many Roland devices", with `Multiplier` and `Offset` (`MIDIEvents10.dtd`, lines 145-150): it tells the byte of a message from the number shown to the user, and gives no bounds. Nothing for family, member, reply, firmware or USB.
- OSCQuery: nothing (`HOST_INFO` gives a name and network addresses, lines 82-88).

### Device: controls and roles

- Property Exchange: the width of a value is `numSigBits` and `minMax` over 32 bits (M2-117-UM, section 2.1.1), and `ctrlType` lists no SysEx parameter, so `params.value_type` has no counterpart. Nothing for a role or a role vocabulary (the "role" of M2-103-UM, section 13.1, is that of a link between Resources).
- MIDNAM: `Control@Type` is `7bit`, `14bit`, `RPN` or `NRPN` (`MIDINameDocument10.dtd`, lines 121-125). Nothing for SysEx parameters or roles.
- OSCQuery: `EXTENDED_TYPE` says "what the value means" in a word, from a list being assembled (`oscquery-proposal.md`, line 109), the nearest of a role; nothing for the condition that requires a vocabulary or for `value_type`.

### Device: programs and banks

- Property Exchange: a ProgramList entry has a `title` and `bankPC`, "the Bank MSB, Bank LSB, and Program Change", 0-based, `[0,0,pc]` "If the Device does not recognize Bank Select" (M2-107-UM, section 2.2), recalled by CC 0, CC 32 and a Program Change (section 2.3); a list is a Program Collection chosen by `resId` from the links of ChannelList (section 2.1), whose entries give the current `bankPC` (M2-105-UM, section 4.3); the reply header gives `totalCount` (M2-107-UM, section 2.2). It has no bank object, no bank without one of the two Bank Selects, no `first_number`, no recall without a Program Change, no `notes`.
- MIDNAM: `PatchBank@Name`, with the `MIDICommands` that select it (`MIDINameDocument10.dtd`, lines 77-80; `ControlChange` in `MIDIEvents10.dtd`, lines 51-55), and `Patch@Number`, `Patch@Name`, `Patch@ProgramChange` (lines 90-94). No size, no switch that omits the Program Change.
- OSCQuery: nothing.

### Device: where the data comes from

- Property Exchange: nothing (searched: author, URL, licence, attribution, commit).
- MIDNAM: `Author`, a text that credits the document (`MIDINameDocument10.dtd`, line 27). Nothing for a URL, an attribution, a commit or notes.
- OSCQuery: nothing.

### Fingerprint

- Property Exchange: DeviceInfo identifies a device (M2-105-UM, section 3.2, with an optional `serialNumber`); nothing for the maker's requests sent, the names a person gave to controls or what a device sent unasked.
- MIDNAM: nothing. OSCQuery: nothing.

### Firmware

- Property Exchange: DeviceInfo `versionId` and `version` are the version of a device (M2-105-UM, section 3.2); nothing for the name, the web page or the installation of a firmware (searched: firmware, install, homepage, URL; M2-103-UM, section 14, names a firmware upload Resource only as an example of one that cannot be read).
- MIDNAM: nothing. OSCQuery: nothing.

### Sound

- Property Exchange: ProgramList `title`, `category` (an array) and `tags`, "manufacturer and user defined meta tags" (M2-107-UM, section 2.2); StateList `timestamp` of the last update, `stateRev`, "a Device-specific reference of the State" used to compare States, and `description` (M2-111-UM, section 2). Nothing for genres, a musical key, a publication date, an origin, links or a preview.
- MIDNAM: `Patch@Name` (`MIDINameDocument10.dtd`, lines 90-94). Nothing else.
- OSCQuery: `DESCRIPTION` and `TAGS` describe a node of the address space (lines 107-108), not a sound.

### Where a reference departs from a definition

No definition is rewritten for a reference: the definitions drawn from original words keep them (the owner's rule of 2026-11-24).

| Definition | Departure | Reason, and what follows |
|---|---|---|
| `device.device_id` | MIDI calls "device ID" the unit number (MIDNAM `SysExDeviceID`) | the original words say product bytes; question 1 of the tensions |
| `sound.category` | ProgramList gives several categories | question from a reference, in the tensions |
| `identity.device_id.min`, `max` | "unit number" is, in the original words, the byte of the message; MIDNAM tells it apart from the number shown to the user | the bytes are what the descriptor holds; the definition keeps its words |
| `arg.default` | the `default` of Controller Resources is the value after a reset | an argument is not a controller: another fact under the same name |
| `subscriptions[].on` | "subscription" in Property Exchange and `LISTEN` in OSCQuery are requests of a client | the original words describe a one-shot message of startup |
| `bank.msb`, `lsb`, `programs.program_change` | `bankPC` always holds three numbers and always recalls by Program Change | the original words allow no Bank Select, one, or both, and a recall without Program Change, which ProgramList cannot say |

## Objections

None yet.

Decided by the owner (2026-11-24): the 5 pointers of the section "Questions for the owner" stay without a description in 0.6.1, since no evidence of any kind gives their meaning; they and the tensions listed above are examined again for a later version.

This decision is quoted as it was taken. The patch version 0.6.1 it names has since been cancelled, and this proposal targets 0.7. The tensions it names are examined for 0.7 (section "Tensions with the intentions of OSD", by the owner's decision of 2026-12-01). The 5 pointers stay without a description under this decision of 2026-11-24, and the acceptance of this proposal does not decide them.

## The lines whose meaning the text of 0.7 gives

172 lines of `reference/undescribed-0.7.txt`.

33 lines are not in the list of 0.6; a section that 0.7 adds says what each is:

Section 5.3.3 (25):

```text
device #/$defs/cc_entry/properties/scale
device #/$defs/cc_entry/properties/values
device #/$defs/cc_way/allOf/0/if/properties/ctrlType
device #/$defs/cc_way/allOf/1/if/properties/ctrlType
device #/$defs/cc_way/allOf/1/then/properties/ctrlIndex
device #/$defs/cc_way/allOf/2/if/properties/ctrlType
device #/$defs/cc_way/allOf/2/then/properties/ctrlIndex
device #/$defs/cc_way/allOf/3/if/properties/ctrlType
device #/$defs/cc_way/allOf/4/if/properties/ctrlType
device #/$defs/cc_way/allOf/4/then/properties/value_bits
device #/$defs/cc_way/allOf/5/if/properties/ctrlType
device #/$defs/cc_way/allOf/5/then/else/properties/value_bits
device #/$defs/cc_way/allOf/5/then/if/properties/ctrlIndex
device #/$defs/cc_way/allOf/5/then/properties/ctrlIndex
device #/$defs/cc_way/allOf/5/then/then/properties/value_bits
device #/$defs/cc_way/allOf/6/then/properties/ctrlType
device #/$defs/cc_way/properties/recognize
device #/$defs/cc_way/properties/transmit
device #/$defs/param_entry/properties/scale
device #/$defs/param_entry/properties/values
device #/$defs/sysex_way/properties/ctrlType
device #/$defs/sysex_way/properties/recognize
device #/$defs/sysex_way/properties/transmit
device #/$defs/sysex_way/properties/value_bits
device #/properties/contexts/additionalProperties/properties/values
```

Section 5.3.6 (2):

```text
device #/$defs/control_reading/properties/firmware
device #/$defs/control_reading/properties/source
```

Section 5.3.9 (6):

```text
device #/$defs/cc_entry/allOf/0/then/properties/readings
device #/$defs/cc_entry/allOf/1/if/properties/possible_meanings
device #/$defs/possible_meaning/properties/values
device #/allOf/2/if/properties/cc_params
device #/allOf/2/if/properties/cc_params/properties/entries
device #/allOf/2/if/properties/cc_params/properties/entries/contains/properties/possible_meanings
```

139 lines are in the list of 0.6 too and were judged to restate its text, which 0.7 inherits:

```text
assembly #/$defs/assembly/properties/$schema
device #/$defs/arg/properties/name
device #/$defs/capture_segment/properties/capture
device #/$defs/cc_entry/properties/role
device #/$defs/command/properties/osc
device #/$defs/command/properties/pre/items/properties/expr
device #/$defs/device/dependentSchemas/stands_for/properties/kind
device #/$defs/device/properties/kind
device #/$defs/device/properties/vendor
device #/$defs/expr/oneOf/1/properties/arg
device #/$defs/expr_binary_add/properties/add
device #/$defs/expr_binary_eq/properties/eq
device #/$defs/expr_binary_gt/properties/gt
device #/$defs/expr_binary_lt/properties/lt
device #/$defs/expr_binary_mul/properties/mul
device #/$defs/expr_binary_ne/properties/ne
device #/$defs/expr_binary_sub/properties/sub
device #/$defs/expr_op/oneOf/7/properties/if
device #/$defs/forward/properties/args
device #/$defs/forward/properties/path
device #/$defs/frame_part/oneOf/0/properties/arg
device #/$defs/frame_part/oneOf/0/properties/encoding
device #/$defs/frame_part/oneOf/1/properties/add
device #/$defs/frame_part/oneOf/1/properties/arg
device #/$defs/frame_part/oneOf/2/properties/device_id
device #/$defs/frame_part/oneOf/3/properties/identity
device #/$defs/frame_part/oneOf/3/properties/index
device #/$defs/frame_part/oneOf/4/properties/checksum
device #/$defs/frame_part/oneOf/4/properties/from
device #/$defs/frame_part/oneOf/4/properties/length
device #/$defs/identity/properties/device_id
device #/$defs/identity/properties/device_id/properties/default
device #/$defs/identity/properties/unpack
device #/$defs/osc_value/oneOf/2/properties/arg
device #/$defs/param_entry/properties/role
device #/$defs/recognised_frame_token/oneOf/2/properties/capture
device #/$defs/reply/properties/match_osc
device #/$defs/resource/$defs/file_write_step/if/properties/step
device #/$defs/resource/$defs/reply_token/oneOf/1/properties/capture_json
device #/$defs/resource/$defs/send_token/oneOf/1/properties/text
device #/$defs/resource/$defs/send_token/oneOf/2/properties/as
device #/$defs/resource/$defs/send_token/oneOf/2/properties/file
device #/$defs/resource/$defs/send_token/oneOf/3/properties/as
device #/$defs/resource/$defs/send_token/oneOf/3/properties/captured
device #/$defs/resource/properties/via/properties/file_write
device #/$defs/sound_elements/properties/bank_number
device #/$defs/sound_elements/properties/channel
device #/$defs/sound_elements/properties/checksum
device #/$defs/sound_elements/properties/data
device #/$defs/sound_elements/properties/device_number
device #/$defs/sound_elements/properties/header
device #/$defs/sound_elements/properties/name
device #/$defs/sound_elements/properties/program_number
device #/$defs/sound_name_element/oneOf/1/properties/in_data
device #/$defs/sound_transfer/if/properties/carries
device #/$defs/sound_transfer/properties/elements
device #/$defs/trigger/properties/channel_mode
device #/allOf/0/if/properties/identity
device #/allOf/0/if/properties/identity/properties/firmware
device #/allOf/0/if/properties/identity/properties/firmware/properties/decode
device #/allOf/0/then/properties/capabilities
device #/allOf/1/then/properties/params
device #/properties/$schema
device #/properties/cc_params/properties/entries
device #/properties/custom_commands/items/properties/profile
device #/properties/device
device #/properties/identity
device #/properties/params/properties/entries
device #/properties/programs/properties/delay_ms
device #/properties/programs/properties/dump/properties/kind
device #/properties/programs/properties/profile
device #/properties/subscriptions/items/properties/forward
device #/properties/sysex/properties/header
device #/properties/triggers/properties/entries
fingerprint #/properties/$schema
fingerprint #/properties/controls/items/properties/cc
fingerprint #/properties/controls/items/properties/cc_lsb
fingerprint #/properties/controls/items/properties/channel
fingerprint #/properties/controls/items/properties/nrpn_lsb
fingerprint #/properties/controls/items/properties/nrpn_msb
fingerprint #/properties/controls/items/properties/rpn_lsb
fingerprint #/properties/controls/items/properties/rpn_msb
fingerprint #/properties/device/properties/firmware
fingerprint #/properties/device/properties/model
fingerprint #/properties/device/properties/vendor
fingerprint #/properties/names/items/properties/control
fingerprint #/properties/ports/properties/inputs
fingerprint #/properties/ports/properties/outputs
fingerprint #/properties/program/properties/kind
fingerprint #/properties/program/properties/name
fingerprint #/properties/program/properties/version
fingerprint #/properties/usb
firmware #/$defs/runs_on/properties/name
firmware #/$defs/runs_on/properties/versions/else/properties/max
firmware #/$defs/runs_on/properties/versions/else/properties/min
firmware #/if/properties/install
firmware #/if/properties/install/properties/method
firmware #/properties/$schema
firmware #/properties/author
firmware #/properties/author/items/properties/name
firmware #/properties/author/items/properties/url
firmware #/properties/builder/properties/name
firmware #/properties/builder/properties/url
firmware #/properties/communities/items/properties/kind
firmware #/properties/communities/items/properties/name
firmware #/properties/communities/items/properties/url
firmware #/properties/install/properties/method
firmware #/properties/install/properties/steps
firmware #/properties/release/properties/url
firmware #/properties/repository
firmware #/properties/targets/items/properties/based_on/properties/name
firmware #/properties/targets/items/properties/based_on/properties/url
firmware #/properties/targets/items/properties/based_on/properties/version
firmware #/properties/targets/items/properties/device/properties/model
firmware #/properties/targets/items/properties/device/properties/vendor
firmware #/properties/targets/items/properties/runs_on
firmware #/properties/version
profile #/properties/$schema
profile #/properties/identity
profile #/properties/programs
sound #/anyOf/0/properties/kind
sound #/properties/$schema
sound #/properties/author/properties/name
sound #/properties/author/properties/url
sound #/properties/content/properties/midi/oneOf/0/properties/sha256
sound #/properties/content/properties/midi/oneOf/0/properties/url
sound #/properties/content/properties/sysex/oneOf/0/properties/sha256
sound #/properties/content/properties/sysex/oneOf/0/properties/url
sound #/properties/derived_from/properties/name
sound #/properties/derived_from/properties/url
sound #/properties/device/properties/model
sound #/properties/device/properties/vendor
sound #/properties/external_ids/items/allOf/0/if/properties/algorithm
sound #/properties/external_ids/items/allOf/0/then/properties/value
sound #/properties/external_ids/items/allOf/1/if/properties/algorithm
sound #/properties/external_ids/items/allOf/1/then/properties/value
sound #/properties/external_ids/items/allOf/2/if/properties/algorithm
sound #/properties/external_ids/items/allOf/2/then/properties/value
sound #/properties/name
```
