# nvsim-dialogue

Conversations between the players and somebody else: who talks to whom, who leads, which line is said, which answers are open, and what a choice does.

Role: `domain`. No file, no clock, no process. The rules are in [conditions-and-topics](../../specs/dialogue/conditions-and-topics.md), and what players share is in [co-op](../../docs/design/co-op.md#what-is-shared-d38). The code names the claim that it follows.

| File or folder | Holds |
| --- | --- |
| `src/forms/topic.rs` | `Topic`: what a player can choose, and the three topics that the rules name: the greeting, the goodbye and the failed challenge |
| `src/forms/line.rs` | `Line`: one answer to a topic, with its quest, marks, conditions, texts, choices and scripts |
| `src/lines.rs` | `Lines`: the lines of each topic in the order in which they are tried. They follow from the plugins and are no state |
| `src/talk.rs` | `Talk`: one conversation, `Speech`: how far a line is, and `Answer`, which finds the text for the player |
| `src/stores/talks.rs` | The conversation that goes on and those that wait, with `start`, `choose`, `over`, `stop`, `enough`, `end`, `end_led_by` and `rests` |
| `src/stores/said.rs` | Which lines were said |
| `src/choice.rs` | Which line is said, and what the player can answer |
| `src/system.rs` | The system `dialogue.talks`: moves the conversation on and runs the scripts of the lines |
| `src/votes.rs` | `Votes`: what the others would choose. No part of the simulation |
| `src/commands/`, `src/events/`, `src/rows/` | One file for each command, event and row |
| `src/section.rs` | The section `dialogue` of a save |
| `src/lib.rs` | `Talking`: what this domain asks of the game around it, beside `Around` of [`nvsim-quests`](../nvsim-quests/README.md) |

## The world rests

**While a conversation goes on, the world rests, alone and with others, and every player is in it** ([P21](../../docs/design/README.md)). A conversation can be forced on a player in the middle of a fight, and nobody may die because he cannot leave it.

- `rests(talks)` says whether the world rests. It is no state of its own: it is so while there is a conversation, so the save and the hash have it.
- The ticks go on, and with them the commands of a conversation, the system `dialogue.talks`, and `quests.results` for what a line starts. Everything else stands still: the clock, the scripts of the world, and whatever moves, fights or waits for a time. Whoever joins the domains does that. This crate stops nothing itself.
- **One conversation goes on at a time.** One that begins meanwhile waits, whoever began it, and they come in the order in which they were begun. So a script at the end of a line can begin the next one. There can be 32, those that wait included, and one more is refused. The next one begins in the tick in which the one before ends, and the world rests as long as one waits, so nobody is hurt between two.
- **It never rests for ever.** A conversation ends when nothing is left to say, when its leader is not here any more, and when nobody leads and no player is here. A leader who is here and does not answer holds nobody: with the command `enough` each of the others says that he wants it to end, and when all of them do it ends without a choice. Whatever the leader does takes that back, and who leaves does not count any more. A line that has begun is finished first (see [below](#how-a-conversation-goes)). With two players the other one can do it alone. Who plays alone can let it wait, like any menu.

## How a conversation goes

1. `start` names the one who speaks, and the player who leads when there is one. The command needs `dialogue.run`, because it works from any distance; a player uses the person instead, which `nvsim-game` joins. The first topic is the greeting unless another is named.
2. The system looks for a line of the topic. It takes the first one that can be said: its quest runs, the conditions of the quest and its own hold, and it was not said already when it is said once. Of a random group it draws one of those that can be said.
3. The line begins: the event `said`, and its first script.
4. The line goes on until `over`. How long it takes is the length of a sound file of the player, and the simulation reads none. The machine of the leader sends it when the sound has ended or when he skips the rest. While nobody leads, that of any player does, and the first one counts.
5. The second script runs, and what it starts in the quests is done. A goodbye ends the conversation. Otherwise the topics that the line names are open, those of which a line can be said. Without one the top-level topics are open, and without those a line of the general goodbye is said and ends it.
6. `choose` names one of the open topics, and it goes on at 2 with the line whose text the player saw. When that one cannot be said any more, another line of the topic is looked for.

- **A line that has begun is also finished.** When the conversation ends in the middle of it, because the leader has left, because the others have enough, or by `stop`, its second script runs first, once, and what it starts in the quests is done. Then the conversation ends, in the same tick, or in the next one when `dialogue.talks` has run already. The world rests until then, and a save has it. So a lost connection cannot block a quest, also when the line is said once. It gives to the players who are still here. When the leader is not, the first player who is here pays for him, in the order of the ids of the characters, which is the same on every machine. Only when the one who speaks is gone, or has died, does it not run, because there is nobody to run it on: `end` is for that. A save that is loaded without a plugin that the conversation names has no such conversation any more. That script can begin a conversation with somebody else, but not the same one again, so who stops one is out of it.
- **Every wait has a number**, the turn. `choose`, `over` and `enough` name the turn that their sender saw, so one that comes late or twice is refused and hits nothing else. `stop` names none, because who leads goes away whatever is said.
- **No loop.** A conversation goes on by at most one line in a tick and waits for a player after each, so a topic may lead to itself. At most 256 answers are open at once.
- **A list that nobody can judge does not hold.** The line is passed over, and the event `passed` says which function was asked. One look tells 32 of them at most.
- **A draw is the same on every machine.** Its number comes from the tick, the one who speaks and the topic. An answer is drawn once, and keeps its line until it is chosen.

## Several players

- **Every player who is here is in the conversation** (P21), wherever his character stands, also one who joins meanwhile.
- **One player leads** (P9): the one who began it. He chooses, he is the acting player of every script of the conversation, and the conditions about the target ask him. What a script gives goes to everyone who is here, and he pays, as with [quests](../nvsim-quests/README.md#several-players).
- **The others see the same row and vote** (P17) with `Votes`, which is a matter of the display. The machines of a session send votes to each other beside the simulation: no command, hash or save has one. Only that they have `enough` is a command, because it ends something.
- **A conversation without a leader**, which a script began, asks its conditions of each player and says a line when it can be said to one of them. The first player who chooses leads from then on. Who only skips a line does not.
- **It ends without a choice when its leader is not here any more** (P17), and the world goes on. A line that has begun is finished first. Somebody else can begin it again, from the greeting.
- **Who was not there** missed what was said before he joined. A line that is said once was said for all players. From then on he is in it, votes, and is rewarded for what scripts give.

## What a script engine has to join

`Talking` is implemented once, where the domains are joined, by whatever implements `Around` for the quests.

1. **`run`** gets a `Script` whose owner is `UnitOwner::Info` with the line, and `end` for the second script. It runs on the one who speaks, `on`. The rest is as with quests.
2. **Functions that begin a conversation** call `stores::talks::start` with the acting player as the leader. A function that says a single line to nobody in particular is not part of this domain.
3. **`challenge`** says whether the player succeeds in a speech challenge. No page says what decides it.
4. **Whoever knows that somebody has died or has left the world**, which a script of the conversation can do, calls `end` for him, and `end_led_by` for a player. After `end` no script of the line runs, and after `end_led_by` its second one does.
5. **The topic of a line.** `register` gets a function for it, because only the groups of a plugin say it, and a form could not ask for that when this was written.

## What a menu needs to show a conversation

Subscribe to `TalkRow`, which stands under the one who speaks. Every player sees the one whose `is_waiting` is not set.

- `line` is what is being said. The form `Line` has its texts in `responses`, one after the other, and its sound is found by the id of the line.
- `answers` is what the player can say, in the order for the menu. `Answer::text` gives the text of each: the prompt of the line, or else that of the topic.
- `leader` says who chooses. A player who is not it gets the same list for his vote, and cannot close the menu.
- `enough` says who of the others wants it to end.
- Send `over` when the sound of the line has ended or the leader skips it, and also without a leader, `choose` with a topic, `stop` when the leader closes the menu, and `enough` when another player has enough, each with the `turn` of the row where it has one.

A text is read once when the game starts and cut at 4,096 bytes. No row, event or save has one.

## What a tick costs

`cargo bench -p nvsim-dialogue --bench tick`, on a desktop with an 8-core x86-64 processor that did other work as well. 500 quests run, each with an objective that has two targets with conditions, and 20 people want to talk to the players, so one conversation goes on and 19 wait. 200 topics are on the top level, with three lines each. A tick at 60 per second is 16,667 µs.

| What | Middle |
| --- | --- |
| A tick without a quest | 0.3 µs |
| A tick with 500 running quests | 6.8 µs |
| The same with a conversation that waits for a player, and 19 that wait for it | 8.4 µs |
| A tick that looks for a line | 12 µs |
| A tick that looks for what the player can answer | 158 µs |
| The tick in which all 500 quests reach a stage | 854 µs (one run) |

A look for the answers asks up to 600 lines here. It happens once after a line, and not in every tick.

The functions of the game answer at once here, so their own time comes on top.

## What is a guess

Each stands in one place, so a measurement changes one line.

| Guess | Where | Waits for |
| --- | --- | --- |
| The lines of the quest with the highest priority come first (C27) | `Lines::new` in `src/lines.rs` | The request [`dialogue-line-choice`](../../specs/observations/dialogue-line-choice.md) |
| Two quests with one priority come in the order of their ids, and two lines that name the same one in the opposite order of theirs | `Lines::new`, `chained` | The same |
| Say Once counts for all players and everybody who has the line (C21) | `src/stores/said.rs` | The same |
| A choice is shown when a line of it can be said (C24) | `Look::answers` in `src/choice.rs` | The same |
| The highest priority comes first in the list of the player (C36) | `Look::answers`, `Lines::new` | An observation, not requested yet |
| Choices of which none can be said lead to the top-level topics (C37) | `Look::answers` | An observation, not requested yet |
| Without a greeting the conversation does not open: it ends in the same tick (C38) | `look_for` in `src/system.rs` | An observation, not requested yet |
| The conditions of a quest are asked about the speaker and the player, like those of the line (C39) | `Look::holds` | An observation, not requested yet |
| The answers and their lines are looked for once, when the line before is over, and not in every frame (C13). The chosen line is asked once more | `after`, `look_for` | An observation, not requested yet |
| A line in the middle of which the conversation ends has been said, and its second script runs all the same. That is a choice of this engine: no page says what the original does | `break_off` in `src/stores/talks.rs`, `finish` in `src/system.rs` | An observation, not requested yet |
| A failed challenge is answered with the first line of its topic that can be said (C33 says that the line is linked) | `look_for` | An observation, not requested yet |

## What is missing

- The marks Say Once A Day, Low Intelligence and High Intelligence, Info Refusal, Run For Rumors and Always Darken: their lines are treated like others. No page says what they ask.
- Topics that a line adds to those that the player knows, the lines that a line follows from, and the links to other topics.
- The person that a line names as its speaker, and the next speaker of a line. So two people who are no players do not talk to each other (C31, C35).
- Topics of other kinds, such as combat and detection, are read like any other and nobody asks for them.
- The world does not rest yet: nothing outside of this crate asks `rests` until the domains are joined.
