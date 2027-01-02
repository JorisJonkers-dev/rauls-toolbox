# nvsim-game

The domains of the simulation joined into one, and how it starts from the plugins of a game. Everything that runs the simulation starts it here: the engine, a server without a window, and the lab.

Role: `domain`. No file, no clock, no process. The crate holds registrations and no rule of the game; it reads the settings from which the domains get theirs. The design is in [engine-extension.md](../../docs/design/engine-extension.md).

| Item | Is |
| --- | --- |
| `Command`, `Event` | One enum of the commands of every domain, and one of the events. The build joins them from the files in `src/domains/` |
| `Setup` | What a simulation starts from: the load order, the records of its plugins and their layouts, the order of the code mods, and the `Grants` of every source of commands. Without a grant nobody may do anything, not even the player |
| `Simulation` | The simulation of a game. `start` gives it with the list of the records that gave no form, `start_as` does so for a real game with its `GameTable`, and `start_on` for a made-up world that begins on a day of its own. `start_with` does the same with the script functions of the caller. `with_models` tells it where the model files are, so that things hold. `sim` and `sim_mut` give the `SimLoop`, which takes commands, makes ticks and shows the world. `save` gives a `SaveFile`, and `load` goes on from one |
| `Loader`, `Loaded` | `Simulation::loader` works out the state of a save, also on another thread while the game goes on, and `Simulation::take_up` goes on from it. `load` is both in one |
| `GameTable` | What somebody has to know of a game beside its plugins: the first day, what the values of a person are called, and the settings that no plugin holds |
| `GameRules` | The rules in which the games differ, made once from the plugins and the table: see [below](#the-rules-of-a-game) |
| `used_settings` | The names of the settings that a rule follows from, for whoever keeps such a table |
| `Models`, `ModelLeftOut` | The solid shapes of the models, each read once, and what of them was left out |
| `MoverOf` | How the next tick would move a body, from `Simulation::mover_of`: the ground, the rules and the length of the tick, for a program that shows a body before the simulation has moved it |
| `Roofs` | What stands around a place, seen from above, from `Simulation::roofs_around`: for a program that draws rain, which ends on it |
| `Walls` | What stops light around a place, from `Simulation::walls_around`: for a program that draws the light of a lamp, which ends on a wall. It has the floor where people walk too. Asking opens no file: when nobody has read a model yet, it gives `UnreadModels`, which another thread reads |
| `LoadReport` | What a load says: the sections that were damaged and left out, the plugins that are missing with the number of their forms that sleep, the sections that no part of this program knows, the forms that play changed and their plugins have changed too, and the version that a section was brought up from |

## The rules of a game

New Vegas and Fallout 3 differ mostly in the settings of their plugins (`GMST`). `src/settings.rs` reads them, for all domains and once, when a game starts. No domain reads one itself. A domain says which settings its rules follow from and which numbers it can use, and `GameRules` hands it the numbers.

- **The name says which setting a record is**, and its first letter the type. Capitals do not count, and the id does not either: many of these records can have the id 0.
- **The last plugin counts**, and a plugin always wins over the `GameTable`, which only fills in what no plugin holds.
- **A value that no rule can use is left out**, with a line among the problems of the start that names the plugin and the setting. Then the value before it counts.
- **A setting that nobody knows leaves its rule out.** No cell expires by its hours then, and a value that follows from it has no number.
- **A setting that no rule follows from costs nothing** but a look at its name.

The rules are in no save and are sent to nobody. They follow from the plugins, which are the same on every machine of a session, and they are part of the hash of the state, so two machines that differ in one find out at once. A game that goes on from a save has the rules of the plugins that are there now, also for what was begun before: a cell that was left 30 hours ago has expired when a mod says 24 hours now. `tests/rules.rs` has all of this.

## Saving

A save is a copy of the state at the end of a tick, so the game can go on while it is written. A game that is saved, loaded and played on has the same hash after every tick as one that was never saved, also when commands were waiting.

A load reads every section into a new state and puts it in place last. When one section cannot be read, the error names it and the game is as it was. The plugins can have another order than in the save. What has no place now is kept as it is and goes into every later save: the state of a form whose plugin is missing, and a section that no domain of this program owns.

In a game with a million references that takes more than a second, nearly all of it in the `Loader`. A save takes as long as there are things that play has changed.

A save from before a part was joined loads: a section that it does not have starts as in a new game, and one with an older layout is brought up. `tests/old_save.rs` has one of an older program, which is never written again.

The `LoadReport` names what did not fit, for the load screen, and `lines` gives it as text for a log. A form of a missing plugin counts when something that sleeps names it: a reference of that plugin that was moved, or the object of one that was made in play. So a plugin with the number 0 is missing and the save needs nothing of it.

A save with a damaged section is refused by the name of the section. `load_without` then goes on without it, when its part can start empty; `can_load_without` tells that beforehand. The part starts from what the plugins say, and the damaged bytes are in every later save. A part that cannot start empty refuses the save, whatever the caller allows, and so does the section `core`. A section that no domain here owns can be left out, and the program that has its domain asks again.

What code mods keep is in the section `mod-data`, with a part for each mod ([`nvsim-moddata`](../nvsim-moddata/README.md)). When the player goes on without this section, only the mods whose part is damaged start without their data. The data of a mod that is not installed stays in every later save as it was, also when the plugins change.

What play changed of the forms of plugins is in the section `overrides`, which a save has only when there is something in it. A load puts those changes in force before any domain fills its stores. When a plugin has another value for such a form than it had, the change of play stays and the report names the form. The next save knows the new value of the plugin, so every update is told once. This section can be left out when it is damaged: every form is then as its plugin has it.

An id of a form that was made in play is free again after a load when nothing in the save names it. A save with something that no domain here can read, or with a section that was left out, frees none, because that could name any of them.

## The same on every machine

`tests/replay.rs` plays games that a seed decides, `tests/scripts.rs` one with scripts, and each scenario has a file in `tests/golden/` with one line for each store. A line has the digest of what the store was after every tick up to 10, 20, and so on, so a difference names its store and has a tick near it. The line `core.forms` is what is in no store: the forms that were made in play and those that play changed.

The merge queue compares the files on Linux, macOS and Windows. A tick that depends on anything but its commands, such as the order of a hash map or a function of the system's library, fails there.

A domain that joins the game adds lines and changes none. When a line changes that was there before, the change says why: every machine of a session needs the new program then. After such a change, write the files again:

```sh
UPDATE_GOLDEN=1 mise exec -- cargo nextest run -p nvsim-game the_committed_hashes
```

## One tick

Commands apply first, in the order of their players and numbers. Then the systems run, by the `Phase` in which their domain hands them over in `src/parts.rs`. A script can write to every store, so the order has to be stated, and it is stated there and nowhere else: no system names another one.

| Phase | Runs in it | While the world rests |
| --- | --- | --- |
| `Players` | Who plays, as the commands have left it | goes on, because somebody who joins or leaves can end a rest |
| `Time` | The clock | stands still |
| `Near` | Which cells are near a player, which of them are reset, and which weather is on where each player is | stands still |
| `People` | The people and the creatures of the plugins decide what they do, and go through doors. A game in which nobody has a task has no such system | stand still |
| `Scripts` | The blocks `GameMode` of the references. A game without a script has no such system | stands still |
| `Moves` | Bodies move | stands still |
| `Quests` | What the stages of quests start, and the conversations | goes on |
| `Refill` | Containers that are filled again | goes on. It does only what `Near` has begun in the same tick, so it does nothing in a tick that rests from its start |
| `End` | What shows the state after all others, such as the rows of the people, the light near a player and the globals of the time. And who is in which cell now, for the systems of the next tick | goes on |

The systems in `Setup`, which only a test has, run last and do not rest. `tests/tick.rs` has the names of all systems in their order, once.

How long a whole tick takes, from three runs of `cargo bench -p nvsim-game --bench tick` on a desktop with an 8-core x86-64 processor that did other work as well. The land is five cells with 400 things in each, a script on every twentieth, and 49 posts that hold. The aim is 6 ms for 99 of 100 ticks.

| Who is there | In the middle | 99 of 100 below |
| --- | --- | --- |
| Nobody | 0.007 ms | 0.012 ms |
| One player who runs | 0.07 ms | 0.11 ms |
| Four players who run | 0.09 ms | 0.17 ms |
| 50 players who run | 0.6 ms | 0.7 ms |
| 50 players who stand | 0.4 ms | 0.7 ms |
| One player who runs, and 50 people of the plugin who wander near them | 0.33 ms | 0.8 ms |

A player who stands costs nearly as much here as one who runs, and the design wants a body at rest to cost nothing. The crates of the domains measure their own systems; nothing measures yet how a joined tick is split between them.

## The world at rest

While somebody talks to the players, nothing of the world happens: the clock stands, no script of the world runs, nobody moves and nothing is filled again. The ticks go on, so commands are taken, a choice is answered, and what a line changes in the quests is done. That is so for everybody in a session (P21 in [the decisions](../../docs/design/README.md)). The same holds while a player who is alone has the pause menu open. With others the menu stops nothing.

`src/rest.rs` has the one question about it, and `Phase::rests` says who obeys. The question is asked for a whole phase, so a system that joins later cannot forget it. It counts from the moment in a tick in which the conversation begins. The answer follows from the state: from the store of the conversations, and from the store `time.pause` with the number of players. So a save has it, and so has a machine that joins. A load by the player closes the menu, because he does not see it any more.

Everybody stands still from the tick in which it begins: the wish to walk or to jump is taken back, also one that comes during the rest. So nobody walks on afterwards with a wish from before. Players can look about. A script can begin a conversation in the middle of a tick, and then what ran before it in that tick has happened. Whoever is in the air stays there and falls on after it.

A conversation goes on for as long as the leader does not answer, and a player who leads and leaves ends it.

### Who reads the changes of a store, and can miss one

A store remembers its changes for 60 ticks. A reader that looks only at the changes of its own tick misses what changed while it stood still. These are all the readers in the game, and whether one of them can miss a change after a pause, a conversation or a load:

- **`world.who-is-where`** (`src/ground.rs`, in `End`) looks at the end of every tick, also while the world rests, and asks after the last two ticks. The stores it reads are written by systems that rest, but also by commands in `Players`, which goes on: a player who joins or leaves writes positions, spaces and turns in a rest. It sees them all the same, because it looks in every tick. It cannot miss a change.
- **`game.dies`** (`src/domains/physics.rs`, in `End`) looks in every tick, also while the world rests, and remembers nothing outside the state: it asks after the last two ticks of `actors.values`, which a command writes in `Players`, and that goes on. What is written after it ran in a tick is seen in the next one. A body that dies in a rest is only marked then, because its neighbours `physics.move` and `physics.fall` stand still; the mark is in `physics.fallen`, which is state, so a save holds it and a machine that joins receives it. `tests/living/falls.rs` has a death during a pause with a save and a load before the world goes on, a machine that joins in the pause, and a rest longer than the 60 ticks that a store remembers.
- **`items.refill`** ([`nvsim-items`](../nvsim-items/README.md), in `Refill`) goes on during a rest. It reads `time.cells` after its own tick only, and a cell is reset in the tick in which somebody enters it: `enter_cell` names that tick in `reset_in` and writes the row then. Every writer of the store runs before it in that tick, the commands `enter`, `leave` and `expire` in `Players`, which goes on, and the system `time.cells` in `Near`, so it sees every reset in the tick of it. It cannot miss a change.
- **`light.near`** ([`nvsim-light`](../nvsim-light/README.md), in `End`) goes on during a rest. It reads the changes of its own tick in the stores of positions, spaces, turns and the like. When one of them has forgotten them, it works everything out anew. It cannot miss a change.
- A **load** replaces the stores, and they forget every change before it. Every reader starts again then, but not every one gets `full`: `world.who-is-where` is made anew (`Index::of`), the stores that `light.near` writes are worked out anew when its section is restored, and `game.dies` asks after two ticks, so its first look reaches before the load, gets `full` and looks at everybody. `items.refill` asks after its own tick only and gets no `full`; it needs nothing older, because a reset is marked in the tick it happens.

## Who plays, and what is near them

Whoever runs the session sends `Join` and `Leave` of [`nvsim-actors`](../nvsim-actors/README.md), and nothing else. All other domains take from the characters who plays:

- `src/domains/actors.rs` tells the quests, so a reward goes to everybody who is here, and lets somebody look into what a new player has.
- `src/domains/world.rs` tells which cells are near a player, and `src/domains/time.rs` that somebody is in them. So a cell can expire only while nobody is near it, and it is reset in the tick in which somebody comes near it again.
- `src/domains/ai.rs` lets the people of the plugins do their tasks, `src/domains/physics.rs` moves the bodies, and `src/domains/script.rs` runs the scripts. All three are for those who are near a player. Whoever is far from every player stands still and goes on from there later. So somebody who goes through a door behind which no player is waits there.

Somebody whom no player plays and who has not walked yet stands where the plugin has put them, and the mover leaves them alone. A place a little above the floor, or a seat, is meant like that. So is whoever sits or lies on a piece of furniture, for as long as he does. The dead and those who are switched off do nothing.

## Where people sit

[`nvsim-ai`](../nvsim-ai/README.md#furniture) decides who goes to which piece of furniture and which pose he has there. `src/on_places.rs` gives it what lies in files:

- **The marks of a piece** come from its model, with the place, the turn and the size of the piece as it stands now.
- **Where somebody rests** is the end of the animation with which one sits down there: its way over the ground from where it begins, and how far the body turns in it. That is claim C7 of [the spec](../../specs/nif/furniture.md), a hypothesis.
- **How somebody is bent there who dies**: `posture_in` puts the skeleton of a person into the first moment of the animation in which he rests, by the rules of the picture. `Bodies` keeps that, once for a skeleton, a size and an animation.
- **Twelve functions of the conditions** are answered here: `GetSitting`, `GetSleeping`, `GetFurnitureMarkerID`, `IsCurrentFurnitureRef`, `IsCurrentFurnitureObj`, `GetIsSex`, `IsChild`, `GetIsID`, `GetEquipped`, `GetRandomPercent`, `IsWeaponOut` and `GetSandman`. The last two are always 0, because nobody can draw a weapon or kill a sleeper yet. `GetInFaction` and `GetCurrentAIProcedure`, which some poses ask, have no answer: the simulation has no factions, and no page says what the numbers of the procedures mean. What has no answer counts as "no".

Each file is read once. `files_of_places` names all that these places can ask for, the models of all furniture and the animations of the tree for whoever sits or lies, and `Models::warm_place` reads one of them on any thread. Whoever starts a game does so while the rest of it is made. A tick reads what is missing itself, is slow then, and its result is the same; `Models::late` counts that. A file that cannot be read is in `Simulation::models` with its reason. `ai::Seat` is what somebody does there, and the row `SeatRow` has it for the picture, with the path of the animation.

## What holds a body

`src/ground.rs` has what is solid in every cell: the land, and the things with the shapes that are in their model files. `src/models.rs` reads each model once, for all things that have it. Whoever starts a game says with `Simulation::with_models` where the files are. Without that only the land holds.

- A model whose file has no body holds nobody, like a beam of light. A body that nobody can read counts as the box around what is drawn, and `Models::left_out` names it. The README of [`nvdata-nif`](../nvdata-nif/README.md) says which shapes are read.
- A thing that is moved, turned or switched off is different in the next tick. One that can be carried holds nobody.
- A door that leads to another cell holds, and so does one with a lock. Any other door is a way through, because nothing opens it yet.
- A model that nobody has read before the tick that needs it is read in that tick. The tick is slow then and its result is the same. `Models::warm` reads one beforehand, on any thread, and `Models::late` counts those that came too late.
- `NeededSoon` says what to make beforehand: first the models, then what is solid, and then what the people there need to fall down, for every cell in which a body can move, for two rings of cells around those, and for the cells into which a door near a player leads. The nearest comes first. Whoever runs the game asks it between two ticks and makes the `NeededPiece` on another thread. `Simulation::made_in_ticks` counts what the ticks had to make themselves.
- Nobody here can see that a player is about to go far away. Whoever sends him says it before, with `NeededSoon::expect`: that place then comes before all else, and `is_ready` says when all of it is made.
- The first ticks after a start or a load come before anybody could make something, so they read it themselves. So do those after a jump that nobody expected.

The bones of a skeleton hold nobody. `src/skeletons.rs` finds the skeleton of somebody by their record, and `Bodies` there reads its file once, for the fall of everybody who has it. The system `game.dies` lets somebody fall in the tick in which the last of their health is gone. It leaves out players, because what a dead player sees and does is not decided, and whoever has no health in their record. Whoever falls off a piece of furniture has no place on it any more from the tick in which the fall begins. Whoever does not fall, because nothing can move him or nobody can read his skeleton, stays there and keeps it.

**No tick opens a file for a death.** What a fall needs is the limbs of the skeleton in the size of the person, and for whoever sits or lies the posture of that place too. `NeededSoon` gives both for everybody in the cells above as soon as they are there or have sat down, also for those who are switched off, because a script can switch somebody on and kill him in the same moment. After that a look at them after each tick takes one question of a table for a person. Whoever comes and dies before the other thread is done with him makes that tick slow and never different, and `Models::late` counts it. No tick waits for a file that the other thread reads: then both read it, and the first one that is done counts.

Which thing is in which cell is worked out from the stores when the game starts and after a load, and then kept up with what they say has changed. It is no state, so a save does not have it.

- **No tick works all of it out.** In a game with hundreds of thousands of placed things that takes more than half a second.
- **The system `world.who-is-where` looks at the end of every tick**, also while the world rests and none of those who ask does. The stores remember their changes for 60 ticks, and a pause or a conversation is longer than that. `tests/rest.rs` counts how many forms the tick after a long rest looks at.

## What a player can use

`Use` of [`nvsim-actors`](../nvsim-actors/README.md) names a thing in the world, and the simulation checks that it is in reach of the player's body. `Parts::used_as` then says what happens, by the kind of the object. Every domain adds the kinds that it knows in its own file:

| Kind | What happens | Where |
| --- | --- | --- |
| A person, `NPC_` | The player talks to them and leads the conversation. One who is dead or who talks already is refused, and so is the body of a player | `src/domains/dialogue.rs` |
| A thing that can be carried | The player takes it. The first who does has it, and the next is refused | `src/domains/items.rs` |
| A door, `DOOR` | The player is on the other side in the same tick, turned as the door says. One with a lock opens for who has the key and for its owner, and stays locked | `src/domains/world.rs` |

Anything else is refused with "there is nothing to do with it", and so is a door that leads nowhere. What is switched off cannot be used. While the world rests nobody uses anything.

Nobody acts for another. `Use` and `Steer` name no body: `in_reach` in `nvsim-actors/src/reach.rs` and `src/stores/wishes.rs` there take the one of the sender, whom the host knows from the link. The commands of a conversation can name a player, for the console and code mods. `commands::by` in `nvsim-dialogue/src/lib.rs` does not look at that name when a player sends one, and takes the sender.

`plays` is what a player may do: steer the own body, use a thing, and choose, go on and end in a conversation. Who comes and goes, what moves the world, and the command that begins a conversation from anywhere are for the host alone.

## What a condition asks

`Parts::answer` adds the functions that a condition of a quest or a line can ask, each with its name and its number. Every domain adds those about itself in its own file: the hour, how many of a thing somebody holds, and how far a quest and its objectives are. A function that nobody has added gives no answer, and the quest or the conversation says so in an event. How many things somebody holds is known before anybody has looked, unless it takes luck: a question changes nothing and draws no random number, so there is no answer until the first look then. A person whom a player talks to is looked into before the greeting is chosen. One who begins to talk by a command or a script is not, yet.

## The scripts

`src/domains/script.rs` joins the scripts of [`nvsim-script`](../nvsim-script/README.md) and the other domains. It says which object a thing or a person stands for and who plays, and it lets a script move and switch what is in the world and change the things and the quests with the functions of the commands.

`src/domains/quests.rs` runs the script of a stage and of a line when the quest or the conversation comes to it, and the script of the quest itself once in its delay while the quest runs, with the same functions. Such a script means everyone who is here when it gives something to the player, and the one who acted when it takes something (P9).

The block `GameMode` of a script runs only while its reference is near a player, in the cells that `src/domains/world.rs` tells. `src/ground.rs` keeps for every cell which of the references in it have such a script, in the same list as the people and the solid things. So a tick asks for the cells near the players and not for the scripts of the whole game, of which a large one has more than 10,000.

- It is enough to be near any of the players of a session, and every machine finds the same ones. Two players at one place let a script run once.
- A person or a creature is a reference like any other, and so is the body of a player.
- A reference that no plugin has in a cell is near nobody, so its script does not run.

The claims are those of `specs/script/language-script-types-and-blocks.md`:

| Who has the script | When its `GameMode` runs | By what |
| --- | --- | --- |
| A thing, a person or a creature in a cell near a player | In every tick, also when it is switched off | Once in a frame while it is loaded: `[documented]`, claim C9. Switched off too: `[documented]`, claim C12. That "loaded" means the cells near a player is a `[hypothesis]` |
| The same far from every player | Not at all | `[documented]`, claim C9. That a persistent reference makes no exception is a `[hypothesis]`, and so is that one which is switched off makes none. The request is `observation:script-disabled-reference-unloaded-cell` |
| Something that a person or a container has | Not yet | It counts as loaded when its holder is: `[documented]`, claim C9. Here an inventory holds numbers of things and no reference with variables of its own |
| A quest | While it runs, once in its delay | `[documented]`, claims C16 and C17. They name no place, so it does not depend on where the players are, and it does not run while the world rests. When the first run falls and how the delay goes on after a stop or a rest is a `[hypothesis]`: `observation:quest-script-delay` |

A script far away counts nothing, moves and switches nothing, and starts no quest until a player is near. Other scripts can still read and set its variables, and the script of a quest stage can still change its reference.

**A timer in such a script** depends on how it counts. One that adds up in a variable of its own stands still and goes on from the number that it had. That the variables stay while the cell is not loaded is a `[hypothesis]` (`observation:script-disabled-reference-unloaded-cell`). One that has kept `GameDaysPassed` or `GameHour` and compares sees all the time that has passed, in the first tick in which a player is near again. `GetSecondsPassed` is not built yet.

A script that sets a stage puts the script of that stage behind itself, in the same tick. That goes 100 deep; then the stage is refused, and the script stops there. So stages that set each other end, and they end at the same place on every machine. Each of these scripts has the 50,000 steps of any script, and none of them counts towards the 100,000 that the scripts of the world share in a tick. A chain of long ones therefore makes one long tick.

## The time in the globals

`src/domains/time.rs` joins the clock of [`nvsim-time`](../nvsim-time/README.md) and the globals of the scripts, so a script that reads `GameHour` reads the clock. The system `time.globals` runs after the clock has moved. A number that a script or a command wrote into such a global in this tick goes to the clock first, and then every one of them shows the clock. So a script sees the time as it was at the end of the tick before, and what it writes itself at once. A game whose plugins have no such global has no such system.

`src/domains/items.rs` joins what containers and people hold. A container is filled again when its cell is reset.

## A new domain

One file in `src/domains/`, like `world.rs`. It exports the `Command` and the `Event` of the crate of the domain, and its function `register` hands over the kinds of form, the stores and the section of a save. The build finds the file, and nobody edits a list. `cargo fmt` does not find it: format it with `rustfmt --edition 2024 <file>`.

The section of a domain that asks for the forms of another one when it loads says `comes_last`, like the one of the scripts, whose variables belong to references.

`src/domains/scenery.rs` is the one for [`nvsim-scenery`](../nvsim-scenery/README.md), which has forms and nothing else: its `Command` and its `Event` have no variant.

A system that needs what the plugins say goes into `systems_from`, which makes it when the forms are there, like `time.globals`. The systems in `Setup`, which only a test has, run after those of all domains.

Two domains that do not fit together, such as two stores with one name, are a `StartError`, before the first tick.
