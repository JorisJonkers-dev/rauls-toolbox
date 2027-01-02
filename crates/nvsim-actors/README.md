# nvsim-actors

Who has a body in the world: the players, and later the people of the game. And how healthy, strong and skilled somebody is, for the players and for everybody whom a plugin puts in the world. A person is a reference of [`nvsim-world`](../nvsim-world/README.md) that moves by itself.

Role: `domain`. No file, no clock of the machine, no process. The plan is in [co-op.md](../../docs/design/co-op.md), which says what each player has for themselves.

| File or folder | Holds |
| --- | --- |
| `src/character.rs` | `Character`: whose body it is, who plays it now, and where it left |
| `src/stores/players.rs` | The characters of all players, with `join`, `leave` and `renumber` |
| `src/wish.rs` | `Wish`: where a person wants to walk, how fast, where they look, and whether they jump |
| `src/stores/wishes.rs` | The last wish of everybody in the world, with `ask`, `steer` and `halt`, and `bodies` for the mover |
| `src/commands/`, `src/events/` | One file for each command and event |
| `src/rows/person.rs` | `PersonRow`: what the picture gets of a person |
| `src/stores/persons.rs` | The rows of all people in the world, put together for whoever reads them |
| `src/forms/` | What the plugins say of a person: the record, and who is placed as whom |
| `src/forms/looks/` | What the plugins say of the looks of a person: race, face, hair, eyes and clothes, and what of their things they wear |
| `src/values.rs` | `ActorValue`: the 77 values by their number, with their limits |
| `src/values/people.rs` | `People`: at which number a value of somebody stands |
| `src/values/worked_out.rs` | What a value is that no record has a field for |
| `src/stores/values.rs` | What play changed in the values of people, with `change_value` |
| `src/levels.rs` | `LevelRules`: how much experience a level needs and what the highest level is, and `Progress`: the level and the experience of a character |
| `src/stores/levels.rs` | The level and the experience of the characters, with `give_experience` and `take_level` |
| `src/values/show.rs`, `src/rows/values.rs` | `ShowValues`, the system that writes the `ValuesRow`: what a screen shows of the values of a player |
| `src/section.rs`, `src/section/` | What a save keeps of all that |
| `src/sharding.rs` | How two machines of a session cut the stores, to find and repair what differs |
| `src/show.rs` | `Show`, the system that writes the rows, and `Motion`, what it asks the mover |
| `src/look.rs` | `Look`: how a body is turned and where it looks, in whole steps |
| `src/velocity.rs` | `Velocity`: how fast a body moves |
| `src/reach.rs` | What a player can reach, for `Use` |
| `src/player.rs` | Which player sends a command, and the number of the one who is alone |

## Players and their bodies

A **player** is a number that says who plays now: the one that the host has given in a session, and 0 for a player who is alone. A **character** is what somebody plays, and has a number of its own that lasts: the program of the player makes it once and brings it to every session. A character has one body, which is a reference made in play, for the first player as for the fourth.

- **`Join`** lets a player play a character. One that this game does not know gets a new body at the place that the command names. Any other comes back where it left, with the body that it had, so everything that other domains keep about that body is there again.
- **`Leave`** takes the body out of the world. The reference and the character stay in the save.
- **`Renumber`** gives a character another number and changes nothing else. A save from before every character had a number of its own needs it once.
- **Only the host may do that.** Both commands need the permission `actors.run`. In a session the players do not get it, and the host does: `Grants` can name `PeerId(0)` alone. Whoever has `world.write` can move every reference, so also every body. A player does not get that either.
- **Two players on one machine** are two machines in a session, each with a number. One player plays one character at a time.
- **A player who joins twice** is in the world once. With the same character nothing happens and nothing is said. With another one, the first leaves.
- **Two players cannot play one character.** The one of the later `Join` has it, and the other has no body until the next one. The host of a session sends no such `Join`: it refuses a newcomer who brings the character of somebody who is there.
- **A session after the last one.** When another player goes on as host, or alone, the characters of the last session still have the numbers of then. Whoever starts sends a `Leave` for every number that is in the store `PLAYERS`, and then a `Join` for each player who is there. Without the first part somebody who is not there would stand in the world, and a newcomer could get the number of somebody else.

