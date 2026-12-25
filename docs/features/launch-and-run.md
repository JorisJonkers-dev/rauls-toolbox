# Run the game or a tool

Summary: start the game or a tool on a Profile with `raul play` and `raul run`, choose the engine of an Instance, and see how the program ended and which saves changed; `nvmod run` is the older command.

`raul play` starts the game with the engine of the Instance, and `raul run` starts a program that works on the merged Mods,
such as an editor. Both show what they will do and ask first, wait until the program has ended, and then say what came of it.

## Play

```sh
raul play                              # the current Instance, its active Profile, its engine
raul play --profile Hardcore --dry-run # show what it would do, change and start nothing
raul play --engine original            # another engine for this time only
raul play --proton ~/proton/proton     # the Proton program that starts the original engine on Linux
raul play --stop                       # end every game that `raul play` started, from another terminal
raul play --stop --instance main       # end the game of this Instance
```

Before the start: Raul refuses while Mod Organizer 2 runs or when it cannot tell, and when the Mod list or the Load order is
another one than in the plan it showed. It takes the lock of the Instance, brings the add-ons of the Profile up to date
([Pinned tools](pinned-tools.md)), and builds the Staging tree when the engine needs one and it is missing or old. It copies the saves to a new backup unless the newest backup has each of them with the same
checksum, places the Profile in the Wine prefix of the Instance ([Profile placement](profile-launch.md)), and notes the
checksum of every save. `--no-backup` leaves the copy out, never the checksums. No step writes into the folder of the game,
and the Instance stays locked until the game has ended.

A Profile with Tale of Two Wastelands needs three settings in `Fallout.ini`: the start quest `SCharGenQuest`,
`bBackgroundLoadLipFiles` and `sIntroMovie` `[documented]` (the step "Custom INI" of the Tale of Two Wastelands guide). The
plan names each line that changes, with its old and its new value. Raul sets a value only when it is missing or still the
game's own. A value of your own stays, and a note says so. What Raul set is written down in `.nvmod/ttw-settings.json` of the
Instance: a value that you change afterwards is yours from then on, also when you put the game's own back. When the Profile
loses Tale of Two Wastelands, what Raul set goes back to what was there before. Every other byte of the file stays, and a file
that is reached through a link is left alone. All of this is done before the game starts, and none of it holds the start
back: when an add-on or a setting does not work, the game starts all the same and the end names it as a warning.

What the game prints goes line by line into the log of the run: `raul logs --filter 'tool = "the game"'` shows it
([Run logs](run-logs.md)).

Afterwards, also when the game crashed, was stopped or could not be started: Raul collects what the game changed in the INIs
and the plugin list into the Profile, compares the saves, and says how the game ended, for how long it ran, and which saves
are new, changed or gone. A save that is gone, or that changed in a folder the Profile does not save to, is a warning. The
command ends with exit code 1 when the game crashed or there is a warning, and with 2 when it was refused. Ctrl-C asks the
game to stop, and a game that was stopped so ends with exit code 0. No save is put back by itself: `raul saves restore` does that.

`raul play --stop` does the same from another terminal, for the game of `--instance` or for every Instance of the settings. It
names each game with the number of its process and asks first. Only a `raul play` on this machine that is still the same
process, by its number and its start, can be asked. That one hears it, ends the game as after Ctrl-C, and does what comes
afterwards. `--stop` waits for that for a minute at most, and ends with exit code 1 when a game has not ended by then. It does
not end a game that was started some other way, and when nobody can tell which process holds the Instance it refuses.

What each engine does today:

| Engine | `raul play` |
| --- | --- |
| `original` | Starts the game, through Proton on Linux, and through xNVSE when the copy of the game has its loader. It reads the `Data` folder of the game itself, so **the Mods of the Profile are not in the game yet**; the plan says so. At most 255 plugins. |
| `nvengine` | Refuses. The engine does not check yet that you own the game ([ADR 0006](../adr/0006-the-engine-starts-only-after-an-ownership-check.md)), and starts no game without that. Raul passes on the reasons of the engine and says what works. |
| `nv-rs` | Refuses while its program does not speak the contract of Raul. `nvmod run nv-rs --viewer <program>` still starts it. |

An engine that is a program of its own gets a launch plan: the folders of the Mods, the archives, the plugins, the INIs and the
picks, each list in order of priority. It reads the Mods where they are, so no Staging tree is built for it. A plugin that is
active and that no enabled Mod has is left out, and the plan names it. A Profile without saves of its own needs a Wine prefix;
without one, `raul profile set local-saves on` is the way.

A load order with more plugins than the engine takes is refused before anything starts.

## Run a program

