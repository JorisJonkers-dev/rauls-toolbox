# Backups of a profile

Summary: snapshots of a Profile's lists and INIs, with restore and prune.

A snapshot is a folder of real copies of a Profile's plugin lists, game INIs and `profile.json` (and, when asked, its
saves), with a manifest of the size and SHA-256 of every file. You can list snapshots, prune old ones and restore one.
A restore first snapshots the state it is about to replace, so it can be undone.

## State

Built. Snapshots can be made, listed, verified, pinned, unpinned, pruned and restored. `nvmod backup pin` and `unpin` are
commands, and also jobs of `nvmod-api` (`backup.pin`, `backup.unpin`). Snapshots made by Mod Organizer 2 itself in a
profile folder (the lists with a stamp in the name) are listed and can be restored, never pruned.

## How to use it

```sh
nvmod backup create --instance ~/fnv --profile Default            # add --with-saves to include the saves
nvmod backup list --instance ~/fnv --profile Default
nvmod backup restore latest --instance ~/fnv --profile Default    # or an id such as 20231114T221320Z
nvmod backup pin 20231114T221320Z --instance ~/fnv                 # prune never removes a pinned snapshot
nvmod backup unpin 20231114T221320Z --instance ~/fnv               # prune treats it like any other again
nvmod backup prune --instance ~/fnv --keep 10 --days 14 --dry-run # drop --dry-run to remove
```

Every command prints JSON with `--json`. `install`, `mods` and `sort --apply` take a snapshot first when the newest one
is older than an hour. The defaults (an hour, the newest 10, one per day for 14 days) change in `.nvmod/backups.json`.

## What happens

- An id is the UTC time of the snapshot, `20231114T221320Z`. Two snapshots in the same second get `-02`, `-03`.
- `create` writes into a hidden `.partial` folder and renames it when complete, so a snapshot is whole or absent. A file
  that is a link or larger than 16 MiB, or a name that is not a plain relative path, refuses the snapshot.
- `restore` verifies the snapshot against its manifest first (exit 3 on a mismatch, nothing changed), takes a snapshot
  of the current state, writes each file through a temporary file and a rename, and removes tracked files the snapshot
  did not have (only for snapshots of nvmod, not for those of MO2). If the profile has a Staging tree it is built again.
  A failing step puts the earlier state back; the journal `restore.journal.json` says `complete`, `rolled-back` or
  `failed`. It refuses while the game runs.
- `prune` keeps the newest few, the newest of each recent day and every pinned snapshot; a pinned snapshot does not
  use up a place of the newest few. `--dry-run` names what would go and removes nothing.
- A pin file is written through a temporary file and a rename: a crash cannot leave half a pin file. Before this change
  it was a plain write. A pin file of another schema, or one that cannot be read, pins nothing.
- A snapshot id that names a day that does not exist (`20230231T...`) is no longer read as the next month; it has no time
  and so is never pruned by age.

## Limits and known faults

- Only the lists, INIs and `profile.json` are tracked, not the mods or the base copy.
- A snapshot folder without a readable manifest is listed with a problem, and `restore` refuses it.
- Pinning needs a snapshot of nvmod's own; a snapshot made by Mod Organizer 2 cannot be pinned (it is never pruned anyway).
- The manifest of a snapshot is written inside the `.partial` folder with a plain write; only the rename makes it
  visible.

## Where it lives

- Crate: [`nvmod-backup`](../../crates/nvmod-backup/), the command in [`nvmod-cli`](../../crates/nvmod-cli/src/backup.rs).
- Time arithmetic: [`nvbase-time`](../../crates/nvbase-time/README.md). Component: [nvmod](../components/nvmod.md).
- Tests: unit tests in the crate (72), `crates/nvmod-backup/tests/`, `crates/nvmod-cli/tests/backup.rs`.
