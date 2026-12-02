# 0028 — A child names the version of its parent

## Status

- State: `draft`
- Candidate since: —
- Under the trial: —

Amended on 2026-11-30: a reading holds no state of confirmation, so the rule of the report and its cases no longer speak of one; "To confirm" stays a fact of the resolution report, computed from the versions named.

## What it changes

The text and the device and profile schemas of 0.7: a device and a profile may carry a version number, a file that names a parent by `midi_of` or `profile` may name the number and the SHA-256 of the parent it was validated against, and a resolving reader says "to confirm" when the parent it reads is another one.

## Why

What this brings to the sharing of sounds on devices: a `midi_of` file or a device on profiles names the version of the parent it was validated against, so a change of the parent never silently changes the meaning of a validated child.

What is wrong without it: a child takes most of what it says from its parent. A firmware file with `midi_of` takes the controls of another driver, and a device on a maker profile takes its identify request or its program scheme. When the parent changes, the resolution of the child changes with it, and nothing says so. Whoever checked the child on a device no longer knows that what is served is what was checked.

The owner decided on 2026-11-28 that a child names the version of its parent it was validated against, as a lock file does; that nothing is pinned while the parent is not validated; and that when the parent changes the child is "to confirm", never silently changed. He decided on 2026-11-29 that a descriptor carries its own version number and that the child names both that number and a fingerprint of the parent.

## The change

This proposal extends section 23 of [0.7](../0.7.md). It depends on no other draft. The older versions do not change.

### Words

- A **link** is one place where a file names a file whose content it takes: a `midi_of`, or the `profile` of a block `identity` or `programs`. The file that writes the link is the **child**, the file it names is the **parent**. A file is the child of its immediate parent only.
- The **version key** of a link is the key beside it that names a version of the parent: `midi_of_version` beside `midi_of`, `profile_version` beside `profile`.

### The version number of a descriptor

A device and a maker profile MAY carry at their root `version`, an integer of 1 or more: the number its author or publisher gives this version of the descriptor.

> NOTE The author or publisher raises the number when it publishes a changed descriptor. A reader compares a number for equality with the number a child names, orders none and checks no history. The number says nothing of the version of the format (`$schema`), of a firmware or of a source.

### The version a child names

A version key is an object:

| Key | Form | Says |
|---|---|---|
| `sha256` | a string of 64 lower-case hexadecimal digits, required | the SHA-256 of the parent (below) |
| `version` | an integer of 1 or more, optional | the `version` of that parent |

A key that starts with `_` is a note, as everywhere. The object has no other key. `sha256` is the one algorithm.

An author or publisher that names a version writes `sha256`, and writes `version` when the parent carries one. A parent without `version`, a file of 0.4 to 0.6 included, is named by `sha256` alone.

```json
{
  "$schema": "https://w3id.org/osd/0.7/device.schema.json",
  "version": 4,
  "device": { "name": "Synth", "osc_prefix": "/synth" },
  "midi_of": "acme/g",
  "midi_of_version": {
    "version": 1,
    "sha256": "5193d800b6152f878ba58d1f0655893aae86856c4de323f6f82606e378ed728a"
  }
}
```

In a block, the version key stands beside `profile`:

```json
"programs": {
  "profile": "acme/fm",
  "profile_version": {
    "version": 1,
    "sha256": "778b1998db26918ee0170d86491eb1e39a06ae9ee10f60d66477c69d8936a3b3"
  }
}
```

**A child of a parent that is not validated names none.** The format gives no descriptor and no profile a mark of validation. Naming a version is the statement of the author or publisher of the child that the child was validated against that parent. "A child of a parent not validated names none" is an instruction to that author or publisher: no reader and no schema checks it.

### The links

Every link of a resolution has its own version key, and the parent is compared at each link that names one.

| Link | Child | Version key | Compared with |
|---|---|---|---|
| `midi_of`, each link of a chain | each file of the chain that writes `midi_of` | `/midi_of_version` | the file its own `midi_of` names, its immediate parent |
| `profile` of the block `identity` | the device that writes the block | `/identity/profile_version` | the profile file that `profile` names |
| `profile` of the block `programs` | the device that writes the block | `/programs/profile_version` | the profile file that `profile` names |
| a profile that names a profile | the profile that writes the block | `/identity/profile_version` or `/programs/profile_version` | the profile file it names |
| `midi_of` of the MIDI file of a module of an assembly | the module's MIDI file | `/midi_of_version` | the stock's MIDI file, as the catalogue holds it, never the MIDI accumulated (23.39) |

