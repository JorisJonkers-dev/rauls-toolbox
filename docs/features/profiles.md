# Instances and profiles

Summary: make an Instance from a game copy, then make, list, copy, rename, delete and select its Profiles, and choose what it runs on.

An Instance is one managed set of mods for one base copy of the game, New Vegas or Fallout 3. A Profile is one selection and order of those mods,
with its own plugin lists. `raul instance init` makes the Instance and `raul profile` makes and manages the Profiles. The
base copy is only read. `raul engine use` chooses the engine that plays it ([Run the game](launch-and-run.md)).

## State

Built. Placing a Profile in a Wine prefix before a launch, collecting afterwards and the three Profile switches are
[a separate page](profile-launch.md).

## How to use it

```sh
raul instance init --instance main --folder ~/games/raul-main --game ~/games/fnv   # for a Steam or GOG copy
raul instance init --instance capital --folder ~/games/raul-capital --game ~/games/fo3   # the same for Fallout 3
raul profile create                              # an empty Profile called Default; or: raul profile create Testing
raul profile copy Default Testing --with-saves   # copy the lists and INIs
raul profile list                                # counts and switches; * marks the active Profile
raul profile rename Testing Playthrough          # not the active Profile
raul profile select Playthrough
raul profile delete Default                      # to the trash; one undo restores it
raul profile set local-saves on                  # a switch: local-saves, local-settings or archive-invalidation
raul profile stage                               # prepare the mods; see the page on preparing them
```

The settings of Raul (`config.toml`) name the Instances and say which one is the current one. `instance init` writes both:

```toml
[instances]
current = "main"

[instances.folders]
main = "/home/me/games/raul-main"
```

Every `raul` command takes `--instance <name>` for an Instance other than the current one, and `--json`. A command that
changes something shows what it would change and asks `Go on? [y/N]`. `--yes` does not ask, and `--dry-run` shows the
plan and stops. Where nobody can answer, as in a script, the command refuses (exit 2) unless one of the two is given.
Commands that need a Profile and get no `--profile` use the active Profile, or the only one the Instance
has.

## What happens

- A `raul` command that changes an Instance holds the lock of the Instance while it applies; its plan only reads. While
  another command or the game holds it, the command is refused (exit 2). Between the plan and the yes, something else
  may change the Instance. The command then refuses with "the plan is out of date" and changes nothing; run it again.
- `instance init` makes the Instance in the folder of `--folder`, adds its name and the folder to the settings and makes it the
  current one, as the plan says. The name must not be in the settings yet, and the folder must not be, be inside or
  be around that of another Instance. When the Instance cannot be made, the settings are again as they were. Without `--folder` it makes the
  Instance that `--instance`, or else the current one of the settings, names, in the folder that they give for it. It detects the storefront from marker files of the base copy.
  Steam and GOG are accepted. An Epic copy, or one that is not recognised, is refused (exit 2). It also refuses a base
  copy that is not a folder, an Instance folder that already exists and an Instance folder inside the base copy. All
  but the last are refused before the question. It writes `nvmod-instance.json`, `mods/` and `profiles/`; if writing
  fails it removes the folder again.
- The program in the base copy says which game the Instance is for: `FalloutNV.exe` New Vegas, `Fallout3.exe` Fallout 3. It
  stays that game. The file of an Instance for Fallout 3 has the line `"game": "fallout3"`; one for New Vegas has none, as
  before Raul knew a second game, so an Instance that you have already is one of New Vegas and is not changed on disk. An older
  Raul refuses an Instance of Fallout 3 instead of taking it for one of New Vegas. An Instance with Tale of Two Wastelands is
  one of New Vegas, because it is played there.
- An empty Profile has a `modlist.txt` with only the header comment, and a `plugins.txt` and `loadorder.txt` that hold the
  base copy's masters that are present, all active: the main file of the game and its DLC. A name must be usable as a folder name on every system: no `\ / : * ?
  " < > |`, no control character, no leading or trailing blank, no trailing dot, no Windows device name. A name the Instance
  already has is refused, by `raul profile create` before the question.
- `copy` copies the lists and INIs; `--with-saves` adds `saves/`. It never copies mods. A link or special file in a
  Profile folder refuses the copy. `rename` moves the folder and rewrites the name in
  `profile.json`; the prepared mods it had are prepared again. `delete` moves the folder to `.nvmod/trash/<id>/profiles/<name>`. All three are journaled and undone
  by `raul instance undo` ([Undo and the trash](undo-and-trash.md)); a deleted Profile is kept 14 days. `raul` says so after
  the change.
- `rename` and `delete` refuse the selected Profile ("select another profile first") and a Profile whose files are placed
  in a Wine prefix (run `raul profile finish` first). A change that is not a dry run is refused while the game or mod
  Organizer 2 runs. `select` accepts the one Profile that matches ignoring case. `raul profile select` asks nothing when
  the Profile is the active one already.
- `set` records one of the three switches in the `settings.ini` of the Profile. The launch of the game applies it
  ([Profile launch](profile-launch.md)). Setting a switch to what it is already changes nothing.
- `list` shows, per Profile, the mods enabled and listed, the active and listed Plugins, and the three switches.
- Opening an Instance whose file has an older schema migrates it on disk and backs the old file up under the journal, so
  `raul instance undo` restores it byte for byte. A file of a newer schema is refused.
- Exit codes: 0 done, 2 refused, 4 a step failed and was rolled back, or the answer to the question was no, 5 command
  line not understood.

## Limits and known faults

- Storefront markers are unverified against every edition of the game copy (a comment in `storefront.rs`).
- `copy` never takes the mods, only the Profile's own files.

## Where it lives

- Crates: [`nvmod-instance`](../../crates/nvmod-instance/) (the Instance, storefront, name rule),
  [`nvmod-install`](../../crates/nvmod-install/) (`profiles.rs`), the rules as jobs in
  [`nvmod-api`](../../crates/nvmod-api/src/profile_ops.rs), the `raul` commands in
  [`raul-jobs`](../../crates/raul-jobs/src/profile.rs) (`instance.rs`, `profile.rs`). Components: [nvmod](../components/nvmod.md),
  [raul](../components/raul.md).
- Tests: those of `nvmod-instance`; the test modules of `crates/raul-jobs/src/instance.rs` and `src/profile.rs`, one or more
  for each command, on an Instance made in code, and `src/mod_manager_tests.rs` for an Instance with an older schema.
