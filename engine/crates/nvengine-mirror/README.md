# nvengine-mirror

Entities that follow the simulation. The simulation owns every value that a script, a save, another player or a test can observe, and an entity only shows it. This crate has the one way in which that happens.

Role: `adapter`. The design is in [engine-extension.md](../../../docs/design/engine-extension.md#the-engine-mirror-d15).

| Item | Is |
| --- | --- |
| `MirrorPlugins` | The one plugin group of this crate |
| `Mirror` | The trait: how one kind of row becomes entities. The crate that shows a kind of row implements it once. |
| `MirrorPlugin` | Runs one `Mirror`. The crate of the mirror has it in its plugin group. |
| `Writes` | Says that a mirror writes components of one type |
| `MirrorWriter` | Writes entities for one mirror, and only the components that it `Writes`. Anything else does not compile. |
| `MirrorIndices` | Resource: the entity of every form that is shown, but for the mirrors that say with `IN_INDEX` that theirs are not in it |
| `RowHistory` | Resource: the row of every form after the last tick and after the one before it, and for the rest of the frame the last row of a form that went away in it |

## What happens in a frame

Everything is in the stage `Mirror`, after all ticks of the frame. The ticks are applied one after the other, the oldest first. In each one:

1. Entities of forms that are gone are removed, children before their parents.
2. Entities of new forms are made, parents before their children.
3. Rows that changed change their entity.

After the last tick, `Mirror::between` gets the last two rows of every form that moves, and how far the frame is between the two. That is also so in a frame without a tick. A form that is at rest costs nothing.

`RowHistory` lists what that was: `shown` has the forms that this frame shows otherwise than the last one, and `left` those that lost their entity. Whoever follows a mirror goes by these two lists and looks at nothing else. To ask Bevy which components changed looks at all of them, and a game has some hundred thousand references.

A full delivery, as after a load, removes every entity of the mirror and makes new ones. Nothing glides from where it stood in the game before. `RowHistory::is_new` says so for the frame, in which nobody goes by `left`. The rows and the index of the game before are gone at once, and its entities in the next frames, 20,000 in each.

## How to show one more kind of row

1. Write a component for what is shown, with the line `// state: mirror` directly above the type.
2. Write a type with `impl Mirror`, and `impl Writes<…>` for every component it writes. `spawn` makes the entity, `update` changes it, and `between` is for what stands between two ticks, such as a place.
3. Name the mirrors whose entities yours looks up in `PARENTS`.
4. Add `MirrorPlugin` of your type to the plugin group of your crate.

### A second mirror for the same forms

A form has one entity in `MirrorIndices`: that of the mirror which shows that the form exists. A mirror that shows something else about forms that another one shows already sets `IN_INDEX` to `false`. Its entities then stand beside those of the other mirror, with components of their own, and nobody finds them by their form: `MirrorIndices` gives this mirror too the entity of the other one.

- **A second mirror is right** when the rows come from another store and only some of the forms have one. The people among all references are such a case: a body is a reference with a place and an object like any other, and only a person looks somewhere and jumps.
- **The row of the first mirror gets a field instead** when every form of it has the value, or when the value says how the thing itself is drawn, such as its size or its turn. Two entities that both say where one thing stands would be wrong.

Two mirrors in the index that show the same form are a fault. That, two mirrors with one name and mirrors that are parents of each other in a circle are faults in the code: the engine stops in the first frame that has them and names them.
