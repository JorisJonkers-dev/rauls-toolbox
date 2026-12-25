# Placing a profile for a launch

Summary: place a Profile in a Wine prefix before a launch, collect afterwards, edit its switches.

`apply` places a Profile in a Wine prefix before a launch, as Mod Organizer 2 does when it starts a profile: its game
INIs, a regenerated `initweaks.ini`, the local-saves redirect, `plugins.txt`, `loadorder.txt` and archive invalidation.
`finish` collects what the game changed there. `set` changes the three switches of a profile.

## State

Built. `raul profile apply` and `raul profile finish` do it for the Wine prefix of an Instance; the older `nvmod` commands
take any prefix.

## How to use it

`raul play` and `raul run` place and collect the Profile by themselves ([Run the game or a tool](launch-and-run.md)).
The commands below do each step alone:

```sh
raul profile set local-saves on                  # see the page on Profiles
raul profile apply                               # shows each file, asks, then places the active Profile
raul profile apply --profile Testing --dry-run   # only shows
raul profile finish                              # collects what the game changed

nvmod profile set LocalSaves true --instance ~/fnv --profile Default
nvmod profile apply --instance ~/fnv --profile Default --prefix <prefix> --dry-run
nvmod profile apply --instance ~/fnv --profile Default --prefix <prefix>
nvmod profile finish --instance ~/fnv --prefix <prefix>
```

You need the two `raul` commands only for a program that you start in the prefix yourself: run `raul profile apply` before it
and `raul profile finish` after it. They take `--instance <name>`; `--yes` does not ask, and `--json` prints the outcome.

## What happens

- `raul profile apply` and `raul profile finish` work on the prefix of the Instance (`compatdata` in its folder). When there
  is none they are refused (exit 2): on Linux and macOS it is made at the first start of the game, and on Windows there is
  none, because the game reads your own folders there. The plan names each file that is written, linked or removed. When the
  lists or settings files of the Profile changed between the plan and the yes, nothing is done.
- `raul profile finish` collects into the Profile that is placed, whichever Profile is active. With none placed there is
  nothing to collect, and it says so.
- `nvmod profile set` accepts `LocalSaves`, `LocalSettings` and `AutomaticArchiveInvalidation` (any case) and edits one line of
  `[General]` in the profile's `settings.ini`; every other byte stays, a missing key or file is added in CRLF, and a value
  already there writes nothing. The write goes through a temporary file with a unique name, flushed and renamed; before
  this change the temporary name was fixed (`nvmod-tmp`).
- `apply` writes only in the Instance and the named prefix, through a transaction with a journal; a failed or interrupted
  run is rolled back, and what apply displaces is backed up. The next `apply` or `finish` copies back what the game
  changed. `--dry-run` writes nothing.
- A run that was cut off is put back by the next `apply` or `finish`. When its journal cannot be read, the run stops
  (exit 4), names the folder `.nvmod/apply-journal/<id>/` and keeps it: it holds the copies of the files as they were, each with
  the name of its file.
- Putting back stays in the Instance and the named prefix. When a journal names a file anywhere else, because the Instance
  was copied or moved or the run was for another prefix, nothing is put back: the run stops (exit 4), names the file and
  keeps the folder. Run it again with the prefix of that run, or copy back what you need and delete the folder.
- What is placed in a prefix is recorded in `.nvmod/prefix/<key>/state.json`, and your own files are saved beside it in
  `originals/`. When that record is there and cannot be read, `apply` and `finish` are refused (exit 2) and change
  nothing. You can delete the record: a saved file of yours is never replaced by a placed one, and a file that was
  changed since then stops the run and is named, because nothing else holds the change.
- Without a `settings.ini` every switch is off. When `settings.ini`, `modlist.txt`, a file with INI tweaks or the folder
  of an enabled Mod is there and cannot be read, `apply` is refused (exit 2), names it and changes nothing.

## Limits and known faults

- The rules for the INI tweak merge, the prefix layout and archive invalidation are covered by unit tests but not
  described here yet.

## Where it lives

- Crate: [`nvmod-profile`](../../crates/nvmod-profile/); the jobs in [`nvmod-api`](../../crates/nvmod-api/src/profile.rs) and
  [`raul-jobs`](../../crates/raul-jobs/src/profile/prefix.rs), the older commands in
  [`nvmod-cli`](../../crates/nvmod-cli/src/profile_apply.rs). Component: [nvmod](../components/nvmod.md).
- Tests: 73 unit tests in the crate (the golden cases of apply among them), one crate test of apply then finish.
