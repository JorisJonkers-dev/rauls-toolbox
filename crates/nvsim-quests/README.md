# nvsim-quests

The quests of a game: which run, their stages, objectives and targets, and what a stage starts.

Role: `domain`. No file, no clock, no process. The rules are in [stages-and-objectives](../../specs/quests/stages-and-objectives.md), and what players share is in [co-op](../../docs/design/co-op.md#what-is-shared-d38). The code names the claim that it follows.

| File or folder | Holds |
| --- | --- |
| `src/forms/quest.rs` | `Quest`: what a plugin says, with the stages, their entries, the objectives and the texts |
| `src/progress.rs` | `Progress`: what play made of a quest: its marks, the stages that were reached, and its objectives |
| `src/stores/progress.rs` | How far every quest is, with `set_stage`, `mark_quest` and `mark_objective` |
| `src/stores/waiting.rs` | The stages whose entries nobody has taken yet |
| `src/stores/players.rs` | Who plays |
| `src/stores/scripts.rs` | When the script of each quest runs next, and the delay that play set for it |
| `src/game_mode.rs` | The system `quests.game_mode`: runs the block `GameMode` of the script of every quest that runs, once in its delay |
| `src/results.rs` | The system `quests.results`: takes the entries of the stages that wait, and asks where the objectives lead |
| `src/around.rs` | `Around`: what this domain and [`nvsim-dialogue`](../nvsim-dialogue/README.md) ask of the game around them |
| `src/commands/`, `src/events/`, `src/rows/` | One file for each command, event and row |
| `src/section.rs` | The section `quests` of a save |
| `src/functions/`, `src/bridge.rs` | The bodies of the script functions about quests, and `ScriptQuests`, through which they reach this domain |

## Rules of this domain

- **One set of functions.** Commands and scripts call the three functions in `src/stores/progress.rs`, and so does a code mod. Each looks at everything first and writes after that. A refusal has a reason.
- **A stage is reached once, for all players.** Of two commands that reach it in one tick the second changes nothing, and it is not refused. A quest with the mark for repeated stages does everything again each time.
- **What a stage starts comes later in the same tick.** The stage waits, and the system takes its entries one after the other. It asks the conditions of an entry, says so in an event, runs its script, and sets its marks. Then it asks the next one, so an entry sees what the one before has done.
- **A quest that is completed goes on running** until somebody stops it.
- **A quest that the game has met keeps its marks**, whatever a newer plugin says. A quest that is new in a saved game and starts with the game is started when the save is loaded.
- **Nothing runs for ever.** Stages of a quest that repeats them can set each other 100 deep. A tick takes 1,000 entries, and what is left waits for the next one. At most 10,000 stages wait, and 1,000 of one quest, so that one that floods the others does not stop them. These numbers are choices of this engine.

## Several players

| What happens | For whom |
| --- | --- |
| A stage, its events, what it changes in the world | Once, for all |
| What a script of a quest gives to "the player" | In full to every player who is here: `Script::receives` |
| What it takes from "the player", and the harm that it does | The player whose action led to it, and without one each player: `Script::pays` |
| A condition that asks the player | The acting player. Without one it holds when it does for one of those who are here |
| Something that belongs to the group, such as a quest item | Once, to the group. The function that gives it knows that, and does not use `receives` |

**Who was not there gets nothing.** A reward goes to those who are here in the tick in which the script of the entry runs, and that is not repeated. Who joins later finds the stage reached. Who has left when the entry runs gets nothing, also when he set the stage. The entry then runs as if nobody had set it. A save holds the stages that still wait and who was here, so a game that goes on from a save rewards those same players, and nobody twice.

**Who is here** says the command `player`, which needs the permission `quests.run`. Whoever runs the session sends it when the character of a player comes into the world and when it leaves. After a load the players of the save are still here until a command says otherwise, so whoever loads sends it for each of them again: a machine can have another number then. This store moves out of this crate when the players have a domain of their own.

## Script functions

`GetStage`, `SetStage`, `StartQuest`, `StopQuest`, `SetObjectiveDisplayed`, `SetObjectiveCompleted`, `GetObjectiveDisplayed` and `GetObjectiveCompleted` have their rows in [`vanilla_quests.toml`](../nvdata-script/catalogue/vanilla_quests.toml) and their bodies here. A body asks the capability `quests` of `nvsim-script`, and `ScriptQuests` answers with the functions of `src/stores/progress.rs`, which commands call as well. So a script cannot do what a command could not.

- **A quest, a stage or an objective that is not there stops the script at the call**, with the reason that a command would get. Nothing is changed. That the original does so is a guess: the request `script-quest-functions`.
- **A stage that was reached and a mark that is set already are no fault.** The script goes on.
- **The stage that a script sets has the acting player of the script**, so what the stage gives and takes is for him or from him.

## What a script engine has to join

`Around` is implemented once, where the domains are joined. A test of this crate has one by hand in `src/testing.rs`.

1. **`run`** gets a `Script`. `owner` says which one, as `nvdata_script::unit::UnitOwner` names the scripts of a record: the quest, the stage, and the place among the scripts of that stage. The script engine makes a form of its own from the same record, with the programs in it. It runs the script to its end, in this call.
2. **Every function that means "the player"** asks the context of the call, which gets `Script::who_plays`: a gift goes to `receives()`, a cost to `pays()`. A quest item goes to the group.
3. **The functions about quests** get `ScriptQuests` in their context (`BodyCtx::with_quests`), over the same `Change` as the other bridges. A new one that only reads takes `Progress`: `reached` answers for a single stage, and `is_over()` is the test for a completed quest.
4. **A script of another kind** that sets a stage, such as that of a trap, finds its acting player itself and hands him over. `sender` gives him for a command.
5. **`ask`, `global` and `reach`** are the answers for conditions. A function that nobody knows is `Unanswered::UnknownFunction`. The entry is then passed over, and the event `passed` says why.

The script of the quest itself is here: `src/stores/scripts.rs` keeps when each run falls and the delay that play set, and `QuestScripts` in `src/game_mode.rs` runs the block `GameMode` of every quest that runs, once in its delay, in the phase of the scripts, whether anybody is near or not, and not while the world rests. An engine answers `Around::run_quest_script` and `Around::ticks_per_second` for it, and `set_delay` in `src/stores/scripts.rs` changes the delay for play, as `SetQuestDelay` does when its row is built. When the first run falls and how the delay goes on after a stop or a rest is a `[hypothesis]`: the request `observation:quest-script-delay`.

## What a menu needs to show a journal

Subscribe to `QuestRow`. A quest is on the player's list when `Mark::Listed` is set. `reached` has its stages and `objectives` what was shown or completed, each with the targets whose markers belong on the map now.

No row and no event has a text. The texts are in the form `Quest`, by the same numbers: `name`, `stages[stage][entry].text` and `objectives[number].text`. They are read once when the game starts, and cut at 4,096 bytes, because a mod can make them as long as it likes. The original never shows the text of a stage.

Which quest a player follows on the compass is not here yet. It is a matter of each player, and script functions can read it.

## What a tick costs

A tick with 500 running quests, each with an objective that has two targets with conditions, takes 7 µs. The tick in which all of them reach a stage takes 854 µs. `cargo bench -p nvsim-dialogue --bench tick` measures it, and its [README](../nvsim-dialogue/README.md#what-a-tick-costs) has the other numbers.

## What is a guess

Each stands in one place, so a measurement changes one line.

| Guess | Where | Waits for |
| --- | --- | --- |
| A completed quest goes on running (C7, against C8) | `mark_quest` in `src/stores/progress.rs` | The request `quest-complete-stage` |
| The script of an entry that completes the quest runs (C17, against C16) | `run_results` in `src/results.rs` | The same |
| Every entry whose conditions hold counts, and each is asked after the script of the one before (C19) | `run_results` | The request `quest-stage-items` |
| The entries of a stage that a script sets come after those of this one (C30) | `set_stage`, which puts it last | An observation, not requested yet |
| The two marks of an objective do not touch each other, and the first one that is shown puts the quest on the list (C24) | `mark_objective` | The request `quest-objective-states` |
| The conditions of an entry and of a target are about the player (C29) | `about` in `src/results.rs` | An observation, not requested yet |
| A completed or hidden objective, and one of a quest that does not run, has no markers (C31) | `Objective::has_targets`, `ask_for_targets` | An observation, not requested yet |
| The conditions of targets are asked again once a second | `TARGETS_AFTER` in `src/results.rs` | An observation, not requested yet |
| Failing a quest does not complete it as well. The test for a completed quest gives both (C9) | `mark_quest`, `Progress::is_over` | An observation, not requested yet |
| `GetStage` gives 0 when no stage was set, and a stage or an objective that is not there stops the script | `src/functions/vanilla_quests.rs` | The request `script-quest-functions` |

## What is missing

- The next quest that an entry can name is not read, because no page says what it does.
- Resetting a quest: no page says what it puts back.
- Adding a target to an objective in play and taking one away.
- The script of a quest and its delay.
