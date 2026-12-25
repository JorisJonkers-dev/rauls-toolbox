# nvsim-items

What containers and people hold, how it goes from one to another, and what lies in the world.

Role: `domain`. No file, no clock, no process. The rules are in [stacks](../../specs/inventory/stacks.md) and [time-and-cell-reset](../../specs/world/time-and-cell-reset.md), and the code names the claim that it follows.

| File or folder | Holds |
| --- | --- |
| `src/thing.rs` | `Thing`: a base form with its `Details`, which are a `Condition` and an `Owner` |
| `src/contents.rs` | `Contents`: the stacks of one holder, with the limit of a count |
| `src/holder.rs` | Who can hold things: a container that is in the world, and a person or a creature |
| `src/stores/held.rs` | What everybody holds, with `add`, `remove`, `remove_any` and `move_things` |
| `src/stores/lying.rs` | What lies in the world other than as one plain thing, with `take_reference` and `drop_things` |
| `src/forms/`, `src/commands/`, `src/events/`, `src/rows/` | One file for each kind of form, command, event and row |
| `src/section.rs` | The section `items` of a save |

## Rules of this domain

- **One set of functions.** Commands, script functions and systems call the functions in `src/stores/`. Each looks at everything first and writes after that, so a move happens whole or not at all, and a refusal has a reason.
- **No move makes or loses a thing.** `add` makes things and `remove` destroys them, and nothing else does. A test plays random moves and counts from outside.
- **Equal things are one stack.** Two things with another condition or another owner are not equal.
- **A holder has room for 2,147,483,647 of one base form**, all stacks together, so every count is a number that a script can hold. Nothing else limits a holder yet.
- **What lies in the world is a reference** of `nvsim-world`. Whoever takes it gets all that it stands for, and it is not in the world any more. What is dropped is a new reference for the whole count, with its details.
- **The first command wins.** Two players who take one thing in one tick are served in the order of the commands. The second gets a refusal, like somebody who comes a minute late.
- **The save holds only what somebody has looked into.** A thing whose plugin is missing sleeps in the save, and so does everything of a holder that is missing. A thing whose owner is missing is there and belongs to nobody.
- **The section is restored after that of `nvsim-world`**, because it takes the references out of the world again that somebody has taken.
