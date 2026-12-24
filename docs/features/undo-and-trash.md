# Undo and the trash

Summary: undo the last change to an Instance with `nvmod rollback`, and see or empty the trash that makes undo possible.

Every command of `nvmod` that changes an Instance first writes a journal entry and moves what it removes or replaces into
`.nvmod/trash` of the Instance, so that `nvmod rollback` can put it back. The trash is kept for a limited time. `nvmod
trash` shows how big it is and what is due to go.

## State

Built. `nvmod rollback` undoes the newest change that is not undone yet. `nvmod trash` reports, cleans and empties. The
library `nvmod-journal` can also roll back to a chosen entry, roll back one Profile only and mark an entry as done again;
the `nvmod` command line does not offer those.

## How to use it

```sh
nvmod mods remove "Road Pack" --instance ~/fnv --profile Default   # a change: the Mod folder goes to the trash
nvmod rollback --instance ~/fnv                                    # undo it; run again to undo the one before
nvmod trash --instance ~/fnv                                       # size of the trash and what a pass would remove
nvmod trash clean --instance ~/fnv --keep 10 --days 7 --dry-run    # say what would go; drop --dry-run to remove it
nvmod trash empty --instance ~/fnv                                 # remove the whole trash
```

Add `--json` to any of them. Each command takes `--instance`; `rollback` takes no other option.

## What happens

- A change writes `.nvmod/journal/<id>/journal.json` and a copy of the profile files it will change. What it removes goes
  to `.nvmod/trash/<id>/`. The change is marked `complete` when it ends.
- `rollback` takes the newest entry that is not `rolled-back` and not a sweep, and undoes it. Run it again to go back one
  more change. It covers installs, `sort --apply`, `mods` and `plugins` changes, Mod removals and renames, Profile copy,
  rename and delete, Overwrite changes and the migration of an old Instance file to the current schema. What each kind
  restores differs: a sort restores only the two plugin lists and the Staging tree, an install removes the Mod and
  restores the lists, a Profile change undoes its recorded file moves.
- An undo removes only what the change itself made. When a change ends, the size and time of every file that it made go to
  `.nvmod/journal/<id>/made.json`. A file that was added or changed since goes to `.nvmod/trash/<id>/undone/`, under the path
  that it had, and is named in the answer. The same holds for files that a program wrote into the first Staging tree. A
  change that was cut off, and one of an older version, has no such list: all that it made goes to the trash.
- `nvmod sweep` writes an entry but is never rolled back, so that what a program wrote is not lost
  (see [the Overwrite folder](overwrite-folder.md)).
- The text line says what was undone for each kind: an install names the Mod it removed; a Mods change, Mod change, sort,
  plugins change, Profile change or migration says so, with the Profile where there is one. `--json` prints the entry's
  kind, Mod and Profile, and `kept`: the paths of the files that it did not remove.
- Before the first step an undo checks the whole entry. A kind that this version does not know (a newer one made it), and
  a Mod name, Profile name or path that is not inside the Instance, refuse the undo and change nothing.
- When you made a Mod of the same name again after a removal, the undo stops and names both. The old Mod stays in the
  trash and the entry stays undoable: move or rename the new Mod and roll back again.
- An entry whose `journal.json` cannot be read stops the rollback (exit 4), because an older change is never undone
  across one that is unknown. An entry folder without that file is a change that was cut off before it began; it is
  passed over.
- `rollback` takes the Instance lock, so it is refused (exit 2) while a program started by `nvmod run` still runs.
  Nothing to undo is also exit 2 (`there is no install to roll back`). A restore step that fails exits 4 and can be run
  again after the cause is fixed. A folder that is not an Instance exits 2.
- Retention: after every journaled change a pass removes the journal entries, with their trash, that are older than 14
  days and not among the newest 20 of their Profile. The entries of a Profile that no longer exists follow the age alone.
  Folders in `.nvmod/trash` with no journal entry go too, and so do forgotten downloads older than 14 days
  (`.nvmod/trash/downloads/`). An entry that is in progress or cannot be read is never touched. The pass skips the walk while
  the last one found that nothing can be due yet (never less than an hour) and the policy is the same.
- Change the numbers in `.nvmod/retention.json`: `{"keep_entries": 20, "keep_days": 14}`. Without the file the defaults
  count. While the file cannot be read, nothing is removed: `trash` and `trash clean` are refused (exit 2) and name it.
- `trash` with no word measures the trash and lists what the next pass would remove; it changes nothing. `trash clean`
  runs the pass now; `--keep` and `--days` set the numbers for this run only. `trash empty` removes every trash folder
  and, for each Profile, the journal entries up to the newest one that has files in the trash, because an older entry
  cannot be undone across a change whose files are gone. `--keep` or `--days` with `empty`, or `--dry-run` with the
  report, is a usage error (exit 5).
- Rolling back a change that the pass already removed is refused, and the message says how long changes are kept.

## Limits and known faults

- A removed Staging tree is counted at the size of its files, but it is made of hard links, so emptying the trash frees
  less than the report says.
- The journal does not hold Mod files, saves or the base copy; undo covers what the change touched. Snapshots of the lists
  and saves are [Backups](backups.md).
- `redo` exists in the library as a mark only; it restores nothing.

## Where it lives

- Crates: [`nvmod-journal`](../../crates/nvmod-journal/) (journal, `retention.rs`), the jobs in
  [`nvmod-api`](../../crates/nvmod-api/) (`install::rollback`, `trash::pass`), the commands in
  [`nvmod-cli`](../../crates/nvmod-cli/src/trash.rs). Component: [nvmod](../components/nvmod.md).
- Decision: [trash retention](../components/nvmod/decisions/2026-12-12-trash-retention.md).
- Tests: 49 unit and integration tests in `nvmod-journal` (`src/undo_tests.rs`, `tests/retention.rs`,
  `tests/old_journal.rs`) and `crates/nvmod-cli/tests/trash.rs` (12 tests).
