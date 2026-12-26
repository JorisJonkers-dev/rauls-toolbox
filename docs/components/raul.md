# raul

The Raul app: the program with its command line and tool server, the jobs behind them, and the engines that it can start. The window over the same jobs is `apps/raul-desktop/` ([its page](../features/desktop-window.md)), with the front end [raul-ui](raul-ui.md). A crate comes with its first caller; the other names in section 8.3 of [docs/PLAN.md](../PLAN.md) are reserved, not created. Raul may depend on every component below it; `cargo xtask deps` checks it.

## Commands

`raul` (crate `raul-cli`) builds its command tree from the job registry (`raul-jobs`). [All commands](../features/raul-commands.md) are
on one page. `raul schema` and `raul mcp` are commands of their own and no jobs. The old program `raul-legacy` is left for what only it can do, which is
to play and to measure the engine nv-rs. See [docs/PLAN.md](../PLAN.md) section 8.5 and
[ADR 0056](../adr/0056-one-interface-raul.md).

## The registry and how to add a job

A job is a request type, an outcome type, a function with progress and cancel, and a spec. The command line, the tool server and the
window runner all take the job from the registry; none of them has a list of its own.

1. Write the work as a function `(Request, &mut dyn ProgressSink, &CancelToken) -> Outcome<Out, Failure>` in the crate that owns it
   (`nvbase-jobs` types). Request and Out derive `Serialize`, `Deserialize` and `JsonSchema`; every field has a doc line.
2. In `raul-jobs`, open the file of the family, such as `src/mods.rs` for `raul mods`, and add `JobSpec::of::<Request, Out>(path, summary, help, page)`: set `.tool_set()`, `.changes(true)` when the job
   changes anything, `.path_param("name")` for a parameter that names a file (never offered to an assistant),
   `.positional("name")` for a value that a person types without the name of the option, then `.finish()`.
3. Wrap it in `Entry::new(spec, run, text, verdict)`: how the outcome prints as text, and whether it is clean, a problem or unverified. A
   job that changes an Instance is made with `on_instance` instead (below). `carry` in `src/nvmod.rs` runs a job of `nvmod-api`
   and brings its progress, its cancel, its error and its result over.
4. Add it to what `family` in that file returns. The summaries of the groups are there already, and a group without a job shows nowhere.
   A command may be a job and a group at once, such as `sort` next to `sort check`. A duplicate name or path is refused.
5. Write the page in `docs/features/` that the spec names, with the command in it, and run `cargo xtask features`.
6. Test the function and the text in the crate; the registry test checks help, page and schemas for every job.

## The job environment

`raul_jobs::Env` is what the jobs know about this machine: the settings file and any problem reading it, the game folders of
the settings, the usual places to look for the game (`Places`), the known Instances by name, and which one is current.
`raul_jobs::load_env()` builds it from the settings file (`config_file.rs`, the one edge file of the crate); the
resolution of a name to a folder (`Env::resolve_instance`) is pure and tested alone. Which Profile is active is in the Instance's own
file, so a job passes the name of a Profile on as it is. A job takes names; the folder comes from the `Env`. A parameter that
names a path is for the command line and the window only (`.path_param`). `raul_cli::run_with(args, &env)` runs with an `Env` made by a test.

What a job does through another crate is a seam in `Env`: the lock of an Instance, the start of a program, the network and the
free space of a folder. `crates/raul/src/seams.rs` puts the real ones in, together with the folder of Raul's data and the store
of the pinned tools. A job says what is missing when a program left one out.

`NewInstance` adds an Instance to the settings and makes it the current one. It plans, writes and undoes, and changes single lines
of the file, so the player's comments stay. Write it after the
Instance is made: a program that is killed in between then leaves no name without an Instance. An `Env` does not change: a program that goes on after that loads it again.

## Jobs that change things: plan, then apply

A job that changes anything is a `ChangingEntry` (in `raul-job`) and has two functions instead of one:

1. `plan(&Request, progress, cancel) -> Outcome<Planned<P>, Failure>` reads and lists the changes as lines, and any state the
   apply needs (`P`). It changes nothing. The registry wraps the result in a `Plan { job, request, changes, data, token }`;
   the token is the SHA-256 of the four others.
2. `apply(Request, P, progress, cancel) -> Outcome<Out, Failure>` does the changes. `Job::apply` refuses a plan made for
   another job and a plan whose token does not match its content ("the plan was changed after it was made; make it again").

A job that changes something and has no plan says why in its spec (`.no_plan(reason)`); without that the registry refuses it.

