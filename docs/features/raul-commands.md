# The Raul program and its commands

Summary: the commands of `raul`, the player's one program, and how they behave alike; and the small program that still drives the engine nv-rs.

`raul` is the player's one program. A second, small program, `raul-legacy`, plays and measures the engine nv-rs until
`raul play` can start that engine.

## State

Partly built. `raul` is built from a registry of jobs ([ADR 0056](../adr/0056-one-interface-raul.md)). These work:

| Command | Page |
| --- | --- |
| `raul account` | [store-sign-in.md](store-sign-in.md), [nexus-key.md](nexus-key.md) |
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
section 8.5 of [PLAN.md](../PLAN.md), `game get`, `game verify` and `compat` are not there yet.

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
raul-legacy run game --instance ~/inst    # play a Profile whose engine is nv-rs, on nv-rs
raul-legacy bench --quick                 # time a sort, the reading of plugins and a mod install
```

## What happens

- The command tree is built when it starts, from the specs of the registered jobs: `raul --help` and
  `raul game find --help` are generated from them, so a job cannot lack its help.
- A command that changes something first shows its plan: a line for each change. Then it asks `Go on? [y/N]`, and only
  `y` or `yes` goes on. `--yes` does not ask, and `--dry-run` stops at the plan. When nobody can answer, as in a script, the
  command refuses (exit 2) and names these two options.
- Before a command changes the lists of a Profile, Raul makes a backup of them when the last one is too old, and the plan says
  so ([backups.md](backups.md)). `raul config set backup.automatic off` turns that off.
- Such a command holds the lock of the Instance while it changes something, the same one that the running game takes.
  When something else changed the Instance between the plan and the answer, or while the plan was made, nothing is done
  and it says so.
- A plan takes no lock, so it is never in the way of another command. A command that is to change something is refused before
  the question when the Instance is in use; `--dry-run` is not, so it works while the game runs.
- When standard error is a terminal, one line there shows how far the work is. It is never part of standard output, and it
  stays away when `--log-level` shows the log in the same place.
- Ctrl-C asks the command to stop at its next safe point (exit 4). On Linux and macOS, SIGTERM and SIGHUP do the same. A second
  Ctrl-C ends the program at once, also with exit 4, and says that work may be left half done. A tool that it has started still
  gets the rest of its 5 seconds to end. The lock file and the journal of the
  Instance stay as they are: the next command takes the lock over, and an undo puts back what was half changed.
- Each run leaves a [log](run-logs.md). `--log-level <level>` says how much of it to show as well.
- The settings (`config.toml`, which `raul config` shows and changes) give the game folders and the Instances. The Instance
  under `storage.root`, when that is set, has the name `default`. The others are in a list. `raul setup`, `raul instance init`
  and `raul instance import-mo2` add a new one with `--instance <name> --folder <folder>`, and make it the current one;
  `raul config set instance <name>` chooses another:

  ```toml
  [instances]
  current = "modded"

  [instances.folders]
  modded = "/games/modded"
  ```

  A command works on the Instance that `--instance <name>` names, else on the current one. Which Profile is active is in the
  Instance's own file, and `--profile <name>` names another one.
- One set of exit codes: 0 done, 1 a problem found, 2 refused, 3 verification failed,
  4 the job failed (also an internal error or a cancel), 5 the command line was not understood. `--help` and `--version`
  exit 0.
- With `--json`, the outcome is printed as JSON on standard output; a failure is `{"error":{"kind","summary"}}` on
  standard error. The shape is the schema `raul schema <job>` prints.
- A refusal that another command solves ends with that command, with its options and quoted for your shell, so that you can paste it.
  With `--json` the error has it as `first`: the job and its request.
- `raul-legacy` has `run`, `bench`, `scene` and `stability`. It refuses every other command of the old Toolbox (exit 2) and
  names the command of `raul` that does the same. `raul engine use nv-rs` chooses the engine that `raul-legacy run` starts.
- `raul-legacy scene`, `stability` and `bench game` print `not available in this build` and exit 4: they need the scene
  library of the engine, which is not in this repository, and the cargo feature `scene` cannot be turned on yet.
- `raul-legacy bench [--quick]` times a load-order sort, plugin reading and a mod install on synthetic fixtures and writes
  `bench.json` and `bench.md`; `bench compare` marks slower cases as warnings, never failures.

## Limits and known faults

- `raul play` starts the original game. It refuses the engines `nvengine` and `nv-rs` for now, and says why.
- Signing in to a store is not tried with a real account yet, and the engine does not look at the record.
- The LOD case of the synthetic benchmark stays skipped until a synthetic plan fixture exists.

## Where it lives

- Component page: [raul](../components/raul.md).
- Crates: [`raul`](../../crates/raul/), [`raul-cli`](../../crates/raul-cli/), [`raul-cli-legacy`](../../crates/raul-cli-legacy/),
  [`raul-core`](../../crates/raul-core/), [`raul-bench`](../../crates/raul-bench/).
- Related pages: [game-discovery.md](game-discovery.md), [setup-pipeline.md](setup-pipeline.md), [launch-and-run.md](launch-and-run.md).
- Crates of the registry: [`raul-job`](../../crates/raul-job/) (what a job is), [`raul-jobs`](../../crates/raul-jobs/) (the jobs and the runner of the window), [`raul-mcp`](../../crates/raul-mcp/) (the tool server).
- Tests: tests in `crates/raul-cli/src/` (in process), `crates/raul/tests/program.rs` (runs of the program) and `crates/raul/src/`; `crates/raul-cli-legacy/tests/` (cli, run, scene, ...).