## What a person wants

A player and the game move a person in the same way: both say what it wants, and one mover reads it. So nothing asks who steers. The mover is not here: this crate says where a body wants to go and never whether it gets there.

- **`Steer`** says what a player wants. It names no body, because the simulation takes the body of the sender. So no player can move that of another. It needs the permission `actors.write`.
- **It has 7 bytes**, all of them whole numbers:

  | Part | Bytes | Range |
  | --- | --- | --- |
  | Direction, as seen from the body: 0 ahead, 64 to the right, 128 back | 1 | All |
  | Share of the full speed, of which 255 is all | 1 | All |
  | How the body is turned | 2 | All, 65,536 steps in a turn |
  | How far up the person looks | 2 | -16,384 to 16,384. Another one is refused before it is stored |
  | Whether to jump | 1 | |

  On its way the names of the command come with it. They have 9 bytes here and 10 more in a game.
- **A wish holds for 30 ticks**, half a second at the usual rate. After that the person stands still and looks where they looked. So a player whose messages do not arrive never runs on for ever, and a program says the same again before the time is over. `HOLDS` is a choice of this engine.
- **A jump is wanted in one tick.** Whoever asks for it in the air has asked for nothing.
- **Of several wishes in one tick the last counts**. Of those that a player sends, a jump of any of them counts too, so that none is lost when messages come in one lump. A script that lets somebody stand with `ask` takes back a jump of the same tick.
- **Who comes into the world wants nothing.** A player who left in the middle of a jump comes back standing at that place, and falls from there.
- **While the world rests**, such as during a conversation, the mover does not run. Whoever brings the world to rest calls `halt` in the same tick, so that nobody walks on afterwards with a wish from before. A wish that comes during the rest is kept and moves nobody, and the newest one counts when the world goes on, as long as it holds. A player who joins during a rest gets a body like any other.

`Wish::over_ground` gives the mover the walk along X and Y of the world, with the same bits on every system. `bodies` gives every body in the world with its place and its wish of this tick, in the order of the ids.

## Using a thing

`Use` names a reference and no body: the body of the sender uses it, so no player acts for another. It needs the permission `actors.write`, which every player has. The simulation checks from its own state that the thing is in the world, in the same space, and at most 200 units from the feet of the body (`REACH`, a choice of this engine), so a program of a player cannot say that it is nearer.

What happens then depends on the kind of the thing, and this crate knows none. Whoever joins the domains asks the command what is in reach (`used`) and hands that on. A thing with which one does nothing is refused, and that is no fault. The row of a person does not show yet that they used something.

## Health, attributes and skills

A person is described by the record `NPC_`. A body that was made in play has it as its object, and whoever is placed by a plugin (`ACHR`) names it. Whatever else is a body has no values, and to ask for one is refused.

A value has a number from 0 to 76 and a name, `ActorValue`. A few numbers have another name in another game, and a game can have fewer values: `ValueNames` says so, which whoever starts a game hands in, and a text for a player takes the name from there. Three things make up where it stands:

| Part | Comes from | Changed by |
| --- | --- | --- |
| The base | The number that was set, or else the field of the record, or else a formula | `SetBase`, and only for a value that has a field in the record. For any other it changes nothing |
| What was added | Play | `Add`, and `Force`, which adds what is missing to the number that is asked for |
| The damage, 0 or more | Play | `Damage` and `Restore`, which never goes past the whole |

`change_value` is the one function that changes them, and `ChangeValue` is the command for it. Rules of the game and scripts use the function, in the tick.

