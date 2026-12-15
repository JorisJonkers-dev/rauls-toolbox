# Instances and profiles

Summary: make an Instance from a game copy, then make, list, copy, rename, delete and select its Profiles, and choose what it runs on.

An Instance is one managed set of Mods for one base copy of the game. A Profile is one selection and order of those Mods,
with its own plugin lists. `nvmod init` makes the Instance; `nvmod profile` makes and manages the Profiles;
`nvmod target` says whether the Instance runs on the vanilla game or on nv-rs. The base copy is only read.

## State

Built. Placing a Profile in a Wine prefix before a launch, collecting afterwards and the three Profile switches are
[a separate page](profile-launch.md).

## How to use it

```sh
nvmod init --base ~/games/fnv --instance ~/fnv                     # a new Instance for a Steam or GOG copy
nvmod profile create --instance ~/fnv --name Default               # an empty Profile (Default when no --name)
nvmod profile copy Default Testing --instance ~/fnv --with-saves   # copy the lists and INIs; --dry-run says first
nvmod profile list --instance ~/fnv                                # counts and switches; * marks the selected one
nvmod profile select Testing --instance ~/fnv
nvmod profile rename Testing Playthrough --instance ~/fnv
nvmod profile delete Default --instance ~/fnv                      # to the trash; `nvmod rollback` brings it back
nvmod target nv-rs --instance ~/fnv                                # or vanilla
```

`list`, `copy`, `rename` and `delete` take `--json`. Commands that need a Profile and get no `--profile` use the selected
Profile, or the only one the Instance has.

## What happens

- `init` detects the storefront from marker files of the base copy. Steam and GOG are accepted. An Epic copy, or one
  that is not recognised, is refused (exit 2). It also refuses a base copy that is not a folder, an Instance folder
  that already exists and an Instance folder inside the base copy. It writes `nvmod-instance.json`, `mods/` and
  `profiles/`; if writing fails it removes the folder again.
- An empty Profile has a `modlist.txt` with only the header comment, and a `plugins.txt` and `loadorder.txt` that hold the
  base copy's masters that are present, all active. A name must be usable as a folder name on every system: no `\ / : * ?
  " < > |`, no control character, no leading or trailing blank, no trailing dot, no Windows device name. A name the Instance already has is refused.
- `copy` copies the lists and INIs; `--with-saves` adds `saves/`. It never copies Mods. A link or special file in a
  Profile folder refuses the copy. `rename` moves the folder and rewrites the name in `profile.json`; a Staging tree it
  had is built again. `delete` moves the folder to `.nvmod/trash/<id>/profiles/<name>`. All three are journaled and undone
  by `nvmod rollback` ([Undo and the trash](undo-and-trash.md)); a deleted Profile is kept 14 days.
- `rename` and `delete` refuse the selected Profile ("select another profile first") and a Profile whose files are placed
  in a Wine prefix ("run `nvmod profile finish` first"). A change that is not a dry run is refused while the game or Mod
  Organizer 2 runs. `select` accepts the one Profile that matches ignoring case.
- `list` shows, per Profile, the Mods enabled and listed, the active and listed Plugins, and the three switches.
- `target` writes `vanilla` or `nv-rs` into the Instance file. The Doctor reads it (the vanilla target needs xNVSE's DLL in
  the base copy) and `nvmod run game` starts nv-rs natively on an nv-rs Instance ([Launch and run](launch-and-run.md)).
- Opening an Instance whose file has an older schema migrates it on disk and backs the old file up under the journal, so
  `nvmod rollback` restores it byte for byte. A file of a newer schema is refused.
- Exit codes: 0 done, 2 refused, 4 a step failed and was rolled back, 5 command line not understood.

## Limits and known faults

- Fault: the text of `nvmod rollback` after a Profile change names no Mod and reads "removed `` and restored profile"
  (see [Undo and the trash](undo-and-trash.md)).
- Storefront markers are unverified against every edition of the game copy (a comment in `storefront.rs`).
- `copy` never takes the Mods, only the Profile's own files.

## Where it lives

- Crates: [`nvmod-instance`](../../crates/nvmod-instance/) (the Instance, storefront, name rule),
  [`nvmod-install`](../../crates/nvmod-install/) (`profiles.rs`), the jobs in
  [`nvmod-api`](../../crates/nvmod-api/src/profile_ops.rs), the commands in
  [`nvmod-cli`](../../crates/nvmod-cli/src/profile_ops.rs). Component: [nvmod](../components/nvmod.md).
- Tests: 25 in `nvmod-instance`; `crates/nvmod-cli/tests/profile_ops.rs` (17 tests), `tests/instance_schema.rs`
  (6 tests).
