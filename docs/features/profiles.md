# Instances and profiles

Summary: make an Instance from a game copy, then make, list, copy, rename, delete and select its Profiles, and choose what it runs on.

An Instance is one managed set of Mods for one base copy of the game. A Profile is one selection and order of those Mods,
with its own plugin lists. `raul instance init` makes the Instance and `raul profile` makes and manages the Profiles. The
base copy is only read. `nvmod target` says whether the Instance runs on the vanilla game or on nv-rs.

## State

Built. Placing a Profile in a Wine prefix before a launch, collecting afterwards and the three Profile switches are
[a separate page](profile-launch.md).

## How to use it

The settings of Raul (`config.toml`) name the Instances and say which one is the current one:

```toml
[instances]
current = "main"

[instances.folders]
main = "/home/me/fnv"
```

```sh
raul instance init --game ~/games/fnv            # make the current Instance, for a Steam or GOG copy
raul instance init --instance second --game ~/games/fnv    # make another one that the settings name
raul profile create                              # an empty Profile called Default; or: raul profile create Testing
raul profile copy Default Testing --with-saves   # copy the lists and INIs
raul profile list                                # counts and switches; * marks the active Profile
raul profile rename Testing Playthrough          # not the active Profile
raul profile select Playthrough
raul profile delete Default                      # to the trash; one undo brings it back
raul profile set local-saves on                  # a switch: local-saves, local-settings or archive-invalidation
raul profile stage                               # build the Staging tree; see the page on staging
nvmod target nv-rs --instance ~/fnv              # or vanilla
```

Every `raul` command takes `--instance <name>` for an Instance other than the current one, and `--json`. A command that
changes something shows what it would change and asks `Go on? [y/N]`. `--yes` does not ask, and `--dry-run` shows the
plan and stops. Where nobody can answer, as in a script, the command refuses (exit 2) unless one of the two is given.
Commands that need a Profile and get no `--profile` use the active Profile, or the only one the Instance
has.

The older commands `nvmod init`, `nvmod profile` and `nvmod stage` still exist and follow the same rules. They take the
folder of the Instance (`--instance <dir>`) and do not ask.

## What happens

- A `raul` command that changes an Instance holds the lock of the Instance while it plans and while it applies. While
  another command or the game holds it, the command is refused (exit 2). Between the plan and the yes, something else
  may change the Instance. The command then refuses with "the plan is out of date" and changes nothing; run it again.
- `instance init` makes the Instance in the folder that the settings give for its name. It does not add a name to the
  settings: write the name and the folder there first. It detects the storefront from marker files of the base copy.
  Steam and GOG are accepted. An Epic copy, or one that is not recognised, is refused (exit 2). It also refuses a base
  copy that is not a folder, an Instance folder that already exists and an Instance folder inside the base copy. All
  but the last are refused before the question. It writes `nvmod-instance.json`, `mods/` and `profiles/`; if writing
  fails it removes the folder again.
- An empty Profile has a `modlist.txt` with only the header comment, and a `plugins.txt` and `loadorder.txt` that hold the
  base copy's masters that are present, all active. A name must be usable as a folder name on every system: no `\ / : * ?
  " < > |`, no control character, no leading or trailing blank, no trailing dot, no Windows device name. A name the Instance
  already has is refused, by `raul profile create` before the question.
- `copy` copies the lists and INIs; `--with-saves` adds `saves/`. It never copies Mods. A link or special file in a
  Profile folder refuses the copy. `rename` moves the folder and rewrites the name in `profile.json`; a Staging tree it
  had is built again. `delete` moves the folder to `.nvmod/trash/<id>/profiles/<name>`. All three are journaled and undone
  by `raul instance undo` ([Undo and the trash](undo-and-trash.md)); a deleted Profile is kept 14 days. `raul` says so after
  the change.
- `rename` and `delete` refuse the selected Profile ("select another profile first") and a Profile whose files are placed
  in a Wine prefix ("run `nvmod profile finish` first"). A change that is not a dry run is refused while the game or Mod
  Organizer 2 runs. `select` accepts the one Profile that matches ignoring case. `raul profile select` asks nothing when
  the Profile is the active one already.
- `set` records one of the three switches in the `settings.ini` of the Profile. The launch of the game applies it
  ([Profile launch](profile-launch.md)). Setting a switch to what it is already changes nothing.
- `list` shows, per Profile, the Mods enabled and listed, the active and listed Plugins, and the three switches.
- `target` writes `vanilla` or `nv-rs` into the Instance file. The Doctor reads it (the vanilla target needs xNVSE's DLL in
  the base copy) and `nvmod run game` starts nv-rs natively on an nv-rs Instance ([Launch and run](launch-and-run.md)).
- Opening an Instance whose file has an older schema migrates it on disk and backs the old file up under the journal, so
  `raul instance undo` restores it byte for byte. A file of a newer schema is refused.
- Exit codes: 0 done, 2 refused, 4 a step failed and was rolled back, or the answer to the question was no, 5 command
  line not understood.

## Limits and known faults

- Fault: the text of `nvmod rollback` after a Profile change names no Mod and reads "removed `` and restored profile"
  (see [Undo and the trash](undo-and-trash.md)).
- No `raul` command adds an Instance to the settings yet, or places a Profile in a Wine prefix (`nvmod profile apply`
  and `finish`), or sets the target (`nvmod target`).
- A plan of `raul instance init` does not see an Instance folder inside the base copy; the command refuses it after the
  yes, and nothing is written.
- Storefront markers are unverified against every edition of the game copy (a comment in `storefront.rs`).
- `copy` never takes the Mods, only the Profile's own files.

## Where it lives

- Crates: [`nvmod-instance`](../../crates/nvmod-instance/) (the Instance, storefront, name rule),
  [`nvmod-install`](../../crates/nvmod-install/) (`profiles.rs`), the rules as jobs in
  [`nvmod-api`](../../crates/nvmod-api/src/profile_ops.rs), the `raul` commands in
  [`raul-jobs`](../../crates/raul-jobs/src/profile.rs) (`instance.rs`, `profile.rs`), the older commands in
  [`nvmod-cli`](../../crates/nvmod-cli/src/profile_ops.rs). Components: [nvmod](../components/nvmod.md),
  [raul](../components/raul.md).
- Tests: 25 in `nvmod-instance`; `crates/raul-jobs/src/instance/tests.rs` and `src/profile/tests.rs`, one or more for each
  command, on an Instance made in code; `crates/nvmod-cli/tests/profile_ops.rs` (17 tests), `tests/instance_schema.rs`
  (6 tests).
