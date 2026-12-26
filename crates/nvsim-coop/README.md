# nvsim-coop

A session of a host and its peers. Every machine runs the whole simulation. The players send their commands to the host, which puts them into one batch per tick, and every machine makes the tick from that batch.

Role: `domain`. No socket, no file, no clock: the time and a `Transport` of [nvsim-net](../nvsim-net/README.md) are handed in, so a host and its peers run in one test. The design is in [co-op.md](../../docs/design/co-op.md).

| Item | Is |
| --- | --- |
| `Session` | One machine of a session, whichever role it has: `poll` once in every frame, `send` for a command of the player there, `leave` |
| `Host`, `HostSetup` | The machine that orders the commands, and how it starts |
| `Joining`, `JoinSetup` | A machine that asks whether it may join, and what it brings. `Session::join` starts it, `Session::accept` agrees to the rules of the host |
| `Peer` | A machine that follows the host. `waits` says how long it stands still for want of a batch, and `confirmed` to which tick it can go back |
| `SessionEvent`, `Outcome` | What the program has to know: the rules that a host offers or why it refuses, the answer to each command, who joins and leaves, that the session is over |
| `Repair`, `Repaired` | A repair of this machine, as one line for the run log |
| `Characters` | Which commands bring the character of a player into the world and take it out again. `()` gives nobody one, and `Bodies` gives everybody a body that walks about |
| `Numbers` | Everything that a session is tuned with. All of it is a first guess |

## One order

