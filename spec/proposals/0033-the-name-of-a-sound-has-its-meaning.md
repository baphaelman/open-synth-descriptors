# 0033 — The name of a sound has its meaning

## Status

- State: `draft`
- Candidate since: —
- Under the trial: —

The owner answered "ok" on 2026-12-01 to the recommendation of the supervisor: the `name` of a sound is the name its author gives the sound, shown with it, as the `title` of a program in the ProgramList of MIDI 2.0 Property Exchange (M2-107-UM).

## What it changes

The version 0.7: section 5.3.15 of the text defines the `name` of a sound, and the same property of the sound schema carries a `description`. Nothing of 0.6 changes.

## Why

What this brings to the sharing of sounds on devices: an editor shows the name of a shared sound as its author meant it.

Without this text 0.7 requires the field and says nowhere what it is.

## The change

- 5.3.15: the `name` of a sound is the name its author gives the sound, shown with the sound.

No field, value or rule changes: `name` stays a required string of at most 80 characters, and every 0.7 descriptor stays valid.

## What a reference does

MIDI 2.0 Property Exchange, ProgramList (M2-107-UM, version 1.01, section 2.2), read at its source on 2026-12-01: each program of the list has a `title`, a required string, "Human-readable name of the Program". The text of that property names no author; that the name is the one the author gives is the owner's answer.

One departure: the field keeps its name `name`, where 0.7 uses `title` (5.3.1, optional) for the name a person reads of a control or a command. The reason: `name` has been the required field of a sound since 0.6, and renaming it would break the compatibility of the descriptors, which this proposal does not change.

## Objections

None yet.
