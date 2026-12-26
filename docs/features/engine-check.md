# Checking a launch plan with the engine

Summary: ask the engine whether it can start a game from a launch plan, and which plugins or records it would leave out, with `nvengine check`.

A launch plan is the file that tells the engine what the game consists of: the folders with its files, the archives, the
INIs and the plugins in load order. `nvengine check` reads the plan and its plugins as a game would, says what is wrong,
and ends. It opens no window and changes no file of the game.

## State

Partly built. The check of the plan and of the plugins works. Two things are missing:

- **The engine cannot check yet that you own the game.** It never starts a game without that, so a check in which nothing
  is wrong ends with exit code 3 today, and not with 0.
- **No command writes a launch plan for you to keep.** `raul play` on an Instance with this engine makes one, asks the
  engine with this check, and removes the plan again ([launch-and-run.md](launch-and-run.md)). A plan of your own comes
  from code: `LaunchPlan::sealed` in [`nvplay-contract`](../../crates/nvplay-contract/) puts the digest in, which a plan
  needs.

## How to use it

```sh
nvengine check --plan plan.json
```

From this repository, in the folder `engine/`, the program is built with
`mise exec -- cargo build -p nvengine` and is then `target/debug/nvengine`.

A try without a game: make an empty folder `game`, save this next to it as `plan.json`, and run the command in the folder
that holds both. The digest belongs to exactly these values. The other files that it names do not have to be there.

```json
{
  "schema_version": 2,
  "data_folders": ["game"],
  "archives": [],
  "plugins": [],
  "inis": [],
  "saves_folder": "saves",
  "overwrite_folder": "overwrite",
  "setting_overrides": {},
  "text_encoding": "windows-1252",
  "ownership_record": "ownership.json",
  "digest": "sha256:d569c31f4cc30d84b8e8513d3d64333ff9c5d3649a970054ff583763785e4b1d"
}
```

The answer is one JSON object on each line of standard output. The first is `started` and the last `finished`:

```json
{"event":"started","schema_version":2,"verb":"check"}
{"event":"log","level":"error","message":"the engine cannot check ownership of the game yet, so it does not start"}
{"event":"finished","exit_code":3}
```

Rename the folder and run it again, and the message is `game is not there any more`, with exit code 4.

A plan says with `games` which game it is for. Without it the plan is for New Vegas, as every plan from before is:

| `games` | What is played |
| --- | --- |
| left out, or `["new-vegas"]` | Fallout: New Vegas |
| `["fallout3"]` | Fallout 3 |
| `["new-vegas", "fallout3"]` | Tale of Two Wastelands |

Any other list is refused with exit code 2.

## What happens

The check stops at the first of these steps that fails, and names everything that is wrong in that step:

1. It reads the plan, and compares its digest with its values.
2. It looks for the data folders, the archives and the INIs of the plan. The folders for saves and for new files can be
   missing.
3. It looks for the file of each plugin in the data folders.
4. It reads the plugins with the record layouts of the game that is played, builds the table of their records, and makes
   the forms of the game. In Tale of Two Wastelands every plugin has the layouts of New Vegas, because those of Fallout 3
   were converted for it.

| Exit code | Means | What to do |
| --- | --- | --- |
| 2 | The command line or the plan cannot be read, or a value of the plan cannot be right, such as a plugin that is listed twice | Read the message. Only a wrong command line gives no events at all: its message is on standard error. |
| 3 | Nothing stops the game except the ownership check | This is the best result today. Read the warnings, if there are any. |
| 4 | The plan is stale: it was changed after it was written, or something in it is gone from the disk | Put back what is gone, or have the plan made again by what made it. Changing the plan by hand does not help, because then its digest is wrong. |
| 1 | The game cannot start from these plugins, or the answer could not be written | Read the message |

- A **warning** is something wrong inside a plugin. The game would go on without that record or that plugin, so a warning
  does not change the exit code. It names the plugin, and for a record its kind, its form id and the part of it:

  ```json
  {"event":"log","level":"warning","message":"Lamps.esp: the file does not start with a plugin header record; the plugin is left out"}
  ```

- No message has text from inside a plugin in it. It can have a path from the plan, so look at those before you share
  an answer.
- Paths in a plan that are not absolute count from the folder in which you run the command.
- Warnings and errors go to standard error as well, for you to read. `NVMOD_LOG=off` turns that off, and `info`, `debug`
  or `trace` show more. Standard output stays the same.
- Every check leaves a run log on this machine, which `raul logs` shows ([run-logs.md](run-logs.md)).

## Limits and known faults

- `nvengine play` does steps 1 to 3 and then refuses, because of the ownership check.
- Archives are only looked for. A damaged archive is not found.
- The check says whether a record can be read. It does not say whether the game does the right thing with it.

## Where it lives

- Component page: [nvengine](../components/nvengine.md).
- Crates: [`nvengine`](../../engine/crates/nvengine/) (the program), [`nvengine-loop`](../../engine/crates/nvengine-loop/)
  (reads the plugins), [`nvplay-contract`](../../crates/nvplay-contract/) (the plan, the events, the exit codes, and the
  table of what depends on the game).
- Tests: `engine/crates/nvengine/tests/plugins.rs`, `games.rs`, `contract.rs` and `run_log.rs`.
