# Checking a launch plan with the engine

Summary: ask the engine whether it can start a game from a launch plan, and which plugins or records it would leave out, with `nvengine check`.

A launch plan is the file that tells the engine what the game consists of: the folders with its files, the archives, the
INIs and the plugins in load order. `nvengine check` reads the plan and its plugins as a game would, says what is wrong,
and ends. It opens no window and changes no file of the game.

## State

Partly built. The check of the plan, of the plugins and of [whether you own the game](#do-you-own-the-game) works. Two
things are missing:

- **The engine starts no game yet.** `nvengine play` asks everything that `check` asks, and then says that it cannot start
  one, with exit code 1.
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
{"event":"log","level":"error","message":"nobody has checked yet that you own the game. Sign in with Raul to the store where you bought it: `raul account login --steam` or `raul account login --gog`"}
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
4. It asks [whether you own the game](#do-you-own-the-game). That comes after the steps before it, so nobody sends you to
   sign in for a plan that has to be made again anyway.
5. It opens the archives, reads the plugins with the record layouts of the game that is played, builds the table of their
   records, and makes the forms of the game. In Tale of Two Wastelands every plugin has the layouts of New Vegas, because
   those of Fallout 3 were converted for it.

| Exit code | Means | What to do |
| --- | --- | --- |
| 2 | The command line or the plan cannot be read, or a value of the plan cannot be right, such as a plugin that is listed twice | Read the message. Only a wrong command line gives no events at all: its message is on standard error. |
| 0 | The game could start | Read the warnings, if there are any |
| 3 | Nobody can say that you own the game | Do what the message says, [below](#do-you-own-the-game) |
| 4 | The plan is stale: it was changed after it was written, or something in it is gone from the disk | Put back what is gone, or have the plan made again by what made it. Changing the plan by hand does not help, because then its digest is wrong. |
| 1 | The game cannot start from these plugins, or the answer could not be written. For `play`: everything is right, and this engine starts no game yet | Read the message |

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

## Do you own the game

The engine starts only for somebody who owns the game on a store that sold it
([ADR 0006](../adr/0006-the-engine-starts-only-after-an-ownership-check.md)). It asks at every start, for `check` and for
`play`. It asks no store itself and has no network: Raul does that ([store-sign-in.md](store-sign-in.md)) and writes the
answer into a record, and the plan names that file in `ownership_record`. `raul play` and the engine judge it by the same
function, so they always say the same.

| The record | Exit code of `check` | What you read | What to do |
| --- | --- | --- | --- |
| counts | 0 | nothing | |
| counts for a week or less | 0 | a warning with the last day | `raul account renew` |
| is not there, or has no check in it | 3 | nobody has checked yet that you own the game | `raul account login --steam` or `--gog` |
| cannot be read | 3 | the last check that you own the game cannot be read | `raul account login --steam` or `--gog` |
| is more than 30 days old | 3 | … is more than 30 days old | `raul account renew` |
| is of another copy of the game | 3 | the check was made for another copy of the game | `raul account renew` |
| is of an account that does not own this game | 3 | the account that was checked does not own the game, and which game | `raul account login` with the right account |
| was seen at a later time than it is now | 3 | the clock of this computer is earlier than at the last start | set the clock right, or `raul account renew` |
| has a time in the future | 3 | the last check that you own the game has a time in the future | the same |
| is there, and the game has no main file | 3 | there is no `FalloutNV.esm` in the game, and where | Look whether the game is whole |

- **No file of the game is opened before the answer is yes**, with one exception: when a check is young enough, the engine
  reads the first 64 KiB of the main file, because that says which copy of the game it is. Otherwise it only looks whether
  the files are there.
- `play` writes the time of the start into the record, so that setting the clock back does not make a check younger. When it
  cannot write there, the game starts all the same, and the run log has the reason. `check` changes nothing.
- A clock may be a day earlier than at the last start. A computer with two systems can be wrong by some hours.

### With a window and without one

`nvengine play` that ends for want of a check opens a window with the reason, what to do, and the commands to copy down, in
the look of the game. Enter, Escape, the button or closing the window ends the engine. The events come first, so a launcher
knows the reason while the window is open; `finished` and the exit code 3 come when it is closed. It stays open until
somebody closes it, so set the variable below where a screen is there and nobody looks at it.

There is no window, only the events and the exit code, which are the same:

- for `nvengine check`, always;
- when the variable `NVENGINE_NO_WINDOW` is set, for example to `1`: for a server, a test or a script;
- on Linux without `DISPLAY`, which every desktop sets;
- without a graphics driver, or when the window cannot be opened. The run log says so.

To see the window without a game, run `mise exec -- cargo run -p nvengine --example ownership_screen` in `engine/`. Behind
the words is a picture of this project from the folder `pictures` beside the program. Without that folder there is only a
plain light.

## Limits and known faults

- `nvengine play` does steps 1 to 4 and starts no game.
- A damaged archive is named in the run log and on standard error only.
- The check says whether a record can be read. It does not say whether the game does the right thing with it.

## Where it lives

- Component page: [nvengine](../components/nvengine.md).
- Crates: [`nvengine`](../../engine/crates/nvengine/) (the program), [`nvengine-loop`](../../engine/crates/nvengine-loop/)
  (reads the plugins), [`nvplay-contract`](../../crates/nvplay-contract/) (the plan, the events, the exit codes, and the
  table of what depends on the game), [`nvplay-ownership`](../../crates/nvplay-ownership/) (what a record means, in Raul
  too).
- Tests: `engine/crates/nvengine/tests/ownership.rs`, `drawn.rs`, `plugins.rs`, `games.rs`, `contract.rs` and `run_log.rs`.
- Tests of other things use a record that allows everything. No release takes it: `cargo xtask deps` fails when a build could.
