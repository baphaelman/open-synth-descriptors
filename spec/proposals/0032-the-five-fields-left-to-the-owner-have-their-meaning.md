# 0032 — The five fields left to the owner have their meaning

## Status

- State: `draft`
- Candidate since: —
- Under the trial: —

The owner answered on 2026-12-01 the four questions of [proposal 0005](0005-the-meaning-of-the-fields-the-text-of-0-6-leaves-undefined.md), section "Questions for the owner": the fields are kept, each with the meaning below. The form of the two descriptions (CommonMark, as in 5.3.1) was chosen on the same day by the supervisor, and the owner can change it before 0.7 is published. 0005 keeps its text.

## What it changes

The version 0.7: sections 5.3.10, 5.3.14 and 5.3.15 of the text define the `notes` of a command, the `description` and the `release.date` of a firmware, and the `description` and the `tags` of a sound, and the same five properties of the schemas carry a `description`. Nothing of 0.6 changes.

## Why

What this brings to the sharing of sounds on devices: the description of a sound, its keywords and the date of a firmware are shared with one meaning.

Without this text 0.7 admits the five fields and says what none of them is.

## The change

- 5.3.10: the `notes` of a command are a note of reserve or history, with the same meaning as the `notes` of a control (5.3.1).
- 5.3.14: the `description` of a firmware is the text for people shown with the firmware. It is written in CommonMark (0.28), as in 5.3.1, and a program draws no structure from it.
- 5.3.14: the `release.date` of a firmware is the day on which its author publishes this version, not the day of a download.
- 5.3.15: the `description` of a sound is the text for people shown with the sound. It is written in CommonMark (0.28), as in 5.3.1, and a program draws no structure from it.
- 5.3.15: the `tags` of a sound are the free keywords its author gives the sound, distinct from its `genres`.

No field, value or rule changes. No reader and no schema checks the form of a description: every string admitted before stays admitted, and every 0.7 descriptor stays valid. A plain text shows as before, except for its characters of markup, which CommonMark reads as such.

## What a reference does

The references are quoted from the section "What a reference does" of proposal 0005, which read them at their source; they were not read again for this text.

- `tags` of a sound: MIDI 2.0 Property Exchange, ProgramList, has `tags`, "manufacturer and user defined meta tags" (M2-107-UM, section 2.2), beside a `category` that is an array. OSCQuery `TAGS` describes a node of the address space, not a sound.
- `description` of a sound: Property Exchange, StateList, has a `description` (M2-111-UM, section 2). OSCQuery `DESCRIPTION` is a text for people that describes a node, not a sound. MIDNAM has `Patch@Name` and nothing else for a sound.
- `notes` of a command, `description` and `release.date` of a firmware: 0005 found nothing for a command in Property Exchange, and nothing in MIDNAM or OSCQuery for a firmware. Property Exchange DeviceInfo gives the version of a device (M2-105-UM, section 3.2), with nothing for the name, the web page or the installation of a firmware.

One departure: ProgramList admits tags that the manufacturer or a user defines, where the `tags` of a sound in OSD are the keywords its author gives it, so a keyword that another person adds is not one of them. The reason is the owner's answer of 2026-12-01: the field holds the free keywords of the author. The form of the two descriptions is the one 0.7 already gives the `description` of a control, a command or a trigger (5.3.1), so one word is read in one way.

## Objections

None yet.