```sh
raul run "Mod Editor"                  # a title from the list of the Instance
raul run ~/tools/editor.exe -- -quick  # a path; arguments that start with a hyphen come after --
```

The program finds the merged Mods in the Staging tree: `%DATA%` in the arguments of the list, and `NVMOD_DATA_DIR` in its
environment. `--no-stage` leaves the tree as it is. A Windows program runs through Proton on Linux, and the Profile is placed
in the prefix for it. It refuses for the same reasons as `raul play`. The lines that the program prints on its standard output are shown as they come. It gets no input from
the terminal. When it has ended, `raul run` says its exit code and which saves changed, and ends with exit code 1 when the
program did not end with 0. No backup of the saves is made for it. The game itself starts with `raul play`.

## Keep a list of programs

```sh
raul exec list                         # the programs that `raul run` starts by title; --all shows the hidden ones too
raul exec add "Mod Editor" ~/tools/editor.exe --arguments '-d "%DATA%"'
raul exec edit "Mod Editor" --new-title Editor --hidden
raul exec remove Editor
raul exec import ~/mo2                 # the programs of a Mod Organizer 2 instance, which is only read
```

The list belongs to the Instance and is in its file. A title is free text and ignores case; `game` and the names of the
engines cannot be one. In the arguments `%DATA%` is the folder of the merged Mods, `%INSTANCE%` that of the Instance and
`%PROFILE%` the name of the Profile, as Wine writes them for a Windows program. A program that is added must exist, and a path
that is not whole starts from the folder you are in. An import takes the programs that are on a drive of this machine
(under Wine drive `Z:`) and whose title is free, and names the others. It does not look whether each program is there.
`nvmod exec` keeps the same list.

## Choose the engine

```sh
raul engine status            # the engine of the current Instance, and what each engine can do
raul engine use nvengine      # or nv-rs, or original
```

Each Instance has its own engine: `original`, the game's own; `nvengine`, the engine of this project; or `nv-rs`. A new
Instance has `original`. The choice is in `nvmod-instance.json` (`target`, where the original engine is called `vanilla`).
The old commands of this version read all three. A program from before `nvengine` refuses a file that names it, says which
name it does not know, and leaves the file as it is; `raul engine use original` makes the file readable for it again.

`raul engine status` asks each engine that is a program of its own what it can do, in the contract of
[`nvplay-contract`](../../crates/nvplay-contract/). It ends with exit code 1 when the chosen engine cannot start the game.
Neither of the two has a release yet. A build of your own of nvengine goes to `engines/nvengine/` in the data folder of
Raul, and `engine status` names the place. `raul engine update` gets a version of nv-rs
([engines-and-versions.md](engines-and-versions.md)).

## The older command: `nvmod run`

`nvmod run` plans a start, builds the Staging tree when it is missing or old, places the Profile in the Wine prefix, starts
the program and locks the Instance while it runs. `nvmod exec` keeps the registry of tools it can start by title. The
launch plan it prints is a description: `--dry-run` shows it and writes nothing. It makes no backup of the saves and does not
compare them. Both stay until `raul` does everything they do.

### State

Built, with a gap. The program starts with the staged Data folder named in its environment (`NVMOD_DATA_DIR`), but the
Proton path of `game` still reads the base copy's own Data folder: a note in the plan says binding the staged folder waits
for the overlay backend. Native nv-rs needs a program named by `--viewer` or `NV_VIEWER`; nothing is searched for. On
Windows the Profile is not placed in the Windows folders yet. The check for a running Mod Organizer 2 is the shared
process check of `nvbase-process`: it reads `/proc` on Linux and the system's process list on macOS and Windows. It
answers running, not running or unknown. On a system that gives no list it can read, the answer is unknown, and
`nvmod run` refuses (exit 2) with "cannot tell whether Mod Organizer 2 is running", because a run stages the Instance;
`--dry-run` still works.

### How to use it

```sh
nvmod exec add --instance ~/fnv --title "Mod Editor" --binary ~/tools/editor.exe --arguments '-d "%DATA%"'
nvmod exec list --instance ~/fnv                                    # the built-in entries and the registered ones
nvmod run "Mod Editor" --instance ~/fnv --profile Default --dry-run # print the plan, change nothing
nvmod run "Mod Editor" --instance ~/fnv --profile Default --wait    # stage, place the Profile, start, wait, collect
nvmod run game --instance ~/fnv --proton ~/proton/proton            # the game on Linux, through Proton
nvmod run nv-rs --instance ~/fnv --viewer ~/engine/viewer           # native nv-rs from a run folder
```

Also `exec edit <title>`, `exec remove <title>` and `exec import --mo2 <dir>` ([import](mo2-import.md)). Arguments after
`--` go to the program. `--json` prints the plan as JSON.

