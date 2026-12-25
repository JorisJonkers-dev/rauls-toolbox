# nvsim-conditions

The conditions that quests, items of quest stages, targets of objectives and lines of dialogue have, and later packages and perks: one reader, and one judge.

Role: `domain`. No file, no clock, no process, no state. The rules are in [conditions-and-topics](../../specs/dialogue/conditions-and-topics.md), and the code names the claim that it follows.

| Item | Is |
| --- | --- |
| `Condition` | One question to a function of the game, with whom it runs on, and what its result is compared with. `Condition::all` reads those of a record that has one list, `Condition::read` a single one |
| `judge` | Whether a list holds. Neighbours that are joined with OR are one part, and every part has to hold |
| `Asked` | Whom a list is about: the subject and the target |
| `Asks` | What a judge asks of the game: the result of a function, the number of a global, and somebody who is found from the subject. A test answers by hand |
| `Doubt` | Why nobody can say whether a list holds: the place of the condition, the function and what is missing |

## A new user of conditions

A form keeps a `Vec<Condition>` for each list in its record. To judge one, say who is asked and hand over an `Asks`. A domain that judges inside a tick gets one from [`nvsim-quests`](../nvsim-quests/README.md), whose trait `Around` has the answers of the game in one place.

A `Doubt` is no answer. Whoever gets one treats the list as one that does not hold, and says why where a player or an author can read it. It comes only when the unknown function decides: a list in which another part fails does not hold, and an OR in which another condition holds does.

## A function of the game

No crate here knows one. The number of a function is in the condition, and its two parameters are there as numbers and as the forms that they name, because only the function knows which of the two they are. Each domain answers for its own functions, and the crate that joins the domains asks them in turn.

A question changes nothing. A function of the original that changes something cannot be answered.

## What is refused

A record with a comparison or somebody to ask that no page knows, with a condition of the wrong length, or with a global or a reference of a plugin that is not there, gives no form. The list of problems at the start names it.

A parameter is never refused, because only the function knows whether it is a form or a number. One that names a plugin that is not there has no form, and the function then asks about nobody.

## What is a guess

Each stands in one place, so a measurement changes one line.

| Guess | Where | Waits for |
| --- | --- | --- |
| The comparison is in the top three bits of the first byte (C4) | `COMPARISON` in `src/condition.rs` | The request `dialogue-condition-byte` |
| OR binds more tightly than AND wherever the group stands, and an empty list holds (C11, C12) | `judge` in `src/judge.rs` | The request `dialogue-condition-groups` |
| A question about nobody gives 0 (C12) | `NOBODY` in `src/judge.rs` | The same |
| Two numbers are equal only when they are the same number, and nearly equal does not count | `Comparison::holds` | An observation, not requested yet |
| When the mark for the target is set and the field names somebody else, the field counts | `Condition::read` | An observation, not requested yet |
| Nothing after the first part that fails is asked | `judge` | An observation, not requested yet. It matters only for functions that change something |
