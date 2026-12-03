# REAPER bank file

The bank file REAPER loads in ReaControlMIDI and in the Bank/Program Select lane of its MIDI editor to name the banks and programs of a device (`.reabank`). The source is REAPER's documentation of the format: the REAPER User Guide 6.81, *Up and Running* (July 2023, <https://www.reaper.fm/userguide/ReaperUserGuide681c.pdf>), § 13.47 « Using MIDI CC Messages to Control FX Presets », steps 3, 6 and 7, with § 13.39 « ReaControlMIDI » (Load File) and § 13.18 « General MIDI Program Patches » (the file `GM.reabank` REAPER ships). The guide gives no licence for its text that this page could find: it is cited by section and step, and nothing of it is copied. The comment, which the guide shows in a picture only, is read as *The Art of REAPER MIDI Patch Banks* says it, the manual the guide recommends at step 4 (joel Sampson, 2011, all rights reserved, page 3; cited, not copied).

What the guide says of the file: it is ordinary text saved with the extension `.reabank` (step 3); a bank line sets the MSB and the LSB of the Bank Select, then the name of the bank, and both numbers may be 0 (step 6); each line after it is a patch number, from 0, then its name, and the program is selected by its number, never by its name (step 7). *The Art of REAPER MIDI Patch Banks* adds the form `Bank MSB LSB Bank-Name`, the comment `//`, and that a bank line is followed by its list of patches.

## What the import reads

The lines in order, each trimmed of its spaces, a `\r\n` read as a line end and a byte order mark at the start left out. An empty line is skipped. A line that opens with `//` is a comment: it is lost at its line (`line N`), the descriptor having no place for it; the source of the descriptor is the one given to the import, never a comment. A line whose first word is `Bank`, in any case, opens a bank: its next two words are the MSB and the LSB, each a whole number from 0 to 127, and the rest of the line is its name; a bank line without these two numbers is refused (`InvalidFile`, at its line). A line whose first word is a whole number from 0 to 127 is a program of the bank opened last, the rest of the line its name.

Each bank becomes a bank of `programs.banks`, in the order of the file: its `name`, its `msb`, its `lsb`, its `size` (the number of its programs) and its `first_pc` (the number of its first program). A bank with no name is named `Bank N`, N its rank among the bank lines, and the loss says so at its line. A bank with no program is lost at its line and not written: the descriptor's bank holds at least one program. The programs of a bank follow one another from the first: a program whose number is not the first plus its place is lost at its line, its place still counted in the `size`. The descriptor does not name its programs: a program is named by its bank and its number, `<bank> <number>`, the number from 1 as `first_number` says when absent; any other name is lost at its line. A program before the first bank line, a number above 127 and a line that is no comment, no bank and no program are lost at their line. A file with no bank gives a device without a `programs` block.

A bank file names no device: the device is named `REAPER bank device`, its `osc_prefix` `/reaper-bank-device`, and nothing of a vendor, an identity or a control is written. The date of the import the caller passes in its source (`imported_at`) is kept as the note `_imported_at` of the source added, its value unchanged, 0.7 having no field for it: a `_imported_at` the source already holds stays, and the date goes under `_imported_at_2` (then `_imported_at_3`, then the next number not taken). It is no loss, no date is invented, and the other keys of the source are kept. A file cannot be added to a descriptor (`import_into`).

## What the export writes

One comment line, `// ` then the line, per line of the credit and licence (each entry of `sources`, then each entry of `midi_of_sources` whose credit line is not already written); then, per bank of `programs.banks` in order, a line `Bank <msb> <lsb> <name>` and one line `<program change> <bank> <number>` per program of the bank, its Program Change `first_pc` plus its place and its number `first_number` (1 when absent) plus its place. A line break in a name is written as a space. A device with no `sources` is not exported (`NoSources`).

The export imports the file it writes and names in the losses every field of the device given that comes back missing, changed or added, at its JSON pointer or at a block that holds it, in the order of the descriptor given; a field that comes back equal is not named. So are named:

- `/sources`, the file having no field for a credit or a licence: the comments carry it; `/midi_of_sources` too, for the same reason.
- Each field of `device`: a bank file names no device.
- Every block but `programs`, at its pointer: a bank file holds the banks of programs only.
- Each field of `programs` but `banks` (`profile`, `selects`, `program_change`, `requires`, `before`, `after`, `recall_script`, `delay_ms`, `dump`, `notes` and each `_` key): a bank file says nothing of how a recall is made; a `program_change` of false has its own reason, the file recalling a program by its Program Change.
- Each field of a bank but `name`, `msb`, `lsb`, `size`, `first_pc` and `first_number` (`display`, `channel`, `selects`, `writable` and each `_` key), at `/programs/banks/N/<field>`.
- The `msb` or the `lsb` of a bank that has none: the bank line holds both, and 0 is written for the one missing, which the import gives back.
- The `first_pc` of a bank that has none: the programs are numbered from 0.
- The `size` of a bank whose last programs would pass 127: they are not written.
- A `first_number`: the number the device shows is only in the names written, which the import does not read.
- The `name` of a bank that does not come back as given: one with spaces around it, or none.

## Lines of the file

The fate is `carried` when the export writes it and the import reads it back, `lost` otherwise.

| Line | Fate | Reason | Piece |
|---|---|---|---|
| `Bank` MSB | carried | the `msb` of the bank, 0 to 127 | User Guide 6.81, § 13.47, step 6 |
| `Bank` LSB | carried | the `lsb` of the bank, 0 to 127 | User Guide 6.81, § 13.47, step 6 |
| `Bank` name | carried | the `name` of the bank | User Guide 6.81, § 13.47, step 6 |
| program number | carried | the `first_pc` of the bank, and its `size` by the count of its programs | User Guide 6.81, § 13.47, step 7 |
| program name | lost | the descriptor does not name its programs: the export writes `<bank> <number>`, which the import reads back as no loss | User Guide 6.81, § 13.47, step 7 |
| `//` comment | lost | a note for the reader of the file; the export writes the credit there | The Art of REAPER MIDI Patch Banks, page 3 |
