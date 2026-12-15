# Saves: list, back up, restore, transfer, check

Summary: list the saves of a Profile, back them up with hashes, restore, copy them to another Profile, and check their Plugins.

`nvmod saves` looks after the saves of a Profile so that they are not damaged. It lists them, backs them up, restores a
backup, copies them to another Profile with their `.nvse` co-saves, and checks that each save's Plugins are active
in the Profile.

## State

Built. The save header layout that gives the Plugin count is documented but not verified against the game; a
save whose header cannot be read is listed as `unreadable`.

## How to use it

```sh
nvmod saves list --instance ~/fnv --profile Default                     # name and Plugin count; --json
nvmod saves backup --instance ~/fnv --profile Default
nvmod saves restore latest --instance ~/fnv --profile Default           # or an id such as 20240102T101500Z
nvmod saves transfer Default Hardcore --instance ~/fnv                  # --force copies a save with no co-save
nvmod saves check --instance ~/fnv --profile Default                    # exit 1 when a save needs an inactive Plugin
nvmod saves checksum --instance ~/fnv --profile Default                 # prints the checksums of the save folders
```

## What happens

- The save folder is the Profile's own `saves/` when its `LocalSaves` switch is on ([Profile switches](profile-launch.md)),
  otherwise the `Saves` folder of the Wine prefix. Without local saves and without a prefix, the command is refused (exit 2);
  give `--prefix <dir>`. Links are skipped.
- `backup` copies the folder to `.nvmod/saves-backup/<UTC time>/` with `manifest.json` (size and SHA-256 of each file).
  Two backups in the same second get `-02`, `-03`. A failed copy removes the partial backup.
- `restore` checks the backup against its manifest first (exit 3 on a mismatch, nothing changed), refuses while the
  game runs and for a backup of another Profile, backs up the folder as it is, then writes each file through a
  temporary file and a rename. It never deletes a file that the backup lacks.
- `transfer <from> <to>` copies each save with its co-save. A save without its co-save is refused unless `--force`;
  a file that would overwrite a different file is always refused; the same two Profiles, or nothing to copy, is
  refused. When a copy fails, the files already made are removed.
- `check` compares each save's Plugin list with `plugins.txt` of the Profile (names without regard to case; the
  base game's main plugin counts as always active). A Profile without `plugins.txt` is refused.
- `checksum` prints the size and SHA-256 of each save, for comparing before and after a launch by hand.
- Exit codes: 0 done, 1 `check` found a save that needs an inactive Plugin, 2 refused, 3 corrupt backup, 4 failed
  and rolled back, 5 command line not understood.

## Limits and known faults

- The crate has a guard that compares save folders across a run (`guard.rs`, tested), but `nvmod run` does not call it:
  the code of `run` has no reference to saves, so a run is not checked for changed saves. Whether to wire the guard in is
  the owner's decision; the help of `saves checksum` and the comment of `guard.rs` now say that it is not wired.
- Only `.fos` saves and their `.nvse` co-saves. `restore` does not remove saves that were made after the backup.
- `backup` copies saves only; the lists and INIs of a Profile are [Backups](backups.md).
- The header read is bounded and the layout is unverified, as above.

## Where it lives

- Crate: [`nvmod-saves`](../../crates/nvmod-saves/) (header reading from `nvdata-fos`); the commands in
  [`nvmod-cli`](../../crates/nvmod-cli/src/saves.rs). Component: [nvmod](../components/nvmod.md).
- Tests: unit tests in the crate (backup, check, guard, transfer, list) and `crates/nvmod-cli/tests/saves.rs`.
