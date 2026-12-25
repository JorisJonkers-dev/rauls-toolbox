# Run the game or a tool

Summary: start the game, nv-rs or a registered tool through the Staging tree of a Profile with `nvmod run`, and keep a registry of tools.

`nvmod run` plans a start, builds the Staging tree when it is missing or old, places the Profile in the Wine prefix, starts
the program and locks the Instance while it runs. `nvmod exec` keeps the registry of tools it can start by title. The
launch plan it prints is a description: `--dry-run` shows it and writes nothing.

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
Raul, and `engine status` names the place. Installing and updating an engine comes with its first release.

## State

Built, with a gap. The program starts with the staged Data folder named in its environment (`NVMOD_DATA_DIR`), but the
Proton path of `game` still reads the base copy's own Data folder: a note in the plan says binding the staged folder waits
for the overlay backend. Native nv-rs needs a program named by `--viewer` or `NV_VIEWER`; nothing is searched for. On
Windows the Profile is not placed in the Windows folders yet. The check for a running Mod Organizer 2 is the shared
process check of `nvbase-process`: it reads `/proc` on Linux and the system's process list on macOS and Windows. It
answers running, not running or unknown. On a system that gives no list it can read, the answer is unknown, and
`nvmod run` refuses (exit 2) with "cannot tell whether Mod Organizer 2 is running", because a run stages the Instance;
`--dry-run` still works.

## How to use it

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

## What happens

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

- See State: the Proton path does not bind the staged Data folder; no viewer is found for you.
- Fault: the older document [modded-run](../components/nvmod/modded-run.md) lists three environment defaults; the code also
  sets `NV_SOUND`.
- Every system that is not Windows is planned as Linux: a Windows program is started through Proton there.
- `exec` entries have no per-program Overwrite target; use `nvmod sweep --to` ([Overwrite](overwrite-folder.md)).

## Where it lives

- Crates: [`nvmod-plan`](../../crates/nvmod-plan/) (plan, registry, lock, native run folder),
  [`nvmod-runner`](../../crates/nvmod-runner/) (the one process starter), [`nvmod-instance`](../../crates/nvmod-instance/)
  (`launch.rs`), the commands in [`nvmod-cli`](../../crates/nvmod-cli/src/run.rs). Component: [nvmod](../components/nvmod.md),
  [modded run](../components/nvmod/modded-run.md).
- Decision: [run starts only the named program](../components/nvmod/decisions/2026-11-20-run-starts-only-the-named-program.md).
- Tests: `crates/nvmod-cli/tests/run.rs` (13 tests, with a fake viewer and a fake launcher); 16 in `nvmod-plan`, 12 in
  `nvmod-runner`.