- **`People::now`** is the sum, which a script reads. It can lie outside the limits. `People::for_rules` cuts it to them, and that is the number for a rule. `People::base` and `People::whole` are the sum without the later parts.
- **Only what differs is kept.** A person whom nobody touched is in no store, no hash and no save. One who is as the record says again is gone from there too. When a plugin changes the record, everybody whose base was not set has the new number as their base, and the damage stays.
- **Only the host changes a value.** `ChangeValue` needs `actors.run`. A player's program cannot say how healthy anybody is, not even its own player.
- **What is refused:** a number that is not finite, a damage or a restore below 0, a value that there is not, somebody who is no person, and to force a value whose base nobody knows. Nothing is changed then.
- **Every machine gets the same bits.** What was added and the damage are sums in `f64`, made with additions and subtractions alone, and the changes of one tick come in the order of the commands. The numbers that somebody reads are rounded to `f32` once.
- **Health that is gone** is the event `OutOfHealth`: who, and who caused it when that is known. It comes once, when the health was above 0 and is not any more, and again only after there was some in between. What follows from it is not decided here. No other change has an event.

### What 3,000 people cost

Nothing, for as long as nobody touches them: the section `actors` is 12 bytes long with them and without, three empty lists. A person with one changed value takes 30 bytes there: 12 for who it is, and 18 for the value. Every further value takes 18 more, and one whose base was set 4 on top of that. So 3,000 people who were all hurt are 90 kB before the save is packed. A test checks these numbers. The system that writes the rows looks at the players alone.

### Which claims are built

The claims are those of [actor-values.md](../../specs/actors/actor-values.md). A test names each of these:

| Claims | What |
| --- | --- |
| C1, C2, C13 | Attributes, skills and health are fields of the record. Of C13 this part alone |
| C5, C7 | The numbers of the values, and the parts of the body, which begin with 100 |
| C4, C33, C34 | Action points, carry weight, the critical chance and melee damage: a base and a factor times an attribute, from the `ValueRules` that whoever starts a game hands in. [`nvsim-game`](../nvsim-game/README.md) reads the settings for them |
| C14, C15, C16, C17, C19, C20, C21 | The parts of a value and what changes them |
| C24, C25, C26, C27 | The limits that a rule uses |

These are left out, and nobody made up a number for them. `People` gives the reason, `NoNumber`, for a value that has none:

- **Heal rate, and the resistances to poison and radiation** (C4, C32, C33): they follow from Endurance, and no page names their settings.
- **Unarmed damage** (C33): it has two settings, and no page says what the second one is multiplied with.
- **The part of health that follows from Endurance and the level** (C13, C33): a person has no level yet, and one of the three settings is not explained. The health is the number in the record alone.
- **The part of a skill that follows from its attribute and Luck** (C3, C33, C34): no page says how that part and the number in the record go together, and no page names a setting for Survival. The skill is the number in the record alone.
- **Inventory weight** (C22, C29, C30) comes with what a person carries.
- **What the numbers mean for a rule**: C6 and C11 (counters and switches), C8 to C10 (crippled limbs), C12 (hardcore needs), C28 (speed) and C31 (fatigue that heals).
- **Effects and perks**: the temporary part of C15, and C18 and C35 to C44.
- **Events of a script about a value** (C19, C23), with the rounding in them.

### What is not certain

Each of these is a `[hypothesis]`, and the simplest that fits what is documented:

| What | What decides it |
| --- | --- |
| A value is the sum of its parts (C17), and force and add work through the added part (C21) | [actor-value-sum-and-functions](../../specs/observations/actor-value-sum-and-functions.md) |
| The four formulas, and that they use the attribute cut to its limits (C34) | [actor-value-derived-formulas](../../specs/observations/actor-value-derived-formulas.md), with an attribute above 10 too |
| All seven attributes have the limits 1 and 10 of Charisma, and the percentages are cut to 0 and 100 | [actor-value-limits](../../specs/observations/actor-value-limits.md) |
| A value of which no page says anything has a base of 0 | Reading the base of these values from somebody whom nothing has changed |
| The mark of a template for the stats covers every field of `ACBS`, `DATA` and `DNAM` used here, and the one for the AI data those of `AIDT` | Reading the base values of a person with one of the marks alone, whose template has other numbers in every field |

