# nvsim-net

The seam between a session of the simulation and a link to other machines: how messages travel, what they say, and how much one can hold.

Role: `domain`. No socket, no clock, no thread: a link over a real network is an adapter that implements `Transport`, and [`nvsim-link`](../nvsim-link/) is the one for the internet. The session itself is [`nvsim-coop`](../nvsim-coop/). The design is in [docs/design/co-op.md](../../docs/design/co-op.md).

| Item | Is |
| --- | --- |
| `Transport` | The seam: `send` on a channel, `poll` what arrived, `stats` of a link, `close` |
| `Channel` | `Ordered`: every message once and in order. `Latest`: only the newest counts, one can be lost, come twice or come late. `Bulk`: every message once, in any order, for what is large |
| `LinkId` | A link to one machine. It is not the number of a player: a stranger who knocks has a link and no `PeerId`, which the host hands out later |
| `loopback` | Two sides in one process |
| `Message` | Everything that machines say to each other, with `to_bytes` and `read` |
| `PlayedGame` | What is played: the game and its plugins in their order, each with the digest of its file. `read` makes it from the files, and `digest` is the one number that two machines compare |
| `limits` | How much a message, a command, a list and a piece can hold, all in one file |

A bad link for tests, which delays, loses, repeats and reorders by a seed, is `ChaosNet` in [`nvsim-testkit`](../nvsim-testkit/).

## Rules

- **The bytes can come from anyone.** `Message::read` never panics. A message, a list and a text have a limit, a length is compared with the bytes that are there, and the room of a list grows with the items that were read. What is over a limit cannot be written either, so nobody sends what the other side refuses.
- **One way to write a message.** What `read` accepts, `to_bytes` writes again byte for byte.
- **The version comes first.** The first four bytes of every message are the version of the protocol, in every version of it. Only the present one is read (`ReadPolicy::ExactlyCurrent`), because all machines of a session run the same engine. Version 4 covers two changes: a newcomer says what it plays and not the digest of its launch plan (#554), and the clock in a copy of the state has the first day of the game (#549). In version 5 the bytes are the same, and the rules that follow from the settings of the game are part of the state that is compared (#570). In version 6 a copy of the state has the head of version 2 of the save file (#602). A machine with another version is recognised by any message, and nothing else of that message is looked at. A change of the bytes or of a limit is a new version, and so is a change of a number in the table of a game.
- **A transport never looks into a message**, and a message says nothing about the link.

## The bytes

Numbers are little-endian. A list and a text have their length before them as a `u32`. A message is the version (`u32`, now 4), the number of its kind (`u8`) and its fields in the order in which `src/message.rs` states them. A plugin is named by its file name, without a folder. A command is the bytes that the simulation writes for a save, with the names of the plugins of its forms, so no place in a load order travels. A shard is named by the text of its store and its place: 0 for the whole store, 1 with two `i32` for a cell, 2 with a `u16` for a player.

| Kind | Message | From | Channel |
| --- | --- | --- | --- |
| 1 | `Hello`: what the newcomer plays, as one digest and as the list behind it, and its mods | Newcomer | Ordered |
| 2 | `Offer`: the rules of the session | Host | Ordered |
| 3 | `Accept`: the number of the character that the player plays, 8 bytes | Newcomer | Ordered |
| 4 | `Refuse`: the first differences, or that the session is full or that somebody in it plays the character | Host | Ordered |
| 5 | `Admit`: the number of the player | Host | Ordered |
| 6 | `Arrived`: a tick and the digest of the state after it. The host says the same back when the newcomer plays | Both | Ordered |
| 7 | `Commands`: new commands with their numbers, and the last tick that the machine made | Player | Ordered |
| 8 | `Batch`: the commands of one tick, those that were dropped, and the delay | Host | Ordered |
| 9 | `Piece`: a piece of a copy of the state | Host | Bulk |
| 10 | `Leave`: why the session is over for the receiver | Both | Ordered |
| 11 | `Hashes`: a tick and the hash of every shard after it | Host | Latest, or Bulk when there are several parts |
| 12 | `Repair`: the shards that a player needs, or the whole state, and after which tick | Player | Ordered |

## What is not here yet

- More adapters: a relay and a lobby. Each is a crate of its own with the role `adapter`.
- `Presence` (where other players look and move) and `Watch` (who watches a conversation). They are for display only and go on `Latest`; each becomes a kind of message here when the engine draws other players.
- What a gameplay mod may do. `Rules` names the mods and their programs; the grants and the budget join them when code mods run in a session, and so does the list of mods that a batch disables.
