# Rebuilds

One file per third party that is rebuilt clean-room, from the template
[`../_templates/rebuild.md`](../_templates/rebuild.md). The rule is
[ADR 0048](../../docs/adr/0048-third-party-code.md); the register of third parties is
[docs/third-party.md](../../docs/third-party.md).

## Files

Each file so far holds the sources allowed and the interface facts. The behaviour sections are
empty: a spec session fills them (see the brief below).

| File | Third party | Path in the register |
| --- | --- | --- |
| [mcm.md](mcm.md) | Mod Configuration Menu plugin | rebuild |
| [tweaks.md](tweaks.md) | lStewieAl's Tweaks | rebuild |
| [knvse.md](knvse.md) | kNVSE | rebuild |
| [xnvse.md](xnvse.md) | xNVSE | rebuild |
| [jip-ln.md](jip-ln.md) | JIP LN NVSE | port, reviewed |
| [johnnyguitar.md](johnnyguitar.md) | JohnnyGuitar NVSE | port, reviewed |
| [showoff.md](showoff.md) | ShowOff xNVSE | rebuild |
| [ttw-plugin.md](ttw-plugin.md) | Tale of Two Wastelands plugin (stub) | rebuild |
| [small-fixes.md](small-fixes.md) | Psycho, VATS Lag Fix, ActorCause Save Bloat Fix: sources, and the index of the specs of faults of the original program | reference |

Saved pages come from the private archive: [docs/source-archive.md](../../docs/source-archive.md).

## Brief for a spec session

Paste this into a new session. Replace `<name>` with the file under `specs/rebuilds/`.

```text
Start in a fresh git worktree of this repository, in a new session (not continued, not forked).
Task: fill specs/rebuilds/<name>.md from specs/_templates/rebuild.md, and write its behaviour
claims in ordinary spec files, tagged as specs/README.md asks. Read AGENTS.md, LEGAL.md,
ADR 0048 and docs/research-method.md first.

Never read: any translation of the third party made in another project (for example in an
nv-rs checkout: its crates/ and research/ folders, any file that says it was translated from
code); the third party's source, DLL or disassembly; extender headers and example sources. Do
not recall from any stored memory or notes how another project implements it. If you read any by
accident: stop, report the path only, and hand over (research-method, "If you read something
you should not have").

Read: the sources table in the rebuild file, the saved pages of the private archive it names,
and the player's mod files (scripts, INI, XML). Reword; never quote. Cite address and saved date.
A page that is missing: add a row to the archive's wanted list and tell the owner
(docs/source-archive.md). Do not fetch the sites.

Keep what mods rely on identical (ADR 0048, point 5): plugin name and accepted version, opcodes,
command names and parameters, return types, co-save ids, INI files and keys.

End: cargo xtask specs check, cargo xtask lint and the checks of CONTRIBUTING.md; open a pull
request; do not merge it.
```

A session that has read a third party's source, binary or disassembly, a translation of them in
another project, or the extender's headers is exposed for that third party
([research-method.md](../../docs/research-method.md), "Exposure"). It does not write that
third party's spec, and it says so instead of starting.

A spec written by an unexposed session in its own words from public sources may also serve the
nv-rs fork, which writes the same specs for lStewieAl's Tweaks and the Mod Configuration Menu.
Text taken over from the GECK Wiki cannot come here.