- The links compared are those the resolution follows. A block that a `midi_of` file replaces whole (23.8) is not completed from the profile of the replaced block: that link is not followed, and is compared with nothing. In an assembly, the links followed to resolve the stock's MIDI file are compared, those of a block that a later module replaces included.
- The MIDI accumulated of an assembly (23.39) is no file: it makes no link of its own. A link followed twice in one resolution is compared and reported once, in the file that writes it.
- A module whose MIDI is `same_as` the stock's (23.38) adds no file and no link.
- `same_as` and `device.stands_for` inherit nothing and name no version. Nor does any other address of a descriptor that takes no content into the resolved device (the `stock` and `modules` of an assembly pin the versions of firmwares, which are not versions of descriptors).

**Two blocks that name one profile at two versions** are two links. Each is compared with the one profile file read. At most one of two differing `sha256` matches it; each link that differs is reported, the resolution is "to confirm", no fault arises, and both blocks are completed from the profile read.

### What is hashed

The `sha256` of a parent is the SHA-256 (FIPS 180-4) of the UTF-8 bytes of the canonical form of RFC 8785 (JSON Canonicalization Scheme) of the parent file as it is written, after every member whose name starts with `_` is removed, with its value, from every object at every depth. It is written in lower-case hexadecimal.

- The input is the one file: no link is followed, no profile is merged, nothing is resolved.
- The file is taken in the version it states: it is not converted first.
- Every other member counts, `$schema`, `version`, `sources` and the version keys of the parent included.
- Layout, the order of members and notes do not count. The order of the elements of a list counts. A string counts character by character: a script with one more space is another text.
- Numbers are written as RFC 8785 writes them, as IEEE 754 doubles.

**Worked example.** The file `acme/w`:

```json
{
  "$schema": "https://w3id.org/osd/0.7/device.schema.json",
  "version": 2,
  "device": { "name": "Synth", "osc_prefix": "/synth" },
  "cc_params": {
    "entries": [
      { "osc": "/cutoff", "ways": [{ "ctrlType": "cc", "ctrlIndex": [74] }] }
    ]
  },
  "_usage": "Checked on the manual."
}
```

Its canonical form without notes is this one line, with no final line feed:

```text
{"$schema":"https://w3id.org/osd/0.7/device.schema.json","cc_params":{"entries":[{"osc":"/cutoff","ways":[{"ctrlIndex":[74],"ctrlType":"cc"}]}]},"device":{"name":"Synth","osc_prefix":"/synth"},"version":2}
```

Its `sha256` is `39edc0c27bc5aa6ef523fca22b096aced5d8015cab4f2cba45026d55dfdbe7f3`.

### The comparison and the conversions

A link **differs** when the `sha256` it names is not that of the parent read, or when it names a `version` and the parent read carries another or none. A link that names no `version` is judged on `sha256` alone.

- **A resolution that converts the parent** (23.22, profiles included) compares with the parent file as written, before the conversion and before any join. The conversion never makes a link differ, and never hides a difference.
- **A resolution that converts the child** (23.22) keeps the values the child names. A child older than 0.7 under a newer parent carries no version key and gains none; a child of 0.7 joined to a later version keeps its own. No resolver and no converter computes or rewrites a `sha256` or a number named.
- **A parent file rewritten by a converter** in the catalogue is another text, its `$schema` at least: its digest changes and every child that names the former one is "to confirm" until its author or publisher validates it again.
- **A child file rewritten by a converter** to a later version keeps its version keys as they are, and compares as before. Its own digest changes, so its own children that name it are "to confirm".

### What a resolving reader does

Added to section 23, at the next free numbers:

- A resolving reader MUST compare, for each link it follows that has a version key, the version named with the parent it reads.
- A resolving reader MUST NOT refuse a resolution because a link differs.
- A resolving reader MUST resolve, when a link differs, from the parent it reads, and MUST report every link that differs. It never gives the child silently changed.
- A resolving reader MUST report, for each link that differs: the id of the child file; the JSON pointer of the version key in that file; the version named, the version key as written without its notes; and the version read, the `sha256` of the parent read and its `version` when it carries one.
- A resolving reader MUST report nothing for a link without a version key, and nothing for a link that does not differ.
- A resolving reader MUST give beside the report the resolved device whose content, readings included, is the one of a resolution of the same files without version keys, the version keys it keeps (below) aside.

