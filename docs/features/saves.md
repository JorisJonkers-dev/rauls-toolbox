# Saves: list, back up, restore, transfer, check

Summary: list the saves of a Profile, back them up with hashes, restore, copy them to another Profile, and check their Plugins.

`raul saves` looks after the saves of a Profile so that they are not damaged. It lists them, backs them up, restores a
backup, copies them to another Profile with their `.nvse` co-saves, and checks that each save's Plugins are active
in the Profile.

## State

Built. The save header layout that gives the Plugin count is documented but not verified against the game; a
save whose header cannot be read is listed as `unreadable`.

## How to use it

```sh
raul saves list                          # name, size and Plugin count
raul saves backup
raul saves restore latest                # or an id such as 20240102T101500Z
raul saves transfer Default Hardcore     # --force copies a save with no co-save
raul saves check                         # exit 1 when a save needs an inactive Plugin, or cannot be read
raul saves checksum                      # the size and the checksum of every file of the save folder
```

Every command takes `--instance <name>` for an Instance other than the current one, `--profile <name>` for a Profile
other than the active one, `--prefix <dir>` for the Wine prefix, and `--json`. A command that changes something shows what it would do and asks `Go on? [y/N]`. `--yes` does not ask, and `--dry-run`
shows the plan and stops. Where nobody can answer, as in a script, the command refuses (exit 2) unless one of the two is
given.
An assistant that uses Raul's tool server cannot give a prefix.

The older command `nvmod saves` still exists and follows the same rules. It takes the folder of the Instance
(`--instance <dir>`) and does not ask.

## What happens

- `raul saves backup`, `restore` and `transfer` hold the lock of the Instance while they plan and while they apply.
  Their plans hold the list of the saves. When a save was written or removed between the plan and the yes, the command
  refuses with "the plan is out of date" and changes nothing; run it again. A backup id that does not exist is refused
  after the yes, and nothing is written.
- Instances that keep their saves in the same Wine prefix share one save folder. While one of them backs up, restores or
  transfers, the same commands of the others are refused (exit 2) and change nothing; run them again when it is done.
- The save folder is the Profile's own `saves/` when its `LocalSaves` switch is on ([Profile switches](profile-launch.md)),
  otherwise the `Saves` folder of the Wine prefix. Without local saves and without a prefix, the command is refused (exit 2);
  give `--prefix <dir>`. Links are skipped.
- `backup` copies the folder to `.nvmod/saves-backup/<UTC time>/` with `manifest.json` (size and SHA-256 of each file).
  Two backups in the same second get `-02`, `-03`. A failed copy removes the partial backup.
- `restore` checks the backup against its manifest first (exit 3 on a mismatch, nothing changed), refuses while the
  game runs and for a backup of another Profile, backs up the folder as it is, then writes each file through a
  temporary file and a rename. It never deletes a file that the backup lacks.
- Every command here is refused (exit 2) and writes nothing when a save folder is there and cannot be read whole, and
  `checksum` also when a file in it cannot be read. A `restore` could not keep the saves it is about to replace
  otherwise. A save folder that is not there is empty, and a `restore` into it goes on. `restore latest` is refused when
  the backups cannot be listed or the manifest of one cannot be looked at; a backup that is named by its id is still
  restored.
- `transfer <from> <to>` copies each save with its co-save. A save without its co-save is refused unless `--force`;
  a file that would overwrite a different file is always refused; the same two Profiles, or nothing to copy, is
  refused. When a copy fails, the files already made are removed.
- `check` compares each save's Plugin list with `plugins.txt` of the Profile (names without regard to case; the
  base game's main plugin counts as always active). A Profile without `plugins.txt` is refused.
- `checksum` prints the size and SHA-256 of each save, for comparing before and after a launch by hand.
- Exit codes: 0 done, 1 `check` found a save that needs an inactive Plugin or cannot be read, 2 refused, 3 corrupt backup, 4 failed
  and rolled back, 5 command line not understood.

## Limits and known faults

- The crate has a guard that compares save folders across a run (`guard.rs`, tested), but `nvmod run` does not call it:
  the code of `run` has no reference to saves, so a run is not checked for changed saves. Whether to wire the guard in is
  the owner's decision; the help of `saves checksum` and the comment of `guard.rs` now say that it is not wired.
- Only `.fos` saves and their `.nvse` co-saves. `restore` does not remove saves that were made after the backup.
- `backup` copies saves only; the lists and INIs of a Profile are [Backups](backups.md).
- The header read is bounded and the layout is unverified, as above.

## Where it lives

- Crate: [`nvmod-saves`](../../crates/nvmod-saves/) (header reading from `nvdata-fos`); the rules as jobs in `nvmod-api`
  (`saves.rs`), the `raul` commands in [`raul-jobs`](../../crates/raul-jobs/src/saves.rs), the older commands in
  [`nvmod-cli`](../../crates/nvmod-cli/src/saves.rs). Component: [nvmod](../components/nvmod.md).
- Tests: unit tests in the crate (backup, check, guard, transfer, list), `crates/nvmod-cli/tests/saves.rs`, and the test
  module of `crates/raul-jobs/src/saves.rs`, on files made in code that are no saves.