A template that is a list of people is not followed, because nobody draws from it yet: such a person has the numbers of their own record. The marks "PC level mult" and "auto-calculate stats" are not followed either. Creatures have no values yet.

## Who owns what

| Store | Holds | Written by | Saved | Shared in a session |
| --- | --- | --- | --- | --- |
| `actors.players` | Every character of a player, by its body | `join`, `leave` and `renumber` | Yes | One shard for each player who is there, and one for all characters that nobody plays |
| `actors.wishes` | The last wish of everybody in the world, by the body. For now these are the players | `ask`, `steer` and `halt` | Yes | One shard |
| `actors.values` | What play changed in the values of people, by the person | `change_value`, and `join` and `leave` for who plays them | Yes | One shard for each player who is there, and one for everybody else |
| `actors.rules` | What the values are called in the game that is played and which it has, and the numbers of the settings that a formula uses | Nobody in play. Whoever starts or loads a game hands them in | No, they follow from the plugins | No |
| `actors.levels` | The level and the experience of every character that has them, by its body | `give_experience` and `take_level` | Yes | One shard: no cut of its own yet |
| `actors.level-rules` | How much experience a level needs and what the highest level is, from the settings `iXPBase`, `iXPBumpBase` and `iMaxCharacterLevel` | Nobody in play. Whoever starts or loads a game hands them in | No, they follow from the plugins | No |
| `actors.persons` | The row of everybody in the world | `actors.show` alone | No, it follows from the rest | No |
| `actors.shown-values` | The values of every player in the world | `actors.show-values` alone | No, it follows from the rest | No |

Where a body stands is in `world.positions` of `nvsim-world`, which the mover writes through `move_reference`. How it moves is with the mover.

For themselves each player has: a number, a character with a body, a place, a look and a wish. All else is one for the whole session.

## The save

The section `actors` holds every character, and for one that is played the place of its body, whether it stands on something, and the last wish with its tick. So a game goes on in the middle of a step or a jump. Behind that it holds what was changed in the values of people, and behind that the level and the experience of the characters. A save of version 1, from before the values, and one of version 2, from before the levels, are brought up when they are read, and nobody in them has a changed value or a level.

- **A character whose player is not there** stays in the save for as long as the save lives, with its place and its look. Nothing removes one yet.
- **A body whose object no plugin has any more** is not in the world after the load, and its character stays with nobody. `Join` is refused with the reason until the plugin is back. Then the character comes back where it was. The player can play another character until then.
- **A save from another set of plugins** is the same case. The order of the plugins does not matter, because a body is named by its number and its object by the name of its plugin.
- **A worldspace or a room that no plugin has any more** is that case too: whoever is in it is away until its plugin is back. When only a cell of a worldspace is gone, a body there stays where it is, and can stand where nothing holds it.
- **A person whom no plugin has any more** keeps what was changed in their values, asleep in the save, until the plugin is back.
- **A character whose place is not known**, such as in a save whose section `world` was lost, is never lost itself: it leaves from 0, 0, 0 or from where its body was put first.
- **A wish that is newer than the save** refuses the save as a damaged part does. The section does not know the tick of the save, so whoever loads one asks `ActorsSection::check` before anything is restored.
- **A save from before this crate** has nobody in it, and everybody who joins gets a new body.
- **When this part is damaged the game does not load.** Going on without it would leave every body in the world as a thing that nobody plays, and everybody would get a second one.

## What is not here yet

- The mover, and what holds a body: `nvsim-physics`.
- What a person wears and carries, effects and perks, and death.
- What scripts call to read and change a value. The functions for it are `People` and `change_value`.
- People who act by themselves. They will write wishes with `ask` like a player.
- Proof of who somebody is. The machine of a player brings the number of a character, and `nvsim-coop` believes it when nobody plays that one.
- How a person sits, sneaks or aims.

## The row of the values