**"To confirm"** is a state of the resolution: it holds when at least one link differs. It is a fact of the resolution report, which the reader computes from the versions named: a resolution that is "to confirm" changes no reading.

A parent that the catalogue does not hold stays refused as `LinkMissing` (23.19, 23.29), whatever the version named; a refused resolution reports no link. A file read alone is compared with nothing: a reader judges the form of its version keys only.

A resolving reader gives only what the parent it reads says. Keeping the successive versions of a parent, and giving the one a child names, is the work of the catalogue (SyntHub), not of a reader or of the format.

### A chain: what is not covered

The decision names the version of the **parent**. A link says nothing of the parents of the parent.

**By `midi_of`.** C is a firmware file, P its parent, G the parent of P.

| File | Content | `sha256` |
|---|---|---|
| G, `acme/g` | `"version": 1`, `device` of the worked example, `/cutoff` on CC 74 | `5193d800b6152f878ba58d1f0655893aae86856c4de323f6f82606e378ed728a` |
| P, `acme/p` | `"version": 1`, `device` of the worked example, `"midi_of": "acme/g"`, no `midi_of_version` | `726b724b45eaea19686bb9a62bd490435c9090b4967853283ae345fd3e3342b1` |
| C, `acme/c` | `device` of the worked example, `"midi_of": "acme/p"`, `midi_of_version` names 1 and the digest of P | |
| G changed | `"version": 2`, `/cutoff` on CC 71 | `38c0ec97fd078762bf94ba98343acd0962519ca08c17e2d3f7f93e07633888b3` |

Each file holds the `$schema` of its kind in 0.7 and what its row lists, no other member but notes; "`/cutoff` on CC *n*" is the `cc_params` of the worked example with that number. After G changes, P is the same file, so the link C → P does not differ, and the link P → G names nothing. The resolution of C is not "to confirm", and `/cutoff` is now on CC 71. Had P named the version of G, the resolution of C would report the link of P.

**By profile.** C is a device whose block `programs` names the family profile `acme/fm` (P), whose block `programs` names the profile `acme` (G). Each profile holds the `$schema` of a profile of 0.7 and what its row lists.

| File | Content | `sha256` |
|---|---|---|
| G, `acme/_profile` | `"version": 1`, `programs`: `"program_change": true`, `"delay_ms": 50` | `3882d7b67296ef9451bf706d8b72a87e6ab40b9d5560f917bc5f8ea39dc5bca0` |
| P, `acme/_profile.fm` | `"version": 1`, `programs`: `"profile": "acme"`, no `profile_version` | `778b1998db26918ee0170d86491eb1e39a06ae9ee10f60d66477c69d8936a3b3` |
| C | `programs`: `"profile": "acme/fm"`, `profile_version` names 1 and the digest of P | |
| G changed | `"version": 2`, `"delay_ms": 200` | `ce6ab7de9adc05f45edabc4981bf009b59618da0569b6569a1b0cfb466842973` |

After G changes, the resolution of C gives `delay_ms` 200 and reports nothing.

> NOTE An author is advised to name the version of a parent only when the links of that parent name theirs, up to the end of the chain. No reader checks it.

### The resolved device and the complete descriptor

A version key qualifies a link and goes where its link goes.

