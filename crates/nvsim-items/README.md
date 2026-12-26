# nvsim-items

What containers and people hold, how it goes from one to another, and what lies in the world.

Role: `domain`. No file, no clock, no process. The rules are in [stacks](../../specs/inventory/stacks.md), [leveled-lists](../../specs/inventory/leveled-lists.md) and [time-and-cell-reset](../../specs/world/time-and-cell-reset.md), and the code names the claim that it follows.

| File or folder | Holds |
| --- | --- |
| `src/thing.rs` | `Thing`: a base form with its `Details`, which are a `Condition` and an `Owner` |
| `src/contents.rs` | `Contents`: the stacks of one holder, with the limit of a count |
| `src/holder.rs` | Who can hold things: a container, a person or a creature that is in the world. The body of a player is one, though it is a reference that was made in play |
| `src/draw.rs` | What a container or a person starts with, with all rules about levelled lists |
| `src/luck.rs`, `src/stores/luck.rs` | The random numbers, the seed and the level that counts |
| `src/refill.rs` | The system `items.refill`, which empties the containers of a cell that is reset |
| `src/stores/held.rs` | What everybody holds, with `look`, `count_of`, `add`, `add_any`, `remove`, `remove_any` and `move_things` |
| `src/stores/lying.rs` | What lies in the world other than as one plain thing, with `take_reference` and `drop_things` |
| `src/forms/`, `src/commands/`, `src/events/`, `src/rows/` | One file for each kind of form, command, event and row |
| `src/section.rs` | The section `items` of a save |
| `src/functions/`, `src/bridge.rs` | The bodies of the script functions about things, and `ScriptInventory`, through which they reach this domain |

## Rules of this domain

- **One set of functions.** Commands, script functions and systems call the functions in `src/stores/`. Each looks at everything first and writes after that, so a move happens whole or not at all, and a refusal has a reason.
- **No move makes or loses a thing.** `add` and `add_any` make things, and `remove` and `remove_any` destroy them. Besides them, only the first look into a holder makes things, and only the reset of a cell destroys them. A test plays random moves and counts from outside.
- **Equal things are one stack.** Two things with another condition or another owner are not equal.
- **A holder has room for 2,147,483,647 of one base form**, all stacks together, so every count is a number that a script can hold. Nothing else limits a holder yet.
- **What lies in the world is a reference** of `nvsim-world`. Whoever takes it gets all that it stands for, and it is not in the world any more. What is dropped is a new reference for the whole count, with its details.
- **The first command wins.** Two players who take one thing in one tick are served in the order of the commands. The second gets a refusal, like somebody who comes a minute late.
- **The save holds only what somebody has looked into.** A thing whose plugin is missing sleeps in the save, and so does everything of a holder that is missing. A thing whose owner is missing is there and belongs to nobody. A player who has left is not missing: what they hold stays in the state, before a load and after it, and is theirs when they come back.
- **The section is restored after that of `nvsim-world`**, because it takes the references out of the world again that somebody has taken.

## What a container starts with

A container has no entry in the store until somebody looks into it. The first function that is asked about it works out what its base form gives, with `draw.rs`, and writes it down together with the change. When that change is refused, nothing is written and no random number is used up. People and creatures are filled in the same way.

- **A question changes nothing.** `count_of` gives how many of a thing somebody holds, for a condition. About a holder into whom nobody has looked it gives what the first look would give at that moment. When that takes a random number there is no answer until somebody looks.
- **Only a container is filled again.** At the reset of a cell a person and the body of a player keep what they have. Whether the game gives people new things then is not looked into yet.
- **The random numbers** follow from the seed and from how many were drawn, by SHA-256. The same seed and the same commands give the same things on every system. The order in which people look counts too. Whoever starts a game sends the command `seed`, which needs the permission `items.run`; without it the seed is 0.
- **A list that contains itself ends**, and so does a tree of lists that grows. A list inside itself, one that lies more than 32 deep, and what comes after 10,000 steps give nothing, and the event `filled` says that something is missing. A draw is a step, and one from a list of more than 256 entries costs one more for each 256.
- **At a reset** a container with the mark respawns loses its entry, and everything in it is gone. The next look works it out anew. A container without the mark keeps what it has. The reset comes at the end of the tick in which a player enters the cell, so what is put into the container in that same tick is gone too.

The system `items.refill` has to know in which cell a reference stands. This crate does not know which cells are near a player, so whoever joins the domains hands over a function and states the stores that it reads.

## Script functions

`GetItemCount`, `AddItem` and `RemoveItem` have their rows in [`vanilla_items.toml`](../nvdata-script/catalogue/vanilla_items.toml) and their bodies here. A body asks the capability `inventory` of `nvsim-script`, and `ScriptInventory` answers with the functions of `src/stores/held.rs`.

