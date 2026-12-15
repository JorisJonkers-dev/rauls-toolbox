# 0048: Third-party code is ported under its licence or rebuilt clean-room

- Status: Accepted
- Date: 2026-12-14
- Plan: sections 4, 5 and 13; decision 65
- Related: [ADR 0040](0040-oracle-classes-for-original-game-capture.md), `docs/research-method.md`, `ports/sources.toml`,
  [docs/third-party.md](../third-party.md)

## Context

The engine has to work with what players already have: script extender plugins (xNVSE, JIP LN,
JohnnyGuitar, kNVSE, AnhNVSE, ShowOff, lStewieAl's Tweaks, the plugin of the Mod Configuration
Menu), small fix plugins, and libraries the original game loads (Microsoft's D3DX and
DirectSound, RAD's Bink). None of that is the game, and each has its own author and licence,
or none.

The owner's nv-rs fork wrote its rule for this on 2026-12-14 (its ADR-0023, epic
JorisJonkers-dev/nv-rs#1428): translate where a licence allows it, from source before
binaries, rebuild clean-room otherwise, and stay compatible with the old. That fork translates
the game's own program; this repository never does. So the rule is taken over where it fits
and made stricter where this repository's copyright rules already are.

Until now every extender was reference-only here, whatever its licence.

## Decision

1. **Three paths, one per third party**, recorded in [docs/third-party.md](../third-party.md)
   and as a tier in `ports/sources.toml`:
   - **port**: the source is published under a licence that fits GPL-3.0-only (GPL-3.0,
     GPL-2.0-or-later, LGPL-2.1, LGPL-3.0, MIT, BSD, Apache-2.0, MPL-2.0, Zlib);
   - **port from an open implementation**: the third party is proprietary and an open
     implementation under such a licence exists (Wine for D3DX and DirectSound, FFmpeg for
     Bink);
   - **clean-room rebuild**: no licence, no published source, or a licence that does not fit.
2. **Licensed extender source is tier B, per piece.** JIP LN NVSE, JohnnyGuitar NVSE, AnhNVSE
   and UI Organizer may be ported from their published source. Their code is their authors'
   own, and it also patches functions of the game and writes out structures of the game that
   were found by reverse engineering. So every piece needs a reviewer's note that it holds
   nothing derived from the game's program: no body of a hooked or replaced game function, no
   layout of a game class as code, no address. What does not pass is rebuilt from the
   documented interface, like an unlicensed plugin. A licence never widens this.
3. **Source before binaries.** A port is made from the published source at a recorded commit,
   never from a DLL, compiled shaders or their disassembly.
4. **Clean-room rebuild.** The spec is written from public documentation: the third party's
   own page, readme, documentation and changelog, wikis, guides, the files of mods that depend
   on it (their scripts, INI, XML, JSON), and observation of the original game with the third
   party installed ([ADR 0040](0040-oracle-classes-for-original-game-capture.md)). Interface facts are not code: plugin
   name, version, file name, opcodes, command names, parameter lists, return types, co-save
   ids, INI and setting keys. Forbidden: the third party's source, its binaries and their
   disassembly, and any translation of them in another project. Whoever has read those for a
   third party writes neither its spec nor its code. Stricter than nv-rs: the game's program
   is not a source here either; static analysis stays the owner-approved last resort of
   `docs/research-method.md`.
5. **Compatible with the old.** A port or a rebuild answers with the same plugin name and a
   version that dependent mods accept, the same opcodes, command names, parameters and return
   types, the same co-save id and record formats, and the same INI files and keys. The spec
   lists these, and tests prove them with compiled scripts and co-saves recorded from the
   original (recordings stay private; plan rule 1).
6. **A stated permission is not a licence.** "The authors gave permission" is recorded in the
   register and changes nothing until the owner decides for a named third party.
7. **Text from documentation is reworded and cited.** A spec states facts in its own words
   and gives the address. Text under MIT, BSD, GPL or LGPL may be quoted with its notice. Text
   under CC BY-SA (UESP) may be quoted in documentation files only, with attribution and the
   licence, never in code, comments, test data or build inputs. Text under a non-commercial
   licence (the GECK Wiki) and text with no stated licence or "all rights reserved" (mod
   pages, most guides) is never copied into this repository. Saved copies of pages stay in
   the owner's private archive. This is stricter than nv-rs, which allows marked
   non-commercial excerpts: this repository is public and wholly GPL-3.0.
8. **Marks.** A ported file keeps its `SPDX-License-Identifier` line and carries
   `Ported-From: <source>/<ledger id>`. A function ported from third-party source is also
   marked `Port of <name> <version> (<commit>), <file>: <function>`. The words
   `Translated from` stay a marker of code translated from the game: the scan refuses them
   everywhere except in files named under `marker_exemptions`. Work that arrives from nv-rs
   with those words is therefore stopped and reviewed, even when it translates a licensed
   plugin, because it was written against translated game types.

## Consequences

- JIP LN, JohnnyGuitar, AnhNVSE and UI Organizer move from tier C to tier B. xNVSE, kNVSE,
  ShowOff and Psycho state no licence and stay reference-only: their documented interfaces
  are rebuilt.
- lStewieAl's Tweaks and the Mod Configuration Menu plugin have no public licensed source and
  are rebuilt clean-room when a mod list needs them.
- Wine and FFmpeg become sources for the parts that stand in for proprietary libraries, next
  to ByroRedux's Bink 2 decoder.
- A rebuild spec has its own template with the interface facts, the compatibility list and
  the index of allowed sources.
- Still to build: a check that compares `Port of` marks and notices with the register, and a
  check that no quoted text sits outside documentation files.

## Alternatives considered

- **Every extender reference-only**: safest, and it rewrites thousands of functions whose
  source is offered under the GPL.
- **Licensed extender source as tier A**: fastest, and it lets reverse-engineered game
  structures in without a second look.
- **Marked non-commercial excerpts as in nv-rs**: saves rewording, and puts text that the
  GPL cannot cover into a public GPL repository.
