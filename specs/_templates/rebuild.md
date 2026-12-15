---
topic: replace-with-file-name
third-party: replace-with-the-name-in-docs/third-party.md
status: draft
---

# Replace with the name of the third party: clean-room rebuild

<!--
Rules for filling this in. Delete this comment when done.
- For a third party whose path in docs/third-party.md is `rebuild` (ADR 0048).
- Write from public documentation, the files of dependent mods and observation only. Never
  from the third party's source, its binaries or their disassembly, or a translation of them
  in another project. If you have read any of those for this third party, do not write this
  file.
- State facts in your own words and give the address. Quote only text whose licence allows it
  (the table in docs/third-party.md); never quote non-commercial or unlicensed text.
- Behaviour claims go in ordinary spec files from spec.md, one per topic, and are listed here.
- No code, no game text, no addresses, no names from the program.
-->

## What players and mods use it for

Two or three sentences, and which mod lists need it.

## Sources allowed for this rebuild

| Source | Address | Licence of its text | Covers | Saved copy |
| --- | --- | --- | --- | --- |
| The third party's own page | https:// | all rights reserved: reword and cite | Features, settings | Path in the private archive (relative to its `docs/sources/`), or `ask the owner`: [how](../../docs/source-archive.md) |

## Interface facts

Facts that dependent mods rely on. Each row has its source.

| Kind | Value | Source |
| --- | --- | --- |
| Plugin name | | |
| Version dependent mods accept | | |
| File name mods check for | | |
| Co-save id | | |

### Commands

| Command | Opcode | Parameters | Returns | Source |
| --- | --- | --- | --- | --- |

### Settings

| File | Section | Key | Default | Source |
| --- | --- | --- | --- | --- |

## Compatibility list

What must keep working, and the test that proves each line (ADR 0048, point 5).

- [ ] Mods that check for the plugin get the same name and an accepted version. Test:
- [ ] Every command above compiles from the same script text to the same opcode and parameters. Test:
- [ ] Co-saves written by the original load. Test, with the id of the private recording:
- [ ] The same settings files and keys are read. Test:

## Behaviour specs

- `specs/<system>/<topic>.md`: what it covers.

## Not rebuilt

What the third party does that the engine does not need (for example a fix for a fault of the
original program), with the reason.
