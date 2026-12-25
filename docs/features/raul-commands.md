# The Raul program and its commands

Summary: what the new `raul` program does today, what only the old Toolbox command line (`raul-legacy`) still does, and what is a stub.

`raul` is the player's program. Today two command lines exist side by side: the new `raul` (`crates/raul`), and the old
Toolbox command line, built as the program `raul-legacy`, which still has nearly all of its commands.

## State

Partly built. The new `raul` is built from a registry of jobs ([ADR 0056](../adr/0056-one-interface-raul.md)). These work:

| Command | Page |
| --- | --- |
| `raul account` | [nexus-key.md](nexus-key.md) |
| `raul addons` | [pinned-tools.md](pinned-tools.md) |
| `raul backup` | [backups.md](backups.md) |
| `raul config` | [game-discovery.md](game-discovery.md) |
| `raul doctor` | [doctor.md](doctor.md) |
| `raul engine` | [launch-and-run.md](launch-and-run.md), [engines-and-versions.md](engines-and-versions.md) |
| `raul exec` | [launch-and-run.md](launch-and-run.md) |
| `raul game` | [game-discovery.md](game-discovery.md) |
| `raul inspect` | [nvdata-inspector.md](nvdata-inspector.md) |
| `raul instance` | [mo2-import.md](mo2-import.md), [undo-and-trash.md](undo-and-trash.md) |
| `raul lod` | [lod-generation.md](lod-generation.md), [lod-inspection.md](lod-inspection.md) |
| `raul logs` | [run-logs.md](run-logs.md) |
| `raul modlist` | [mod-lists-and-collections.md](mod-lists-and-collections.md) |
| `raul mods` | [mod-list-and-priority.md](mod-list-and-priority.md), [mod-install.md](mod-install.md), [downloads.md](downloads.md), [overwrite-folder.md](overwrite-folder.md) |
| `raul picks` | [asset-groups-and-picks.md](asset-groups-and-picks.md) |
| `raul play` | [launch-and-run.md](launch-and-run.md) |
| `raul plugins` | [plugin-order.md](plugin-order.md) |
| `raul profile` | [profiles.md](profiles.md), [staging.md](staging.md), [profile-launch.md](profile-launch.md), [engines-and-versions.md](engines-and-versions.md) |
| `raul report` | [bug-report.md](bug-report.md) |
| `raul run` | [launch-and-run.md](launch-and-run.md) |
| `raul saves` | [saves.md](saves.md) |
| `raul settings` | [game-settings.md](game-settings.md) |
| `raul setup` | [setup-pipeline.md](setup-pipeline.md) |
| `raul sort` | [load-order-sorting.md](load-order-sorting.md) |
| `raul tools` | [pinned-tools.md](pinned-tools.md) |
| `raul ttw` | [ttw-install.md](ttw-install.md) |
| `raul update` | [self-update.md](self-update.md) |
| `raul verify` | [verify-install.md](verify-install.md) |
| `raul version` | this page: the version, whether it is a development build, and its commit |

A build with the feature `lab`, for work on this repository, also has `raul lab` ([lab.md](lab.md)). No release has it.

`raul schema` prints the JSON Schemas of the jobs, and `raul mcp` serves them to an assistant, except those that
are for the person only, such as `logs`, `account` and `update` ([raul-mcp.md](raul-mcp.md)). Of the commands planned in
section 8.5 of [PLAN.md](../PLAN.md), `game get`, `game verify` and `compat` are not in the new program.
The old programs are there until they are deleted.

## How to use it

```sh
raul game find                             # the folders of the settings and the usual places
raul game find --path /path/to/nv-copy     # only this folder: one line per install: folder, game, version
raul game find --path /path/to/nv-copy --json   # the same as JSON; --json works on every job
raul schema game_find                      # the request and outcome schemas of one job
raul mcp                                   # the tool server for an assistant, on standard input and output
raul doctor                                # check the current Instance; exit 1 when a finding counts
raul doctor --mo2 /path/to/mo2             # check a Mod Organizer 2 folder before you import it
raul sort --dry-run                        # show how the Load order would be sorted
raul verify --instance default             # confirm an Instance; exit 3 when it is not confirmed
raul play --profile Made-Up --dry-run     # show how the game would be started
raul play --stop                          # end the games that Raul started, from another terminal
raul run "Mod Editor"                     # start a program on the merged Mods
raul config list                          # the game folders and the Instances
raul version --json                       # {"raul", "development", "commit"}; `raul --version` prints one line
raul-legacy --help                        # the Toolbox's own commands
raul-legacy mods list --instance ~/inst   # any other command is run by the nvmod command line in the same process
raul-legacy nvmod-help                    # the list of those commands
```

## What happens

- The command tree of the new program is built when it starts, from the specs of the registered jobs: `raul --help` and
  `raul game find --help` are generated from them, so a job cannot lack its help.
