# nvsim-coop

A session of a host and its peers. Every machine runs the whole simulation. The players send their commands to the host, which puts them into one batch per tick, and every machine makes the tick from that batch.

Role: `domain`. No socket, no file, no clock: the time and a `Transport` of [nvsim-net](../nvsim-net/README.md) are handed in, so a host and its peers run in one test. The design is in [co-op.md](../../docs/design/co-op.md).

| Item | Is |
| --- | --- |
| `Session` | One machine of a session, whichever role it has: `poll` once in every frame, `send` for a command of the player there, `leave` |
| `Host`, `HostSetup` | The machine that orders the commands, and how it starts |
| `Peer` | A machine that follows the host. `waits` says how long it stands still for want of a batch |
| `SessionEvent`, `Outcome` | What the program has to know: the answer to each command, who joins and leaves, that the session is over |
| `Characters` | Which commands bring the character of a player into the world and take it out again. `()` gives nobody one |
| `Numbers` | Everything that a session is tuned with. All of it is a first guess |

## One order

A machine sends a command at once, with the number that its player gave it. The host puts every command into the batch that it closes next, in the order in which they came. It closes a batch a few ticks before its tick: as many as a message to the slowest machine takes, and one more. All machines, the host too, make a tick only from its batch. Within a tick the inbox of the simulation puts the commands in one order, by the number of the player and then of the command, so nobody has to agree about that.

Every command that was sent has one answer: what the simulation said, `Dropped` when its player had too many waiting, or `Lost` when the session was over before its tick.

A peer without a batch waits and does not guess. When more batches wait than the host keeps ahead, the peer is behind, and makes several ticks in one call. The host does not wait for anybody. A machine that stays too far behind for too long is dropped, and its character leaves with a command in a batch, in the same tick for all.

## A stranger's bytes

Whose command it is follows from the link on which it came, and no message can say otherwise. A message that cannot be read, a command that is none, a number that does not rise or a tick that was never closed ends the session for the machine that sent it, and for nobody else. What a player may do is up to the `Grants` of the simulation, on every machine alike.

## Not here yet

- Comparing and repairing.
- **Joining** a session that runs, and going on without the host (#405). Until then `Host::seat` and `Peer::seated` put a player who starts from the same state into the session before its first tick. They ask nothing, so only a test may use them.
- **What players share**, such as quests, rewards and conversations: domains of their own beside the others, and commands like any other. The session needs nothing for them.
- **Prediction** of a player's own movement: the program that draws keeps it, from the commands in flight. The simulation never holds a guess.
- **Presence**, such as where another player looks: a message on `Latest` in nvsim-net, past the simulation.
- **Code mods in a session**: which of them follow the host's grants and budget goes into the rules, and a mod that is switched off becomes a command.
- **A real link**: an adapter that implements `Transport`, in a crate that may open a socket.

## Tests

[`src/tests/`](src/tests) has whole sessions over the bad link of nvsim-testkit. The rest is beside what it tests.

```sh
mise exec -- cargo nextest run -p nvsim-coop
```
