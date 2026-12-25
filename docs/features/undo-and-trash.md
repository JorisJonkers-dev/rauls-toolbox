# Undo and the trash

Summary: undo the last change to an Instance with `raul instance undo`, and see or empty the trash that makes undo possible.

A command that changes an Instance first writes a journal entry and moves what it removes or replaces into `.nvmod/trash`
of the Instance, so that `raul instance undo` can put it back. The trash is kept for a limited time. `raul instance trash`
shows how big it is and what is due to go.

## State

Built. `raul instance undo` undoes the newest change that is not undone yet. `raul instance trash` reports, cleans and
empties. The library `nvmod-journal` can also roll back to a chosen entry, roll back one Profile only and mark an entry as
done again; no command offers those.

## How to use it

```sh
raul mods remove "Road Pack"                          # a change: the Mod folder goes to the trash
raul instance undo --dry-run                          # say which change it would undo
raul instance undo                                    # undo it; run again to undo the one before
raul instance trash                                   # size of the trash and what a pass would remove
raul instance trash clean --keep 10 --days 7 --dry-run    # say what would go; drop --dry-run to remove it
raul instance trash empty                             # remove the whole trash
```

Every command takes `--instance <name>` for an Instance other than the current one, and `--json`. A command that changes
something shows what it would do and asks `Go on? [y/N]`; `--yes` does not ask, and `--dry-run` shows the plan and stops.

The older commands `nvmod rollback` and `nvmod trash` still exist and follow the same rules. They take the folder of the
Instance (`--instance <dir>`) and do not ask.

## What happens

- A change writes `.nvmod/journal/<id>/journal.json` and a copy of the profile files it will change. What it removes goes
  to `.nvmod/trash/<id>/`. The change is marked `complete` when it ends.
- `raul instance undo` takes the newest entry that is not `rolled-back` and not a sweep, and undoes it. Its plan names the
  change and when it was made. Run it again to go back one more change. A pick is not in the journal; take it back with
  `raul picks clear` ([Asset groups and picks](asset-groups-and-picks.md)).
- An undo covers installs, sorts, `mods` and `plugins` changes, Mod removals and renames, Profile copy, rename and delete,
  Overwrite changes and the migration of an old Instance file to the current schema. What each kind
  restores differs: a sort restores only the two plugin lists and the Staging tree, an install removes the Mod and
  restores the lists, a Profile change undoes its recorded file moves.
- An undo removes only what the change itself made. When a change ends, the size and time of every file that it made go to
  `.nvmod/journal/<id>/made.json`. A file that was added or changed since goes to `.nvmod/trash/<id>/undone/`, under the path
  that it had, and is named in the answer. The same holds for files that a program wrote into the first Staging tree. A
  change that was cut off, and one of an older version, has no such list: all that it made goes to the trash.
- `raul mods overwrite sweep` writes an entry but is never undone, so that what a program wrote is not lost
  (see [the Overwrite folder](overwrite-folder.md)).
- The text line says what was undone for each kind: an install names the Mod it removed; a Mods change, Mod change, sort,
  plugins change, Profile change or migration says so, with the Profile where there is one. `--json` prints the entry's
  kind, Mod and Profile, and `kept`: the paths of the files that it did not remove.
- Before the first step an undo checks the whole entry. A kind that this version does not know (a newer one made it), and
  a Mod name, Profile name or path that is not inside the Instance, refuse the undo and change nothing.
- When you made a Mod of the same name again after a removal, the undo stops and names both. The old Mod stays in the
  trash and the entry stays undoable: move or rename the new Mod and undo again.
- An entry whose `journal.json` cannot be read stops the undo (exit 4), because an older change is never undone
  across one that is unknown. An entry folder without that file is a change that was cut off before it began; it is
  passed over.
- An undo takes the Instance lock, so it is refused (exit 2) while a program started by `nvmod run` still runs.
  Nothing to undo is also exit 2 (`there is no change to undo`). A restore step that fails exits 4 and can be run
  again after the cause is fixed.
- Retention: after every journaled change a pass removes the journal entries, with their trash, that are older than 14
  days and not among the newest 20 of their Profile. The entries of a Profile that no longer exists follow the age alone.
  Folders in `.nvmod/trash` with no journal entry go too, and so do forgotten downloads older than 14 days
  (`.nvmod/trash/downloads/`) and deleted saves of that age (`.nvmod/trash/saves/`, [Saves](saves.md)). An entry that is in progress or cannot be read is never touched. The pass skips the walk while
  the last one found that nothing can be due yet (never less than an hour) and the policy is the same.
- Change the numbers in `.nvmod/retention.json`: `{"keep_entries": 20, "keep_days": 14}`. Without the file the defaults
  count. While the file cannot be read, nothing is removed: `trash` and `trash clean` are refused (exit 2) and name it.
- `trash` with no word measures the trash and lists what the next pass would remove; it changes nothing. `trash clean`
  runs the pass now; `--keep` and `--days` set the numbers for this run only. `trash empty` removes every trash folder
  and, for each Profile, the journal entries up to the newest one that has files in the trash, because an older entry
  cannot be undone across a change whose files are gone. `--keep` or `--days` with `empty` is a usage error (exit 5).
- Rolling back a change that the pass already removed is refused, and the message says how long changes are kept.

## Limits and known faults

- A removed Staging tree is counted at the size of its files, but it is made of hard links, so emptying the trash frees
  less than the report says.
- The journal does not hold Mod files, saves or the base copy; undo covers what the change touched. Snapshots of the lists
  and saves are [Backups](backups.md).
- `redo` exists in the library as a mark only; it restores nothing.

## Where it lives

- Crates: [`nvmod-journal`](../../crates/nvmod-journal/) (journal, `retention.rs`), the rules as jobs in
  [`nvmod-api`](../../crates/nvmod-api/) (`install::rollback`, `trash::pass`), the `raul` commands in
  [`raul-jobs`](../../crates/raul-jobs/src/packages/undo.rs), the older ones in
  [`nvmod-cli`](../../crates/nvmod-cli/src/trash.rs). Component: [nvmod](../components/nvmod.md).
- Decision: [trash retention](../components/nvmod/decisions/2026-12-12-trash-retention.md).
- Tests: 49 unit and integration tests in `nvmod-journal` (`src/undo_tests.rs`, `tests/retention.rs`,
  `tests/old_journal.rs`), `packages/tests.rs` of `raul-jobs` and `crates/nvmod-cli/tests/trash.rs` (12 tests).
