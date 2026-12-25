# nvsim-actors

Who has a body in the world: the players, and later the people of the game. A person is a reference of [`nvsim-world`](../nvsim-world/README.md) that moves by itself.

Role: `domain`. No file, no clock of the machine, no process. The plan is in [co-op.md](../../docs/design/co-op.md), which says what each player has for themselves.

| File or folder | Holds |
| --- | --- |
| `src/character.rs` | `Character`: whose body it is, who plays it now, and where it left |
| `src/stores/players.rs` | The characters of all players, with `join` and `leave` |
| `src/wish.rs` | `Wish`: where a person wants to walk, how fast, where they look, and whether they jump |
| `src/stores/wishes.rs` | The last wish of everybody in the world, with `ask`, `steer` and `halt`, and `bodies` for the mover |
| `src/commands/`, `src/events/` | One file for each command and event |
| `src/rows/person.rs` | `PersonRow`: what the picture gets of a person |
| `src/stores/persons.rs` | The rows of all people in the world, put together for whoever reads them |
| `src/section.rs` | What a save keeps of all that |
| `src/sharding.rs` | How two machines of a session cut the stores, to find and repair what differs |
| `src/show.rs` | `Show`, the system that writes the rows, and `Motion`, what it asks the mover |
| `src/look.rs` | `Look`: how a body is turned and where it looks, in whole steps |
| `src/velocity.rs` | `Velocity`: how fast a body moves |
| `src/player.rs` | Which player sends a command, and the number of the one who is alone |

## Players and their bodies

A **player** is a number that says who plays now: the one that the host has given in a session, and 0 for a player who is alone. A **character** is what somebody plays, and has a number of its own that lasts: the program of the player makes it once and brings it to every session. A character has one body, which is a reference made in play, for the first player as for the fourth.

- **`Join`** lets a player play a character. One that this game does not know gets a new body at the place that the command names. Any other comes back where it left, with the body that it had, so everything that other domains keep about that body is there again.
- **`Leave`** takes the body out of the world. The reference and the character stay in the save.
- **Only the host may do that.** Both commands need the permission `actors.run`. In a session the players do not get it, and the host does: `Grants` can name `PeerId(0)` alone. Whoever has `world.write` can move every reference, so also every body. A player does not get that either.
- **Two players on one machine** are two machines in a session, each with a number. One player plays one character at a time.
- **A player who joins twice** is in the world once. With the same character nothing happens and nothing is said. With another one, the first leaves.
- **Two players cannot play one character.** The one who comes later has it, such as after a link was lost and is back, and the other has no body until the next `Join`.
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
- **Of several wishes in one tick the last counts**, and a jump of any of them. Messages that come in one lump move nobody further.
- **Who comes into the world wants nothing.** A player who left in the middle of a jump comes back standing at that place, and falls from there.
- **While the world rests**, such as during a conversation, the mover does not run. Whoever brings the world to rest calls `halt` in the same tick, so that nobody walks on afterwards with a wish from before. A wish that comes during the rest is kept and moves nobody, and the newest one counts when the world goes on, as long as it holds. A player who joins during a rest gets a body like any other.

`Wish::over_ground` gives the mover the walk along X and Y of the world, with the same bits on every system. `bodies` gives every body in the world with its place and its wish of this tick, in the order of the ids.

## Who owns what

| Store | Holds | Written by | Saved | Shared in a session |
| --- | --- | --- | --- | --- |
| `actors.players` | Every character of a player, by its body | `join` and `leave` | Yes | One shard for each player who is there, and one for all characters that nobody plays |
| `actors.wishes` | The last wish of everybody in the world, by the body. For now these are the players | `ask`, `steer` and `halt` | Yes | One shard |
| `actors.persons` | The row of everybody in the world | `actors.show` alone | No, it follows from the rest | No |

Where a body stands is in `world.positions` of `nvsim-world`, which the mover writes through `move_reference`. How it moves is with the mover.

For themselves each player has: a number, a character with a body, a place, a look and a wish. All else is one for the whole session.

## The save

The section `actors` holds every character, and for one that is played the place of its body, whether it stands on something, and the last wish with its tick. So a game goes on in the middle of a step or a jump.

- **A character whose player is not there** stays in the save for as long as the save lives, with its place and its look. Nothing removes one yet.
- **A body whose object no plugin has any more** is not in the world after the load, and its character stays with nobody. `Join` is refused with the reason until the plugin is back. Then the character comes back where it was. The player can play another character until then.
- **A save from another set of plugins** is the same case. The order of the plugins does not matter, because a body is named by its number and its object by the name of its plugin.
- **A place in a cell that no plugin has any more** stays what it is, because a position does not name a cell yet. A body can then stand where nothing holds it. When `nvsim-world` knows cells, a character there comes back at the place that `Join` names.
- **A save from before this crate** has nobody in it, and everybody who joins gets a new body.
- **When this part is damaged the game does not load.** Going on without it would leave every body in the world as a thing that nobody plays, and everybody would get a second one.

## What is not here yet

- The mover, and what holds a body: `nvsim-physics`.
- Health, skills and what a person wears.
- People who act by themselves. They will write wishes with `ask` like a player.
- Who brings a character number to the host. `nvsim-coop` asks the program at the host for the `Join` of a new player and gives it the number of the player, but not yet which character their machine brings.
- How a person sits, sneaks or aims.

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
- **What a person looks like** is in the `ReferenceRow` of the same id.
- **More fields come**, such as how a person sits, sneaks or aims, or how fast the feet go on something that carries the body. The row can only be made with `PersonRow::standing`, whose fields are then set, so a new field breaks no reader and no example.
- **The rows are no state.** Everything in them follows from stores that are hashed, compared and saved, but for the counters, which are for the readers of one machine. So the rows are in no comparison and in no save. One system of this crate writes the store `PERSONS`, and nothing else may.

That system is `actors.show`. It runs after the mover and writes only the rows in which something changed, so nobody is told of a person who stands still. What another system does to a body later in the same tick is in the row of the next one. This crate does not know the mover, so whoever joins the domains gives `systems` a function that says how a body moved, and the stores that it reads for that. While the world rests that function has to say that nothing moves, also for a body in the air, because a picture would carry it further. The mover keeps the motion for when the world goes on.