`on_instance(env, spec, plan, apply, text, verdict)` makes such a job for an Instance, which the parameter `instance` names. The apply takes
the lock of the Instance. The plan only reads and takes none, so it is never in the way of another command; it is refused when somebody has the Instance before it or after it.
Before the apply it plans again under the lock and refuses when the answer is another one, which also catches a plan that had read half of a change. So the lines and the
data of a plan say everything it depends on and nothing that differs by itself, such as the time.

The command line shows the plan, asks, and applies it. `--yes` does not ask, and `--dry-run` prints the plan and stops. The command
tree adds both to every job that has a plan; a request type may not have a parameter with one of these names. The runner of the
window plans with one call and applies with another. In the player's set the tool server lists only the plan of such a job, as the
read-only tool `<name>_plan` (`plan_tool_name`), and refuses the job itself; the set of the lab offers both. `spec.report(true)` marks a job whose text is a
report: it is printed on standard output also when the verdict is a problem or unverified. The
smallest one to read is the fake job in the tests of `raul-job`.

## The run log and a stop

`raul` starts the [run log](../features/run-logs.md) before the command and names it after the command, never after a value. Ctrl-C cancels
the token of the command, and the job stops at its next safe point. A second Ctrl-C ends the program where it is: the lock file and
the journal of the Instance stay, so the next command takes the lock over and an undo works. Signals within 300 ms count as one. When
a job has started a program through the seam, `raul` waits until that has ended, so that nothing writes on after the lock is free.

## Crates of the registry

| Crate | Role | Does |
| --- | --- | --- |
| [`raul-job`](../../crates/raul-job/) | domain | The job spec, the job trait, the one parser of arguments, the exit codes and the printing. No input or output. |
| [`raul-jobs`](../../crates/raul-jobs/) | service | The registered jobs and the runner API for the window. |
| [`raul-mcp`](../../crates/raul-mcp/) | driver | The tool server of the registry. |

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`raul`](../../crates/raul/) | app | The Raul program. |
| [`raul-cli`](../../crates/raul-cli/) | driver | The command line of Raul. |
| [`raul-engine`](../../crates/raul-engine/) | domain | One trait for every engine that Raul can start, its errors in words for a player, and the reading of an engine's event stream. |
| [`raul-engine-nvengine`](../../crates/raul-engine-nvengine/) | adapter | Starts an engine program that speaks `nvplay-contract`, and stops it so that the game can save. |
| [`raul-runner`](../../crates/raul-runner/) | service | The one subprocess runner of the Toolbox: argument vector, timeout, output cap, scrubbed environment, streaming mode. The timeout and the grace period of a stop are decided by pure rules (`watch`) that read a `Monotonic` clock, so tests move time themselves. |
| [`raul-store`](../../crates/raul-store/) | service | Signing in to a store that sold the game, checking again and signing out, over the seam `GameStore`. |
| [`raul-store-steam`](../../crates/raul-store-steam/) | adapter | Steam behind that seam. |
| [`raul-store-gog`](../../crates/raul-store-gog/) | adapter | GOG behind that seam. |
| [`raul-store-testkit`](../../crates/raul-store-testkit/) | testkit | A made-up store and a made-up player who signs in to it. |
| [`raul-modlist`](../../crates/raul-modlist/) | service | Mod lists: the raul-modlist/1 format, its parser, validation, export, the picks of asset groups a list carries and the install plan. |
| [`raul-drivers`](../../crates/raul-drivers/) | seeded | The drivers of the TTW and LOD components, the add-ons and the LOD settings. |
| [`raul-bench`](../../crates/raul-bench/) | seeded | The suite of `raul-legacy bench`: load-order sort, plugin reading and a mod install timed on synthetic fixtures. |
| [`raul-core`](../../crates/raul-core/) | seeded | Orchestration of Raul: the setup pipeline and its journal, the pinned masterlist, engine builds, saved versions, update and self-update. Tokens are not stored in a secret store on Linux in this build (three unmaintained packages behind the Secret Service store); see its README. |
| [`raul-cli-legacy`](../../crates/raul-cli-legacy/) | app | The program `raul-legacy`: it plays, measures and tests nv-rs until `raul play` can start that engine, and refuses every other word with the command of `raul`. `scene`, `stability` and `bench game` wait for the engine's scene library. |
| [`raul-testkit`](../../crates/raul-testkit/) | testkit | The ids of the feature catalogue `catalogue/raul/`, for `covers(...)` in tests. |

## Tests

```
cargo nextest run --locked -p raul -p raul-cli
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).