| Key | Resolved device | Complete descriptor |
|---|---|---|
| `version` at the root | the one of the file asked for; none when it writes none. The `version` of a target or a profile is never taken. The resolved device of an assembly has none | kept |
| `midi_of_version` | kept exactly when the file asked for writes it, beside its `midi_of`, which the resolved device keeps. That of a target is dropped with the target's `midi_of`. The resolved device of an assembly, which has no `midi_of` (23.37), has none | dropped with `midi_of` |
| `identity.profile_version`, `programs.profile_version` | kept beside the `profile` the block keeps (23.24), as written by the device file that writes that block (the file asked for, a target, a module's MIDI file), and absent when that file writes none. That of a profile is never merged into a block | dropped with the name of the profile |

So a resolved device holds no version key of a link it does not hold: resolving it again reports no link it no longer has. The links it keeps are read, and compared, as before.

**A stale child.** `acme/c.fw2` is the first child shown above: it names `acme/g` at version 1. The catalogue now holds G changed. The resolution reports:

```json
[
  {
    "file": "acme/c.fw2",
    "pointer": "/midi_of_version",
    "named": { "version": 1, "sha256": "5193d800b6152f878ba58d1f0655893aae86856c4de323f6f82606e378ed728a" },
    "read": { "version": 2, "sha256": "38c0ec97fd078762bf94ba98343acd0962519ca08c17e2d3f7f93e07633888b3" }
  }
]
```

The resolved device keeps `"version": 4`, `midi_of` and `midi_of_version` as the child writes them, and its `/cutoff` is on CC 71. Its complete descriptor is:

```json
{
  "$schema": "https://w3id.org/osd/0.7/device.schema.json",
  "version": 4,
  "device": { "name": "Synth", "osc_prefix": "/synth" },
  "cc_params": {
    "entries": [
      { "osc": "/cutoff", "ways": [{ "ctrlType": "cc", "ctrlIndex": [71] }] }
    ]
  }
}
```

Whoever receives this document alone knows which device it is and which `version` number its child file carries. It cannot know which parent the child was validated against, which parent was read, or that the resolution was "to confirm": the document is the one a child without version keys would give. Two complete descriptors of one `version` may differ, since a parent may have changed between them. A publisher that wants its clients to know says so by its own service, beside the document.

### The schemas of 0.7

Added to the `$defs` of the device schema:

```json
{
  "descriptor_version": { "type": "integer", "minimum": 1 },
  "parent_version": {
    "type": "object",
    "required": ["sha256"],
    "additionalProperties": false,
    "patternProperties": { "^_": true },
    "properties": {
      "version": { "$ref": "#/$defs/descriptor_version" },
      "sha256": { "type": "string", "pattern": "^[0-9a-f]{64}$" }
    }
  }
}
```

Added to the root of the device schema:

```json
{
  "properties": {
    "version": { "$ref": "#/$defs/descriptor_version" },
    "midi_of_version": { "$ref": "#/$defs/parent_version" }
  },
  "dependentRequired": { "midi_of_version": ["midi_of"] }
}
```

Added to `$defs.identity` and to `properties.programs` of the device schema, which the profile schema already refers to:

```json
{
  "properties": { "profile_version": { "$ref": "#/$defs/parent_version" } },
  "dependentRequired": { "profile_version": ["profile"] }
}
```

Added to the root of the profile schema:

```json
{
  "properties": { "version": { "$ref": "device.schema.json#/$defs/descriptor_version" } }
}
```

In the text:

- Section 3 gains RFC 8785 (JSON Canonicalization Scheme) and FIPS 180-4.
- Section 5.3 gains a part with the version number, the version key and what is hashed.
- Section 23.9: a file with `midi_of` of 0.7 MAY hold `version` and `midi_of_version`. `profile_version` stands inside the blocks it already admits.
- Section 23.25: `null` is accepted on a key directly in `identity` or `programs` other than `profile` and `profile_version`. A profile gives no `profile_version` to the block it completes, so there is nothing to drop.
- Sections 23.4, 23.24 and 23.26 gain the rules of the table of the resolved device.

### The faults

| Fault | Kind | JSON pointer | Schema |
|---|---|---|---|
| `version` that is no integer of 1 or more | `BadValue` | `/version` | refuses, there |
| `midi_of_version` that is no object, `null` included | `BadValue` | `/midi_of_version` | refuses, there |
| `profile_version` that is no object, `null` included | `BadValue` | `/<block>/profile_version` | refuses, there |
| a malformed `sha256` (no string, another length, an upper-case or other character) | `BadValue` | `<key>/sha256` | refuses, there |
| a `version` of a version key that is no integer of 1 or more | `BadValue` | `<key>/version` | refuses, there |
| no `sha256` | `Missing` | `<key>/sha256` | refuses, at `<key>` |
| an unknown algorithm (`sha1`, `md5`) or any other unknown key | `UnknownField` | the key, `<key>/sha1` | refuses, at `<key>` |
| `midi_of_version` without `midi_of` | `Missing` | `/midi_of` | refuses, at the root |
| `profile_version` without `profile` | `Missing` | `/<block>/profile` | refuses, at `/<block>` |
| `midi_of_version` in a profile | `UnknownField` | `/midi_of_version` | refuses, at the root |

`<key>` is the pointer of the version key. A reader MUST refuse each fault with the kind and the pointer of this table. For an object that holds an unknown key and no `sha256`, it MUST report the unknown key.

0.4, 0.5 and 0.6 refuse `version`, `midi_of_version` and `profile_version` as they refuse any field they do not define, as `UnknownField` at the key, and their schemas refuse them.

### What the converter from 0.6 writes

No `version`, no `midi_of_version` and no `profile_version`: a descriptor of 0.6 says nothing of the parent it was validated against, and a converter invents no value (section 7). A converted descriptor names no version.

### Conformance cases to add

The format of a resolution case gains, beside `result`, the key `to_confirm`: the list of the links that differ, each `{file, pointer, named, read}`, compared whatever their order; absent means none.

Under `conformance/0.7/read/`:

- accepted: a device with `version`; a profile with `version`; a `midi_of` file with a version key, read alone; a block with `profile_version`, in a device and in a profile; a version key with `sha256` alone;
- refused, one for each line of the table of faults;
- refused under 0.6 (`conformance/0.6/`): each of the three keys.

Under `conformance/0.7/convert/`: a `midi_of` file and a device on profiles of 0.6 gain no version key and no `version`.

Under `conformance/0.7/resolve/`:

- a link that matches, by `midi_of` and by profile: no `to_confirm`;
- a link that differs: by `midi_of`; by `identity`; by `programs`; between two profiles; in the middle of a chain; in the MIDI file of a module, compared with the stock's file and not with the MIDI accumulated;
- a `sha256` that matches with a `version` that differs, and a `version` named on a parent without one;
- a parent whose layout and notes alone changed: no `to_confirm`;
- two blocks that name one profile at two versions;
- the two chains C → P → G above: no `to_confirm`;
- a reading under a link that differs, unchanged;
- an older parent, named by its digest as written, converted by the join: no `to_confirm`;
- the resolved device keeps the `version` and the version keys of the table, and takes none from a target or a profile;
- a resolved device with a version key and a parent the catalogue does not hold: `LinkMissing`.

### What stays SyntHub's

Keeping the successive versions of a parent and serving the one a child names; giving numbers to the descriptors it publishes and raising them; saying which descriptors are validated; telling its clients that a child is "to confirm"; having it validated again.

### Open points

- **A mark in the resolved document.** As written, the state is in the report of the resolution alone, as Cargo reports a difference in the tool and writes it in no product. The other choice, a field of the resolved document, would let whoever receives the complete descriptor alone know it, at the price of a field that [proposal 0001](0001-publisher-serves-complete-descriptor.md) sets aside to tell that document apart.
- **The whole chain.** As written, one link names one version. The other choice, a child that pins every ancestor, as `Cargo.lock` lists the transitive dependencies, would cover the two examples above.
- **A member name written twice.** RFC 8785 takes I-JSON (RFC 7493), where names are unique. The text of 0.7 does not say what a file that writes a name twice means, so this draft does not say what its digest is.

## What a reference does

None of these was read at its source for this draft: what follows is their widely known behaviour, to be checked at the source before the state `candidate`.

- **`Cargo.lock`** names each dependency with its version and a checksum of the published archive. **`package-lock.json`** names a version and an `integrity` hash.
- **Debian `Depends`** names a package with a relation on its version, without a hash.
- A **git submodule** is pinned to one commit, a hash of the content.
- **RFC 8785** gives one byte form to a JSON value, so that a hash of it does not depend on layout.

**What OSD takes**: a parent named with its version and a hash of its content, written in the child, under the key `sha256` as the other fingerprints of the format.

**Where OSD departs, and why.**

- The hash is of the canonical form without notes, not of the served bytes as for an archive: a descriptor is a JSON document that a catalogue may lay out again, and a note changes no meaning.
- A difference refuses nothing, where a lock file keeps the locked version or fails: the format keeps no former version of a parent, and the owner decided that the child is "to confirm".
- One link, one version: a lock file also lists transitive dependencies (open point).
- The number is an integer compared for equality, not a version range: OSD declares no compatibility between two versions of a descriptor, and a range is a small language inside a string.

## Objections

None yet.
