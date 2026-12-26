# Run the game or a tool

Summary: start the game or a tool on a Profile with `raul play` and `raul run`, choose the engine of an Instance, and see how the program ended and which saves changed.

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
| `original` | Starts the game, through Proton on Linux, and through the script extender when the copy of the game has its loader and its library: xNVSE for New Vegas, FOSE for Fallout 3. A Fallout 3 that the Fallout Anniversary Patcher has patched loads FOSE by itself, so it is started without the loader, and the plan says so. It reads the `Data` folder of the game itself, so **the Mods of the Profile are not in the game yet**; the plan says so. At most 255 plugins. |
| `nvengine` | Refuses. The engine does not check yet that you own the game ([ADR 0006](../adr/0006-the-engine-starts-only-after-an-ownership-check.md)), and starts no game without that. Raul passes on the reasons of the engine and says what works. |
| `nv-rs` | Plays New Vegas alone: for an Instance of Fallout 3 it is refused, also as the choice of `raul engine use`. It refuses to play while its program does not speak the contract of Raul. `raul-legacy run` starts it until then, [below](#play-on-nv-rs-raul-legacy-run). |

An engine that is a program of its own gets a launch plan: the folders of the Mods, the archives, the plugins, the INIs and
the picks, each list in order of priority, and which game is played. The program in the copy of the game says whether that is
New Vegas or Fallout 3, and an active `TaleOfTwoWastelands.esm` that it is both in one. Raul refuses to play a copy without
either program with such an engine, and guesses nothing. The engine reads the Mods where they are, so no Staging tree is
built for it. A plugin that is active and that no enabled Mod has is left out, and the plan names it. A Profile without saves
of its own needs a Wine prefix; without one, `raul profile set local-saves on` is the way.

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

## Choose the engine

```sh
raul engine status            # the engine of the current Instance, and what each engine can do
raul engine use nvengine      # or nv-rs, or original
```

Each Instance has its own engine: `original`, the game's own; `nvengine`, the engine of this project; or `nv-rs`. A new
Instance has `original`. `nv-rs` plays New Vegas alone, so an Instance of Fallout 3 is played with `original`, or with
`nvengine` once that one starts a game. The choice is in `nvmod-instance.json` (`target`, where the original engine is called `vanilla`).
A program from before `nvengine` refuses a file that names it, says which
name it does not know, and leaves the file as it is; `raul engine use original` makes the file readable for it again.

`raul engine status` asks each engine that is a program of its own what it can do, in the contract of
[`nvplay-contract`](../../crates/nvplay-contract/). It ends with exit code 1 when the chosen engine cannot start the game.
Neither of the two has a release yet. A build of your own of nvengine goes to `engines/nvengine/` in the data folder of
Raul, and `engine status` names the place. `raul engine update` gets a version of nv-rs
([engines-and-versions.md](engines-and-versions.md)).

## Play on nv-rs: `raul-legacy run`

`raul play` cannot start nv-rs yet, so a second, small program does ([raul commands](raul-commands.md)):

```sh
raul engine use nv-rs                                               # the Instance plays on nv-rs
raul-legacy run game --instance ~/fnv --viewer ~/engine/viewer --dry-run   # print the plan, change nothing
raul-legacy run game --instance ~/fnv --viewer ~/engine/viewer --wait      # stage, start, wait, collect
```

- It takes the folder of the Instance. `nv-rs` in the place of `game` starts nv-rs whatever engine the Instance has. The
  program is the one that `--viewer` or `NV_VIEWER` names; nothing is searched for. Arguments after `--` go to it, and
  `--json` prints the plan as JSON.
- The run builds `run/<profile>/` with a link to the Staging tree as `Data`, a link to the base copy's executable, a profile
  file and `userdata/`. No game file is copied. Output goes to a log in `$XDG_STATE_HOME/nv-rs/logs` (else
  `~/.local/state/nv-rs/logs`). `NV_D3D9`, `NV_SOUND`, `RUST_LOG` and `RUST_BACKTRACE` get defaults unless set.
- Order: plan, refuse while Mod Organizer 2 runs or when the system does not say whether it runs, take the lock of the
  Instance, stage if the tree is missing or old (`--restage` always, `--no-stage` never), place the Profile in the run
  folder (`--no-profile` skips), start.
- Without `--wait` the lock passes to the program and stays until it ends; every command that changes the Instance is
  refused meanwhile, and names the holder. With `--wait` the exit code of the program is that of the command, and what the
  game changed is collected afterwards.
- It makes no backup of the saves and does not compare them. A refusal ends with exit code 2 and the reason, a step that
  fails with 4, and a command line that is not understood with 5.

## Limits and known faults

- On Windows, and before the Wine prefix of the Instance is there, `raul play` does not set what Tale of Two Wastelands
  needs. The plan says so, and on Windows it names the lines for you to set.
- The standard error of the game is in the log as one record of at most 64 KiB, written when the game has ended.
- Fault: the older document [modded-run](../components/nvmod/modded-run.md) lists three environment defaults; the code also
  sets `NV_SOUND`.
- Every system that is not Windows is planned as Linux: a Windows program is started through Proton there.
- `exec` entries have no per-program Overwrite target; use `raul mods overwrite sweep --to` ([Overwrite](overwrite-folder.md)).

## Where it lives

- The jobs: [`raul-jobs`](../../crates/raul-jobs/src/play.rs) (`play`, `engine`). What goes around a start and the lists of
  the launch plan: [`nvmod-api`](../../crates/nvmod-api/src/run.rs) (`run`). The engines:
  [`raul-engine`](../../crates/raul-engine/) and [`raul-engine-nvengine`](../../crates/raul-engine-nvengine/).
- The start itself: [`nvmod-plan`](../../crates/nvmod-plan/) (plan, registry, lock, native run folder),
  [`nvmod-instance`](../../crates/nvmod-instance/) (`launch.rs`) and [`raul-runner`](../../crates/raul-runner/). The run on
  nv-rs: [`raul-cli-legacy`](../../crates/raul-cli-legacy/src/run.rs). Component: [nvmod](../components/nvmod.md),
  [modded run](../components/nvmod/modded-run.md).
- Decision: [run starts only the named program](../components/nvmod/decisions/2026-11-20-run-starts-only-the-named-program.md).
- What Tale of Two Wastelands needs, and the request to stop: [`raul-core`](../../crates/raul-core/) (`game_ini::ttw`,
  `instance_lock::stop`).
- Tests: `crates/raul-jobs/src/play/tests.rs` and `tests/needs.rs`, `crates/raul/tests/program.rs` (a game that another program ends), `crates/raul-jobs/src/engine/tests.rs` and `crates/nvmod-api/src/run/tests.rs`,
  with a made-up engine and programs that are not started; `crates/raul-cli-legacy/tests/run.rs`, with a script in place of
  nv-rs; the unit tests of `nvmod-plan`.
