# 0030 — A file with `midi_of` adds types to `midi_in`

## Status

- State: `draft`
- Candidate since: —
- Under the trial: —

## What it changes

The text and the device schema of 0.7: a file with `midi_of` MAY hold `midi_in`, which adds its types to those of its target (sections 9.3 and 23.9).

## Why

What this brings to the sharing of sounds on devices: a file that inherits by `midi_of` says what its device sends beyond its parent, without copying the parent.

Without this text the key is refused as the target's, and a firmware that reports one more message has to leave the inheritance and copy the whole MIDI interface.

## The change

Section 9.3: `midi_in` keeps one meaning, the list of the messages of the device that are reported, for a descriptor without `midi_of` and for a resolved device, where `[]` reports nothing. In the file of a descriptor with `midi_of`, the key writes the types added to those of the target, where `[]` adds nothing; no type of the target is removed.

Section 23.9: a descriptor of 0.7 with `midi_of` MAY hold `midi_in`. The resolved list is the target's types in their order, then those of the file that the target lacks, in theirs. A target without `midi_in` gives the file's; a file without `midi_in`, or with `[]`, keeps the target's. The join is made at each link of a chain and for each module of an assembly (23.37, 23.39), after the target is converted. Every resolving reader applies it, whether or not it reads the extension. A file older than 0.7 with `midi_of` and `midi_in` stays refused as `UnknownField` at `/midi_in`; converted alone to 0.7 it changes only its `$schema`, and the converted text resolves with the join.

Schema: the description of `midi_in` in the 0.7 device schema says that a file with `midi_of` adds its types to its target's.

## What a reference does

The need: a derived description adds to a list of its parent.

OSD already does it for the routes of a `midi_of` file (23.5, 23.6): the file's routes are added to the target's. This proposal applies the same inheritance to the list of reported messages, as a union since a type has no content to replace. No external reference was read for it.

## Objections

None yet.