### What happens

- The target is `game`, `nv-rs`, a registered title (ignoring case) or a path to a program. Titles `game` and `nv-rs` are
  reserved. An unknown target is refused and the entries are listed; a registered program that is not a file is refused.
- `game` follows the same launch plan as `nvmod verify`: on Linux, Proton runs `nvse_loader.exe` when the base copy has it,
  else the game executable (the plan says that no NVSE plugin loads in that case); on Windows the executable runs directly.
  On an Instance whose target is `nv-rs` on Linux, `game` is the native run; `--via-proton` takes the Proton plan instead.
- A registered Windows program (`.exe`) runs through Proton on Linux. In its arguments `%DATA%`, `%INSTANCE%` and
  `%PROFILE%` are replaced, as Wine paths for a Windows program. Every program sees `NVMOD_DATA_DIR`, `NVMOD_INSTANCE` and
  `NVMOD_PROFILE`. A value whose variable name looks secret is shown as `<hidden>`.
- The native nv-rs run builds `run/<profile>/` with a link to the Staging tree as `Data`, a link to the base copy's
  executable, a profile file and `userdata/`. No game file is copied. Output goes to a log in
  `$XDG_STATE_HOME/nv-rs/logs` (else `~/.local/state/nv-rs/logs`). `NV_D3D9`, `NV_SOUND`, `RUST_LOG` and `RUST_BACKTRACE`
  get defaults unless set.
- Order: plan, refuse while Mod Organizer 2 runs or when the check cannot tell (see State), take the Instance lock, stage if the tree is missing or older than
  `modlist.txt`, `profile.json`, `mods/` or `overwrite/` (or `--restage`; `--no-stage` skips), place the Profile in
  the prefix (`--no-profile` skips), start.
- Detached (the default), the lock passes to the program and stays until it ends; every writing `nvmod` command is refused
  meanwhile (exit 2, naming the holder). A lock of a process that is gone is taken over with an info line. With `--wait`
  the program's exit code is the command's, and what the program changed in the prefix is collected afterwards; detached,
  run `nvmod profile finish` ([Profile placement](profile-launch.md)).
- Failures: refusals exit 2 with the reason; a failed staging, run folder or Profile placement exits 4 and rolls back; a
  command line that is not understood exits 5.

## Limits and known faults

- On Windows, and before the Wine prefix of the Instance is there, `raul play` does not set what Tale of Two Wastelands
  needs. The plan says so, and on Windows it names the lines for you to set.
- The standard error of the game is in the log as one record of at most 64 KiB, written when the game has ended.
- See State: the Proton path does not bind the staged Data folder; no viewer is found for you.
- Fault: the older document [modded-run](../components/nvmod/modded-run.md) lists three environment defaults; the code also
  sets `NV_SOUND`.
- Every system that is not Windows is planned as Linux: a Windows program is started through Proton there.
- `exec` entries have no per-program Overwrite target; use `nvmod sweep --to` ([Overwrite](overwrite-folder.md)).

## Where it lives

- The jobs: [`raul-jobs`](../../crates/raul-jobs/src/play.rs) (`play`, `engine`). What goes around a start and the lists of
  the launch plan: [`nvmod-api`](../../crates/nvmod-api/src/run.rs) (`run`). The engines:
  [`raul-engine`](../../crates/raul-engine/) and [`raul-engine-nvengine`](../../crates/raul-engine-nvengine/).
- Crates of `nvmod run`: [`nvmod-plan`](../../crates/nvmod-plan/) (plan, registry, lock, native run folder),
  [`nvmod-runner`](../../crates/nvmod-runner/) (the one process starter), [`nvmod-instance`](../../crates/nvmod-instance/)
  (`launch.rs`), the commands in [`nvmod-cli`](../../crates/nvmod-cli/src/run.rs). Component: [nvmod](../components/nvmod.md),
  [modded run](../components/nvmod/modded-run.md).
- Decision: [run starts only the named program](../components/nvmod/decisions/2026-11-20-run-starts-only-the-named-program.md).
- What Tale of Two Wastelands needs, and the request to stop: [`raul-core`](../../crates/raul-core/) (`game_ini::ttw`,
  `instance_lock::stop`).
- Tests: `crates/raul-jobs/src/play/tests.rs` and `tests/needs.rs`, `crates/raul/tests/program.rs` (a game that another program ends), `crates/raul-jobs/src/engine/tests.rs` and `crates/nvmod-api/src/run/tests.rs`,
  with a made-up engine and programs that are not started; `crates/nvmod-cli/tests/run.rs` (13 tests, with a fake viewer and a fake launcher); 16 in `nvmod-plan`, 12 in
  `nvmod-runner`.