- **A script names a base form.** What it gives is a plain thing, or what a levelled list gives. What it takes is any of them, and `Contents::pick` says which go first.
- **The player** is whoever [`nvsim-script`](../nvsim-script/README.md#the-player-of-a-script) says. A reward of a quest goes to everyone who is here, in full. When one of them has no room, the others still get it, and then the script stops with the reason.
- **A question to the player** asks the one who acted. Without him the player who has the most counts. So a script that asks whether there are enough goes on when one player has them, and one that asks for none finds out that nobody has any.
- **With or without a message:** the events `added` and `removed` have `quiet`. Whoever shows messages leaves out what is quiet. Nobody shows any of them yet.
- **What stops a script**: a thing that nobody can hold, a holder who is none, a count below 0, and a list that contains itself. A count of 0 does nothing.
- **A question can write.** It opens a container that nobody has looked into, like everything else that is asked about it. So the row has the effect `both`, and no code mod can call it.

## A new property of a thing

`Details` in `src/thing.rs` has the properties of a thing, such as its condition. A new one, for example what is built onto a weapon, is a change of that file and of the few places below. Everything else passes the details on as a whole: the stacks, the moves, the commands, the events and the rows.

1. **The field** in `Details`, with the claim that says what it is, and with a value in `Default` that means "as its plugin has it". `Details` is ordered field by field, and `Contents::pick` takes stacks in that order. So the place of the field decides which stack is emptied first.
2. **`Details::with_forms`** when the property names a form. Say what becomes of the thing when that form is gone.
3. **`Details::write` and `Details::read`**, as the last thing that each does, and the version of `ItemsSection` in `src/section.rs` goes up. The step from the old version is written as [`nvsim-save`](../nvsim-save/README.md) says.
4. **The hash**: a line in `hash_state` of `Details`. Without it two machines can differ and nobody sees it.
5. **`Thing::tidy`** when two values mean the same, like no condition and a whole one. Otherwise equal things lie in two stacks.
6. **`details` in `src/entry.rs`** when the entry of a container can name the property, and `Draw::entry` in `src/draw.rs`, which says whether the outer entry or the inner one counts.
7. **The tests.** `an_entry_says_whose_a_thing_is_and_how_good` in `src/draw.rs` has things with half a condition that come from a record, and gets one with the new property. `src/random_moves.rs` gives half a condition to some of its things and gets the property too, so a property that is lost in a move, a save or the hash is found.

## What a tick costs

`cargo bench -p nvsim-items --bench tick`, on a desktop with an 8-core x86-64 processor that did other work as well. Each container has ten entries and a list that is drawn from five times. A tick at 60 per second is 16,667 µs.

| What | Middle |
| --- | --- |
| A tick without a container | 0.4 µs |
| A tick with 10,000 containers, none opened | 0.5 µs |
| A tick with 10,000 containers, 100 of them opened | 0.5 µs |
| The same with one move | 1.7 µs |
| The tick in which 100 are opened for the first time | 392 µs |
| The tick in which the cell of all 100 is reset | 32 µs |

A container that nobody has looked into has no part in the tick, the hash or the save of this domain.

## What is a guess

Each stands in one place, so a measurement changes one line.

| Guess | Where | Waits for |
| --- | --- | --- |
| A static, a movable static and a light cannot be taken up (stacks C3) | `FIXED` in `src/thing.rs` | An observation, not requested yet |
| There is room for 2,147,483,647 of one base form, and what is more is refused (stacks C6) | `Contents::MOST` | The same |
| When only the base form is named, plain things go first (stacks C7) | `Contents::pick` | The same |
| A script that takes more than there is takes all, and a count of 0 does nothing | `remove_any`, `src/functions/vanilla_items.rs` | The request `script-quest-functions` |
| The last number of `AddItem` and `RemoveItem` hides the message | `src/functions/vanilla_items.rs` | The same |
| A list that a script gives is drawn from like the entry of a container (leveled-lists C12) | `add_any` | The request `leveled-draw` |
| How a list is drawn from, and that nothing limits how far below the level an entry can lie (leveled-lists C8, C10 to C14) | `src/draw.rs` | The request `leveled-draw` |
| The level that counts is 1 until a domain knows the level of the player | `Luck` in `src/luck.rs` | The request `leveled-zone-level` |
| At a reset a container with the mark loses everything, and one without it keeps everything (time-and-cell-reset C20) | `src/refill.rs` | The request `cell-reset-contents` |

## What is missing

- **The player holds nothing of his own.** He has no reference and no record of his own in the simulation yet. A script reaches the characters of those who play.
- **Nothing belongs to the group.** A quest item belongs to all players together (P14 in [docs/design](../../docs/design/README.md)), and a script that gives one gives it to each of them. This domain does not know which things are quest items, and it has no holder that is the group.
- **At a reset, only containers change.** What was taken does not come back and what was dropped does not go away (time-and-cell-reset C16).
- **A template is not followed**, so somebody who has the things of another one starts with his own entries alone.
- **A reference is one plain thing.** The count, the owner and the condition that a plugin gives it are not read, because its form belongs to `nvsim-world`.
- **What was dropped and taken again leaves its form behind**, in memory and in the save. `nvsim-world` cannot give one back yet.
- **A reset does not reach what sleeps.** When the plugin of a thing is missing while its container is reset and opened again, the thing is back in it when the plugin is.
- **The global of a list** that takes the place of its chance of nothing is not read.