A machine sends a command at once, with the number that its player gave it. The host puts every command into the batch that it closes next, in the order in which they came, and of the wishes to move [one of each player](#one-wish-for-each-tick). It closes a batch a few ticks before its tick: as many as a message to the slowest machine takes, and one more. All machines, the host too, make a tick only from its batch. Within a tick the inbox of the simulation puts the commands in one order, by the number of the player and then of the command, so nobody has to agree about that.

Every command that was sent has one answer: what the simulation said, `Dropped` when its player had too many waiting or a wish to move was skipped, or `Lost` when the session was over for them before its tick.

A peer without a batch waits and does not guess. When more batches wait than the host keeps ahead, the peer is behind, and makes several ticks in one call. The host does not wait for anybody.

## One wish for each tick

A machine sends one wish to move for each of its ticks, and a link can deliver three of them at once and then none for two ticks. A batch has one wish of a player, so the host does in one tick what the player did in one, and the body goes the way that the player saw. The others wait for the next batches, and so does whatever that player sent after them. `src/waiting.rs` does this, and it counts batches and no time, so the same messages always give the same batches.

**How many wait is what the link needs, and the link shows it.** Nothing is asked for beforehand. A batch that finds no wish of a player leaves one more for later:

| When | Then |
| --- | --- |
| The link is steady | Every wish is in the next batch, as without a store |
| Wishes come late and the body **stood** | All of them are done, one in each batch. From then on that many are there when the link is late again. Nobody sees that, because nobody moved |
| Wishes come late and the body **moved** | It went on with its last wish, as the simulation lets it for 30 ticks. So as many of the late ones are skipped as batches had none, and it does not go that way twice |
| The same for the third time in 60 ticks | They are kept, also for a body that moves: it goes too far once, and not each time |
| One more than needed was there after every batch for 300 ticks | One is skipped, and after 60 such ticks the next. So nobody stays late after a bad moment, and the wishes of a clock that is one percent fast are skipped one by one, about 36 in a minute. More than 1.6 percent fills the store |
| 15 are there and another comes | The oldest that is no jump is skipped |
| No wish came for 15 batches or more, also when the body stood | Only the newest is done, after the jumps: nobody runs the way of a long pause later |

**15 is a quarter of a second** at the usual rate (`Numbers::wishes_waiting`), and never more than `max_delay` of the rules. A message that was lost and sent again comes about one and a half round trips later, so this evens it out for a round trip of up to about 150 ms. The machine of a player moves its body on by itself for 30 ticks, and way there, batch and way back are in these too, so all of them would be too many. Every wish that waits lets the others see this player a tick later, and the player waits a tick longer for what else they do, such as opening a door.

A **jump** is never skipped for being late, nor is the newest wish. In the **first moments** nothing waits, because a new body stands. Who **leaves** takes their wishes along, and who comes back begins anew.

While the world **rests** in a conversation, nobody moves, and every wish is dropped at once. After it, a wish counts when the machine that sent it had made the tick in which the world goes on. So nobody walks off with what they pressed meanwhile. A machine can be a few ticks ahead of the host, and its wish waits until the host has made those ticks and knows. Only the few batches that were closed before the host knew of the rest still have a wish. It moves nobody, unless the conversation is over within half a second.

**Who sends too many** wishes, far ahead or in one lump, has 15 waiting and an answer for each of the others. Beside them 64 other commands of a player can wait.

## Joining

1. The newcomer says what it plays and which mods it has. The host answers with its rules, or with what differs, and that ends it. A host of another version of the protocol is named with its version. What has to be the same is [below](#what-has-to-be-the-same).
2. The player reads the rules and agrees, or leaves. Who agrees says which character they play: a number that their program has made once (`JoinSetup::character`). That can take some minutes. Only so many newcomers can read at the same time.
3. The host gives the machine a number, and sends a copy of the state after its last tick and every batch after that tick. A copy that is too old before all of it is sent gives way to a newer one.
4. The newcomer puts the copy in the place of its own state and makes the ticks after it. When it has caught up and its hashes are those of the host, it says for which tick. The host looks up whether it had the same, and answers with the same message, or with a newer copy.
5. With that answer the player plays: the host brings in the character with a command, so it comes in the same tick for all. No other machine can send that command.

Joining costs nobody else anything: the host goes on, and it does not wait for a machine that is getting the state. That machine has a time and a number of copies until it has to be done. Nothing else puts a player into a session.

## What has to be the same

The program says what is played (`HostSetup::played`, `JoinSetup::played`): the game and its plugins in their order, each with the SHA-256 of its whole file. `PlayedGame::read` makes that list from the files. The host compares **one digest** of it. A list with other plugins than the simulation has is a fault in the program, and the session does not start with it.

The digest decides alone. The newcomer sends the list too, and the host uses it only for the answer: the other game with both names, or each plugin that is missing, too many or in another version, and the first two that have another order. It names the first sixteen differences. A list that is too long for a message, from about four thousand plugins on, stays at home: whoever has the same plugins comes in all the same, and whoever has not hears only that they differ.

This finds mistakes and no lies. A newcomer that says the digest of the host and plays something else gets in, because nobody can see its files. That harms only itself: the host never takes state from another machine, and repairs that one all the time.

| What | Compared | Why |
| --- | --- | --- |
| The game | yes | It says by which layouts the records are read, and which rules hold |
| The plugins and their order | yes | They are what the simulation starts from, and the last one of two that change a record counts |
| The bytes of each plugin | all of them | Below |
| The tick rate | no, the host sets it | It is in the rules and in the state. No other setting changes the simulation today |
| Code mods that change the game | yes, on their own | `gameplay_mods`, each with the digest of its program |
| Folders, the saves, the ownership record, settings of the display | no | They differ between any two computers and change nothing in the simulation |
| Archives, textures, sounds, INI files | no | The simulation reads none of them |
| Meshes | no, and that is a gap | Below |

**The whole file, and not less.** Names alone let two versions of a mod meet, and size and head let through every change that only puts another number in the place of one. A digest of only those records that the simulation reads would let more people meet, such as two whose plugins differ in a text that is only shown. But it needs a list of what is read, and a record that is missing in that list is a difference that nobody hears of. The whole file refuses too much and never too little: also a translated plugin, and one that somebody opened and saved again.

**It costs time, and only for a session.** Reading 1 GB of plugins this way takes 0.6 seconds on a Ryzen 7 5800X3D, and 5 seconds without the instructions for SHA-256 that a processor of the last years has. A slow disk takes longer: 1 GB from one with 100 MB in a second is ten seconds. A player alone never pays that, because the simulation starts without it. So whoever opens or joins a session reads the list then, on another thread than the one that draws.

**A plugin that is changed while the game runs** is read as it is when the list is made, and not as the simulation read it. That shows in repairs, like the meshes.

**Meshes.** What is solid of a thing comes from its mesh, so two machines with other meshes of one wall let a body walk to other places. Nothing at the door tells them, because a digest of every mesh would mean to unpack all archives. Today the simulation gets no mesh yet, only the heights of the land from the plugins. When it does, the session finds out as with every other difference: from the first touch on, the same part of the state is repaired again and again, and the line in the run log counts it (`a_wall_with_another_mesh_shows_in_repairs_of_one_place_that_do_not_end`). The host is right meanwhile, and the player at the other machine is put back each time. Who hands the shapes to the simulation can then compare a digest of those that were used, which is the way to name the mesh.

## Leaving

A player leaves, or the host goes on without them: `Host::send_away`, a link that is gone, a machine that says nothing for as long as the rules allow, one that stays too far behind for that time, or one that sends what makes no sense. Each side tells the other why. A machine that stands still, because it waits for a batch or a part of the state, says that it is there all the same.

The character leaves with a command in a batch, so it goes in the same tick for all, also when it was only on its way into the world. Commands that are in no batch yet are not done any more. Who comes back joins like anybody else, on a new link and with a new number. Which character belongs to whom is up to `Characters`.

Two cannot play one character. The host refuses a newcomer who brings the one of somebody in the session, also of somebody who is still on the way into it, with "somebody in the session plays this character", and nothing changes for the others. With `Bodies` a character whose player has left belongs to whoever brings its number, and stands where it was left. Whoever loses the link and comes back at once can hear that refusal too, until the host has noticed that the old link is dead (`drop_after`), and then tries again.

**The number is no proof of who somebody is.** It is in the save, and every machine of the session has the state, so another player could bring it when its player is not there and get that character with everything it holds. That is a choice to make: the number can be tied to the key of the machine later.

## Going on without the host

A tick is confirmed on a machine when the machine has made it and its hashes were those of the host. Every so often a machine makes a save of such a tick, and it keeps the batches and the repairs that came after it. So it can go back to the last confirmed tick, whenever the host goes away: it takes the save and makes the ticks after it again. A copy of the whole state is confirmed by itself.

`Session::into_simulation` gives that state, also when the session ended for another reason. The program saves it, plays on alone, or makes a `Host` of it that the others join. What happened after the confirmed tick is lost, also when its batch is there, because nobody knows who else has it. Two players can have different ticks: `Peer::confirmed` says which, so that the newest is proposed.

A machine that was not compared for too long ends the session while it still can go back.

## Comparing and repairing

A session should need no repair: equal commands give equal states. Repairs are for what slips through, they are counted, and a rise is a fault to look for.

- Every machine hashes its state after the same ticks, shard by shard, with the rounded values. The host sends its hashes, and a peer compares each tick once, when both hashes are there. [`src/shards.rs`](src/shards.rs) says which stores are cut and how. A store that is not named there is one shard.
- A second difference in the same shard asks for that shard. One that went away by itself was a matter of rounding. A difference that never is in the same shard twice is repaired after a few comparisons in a row.
- The peer asks for shards as they are about one round trip ahead, makes its ticks up to there and waits. It puts them in as one step that sends no event, and catches up.
- More differing shards than a set number, or one that cannot be taken alone, ask for the whole state. The peer plays on until the copy is there, goes back to its tick, and makes the ticks after it again. No command is answered twice.
- A shard that was repaired again and again is asked for with everything in the same place, and the line for the run log says how often.
- The host gives one copy at a time, and the next one only after the time in which a peer can have compared twice.

The hashes of all shards are worked out anew each time and sent in full. That is the simplest way and not the cheapest: a world with many cells needs a measurement first.

## Time

The time is handed in, and a tick is due when its time has come. A host that cannot keep up makes a few ticks in one call and leaves the rest of the time out, so the game runs behind the clock on the wall and nobody has to make up for it.

A machine that sleeps for minutes finds that time gone at its next call. Nothing could arrive in it, so whenever this crate waits for another machine, a long time between two calls counts as a short one.

## A stranger's bytes

Whose command it is follows from the link on which it came, and no message can say otherwise. A message that cannot be read, a command that is none, a number that does not rise or a tick that was never closed ends the session for the machine that sent it, and for nobody else. A newcomer costs the host a line in a short list until its player agrees. The rules of a host have limits as well. What a player may do is up to the `Grants` of the simulation, on every machine alike.

## Not here yet

- **Which player goes on** when several have a save, and how the others find them: the lobby.
- **A save outside of `poll`**: the copy for a newcomer and the saves to go back to are made inside of the call. A large game needs a measurement first.
- **What players share**, such as quests, rewards and conversations: domains of their own beside the others, and commands like any other. The session needs nothing for them.
- **Prediction** of a player's own movement: the program that draws keeps it, from the commands in flight. The simulation never holds a guess.
- **Presence**, such as where another player looks: a message on `Latest` in nvsim-net, past the simulation.
- **Code mods in a session**: which of them follow the host's grants and budget goes into the rules, and a mod that is switched off becomes a command.
- **The mesh that differs**, by name. See [what has to be the same](#what-has-to-be-the-same).

## Tests

[`src/tests/`](src/tests) has whole sessions over the bad link of nvsim-testkit. The rest is beside what it tests.

```sh
mise exec -- cargo nextest run -p nvsim-coop
```
