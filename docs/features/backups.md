# Backups of a profile

Summary: snapshots of a Profile's lists and INIs, made by yourself or by Raul before a change, with restore and prune.

A snapshot is a folder of real copies of a Profile's plugin lists, game INIs and `profile.json` (and, when asked, its
saves), with a manifest of the size and SHA-256 of every file. You can list snapshots, prune old ones and restore one.
A restore first snapshots the state it is about to replace, so it can be undone.

## State

Built. Snapshots can be made, listed, verified, pinned, unpinned, pruned and restored with `raul backup`; each command
runs the job of `nvmod-api` that `nvmod backup` runs. Snapshots made by Mod Organizer 2 itself in a
profile folder (the lists with a stamp in the name) are listed and can be restored, never pruned.

## How to use it

```sh
raul backup create                      # add --with-saves to include the saves
raul backup list
raul backup restore latest              # or an id such as 20231114T221320Z
raul backup pin 20231114T221320Z        # prune never removes a pinned snapshot
raul backup unpin 20231114T221320Z      # prune treats it like any other again
raul backup prune --keep 10 --days 14   # shows what would go and asks; there is no undo
```

Every command takes `--instance <name>` for an Instance other than the current one, `--profile <name>` for a Profile
other than the active one, and `--json`. A command that changes something shows what it would do and asks `Go on? [y/N]`. `--yes` does not ask, and `--dry-run`
shows the plan and stops. Where nobody can answer, as in a script, the command refuses (exit 2) unless one of the two is
given.

Before a command changes the lists of a Profile, Raul makes a snapshot by itself when the newest one is older than an hour
or there is none. The plan says so in its first line, and the end names the id that puts the lists back. This is so for
an install, a sort, `raul modlist install` and `fill` (an update of a Mod list too), and every change with `raul mods`,
`raul plugins`, `raul addons apply` and `raul profile set` or `apply`.

```sh
raul config set backup.automatic off    # no snapshot by itself any more; `on` turns it on again
```

The older command `nvmod backup` still exists and follows the same rules. It takes the folder of the Instance
(`--instance <dir>`) and does not ask. Its `install`, `mods` and `sort --apply` take a snapshot by the same rule, but go on
with a warning when that fails. The defaults (an hour, the newest 10, one per day for 14 days) change in `.nvmod/backups.json`.
While that file is there and cannot be read, `prune` is refused (exit 2), names it and removes nothing.

## What happens

- A `raul` command that changes something holds the lock of the Instance while it plans and while it applies. The plans
  of `restore`, `pin` and `unpin` hold the list of the snapshots, and the plan of `prune` names the snapshots that go.
  When a snapshot was made or removed between the plan and the yes, the command refuses with "the plan is out of date"
  and changes nothing; run it again. So `restore latest` restores the snapshot that was the latest when it was shown.
- `raul backup restore` with an id that the Profile does not have is refused after the yes, and nothing is written. `pin`
  asks nothing when the snapshot is pinned already.
- The snapshot that Raul makes by itself is made after the yes and before anything is written. `--dry-run` makes none, and
  neither does a command that has nothing to change. When it cannot be made, the command stops and nothing is changed.
  When the command fails or is stopped, the snapshot goes again if the lists are still the same, and stays if they are not.
  A plan that said nothing about a snapshot makes none, also when the last one became an hour old before the yes.
- No snapshot is ever removed by itself, those that Raul made neither. `raul backup prune` does it.
- An id is the UTC time of the snapshot, `20231114T221320Z`. Two snapshots in the same second get `-02`, `-03`.
- `create` writes into a hidden `.partial` folder and renames it when complete and on the disk, so a snapshot is whole or
  absent, also after a power cut. A file that is a link or larger than 16 MiB, or a name that is not a plain relative
  path, refuses the snapshot. So does a folder of the Profile, and with `--with-saves` one below `saves/`, that cannot be
  read whole or is nested deeper than 64: a snapshot never lacks files without saying so.
- `restore` verifies the snapshot against its manifest first (exit 3 on a mismatch, nothing changed), takes a snapshot
  of the current state, writes each file through a temporary file and a rename, and removes tracked files the snapshot
  did not have (only for snapshots of nvmod, not for those of MO2). If the profile has a Staging tree it is built again.
  A failing step puts the earlier state back; the journal `restore.journal.json` says `in-progress`, `complete`,
  `rolled-back` or `failed`. It refuses while the game runs.
- A restore that was cut off, by a crash or a power cut, leaves lists that are partly old and partly new. From then on
  every change of those lists, `rollback` and `profile apply` stop and say so (exit 2 or 4, nothing changed). They name the
  snapshot from before the restore: `backup restore` with it puts the lists back, and with the first snapshot it finishes
  the restore. `prune` keeps both. To keep the lists as they are, delete `restore.journal.json` in the folder of the snapshots.
- `prune` keeps the newest few, the newest of each recent day and every pinned snapshot. `--days 14` means the last 14
  days, today included, and of each of them the newest one: with `--keep 1`, the other snapshots of those days go for good. A pinned snapshot does not
  use up a place of the newest few, and neither does one whose manifest cannot be read. `--dry-run` names what would go
  and removes nothing.
- A pin file is written through a temporary file and a rename: a crash cannot leave half a pin file. Before this change
  it was a plain write. While a pin file is of another schema or cannot be read, nobody knows which snapshots are pinned:
  `prune` (a dry run too), `pin`, `unpin` and the removal of a snapshot are refused (exit 2) and change nothing, and
  `list` shows no pins.
- A snapshot id that names a day that does not exist (`20230231T...`) is no longer read as the next month; it has no time
  and so is never pruned by age.

## Limits and known faults

- Only the lists, INIs and `profile.json` are tracked, not the mods or the base copy.
- A snapshot folder without a readable manifest is listed with a problem, and `restore` refuses it.
- Pinning needs a snapshot of nvmod's own; a snapshot made by Mod Organizer 2 cannot be pinned (it is never pruned anyway).

## Where it lives

- Crate: [`nvmod-backup`](../../crates/nvmod-backup/), the rules as jobs in `nvmod-api` (`backup.rs`), the `raul` commands
  in [`raul-jobs`](../../crates/raul-jobs/src/backup.rs), the older command in
  [`nvmod-cli`](../../crates/nvmod-cli/src/backup.rs).
- The snapshot by itself: when it is due and for which commands in `nvmod-api` (`backup/automatic.rs`), and its place in a
  plan in [`raul-jobs`](../../crates/raul-jobs/src/on_instance/backup.rs).
- Time arithmetic: [`nvbase-time`](../../crates/nvbase-time/README.md). Component: [nvmod](../components/nvmod.md).
- Tests: unit tests in the crate (75), `crates/nvmod-backup/tests/`, `crates/nvmod-cli/tests/backup.rs`; the test module
  of `crates/raul-jobs/src/backup.rs`, which also walks one Instance from its making to a restore.
