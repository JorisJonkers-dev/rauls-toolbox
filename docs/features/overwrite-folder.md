# Overwrite and sweep

Summary: take what a program wrote into the Staging tree into the Overwrite folder, then keep it, give it to a Mod or delete it.

A program that runs through the Staging tree can create files in it, replace files, write through a hard link or delete
files. `raul mods overwrite sweep` finds these changes and moves the new and replaced files into the Overwrite folder
(`<instance>/overwrite/`). The other commands of `raul mods overwrite` then list, keep, move or delete what is
there. Overwrite is the highest layer of the Staging tree, above every Mod.

## State

Built: `sweep`, `list`, `create-mod`, `move`, `delete` and `sync`. Not built: a
separate target per program, and paths outside the Data folder such as logs of an extender
([sweep decision](../components/nvmod/decisions/2026-11-21-sweep.md)).

## How to use it

```sh
nvmod run "Mod Editor" --instance ~/fnv --wait       # a program writes into the Staging tree
raul mods overwrite sweep --dry-run                  # say what it did
raul mods overwrite sweep                            # move new and replaced files to Overwrite; --to <mod>
raul mods overwrite list                             # each file, with the Mods that have the same path
raul mods overwrite create-mod "Editor Output" "logs/**"
raul mods overwrite move textures/road "Road Pack"
raul mods overwrite delete logs/old.log
raul mods overwrite sync                             # give files back to the one Mod that has the path; --to <mod>
```

Every command takes `--instance <name>` for an Instance other than the current one, `--profile <name>` for a Profile other
than the active one, and `--json`. A command that changes something shows what it would change and asks `Go on? [y/N]`;
`--yes` does not ask, and `--dry-run` shows the plan and stops. Paths are written with `/` and are relative to
Overwrite; on Windows `\` works too. A pattern uses `*` and `?` inside one name and `**` across folders, and ignores case.

The older commands `nvmod sweep` and `nvmod overwrite` still exist and follow the same rules. They take the folder of the
Instance (`--instance <dir>`) and do not ask.

## What happens

- `sweep` compares the tree with the record of every file in its manifest. A path with no record is `new`. A path whose
  file changed identity, or whose content changed while it was a copy, is `replaced`: the Mod keeps its own file. Both
  go to Overwrite, or to the Mod named with `--to`, spelled as the Mods spell their folders. A file that is already at the
  destination goes to the trash first. The tree is then built again, so every Mod's file is back and Overwrite shows on
  top. A path that is only the same in letter case as another is left in the tree and named.
- A path written in place, through the hard link, changed the Mod's own file. `sweep` reports it as `modified-in-place`
  and moves nothing. `--protect <glob>` adds a line to `profiles/<name>/nvmod-protect.txt`; matching paths are staged
  as copies from the next build, so a later write goes to Overwrite and not into the Mod.
- A path the program deleted is reported as `deleted-by-program`; the rebuild puts the Mod's file back.
- `create-mod <name> [pattern...]` moves the matching files (all of them without a pattern) into a new Mod at the top of
  the list, enabled. A top-level `.esp`, `.esm` or `.esl` is listed as an inactive Plugin. `move <path> <mod>` moves a
  file or folder into a Mod and refuses, moving nothing, if the Mod already has one of the files. `delete` moves paths to
  the trash. `sync` moves each file whose path is provided by exactly one enabled Mod into that Mod, replacing its file
  (the old one goes to the trash); with several providers it refuses, naming them, unless `--to` picks one.
- Every `overwrite` change is journaled and `raul instance undo` undoes it ([Undo and the trash](undo-and-trash.md)). A
  sweep is journaled but never undone, so that an undo cannot drop what a program wrote; an interrupted sweep is
  finished by running it again.
- The Doctor reports `stage.unswept` while the tree differs from its records.
- Failures: a name in use, no match for a pattern, or empty Overwrite exits 2 with the reason; a link or special file in
  Overwrite is refused; a step that fails in the middle is rolled back (exit 4). The commands (not a dry run) refuse
  while the game or Mod Organizer 2 runs (or the system cannot say whether they do), and take the Instance lock. A tree built by an older nvmod, with no
  records, is refused: run `raul profile stage` first.

## Limits and known faults

- There is no undo for a sweep. `raul instance undo` skips it on purpose, so that it cannot drop what a program wrote, and
  the text of `sweep` says so and points to `raul mods overwrite list`, `move` and `delete`. A file the sweep replaced in
  Overwrite went to the trash first (see [Undo and the trash](undo-and-trash.md)). Tests assert the not-rolled-back rule
  (`a_sweep_is_not_rolled_back_so_what_a_program_wrote_is_never_lost`).
- Writes in place reach the Mod's own file unless the path is protected.
- A program that bypasses the Staging tree is not seen.

## Where it lives

- Crates: [`nvmod-deploy`](../../crates/nvmod-deploy/src/sweep.rs) (scan), [`nvmod-install`](../../crates/nvmod-install/)
  (`lifecycle/overwrite.rs`), the rules as jobs in `nvmod-api` (`overwrite.rs`), the `raul` commands in
  [`raul-jobs`](../../crates/raul-jobs/src/packages/overwrite.rs), the older commands in
  [`nvmod-cli`](../../crates/nvmod-cli/src/overwrite.rs). Component: [nvmod](../components/nvmod.md).
- Decisions: [sweep](../components/nvmod/decisions/2026-11-21-sweep.md),
  [overwrite commands](../components/nvmod/decisions/2026-11-20-overwrite-commands.md).
- Tests: `packages/tests.rs` of `raul-jobs`, and `tests/overwrite.rs` (9 tests) and `tests/sweep.rs` (10 tests) of
  `nvmod-cli`.
