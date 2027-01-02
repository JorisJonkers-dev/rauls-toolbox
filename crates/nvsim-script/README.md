# nvsim-script

The domain of the scripts: it runs compiled scripts, keeps what their variables and the globals hold, and has the table that binds script functions to their bodies.

Role: `domain`. No file, no clock, no process.

| Item | Purpose |
| --- | --- |
| `vm` | Runs one event of a decoded script over a small `Host`. The rules of the language are one function each in `vm::rules`. |
| `GameMode` | The system that runs the block `GameMode` of the script of every placed reference that is loaded, once in every tick |
| `run_once` | Runs the script of a stage or of a line of dialogue, when the quest or the conversation is there |
| `forms` | What the plugins say: a script with its plan, a global, and which record has which script |
| `stores` | State in play, with the functions that change it: the variables, the globals, how often a script stopped, and where the next tick goes on |
| `commands`, `rows` | `set_global` is what can be asked from outside. The rows show the variables of a reference with their names, and the globals. |
| `ScriptSection` | What a save keeps of all this |
| `Around` | What this crate asks of the game around it: the references, their objects, who plays, and the bridges to the domains. `nvsim-game` answers, so no other domain is named here. |
| `FunctionTable` | Joins the rows of `nvdata-script` to bodies by name or alias, checks every call against its row, and reports where rows, bodies and capabilities do not fit together |
| `Body` | The type of a body: `fn(&mut BodyCtx, &[Value]) -> Result<Value, CallError>` |
| `BodyCtx` | What a body is given: the log, the `Origin` of the call, who plays, and the capabilities that its row names |
| `Players` | Whom a script means by "the player" |
| `capabilities` | One small trait for each capability: `Log`, `Ui`, `Sound`, `World`, `Inventory`, `Quests`, `Light` and `Weather`. `WITH_A_TRAIT` lists them. |
| `ScriptEvent` | What a script did for the player to see or to hear, as an event of the simulation |
| `Recording` | The recording fakes of all capabilities together, for the test of a body |
| `functions` | The bodies whose domain is scripting itself: one module per file of `src/functions/`, found by the build |

This crate never links Bevy and needs no GPU.

## Running a script

`vm::Plan` is a decoded program as a list of steps, and `vm::run` goes through it for one event. Everything else comes from a `Host`: the variables, the globals, the forms that there are, and the functions. It has no clock and no state, and it uses no rounding or other function of the platform, so a run gives the same on every machine.

- **Every rule names its claim.** `vm::rules` has one function for each rule of the language, with the claim of `specs/script/` that it follows. A rule that no page settles says `[hypothesis]` there and names the observation request that waits for a measurement, so a measurement changes one function.
- **A script that cannot go on stops where it is.** `Ran::stop` has the number of the statement and `Why`: a form that is not there, a wrong type, a function without a body, bytes that nobody can read. What it did before stays done.
- **A run is bounded.** `Limits` counts steps and waiting values, and not time. A run has 50,000 steps: every statement is one, and so is every part of an expression and every argument. A script that takes more stops at the same step everywhere.

## What a script keeps

- **Variables belong to a reference.** Each reference with the script has its own. The store has only what is not 0, because every variable starts at 0; a reference without a row has all of them there.
- **Globals belong to the game.** The store has them all. The number of a plugin is only the start; after that the save says what they hold.
- **A save names a variable, and does not count it.** A newer version of a script keeps the variables that it still has, also when their numbers or their types are others. What has no place now stays in the save.
- **A constant global goes back** to the number of its plugin when the player loads a save. A machine that joins a session goes on with the number that the others have.

## The scripts of a tick

