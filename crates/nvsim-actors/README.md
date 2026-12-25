# nvsim-actors

Who has a body in the world: the players, and later the people of the game. A person is a reference of [`nvsim-world`](../nvsim-world/README.md) that moves by itself.

Role: `domain`. No file, no clock of the machine, no process. The plan is in [co-op.md](../../docs/design/co-op.md), which says what each player has for themselves.

| File or folder | Holds |
| --- | --- |
| `src/character.rs` | `Character`: whose body it is, who plays it now, and where it left |
| `src/stores/players.rs` | The characters of all players, with `join` and `leave` |
| `src/commands/`, `src/events/` | One file for each command and event |
| `src/rows/person.rs` | `PersonRow`: what the picture gets of a person |
| `src/stores/persons.rs` | The rows of all people in the world, put together for whoever reads them |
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

## The row of a person

`PersonRow` is what a reader outside the simulation gets of each person in the world, under the id of the reference that is their body. It is the state at the end of a tick, and the delivery says of which one (`ProjectionDelta::tick`).

| Field | Means | Unit and range |
| --- | --- | --- |
| `position` | Where the middle of the feet is | X, Y and Z of the plugin file, finite |
| `look.around()` | How the body is turned about the upright axis | Steps of 45/8192 of a degree, of which a turn has 65,536. 0 is along +Y, and it grows clockwise as seen from above, so 16,384 is along +X. Behind 65,535 comes 0 |
| `look.up()` | How far the person looks up | The same steps, from -16,384 (straight down) to 16,384 (straight up) |
| `velocity.xyz()` | How fast the body moves in the world along X, Y and Z, with everything that carries or pushes it | Units of the plugin file in a second, finite. It is what the body did, so in front of a wall it is 0 |
| `velocity.over_ground()` | The same over the ground alone, whichever way | 0 or more |
| `on_ground` | Whether the body stands on something | |
| `happened.jumps` | How often it left the ground because the person wanted to jump | A counter that only grows. Behind 65,535 comes 0 |
| `happened.landings` | How often it stood on something again | The same |
| `player` | The number of the player who plays this person | The same number on every machine. Nobody for a person of the game |

- **A picture may be one tick behind.** It stands between the last two ticks, so what it shows is up to one tick old. It never tells the simulation where a body is.
- **Which one is me.** A picture compares `player` with the number of its own player. In a session that is `Peer::me()` on a machine that has joined, and `HOST` at the host. For a player who is alone it is `FIRST`, which is the same as `HOST`, so nothing changes when a game becomes a session.
- **What happened** is the difference to the row that the reader saw last: `now.happened.since(before.happened)`. A reader that is told of two ticks at once still sees the jump and the landing. The first row that it sees of a person is nothing new, and neither is one of a full delivery, because every machine counts from another moment. A later event of this kind, such as a use or a hit, is one more counter.
- **Between two rows** the turn goes the shorter way: `to.wrapping_sub(from)`, read as an `i16`.
- **Coming and going is not in the row.** A person who comes into the world is `added` to the delivery, and one who leaves it is `removed`.
- **What a person looks like** is in the `ReferenceRow` of the same id.
- **More fields come**, such as how a person sits, sneaks or aims, or how fast the feet go on something that carries the body. The row can only be made with `PersonRow::standing`, whose fields are then set, so a new field breaks no reader and no example.
- **The rows are no state.** Everything in them follows from stores that are hashed, compared and saved, but for the counters, which are for the readers of one machine. So the rows are in no comparison and in no save. One system of this crate writes the store `PERSONS`, and nothing else may.

Nothing fills the rows yet. Until then a test or an example writes them into the store by hand, as the test in `src/rows/person.rs` does.
