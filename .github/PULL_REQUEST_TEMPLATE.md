<!--
Title: a conventional commit with the crate as scope, for example
`fix(nvdata-esm): accept an empty master list`. The title becomes the changelog line.

One area, small change, tests pass, every commit signed off (`git commit -s`).
`Fixes #<n>` below must name a Task you have claimed. A fix of at most 25 lines needs no Task:
add the label `no-task` and remove the `Fixes` line.
-->

## What changed

<!-- What and why, in a few sentences. -->

Fixes #

## How it was checked

<!-- The commands you ran and what they showed. -->

## Documentation

- [ ] A feature this change adds or changes has its page in `docs/features/` added or
      updated. (Tick if no user can see the change.)

## Provenance

- [ ] No game data: no plugins, archives, meshes, textures, audio, saves or executables.
- [ ] No image rendered from game data. Any image added is the project's own and is on the
      allow-list in `guard.toml`.
- [ ] Code copied or adapted from another project has a ledger entry under `ports/ledger/`
      and keeps its notices. (Tick if nothing was copied.)
- [ ] Every claim about how the game behaves carries a tag (documented, observed, analysed or
      hypothesis) and names its source: the page, the observation file, or the approved
      analysis request. None comes from a decompiler, a disassembler or a debugger used
      outside an approved request. (Tick if there is none.)
- [ ] Every commit is signed off.

## Clean-room question

Have you ever worked from decompiled, disassembled or machine-translated code of the game,
for example in a project built that way?

- [ ] No.
- [ ] Yes, and this change touches no engine code for the systems I saw.

If neither box fits, say so here before review. See rule 11 in `LEGAL.md`.