- The scripts run in the order of the ids of their references. [`nvsim-game`](../nvsim-game/README.md) says when in a tick. After a tick that was full, that order begins in the middle and goes round.
- **A script that stops is named and not skipped.** It begins again in the next tick. `ScriptEvent::Stopped` says the script, the place, the reason and the count, the first time, the tenth, the hundredth and so on. A script without a program is said once.
- **A tick has room for 100,000 steps** (`STEPS_OF_A_TICK`). The script that is running then goes on to its end. The others wait, and the next tick begins with them, so every script gets its turn. `ScriptEvent::Waits` says when that begins.
- **A tick costs as much as there are scripts near the players**, however many things and scripts there are elsewhere: `crates/nvsim-game/tests/loaded.rs` and `made_in_play.rs` count the forms that it looks at.
- **Only what is loaded runs.** That is so by the claims C9 and C12 of `specs/script/language-script-types-and-blocks.md`, also for what is switched off. This crate knows no cells, so whoever makes the system gives those that are loaded: `GameMode::of_loaded`. In the game they are near a player, and [`nvsim-game`](../nvsim-game/README.md#the-scripts) keeps a list of them for every cell. A script far away keeps its variables, and goes on with them when somebody comes. `GameMode::new` is for a world of one place, such as that of the playground, in which everything is loaded.
- **What is in an inventory runs nothing yet.** By claim C9 it counts as loaded when its container is. Here it is a number in a list, which has neither an id nor variables of its own. When somebody drops it, it is a new reference, and its script begins anew.

## The scripts of a stage and of a line

`run_once` runs a script that stands in the record of a quest or of a line of dialogue. It is a script without a block, and it runs once from its first statement to its last, with the limits of any other. Where it stops goes back to whoever let it run, and the quest or the conversation says it in its own event. The variables that it declares itself are gone at its end; that is a `[hypothesis]`.

Such a script calls no other. One that sets a stage puts the scripts of that stage behind itself: [`nvsim-quests`](../nvsim-quests/README.md) says how many follow in one tick.

## What the scripts of a tick cost

From `cargo bench -p nvsim-script --bench tick`, on a desktop with an 8-core x86-64 processor. A tick at 60 per second is 16,667 µs.

| A game with 1,000 scripted references near a player | A tick, middle of 300 |
| --- | --- |
| A small script: it counts, decides in three arms, and uses a global and a variable of another reference | 1.1 ms |
| The same among 100,000 references without a script | 1.3 ms |
| The same with 100,000 more scripts far from every player | 1.3 ms |
| 20 times as long, so that the tick is full at 100,000 steps | 3.9 ms |

## How to add the next thing

- **A body for a script function**: a row in the catalogue and one file in `src/functions/` of the crate of its domain. [docs/extension-points.md](../../docs/extension-points.md) has the steps. `BodyCtx::reference` gives the reference that it is called on. A body that changes the game does it through a capability, whose bridge calls the function that the command of that domain calls.
- **A block type**: its code goes next to `GAME_MODE` in `src/vm/rules.rs`, with the page or the observation that gives it. `vm::run` takes the code as its event, so the interpreter stays as it is. Then something has to say when the block runs. One that runs in every tick is a system like `src/game_mode.rs`. One that answers an event, such as a hit, runs where that event is handled, with `Change::for_script` and the same `Host`. When the block names what it waits for, its parameters are in `Block::params` of the decoder; `Plan` drops them today and has to keep them.
- **A kind of script**: a quest script or an effect script. The type of record that has it is in the list of `src/forms/holder.rs`; quests are there already, for the scripts that use their variables. Then it needs a system that knows when it runs, and what its variables belong to: `stores::variables` takes any form as the owner. Take a claim of `specs/script/language-script-types-and-blocks.md` for each of these.
- **A rule of the language**: one function in `src/vm/rules.rs`, with its claim.

`cargo fmt` does not find the files of `src/functions/`, `src/forms/`, `src/stores/`, `src/commands/` and `src/rows/`, because only generated code declares them. Format one with `rustfmt --edition 2024 <file>`.

## Tests

A test makes its scripts by code, with `Script` of [`nvsim-testkit`](../nvsim-testkit/README.md): the variables by name, the statements one by one, and the record of a plugin at the end. No test holds the bytes of a script of the game.

| Where | Tests |
| --- | --- |
| `src/vm/tests.rs` | The language, over a host of a few maps |
| `src/section.rs`, `src/game_mode.rs` | The save, and the scripts of a tick, over a made-up world |
| `crates/nvsim-game/tests/made_in_play.rs` | The order of the scripts while things are made, moved, switched off and taken, and how many forms a tick looks at |
| `crates/nvsim-game/tests/loaded.rs` | Which scripts run while players and things come, go, are carried and go through doors |
| `crates/nvsim-game/tests/scripts.rs` | Whole games: the hash after every tick with and without a save, committed hashes, and scripts that cannot go on |

## Capabilities

A body reaches the outside only through its `BodyCtx`. Its row says in `needs` which capabilities that are, in the words of [nvdata-script](../nvdata-script#the-needs-and-effect-fields).

| Capability | A body can | The bridge |
| --- | --- | --- |
| `log` | Write a line for the developer. Every body has it, whether its row names it or not. | Comes with the program that runs scripts |
| `ui` | Show a message to some of the players | `EventUi` writes a `ScriptEvent` into the event log |
| `sound` | Play a sound that ends by itself | `EventSound` does the same |
| `world` | Put a reference somewhere, and ask for the way from one reference to another | In `nvsim-game`. It calls the function of `nvsim-world` that a command calls, and that function says what happened. |
| `inventory` | Ask how many of a thing somebody holds, give things and take them, with a message for the player or without | `ScriptInventory` in [`nvsim-items`](../nvsim-items/README.md#script-functions), in the same way |
| `quests` | Ask and set the stages and the objectives of a quest, start it and stop it | `ScriptQuests` in [`nvsim-quests`](../nvsim-quests/README.md#script-functions), in the same way |
| `light` | Ask and set the numbers and the marks of a room, a template of light and a lamp, whom a room and a template follow, and how far a placed lamp shines | `ScriptLight` in [`nvsim-light`](../nvsim-light/README.md#script-functions), in the same way |
| `weather` | Ask and set the weather, the climate and the wind where the script runs, and what weathers, climates and regions say | `ScriptWeather` in [`nvsim-weather`](../nvsim-weather/README.md#script-functions), in the same way |

- **What is missing is found when the table is built.** `FunctionTable::new` is told what the program offers. A row with a body that needs more is a `NeedsNotOffered` in `problems()`. It does not count as built, and a call of it returns an error before the body runs.
- **A body gets what its row names and nothing else.** When it asks for more, it gets `CallError::NotNamed`, also where the capability is there. So a word that is missing in `needs` shows in the first test that calls the body through the table.
- **A script asks nothing of the engine.** The bridges write an event, with the script as its origin and in the order in which it happened, and the engine reads the event log. So a server without a window has the same bridges as the game.
- **What a body did before it failed stays done.** Nothing takes its events or its changes back, so a body checks its arguments first.
- Nobody reads the lines of `log` yet when a game runs.
- That a sound is a form is a `[hypothesis]`. No row with a body takes one yet.
- The event of a message names the players who see it. They are those who get what the script gives. Nobody shows it yet.

Every capability is one file in `src/capabilities/`, with its trait, a null fake that does nothing, a recording fake and its one bridge. To add one: write the file, give `BodyCtx` a `with_…` and a way to ask for it, and add the word to `WITH_A_TRAIT`. The compiler asks for the word in `BodyCtx::has`. A method is added to a trait together with the first body that needs it and the spec that describes it.

The other words of `needs` have no trait yet. A row may name them, and only its body has to wait. The capabilities that change the game are functions of a domain. They get their trait here and its implementation in the crate of the domain.

## The player of a script

A script knows one player, and a game can have several. No body of a function asks how many there are. A script names the player as a form that is built into the game and that nobody in the world has (`is_the_player`). `BodyCtx::who_gets` says to whom a gift for a form goes, and `BodyCtx::who_pays` from whom something is taken and who is asked. For every other form both give that form.

| The script | A gift goes to | A cost, a harm and a question go to |
| --- | --- | --- |
| Belongs to a quest or a conversation (`Players::of_a_quest`) | Everyone who is here | The player whose action led to it. Without one, each who is here |
| Any other, with a player whose action led to it (`Players::new`) | That player | That player |
| Any other, that nobody caused, such as the block `GameMode` | Everyone who is here | Each who is here |

These are P9 and P17 of [docs/design](../../docs/design/README.md) and [co-op.md](../../docs/design/co-op.md). With nobody here, a gift goes to nobody and that is no fault of the script.

## Rows that are not built

Most rows come from documentation and have no body. Such a row does not say `built = true`, and the table leaves it alone: it is no problem, and a call of it returns `CallError::NoBody`. `problems()` reports the two ways a row and its body can disagree: a row that says `built` and has no body, and a body for a row that does not say it. `is_built` is true only when both agree and the program offers what the row needs, and only then does a call run the body: a body for a row that does not say `built` is not run, and the call returns `CallError::NotBuilt`.

## State

The interpreter, the stores, the save, the table and the bridges are real. The bodies here are `GetDistance`, `ShowMessage` and a synthetic example. Those about quests are in `nvsim-quests`, those about things in `nvsim-items`, those about light in `nvsim-light`, and those about the weather in `nvsim-weather`.

- **A real script stops at the first function without a body.** 270 functions of the game have the number that compiled scripts call them by, and 16 of these have a body.
- **What the number at the end of a message does is not known.** The interpreter leaves it out. It gives the values of a message to the body one by one, behind the message.
- **Some rules in `vm::rules` are a `[hypothesis]`.** Each names the request in [specs/observations](../../specs/observations) that settles it.
- **`GetDistance` between two inner cells** gives the largest number of 32 bits. The page of its twin says that, and the request `script-quest-functions` asks for the function itself.
- **`Enable` and `Disable` switch at once.** What they are told about fading goes nowhere yet, because the picture has no fading.
- Effect scripts do not run, and neither does any other block type. The script of a quest runs in [`nvsim-game`](../nvsim-game/README.md), once in its delay while the quest runs.
- The script extender's loops, arrays, strings and expressions are not here. A script that has them stops there.