`ValuesRow` is what a screen gets of the health and the skills of its player, under the id of the body. A screen takes the row whose `player` is its own. `ValuesRow::of(value)` gives where a value stands (`now`) and where it would stand without the damage (`whole`), or nothing when the number is not known. Only players who are in the world with a body that is a person have a row, and it is written only when a value changed. It is no state, like the rows below. In a session a machine has the rows of all players.

## The row of a person

`PersonRow` is what a reader outside the simulation gets of each person in the world, under the id of the reference that is their body. It is the state at the end of a tick, and the delivery says of which one (`ProjectionDelta::tick`).

| Field | Means | Unit and range |
| --- | --- | --- |
| `position` | Where the middle of the feet is | X, Y and Z of the plugin file, finite |
| `look.around()` | How the body is turned about the upright axis | Steps of 45/8192 of a degree, of which a turn has 65,536. 0 is along +Y, and it grows clockwise as seen from above, so 16,384 is along +X. Behind 65,535 comes 0 |
| `look.up()` | How far the person looks up | The same steps, from -16,384 (straight down) to 16,384 (straight up) |
| `velocity.xyz()` | How fast the body moves in the world along X, Y and Z, with everything that carries or pushes it | Units of the plugin file in a second, finite |
| `velocity.over_ground()` | The same over the ground alone, whichever way | 0 or more |
| `on_ground` | Whether the body stands on something | |
| `happened.jumps` | How often it left the ground because the person wanted to jump | A counter that only grows. Behind 65,535 comes 0 |
| `happened.landings` | How often it stood on something again | The same |
| `player` | The number of the player who plays this person | The same number on every machine. Nobody for a person of the game |

- **A picture may be one tick behind.** It stands between the last two ticks, so what it shows is up to one tick old. It never tells the simulation where a body is.
- **Which one is me.** A picture compares `player` with the number of its own player. In a session that is `Peer::me()` on a machine that has joined, and `HOST` at the host. For a player who is alone it is `FIRST`, which is the same as `HOST`, so nothing changes when a game becomes a session.
- **`velocity` is made like this:** the place where the mover left the body in this tick, minus the place where it found it, divided by the length of a tick. So it is what the body did after all collisions and not what the person wants, and in front of a wall it is 0. The mover may leave out the height of a stair. A body that a door or a script puts elsewhere gets no speed from that. When the numbers are not finite, the row says 0.
- **What happened** is the difference to the row that the reader saw last: `now.happened.since(before.happened)`. A reader that is told of two ticks at once still sees the jump and the landing. The first row that it sees of a person is nothing new, and neither is one that is `added` again or one of a full delivery, because the counters begin at 0 when somebody comes into the world and after a load. A counter that went back is nothing new either. A later event of this kind, such as a use or a hit, is one more counter.
- **Between two rows** the turn goes the shorter way: `to.wrapping_sub(from)`, read as an `i16`.
- **Coming and going is not in the row.** A person who comes into the world is `added` to the delivery, and one who leaves it is `removed`. Whoever leaves and comes back in one tick was there all the time for a reader, and the counters go on.
- **What a person looks like** is not in the row. The `ReferenceRow` of the same id says of which record they are one, and `forms::looks::Look::of` reads the looks from that.
- **More fields come**, such as how a person sits, sneaks or aims, or how fast the feet go on something that carries the body. The row can only be made with `PersonRow::standing`, whose fields are then set, so a new field breaks no reader and no example.
- **The rows are no state.** Everything in them follows from stores that are hashed, compared and saved, but for the counters, which are for the readers of one machine. So the rows are in no comparison and in no save. One system of this crate writes the store `PERSONS`, and nothing else may.

That system is `actors.show`. It runs after the mover and writes only the rows in which something changed, so nobody is told of a person who stands still. What another system does to a body later in the same tick is in the row of the next one. This crate does not know the mover, so whoever joins the domains gives `systems` a function that says how a body moved, and the stores that it reads for that. While the world rests that function has to say that nothing moves, also for a body in the air, because a picture would carry it further. The mover keeps the motion for when the world goes on.
