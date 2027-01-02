# Co-op

Status: draft for the owner's review, 2026-12-23, Task #118 of epic #113. Decisions D27, D31, D33
and D36 to D38 are in the [README](README.md#decisions), and so are those that start with P. A type
marked `today` exists in the code; every other name is a proposal.

## The rules

1. **Every machine runs the simulation; the host is right** (D27). The host orders and checks
   commands. Where a peer differs, the peer changes.
2. **Only commands and repairs change a peer's simulation from outside.** Events, rows and
   predictions are never sent as state.
3. **Equal input should give equal results.** Repair is for what slips through, not a way of
   working. The number of repairs is measured, and a rise is a bug.
4. **The simulation does not know that there is a network.** `nvsim-coop` feeds it batches and
   repairs through `SimLoop`, as the lab does with a recording.

## Parts

```mermaid
classDiagram
  direction LR
  class Session {
    <<nvsim-coop>>
    +id: SessionId
    +rules: SessionRules
    +peers: Vec~PeerInfo~
    +poll(now: Monotonic) Vec~SessionEvent~
  }
  class SessionRules {
    +protocol: u32
    +played: Digest
    +gameplay_mods: Vec~ModPin~
    +tick_rate: u16
    +max_delay: ticks
    +drop_after: Duration
    +display_mods_allowed: bool
    +max_peers: u8
  }
  class PlayedGame {
    <<today, nvsim-net>>
    +game: name
    +plugins: Vec~PluginPin~ in order
    +read(game, order, open) PlayedGame
    +digest() Digest
  }
  class PluginPin {
    <<today, nvsim-net>>
    +name: PluginKey
    +file: Digest
  }
  class ModPin {
    +mod: ModId
    +program: Digest
    +grants: GrantSet
    +budget: TickBudget
  }
  class HostRole {
    +accept(env: CommandEnvelope)
    +close_batch(tick: Tick) CommandBatch
    +answer(req: RepairRequest) ShardSnapshot
    +offer(hello: Hello) Result~Offer, Refusal~
    +admit(accept: Accept) JoinStream
  }
  class PeerRole {
    +send(cmd: Command) seq
    +receive(m: HostMessage)
    +confirmed() Tick
    +checkpoint() SaveView
  }
  class BatchJournal {
    +push(b: CommandBatch)
    +since(tick: Tick) Vec~CommandBatch~
    +drop_before(tick: Tick)
  }
  class ShardMap {
    +shard_of(store: StoreId, id: FormId) ShardId
    +hashes() ShardHashes
  }
  class Transport {
    <<trait, nvsim-net>>
    +send(to: PeerId, ch: Channel, bytes)
    +poll() Vec~Incoming~
    +stats(peer: PeerId) LinkStats
  }
  class Channel {
    <<enum>>
    Ordered
    Latest
    Bulk
  }
  class UdpTransport {
    <<nvsim-link>>
  }
  class RelayTransport
  class LoopbackTransport
  class ChaosTransport {
    <<testkit: delay, loss, order>>
  }
  Session *-- SessionRules
  SessionRules *-- ModPin
  SessionRules ..> PlayedGame : one digest of it
  PlayedGame *-- PluginPin
  Session --> HostRole : one machine
  Session --> PeerRole : the others
  HostRole *-- BatchJournal
  PeerRole *-- BatchJournal
  HostRole --> ShardMap
  PeerRole --> ShardMap
  Session --> Transport
  Transport --> Channel
  Transport <|.. UdpTransport
  Transport <|.. RelayTransport
  Transport <|.. LoopbackTransport
  Transport <|.. ChaosTransport
```

`Session` does no input or output and reads no clock: messages and time are handed in. So a session
of one host and five peers runs in one test, over `ChaosTransport`.

## A tick

A peer sends its commands at once. The host closes the batch of tick N+k when tick N starts, where
k covers the slowest link up to `max_delay`. A command that arrives after its batch was closed goes
into the next one, and the answer to each command names the tick it got (`Applied { tick, created }`,
S10).

A machine makes one wish to move for each tick, and a batch has one of each player, so the host does in
one tick what the player did in one, also when the link delivers several ticks at once. The others wait
for the next batches, with whatever the player sent after them. How many wait follows from the batches
that found none, up to a limit. When more wait than the link needs, the oldest is skipped and answered
with `Dropped`. While the world rests in a conversation none waits, and none from that time is done after
it. The rule and its numbers are in the
[README of nvsim-coop](../../crates/nvsim-coop/README.md#one-wish-for-each-tick).

A peer that has no batch
for the next tick waits, shows the last state and says so after a moment. A peer that is behind
steps several ticks in one frame until it has caught up. It predicts only up to `max_delay` ahead,
so its player stands still when nothing arrives. A peer that stays behind longer than `drop_after`
is dropped at the start of a tick, with a command that takes its character out of the world, and
may join again.

| Message | From | Channel |
| --- | --- | --- |
| `Commands`: own commands with `seq` | Peer | Ordered |
| `Batch`: ordered commands of one tick, refusals by `seq`, mods disabled from this tick | Host | Ordered |
| `Hashes`: tick and hash per shard | Host | Latest |
| `RepairRequest`: some shards or the whole state, and the tick | Peer | Ordered |
| `ShardSnapshot` of one tick | Host | Bulk |
| Pieces of the snapshot for a newcomer | Host | Bulk |
| `Presence`: where another player looks and moves, for display only | All | Latest |
| `Watch`: the answer that a player votes for in the conversation, for display only | All | Latest |
| `Hello`, `Offer`, `Accept`, `Admit`, `Refuse`, `Leave` | Both | Ordered |

`Presence` smooths other players between ticks. It never enters the simulation.

## Shards and repair

- A shard is one store for one cell, or one store as a whole for things without a place, such as
  quests, mod data of one mod, and the ids of run-time forms. What belongs to one player is a shard
  per player. The size limits the cost of one repair.
- The hash of a shard is SHA-256, from `nvbase-digest`, until a measurement says that it is too slow
  (S7). A field that is rounded states its step next to the field, so the rounding is in one place
  and a review sees it. The hashes that machines compare use the rounded values. A replay in a test
  compares the exact bits.
- Both sides hash the same tick. A peer keeps the hashes of its last ticks, so it compares like
  with like although the host's message arrives later.
- A difference in the same shard in a second comparison starts a repair (P8). One that disappeared
  by itself was a matter of rounding.
- The peer asks for the shard as it is after a tick F, chosen about one round trip ahead, steps up
  to F and waits. The host answers when it has stepped F, or names a later tick when it was past F
  already, and then the peer steps to that one first. The peer sets the shard and catches up. The
  wait is about the time one message takes, and only this peer has it. A large shard is sent in
  parts, and the peer waits for all of them.
- What was worked out from a wrong shard can be wrong too. The next comparison finds it. When more
  shards differ at once than a set number, the peer asks for the whole state instead and gets it as
  a newcomer does.
- Repairs are counted per shard and store in the run log, with the tick. A shard that needs repair
  again and again is asked for as a whole cell, and then reported.

## Prediction

Only the engine predicts, and only the player's own movement, weapon handling and opening of
things. A predicted action is kept with the `seq` of its command. When the host accepts it, it is
dropped as soon as the batch has been stepped, and later predictions are worked out again from
there; when the host refuses it, or the result differs, the display moves to the real state within
a short time. Hits, kills and loot are never predicted.

## Joining and leaving

```mermaid
sequenceDiagram
  participant N as Newcomer
  participant H as Host
  participant P as Other peers
  N->>H: Hello: protocol, what is played, mods, display mods
  H-->>N: Refuse with the first differences, or Offer with the rules
  N->>N: show what the gameplay mods may do
  N->>H: Accept, when the player agrees
  H-->>N: Admit
  H->>H: copy of the state at the end of tick S, journal from S
  H-->>N: snapshot, in pieces
  H-->>N: batches since S, then live ones
  N->>N: step until it has caught up
  N->>H: hash of the current tick
  H-->>P: a command in batch J adds the character, for everyone
```

- The host makes a `SaveView`, the same unchanging copy that an autosave uses, and sends it from
  another thread, so play goes on (D37). Its journal keeps every batch since S until the hash of
  the newcomer matches. When that grows beyond a limit, joining starts again with a newer copy.
- The character of a newcomer comes from their own file in the session's save or is made new (D38).
- A tick is **confirmed** for a peer when it has stepped the whole batch and its hashes matched
  those of the host. Every so often a peer keeps a `SaveView` of a confirmed tick, and the batches
  after it.
- When the host is gone, a peer goes back to that copy, steps up to the last confirmed tick, and
  offers to save that (D36). Two peers can have a different last tick. That is no problem: a
  session that is hosted again starts from one save, and everyone joins that. The game shows the
  tick of each player's save and proposes the newest. What a player gained after that tick is lost,
  for everyone the same few seconds.
- A peer that leaves keeps its character in the save of the session. The character is not in the
  world until the player is back.

## What is compared before anybody plays

Two machines give the same results only when the simulation starts from the same things. So a newcomer
says **what is played**: the game, and the plugins in their order, each with the digest of its file. That
is `PlayedGame` (today), and one digest of it is what the host compares.

- **It is no digest of the launch plan.** That one says whether a plan was changed after it was written.
  It covers the folders, the saves, the ownership record and every setting of the player, so it differs
  between any two computers.
- **Nothing of a machine is in it**: no folder, no setting of the display, no ownership. No setting of the
  player changes the simulation today but the tick rate, and that comes with the rules and the state. One
  that is added has to go into the state as well, where every machine gets it from the host.
- **The digest is of the whole file.** The table shows what the other choices would have done. It is worked
  out when a session begins and never for a player alone, on another thread than the one that draws.
- **The refusal says what differs**: the other game, or the plugins by name that are missing, too many, in
  another version or in another order. For that the newcomer sends the list too. It never decides: the
  digest does.
- **Archives, textures and sounds are not compared**, because the simulation does not read them.
- **Meshes are not compared either, and that is a limit.** What is solid comes from them, in a folder or
  in an archive, so they count. Until a digest of the used shapes is compared, the
  session finds out by its repairs: the same shard is repaired again and again from the first touch of that
  wall on, and the run log counts it.

| What stands for a plugin | Lets in | Refuses | Costs |
| --- | --- | --- | --- |
| Its name | Every other version of it. Then the repairs never end | Who has another list | Nothing |
| Its size and its head | A version in which a number is another one | A version of another length | Nothing: the reader has both |
| The records that the simulation reads | Whoever has the same there, also with another text or picture | A version in which such a record differs | The list of what is read has to be complete, or a difference is heard of by nobody. A record can be read by several domains |
| **The whole file** (today) | Who has the same file | Every other file, also a translation and a plugin that was opened and saved again | Reading and hashing all plugins: 0.6 seconds for 1 GB on a desktop of 2022, 5 seconds without SHA-256 in the processor, more on a slow disk |

## What is shared (D38)

| Shared | Per player |
| --- | --- |
| World, time, weather, containers, doors | Inventory, equipment, level, skills, perks |
| Quests, their stages and choices, the places that were found and visited | Position, health and effects |
| Companions, their orders by the one who recruited them | Hotkeys, display mods, the marks a player puts on the map himself |
| Who likes or hates the group | Statistics |

- **Map marks are shared.** A place that one player finds is found for all, and a place that one player has
  visited is visited for all, as with the stages of a quest. This is the choice taken here, open to change: no page
  that was read says whether the marks of the map belong to one player or to all.

- **The acting player** is the one whose action led to a script: who spoke, picked up, shot, or set
  the trap. The simulation finds them by following the causes of the event back to a command. What
  acts later, such as a trap or a poison, keeps the player who caused it in its own state, so a
  save or a late join does not lose them. There can be nobody, as with a timer, and a player who
  has left counts as nobody (P17). The rules below say what a script that means one player does to
  whom. A code mod names the player it means, so they do not apply to it.
- **Quests are done together** (P9). Every player can complete an objective and trigger an event of
  a quest. A stage is reached once, for all, as soon as its
  condition holds for one of them, and what it changes in the world happens once.
- **Everyone is rewarded** (P9). What the script of a quest gives "the player", also from within a
  conversation, goes in full to every player whose character is in the world at that tick: experience, caps and
  items. A unique item is given once to each of them. Who joins later does not get it afterwards.
  What any other script gives goes to the acting player, or to everyone when there is nobody. The
  spec of quests says which scripts belong to a quest.
- **One player pays** (P9). What a script takes from "the player", and the harm it does to them,
  falls on the acting player of that step. A condition asks the same player, so a choice that they
  cannot pay for is not open to them. Damage from a trap, a shot or a poison is no such script: it
  lands on the body it hits. When there is nobody, conditions, costs and harm are worked out for
  each player by themselves (P17). The stage and what changes in the world still come once, and so
  does the reward: every player gets it one time, as the rule above says, however many of them
  fulfil the condition.
- **A conversation stops the world** (P21), as it does in a game alone. While it runs, nothing moves,
  fights or gets older for anybody, because a conversation can be forced on a player in the middle
  of a fight, and nobody may die because they cannot leave it. Every player of the session is in it,
  wherever their character stands, also one who joins meanwhile. An answer is a command, so it and
  what its script changes go on. A second conversation waits for the first, and the world rests on
  between the two, without a single tick in which somebody could be hurt. A leader who went away
  holds nobody: the others can end the conversation together, without a choice (provisional).
- **One player leads a conversation** (P9): the one who started it. They choose, and are the acting
  player of what follows from it. Everyone sees who leads, and can vote for an answer that is open to
  the leader. The leader sees the votes and decides alone (P17). Voting is a matter of the display and
  travels in `Watch`: it never enters the simulation, only the leader's choice is a command. A
  conversation that a script starts is led by the acting player, or without one by the first player
  who answers. When the leader leaves it ends without a choice, and the world goes on. What it did
  until then stays, and it can be started again like any other (P17).
- **Quest items belong to the group** (P14). They lie in a shared store that every player's
  inventory shows and can use, so no one can leave with the only key. This rule goes before the one
  on rewards and costs: a quest item is given to that store and taken from it, once. The spec of
  quests says what makes an item a quest item; any other unique item follows the rule on rewards.
- Time is skipped when everyone who was in the session at the moment of the question agrees. The
  question and each answer are commands, so every machine counts the same votes in the same tick.
  Someone who leaves does not count any more; someone who joins comes in afterwards; no answer
  within a set time means no. Menus do not stop the time; a conversation does (P21).

## The link

`UdpTransport` is in [`nvsim-link`](../../crates/nvsim-link/README.md). It speaks QUIC over one UDP
port of the host, driven from `poll` and `send`, without a thread.

- The host gives the others a **code** outside of the game. It holds the addresses, the port, the
  fingerprint of a key and a secret word, both new in every session.
- A newcomer who does not know the word has no `LinkId`, and the host reads no message of theirs. A
  host with another key than that of the code is refused.
- A link says who has the code. Who may play is up to the session, with `Hello` and `Offer`.
- The host has to be reachable from outside: a port that its router forwards, or IPv6. What to do
  without that is the matter of `RelayTransport`.

## Limits

The plan names four players for one source and six for the other. `max_peers` is a session rule,
first set to four and raised when a measured session of six stays within the budget for bandwidth
and time (P10).

## Tests

- A simulator runs a host and peers for thousands of ticks over a link with delay, loss and changed
  order, and compares hashes at the end.
- A link delivers three ticks at once, and the player wants something else in each: the body goes the same
  way on the host as over a steady link.
- One value on one peer is changed by hand: it is found and repaired, no event is emitted, and
  nothing else changes.
- Two computers with other folders and the same plugins play together. One with another version of a plugin
  is refused, and the message names it.
- One machine has another mesh for a wall: the same shard is repaired again and again, and is named with the
  number of its repairs.
- The host disappears at each stage of a tick; every peer can save, and each save can be hosted.
- A join during a fight ends with equal hashes, also when the first copy grew too old.
- A player who holds a quest item leaves, and the others can still use it.
- One player leads a conversation that costs caps, and another completes the objective. The stage
  changes once, every player has the full reward, and only the leader has paid.
- A quest item that is given as a reward exists once, in the shared store.
- The leader of a conversation leaves: it ends, nothing is chosen, the world goes on, and another
  player can start it.
- A conversation begins in the middle of a fight: nobody moves or is hurt until it ends, a player who
  joins meanwhile is in it, and every machine has the same hashes.
- A trap set by one player kills after a while, and that player is the acting one.
- A refused command gives an answer with its `seq`, and the display goes back.
- Recordings of commands replay to the same hashes on Linux, macOS and Windows.

## Open questions

None that blocks.
