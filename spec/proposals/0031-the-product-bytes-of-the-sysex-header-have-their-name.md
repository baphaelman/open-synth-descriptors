# 0031 — The product bytes of the SysEx header have their own name

## Status

- State: `draft`
- Candidate since: —
- Under the trial: —

The owner decided on 2026-12-01 to accept the recommendation of tension 1 of [proposal 0005](0005-the-meaning-of-the-fields-the-text-of-0-6-leaves-undefined.md). This text replaces answer 4 of the questions of [proposal 0008](0008-what-0-7-removes-and-what-changes-form.md) (`device.device_id` stays where it is in 0.7). Both keep their text.

## What it changes

The version 0.7: `device.device_id` is renamed `device.sysex_product_id` in the device schema, in section 5.3.5 of the text and in the converter from 0.6. Nothing of 0.6 changes.

## Why

What this brings to the sharing of sounds on devices: "device ID" keeps the one meaning MIDI gives it, the unit number, so a reader that knows MIDI does not read a field backwards.

Without this text `device.device_id` holds the bytes that name the product, while `identity.device_id` holds the unit number.

## The change

- `device.sysex_product_id`: optional, a list of bytes (0 to 127), empty included. The bytes that name the product in the SysEx header of the device, from 0 to any number of them. They stand after the maker's id (`identity.manufacturerId`), not necessarily right after it (Korg M3: maker [66], field [117], header [240, 66, 48, 117]). They are not the unit number. `sysex.header` writes the bytes sent; a reader deduces or composes neither from the other.
- `device.device_id` is no field of 0.7, with no alias: a reader refuses it as `UnknownField` at `/device/device_id`, whatever its value. A note `_device_id` stays admitted.
- Before 0.7 nothing changes for a text: `device.device_id` is read and written back, and `sysex_product_id` is refused.
- The converter to 0.7 renames the key, the same bytes in the same order, an empty list too, with or without `midi_of`, and writes no note.
- `identity.device_id` and the frame element `{"device_id": true}` keep their name and meaning.
- A text of an earlier 0.7 candidate is rewritten by no converter: convert it again from its text before 0.7, else rename the key, the value unchanged.

## What a reference does

MIDI does not name these bytes: the DeviceInfo of MIDI 2.0 Property Exchange gives `familyId` and `modelId` (M2-105-UM, section 3.2), other facts that `identity.family` and `identity.member` say, and the "device ID" of MIDI is the unit number (MIDNAM `SysExDeviceID`). So the name is the example of proposal 0005: it says the SysEx header and keeps the snake_case of the block `device`. The references are as proposal 0005 read them; they were not read again for this text. A rename between versions carried by a converter is what OpenAPI does from 3.0 to 3.1.

## Objections

None yet.
