# Co-op

Status: draft for the owner's review, 2026-12-23, Task #118 of epic #113. Decisions D27, D31, D33
and D36 to D38 are in the [README](README.md#decisions); provisional ones start with P. A type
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
    +plan_digest: Digest
    +gameplay_mods: Vec~ModPin~
    +tick_rate: u16
    +max_delay: ticks
    +drop_after: Duration
    +display_mods_allowed: bool
    +max_peers: u8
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
  class UdpTransport
  class RelayTransport
  class LoopbackTransport
  class ChaosTransport {
    <<testkit: delay, loss, order>>
  }
  Session *-- SessionRules
  SessionRules *-- ModPin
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
into the next one, and the answer to each command names the tick it got. A peer that has no batch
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
| `Hello`, `Offer`, `Accept`, `Admit`, `Refuse`, `Leave` | Both | Ordered |

`Presence` smooths other players between ticks. It never enters the simulation.

## Shards and repair

- A shard is one store for one cell, or one store as a whole for things without a place, such as
  quests, mod data of one mod, and the ids of run-time forms. What belongs to one player is a shard
  per player. The size limits the cost of one repair.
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
  N->>H: Hello: protocol, plan digest, mods, display mods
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

## What is shared (D38)

| Shared | Per player |
| --- | --- |
| World, time, weather, containers, doors | Inventory, equipment, level, skills, perks |
| Quests, their stages and choices | Position, health and effects |
| Companions, their orders by the one who recruited them | Map marks, hotkeys, display mods |
| Who likes or hates the group | Statistics |

- A quest script written for one player gets **the acting player**: who spoke, picked up, shot, or
  set the trap. The simulation finds them by following the causes of the event back to a command.
  What acts later, such as a trap or a poison, keeps the player who caused it in its own state, so
  a save or a late join does not lose them. When there is nobody, as with a timer, what the script
  gives goes to every player, and what it changes in the world happens once (P9).
- In a conversation the player who started it chooses. Others nearby hear it and can leave.
- What a script gives "the player" goes to the acting player. Quest items belong to the group: they
  lie in a shared store that every player's inventory shows and can use, so no one can leave with
  the only key (P14).
- Time is skipped when everyone who was in the session at the moment of the question agrees. The
  question and each answer are commands, so every machine counts the same votes in the same tick.
  Someone who leaves does not count any more; someone who joins comes in afterwards; no answer
  within a set time means no. Menus do not stop the time.

## Limits

The plan names four players for one source and six for the other. `max_peers` is a session rule,
first set to four and raised when a measured session of six stays within the budget for bandwidth
and time (P10).

## Tests

- A simulator runs a host and peers for thousands of ticks over a link with delay, loss and changed
  order, and compares hashes at the end.
- One value on one peer is changed by hand: it is found and repaired, no event is emitted, and
  nothing else changes.
- The host disappears at each stage of a tick; every peer can save, and each save can be hosted.
- A join during a fight ends with equal hashes, also when the first copy grew too old.
- A player who holds a quest item leaves, and the others can still use it.
- A trap set by one player kills after a while, and that player is the acting one.
- A refused command gives an answer with its `seq`, and the display goes back.
- Recordings of commands replay to the same hashes on Linux, macOS and Windows.

## Open questions

None that blocks. P8 to P10 and P14 wait for the owner.