- `raul doctor` and `raul verify` run the job of `nvmod-api` that `nvmod doctor` and `nvmod verify` run, so they find the same
  things; see [doctor.md](doctor.md) and [verify-install.md](verify-install.md). `raul-legacy doctor|verify|detect` and
  `nvmod doctor|verify` are unchanged and are now duplicates of the new commands.
- A command that changes something first shows its plan: a line for each change. Then it asks `Go on? [y/N]`, and only
  `y` or `yes` goes on. `--yes` does not ask, and `--dry-run` stops at the plan. When nobody can answer, as in a script, the
  command refuses (exit 2) and names these two options.
- Before a command changes the lists of a Profile, Raul makes a backup of them when the last one is too old, and the plan says
  so ([backups.md](backups.md)). `raul config set backup.automatic off` turns that off.
- Such a command holds the lock of the Instance, the same one that `nvmod` and the running game take. When something else changed
  the Instance between the plan and the answer, nothing is done and it says so.
- `--dry-run` takes no lock, so it works while the game runs.
- When standard error is a terminal, one line there shows how far the work is. It is never part of standard output, and it
  stays away when `--log-level` shows the log in the same place.
- Ctrl-C asks the command to stop at its next safe point (exit 4). On Linux and macOS, SIGTERM and SIGHUP do the same. A second
  Ctrl-C ends the program at once, also with exit 4, and says that work may be left half done. A tool that it has started still
  gets the rest of its 5 seconds to end. The lock file and the journal of the
  Instance stay as they are: the next command takes the lock over, and an undo puts back what was half changed.
- Each run leaves a [log](run-logs.md). `--log-level <level>` says how much of it to show as well.
- The settings (`config.toml`, which `raul config` shows and changes) give the game folders and the Instances. The Instance
  under `storage.root` is always there, by the name `default`. More of them go in a list, which has no command yet;
  `raul config set instance <name>` chooses the current one:

  ```toml
  [instances]
  current = "modded"

  [instances.folders]
  modded = "/games/modded"
  ```

  A command works on the Instance that `--instance <name>` names, else on the current one. Which Profile is active is in the
  Instance's own file, and `--profile <name>` names another one.
- One set of exit codes, the same as the nvmod commands: 0 done, 1 a problem found, 2 refused, 3 verification failed,
  4 the job failed (also an internal error or a cancel), 5 the command line was not understood. `--help` and `--version`
  exit 0. The old new-program code 2 for a command line it did not understand is now 5.
- With `--json`, the outcome is printed as JSON on standard output; a failure is `{"error":{"kind","summary"}}` on
  standard error. The shape is the schema `raul schema <job>` prints.
- `raul-legacy` handles its own commands (`setup`, `detect`, `space`, `config`, `update`, `ttw`, `lod`, `display`, `game`,
  `addons`, `modlist`, `stable`, `versions`, `engine`, `loot`, `nexus`, `support-bundle`, `report`, `target`, `run`,
  `sort`, `bench`, `scene`, `stability`). Every other word goes to the nvmod commands. `raul-legacy <command> --help` prints
  the one help page of the Toolbox. Exit codes are those of nvmod: 0, 1 problems found, 2 refused, 3 verification,
  4 step failed, 5 usage.
- `raul-legacy install-nv-rs` is gone and exits 5 with a message that says what replaces it (`target nv-rs`).
- `raul-legacy scene`, `stability` and `bench game` print `not available in this build` and exit 4: they need the scene
  library of the engine, which is not in this repository, and the cargo feature `scene` cannot be turned on yet.
- `raul-legacy bench [--quick]` times a load-order sort, plugin reading and a mod install on synthetic fixtures and writes
  `bench.json` and `bench.md`; `bench compare` marks slower cases as warnings, never failures.

## Limits and known faults

- The program name differs: the old commands are `raul-legacy ...` until the two lines merge. The window of the old
  Toolbox drives this command line.
- No store sign-in, no ownership record command and no engine start exist in the new program.
- The LOD case of the synthetic benchmark stays skipped until a synthetic plan fixture exists.

## Where it lives

- Component page: [raul](../components/raul.md).
- Crates: [`raul`](../../crates/raul/), [`raul-cli`](../../crates/raul-cli/), [`raul-cli-legacy`](../../crates/raul-cli-legacy/),
  [`raul-core`](../../crates/raul-core/), [`raul-bench`](../../crates/raul-bench/).
- Related pages: [game-discovery.md](game-discovery.md), [setup-pipeline.md](setup-pipeline.md), [launch-and-run.md](launch-and-run.md).
- Crates of the registry: [`raul-job`](../../crates/raul-job/) (what a job is), [`raul-jobs`](../../crates/raul-jobs/) (the jobs and the runner of the window), [`raul-mcp`](../../crates/raul-mcp/) (the tool server).
- Tests: tests in `crates/raul-cli/src/` (in process), `crates/raul/tests/program.rs` (runs of the program) and `crates/raul/src/`; `crates/raul-cli-legacy/tests/` (cli, run, scene, ...).
