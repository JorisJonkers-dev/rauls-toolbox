# nvengine-ui

Every menu as one tree of parts: the menus of the engine, those of mods, and later the menu files of mods. It knows what a menu is, which one is open and what has the focus. It draws nothing on a screen: [nvengine-ui-bevy](../nvengine-ui-bevy) does.

Role: `domain`. It holds rules over plain values and knows no Bevy, no device and no clock. That is why it is a crate of its own: `nvengine-codemod`, a `service`, will hand on the menus of mods, and a service cannot depend on anything that knows Bevy. The design is in [engine-side.md](../../../docs/design/engine-side.md#menus).

| Item | Is |
| --- | --- |
| `UiModel`, `Node` | A menu as its owner describes it: a list of parts, each with a name, a kind, values, a fallback text, the names of the parts in it, and an action |
| `Branch`, `parts` | How a menu is written in Rust, one function for each kind of part |
| `UiTree`, `Limits`, `UiProblem` | A menu that was checked, what a stranger can send at most, and why one is refused |
| `UiHost` | What is open for one player: `handle` does what an owner asks for, `navigate`, `turn`, `activate` and `back` are the steps of a player, `point`, `press`, `release` and `wheel` are the mouse, `write` and `erase` the letters of a keyboard |
| `UiAnswer` | What the player did, with the owner, the menu and the player |
| `UiRenderer`, `Shown`, `Places` | The seam for what draws. It says where the parts are, and the focus moves by that. |
| `PlainText`, `spoken` | A menu as lines of text, and the sentence for the part with the focus |
| `Theme`, `Texts` | Sizes and colours, and the engine's own texts, a table for each language |

## The parts

| Kind | Its values | With a controller |
| --- | --- | --- |
| `column`, `row` | `wide` of a column, for a menu that needs more room; `even` of a row, for parts that are equally wide | |
| `list` | `wide` | Scrolls to what has the focus. A page without a list gets one, and a menu without any is one. |
| `tabs`, `page` | `shown`, the name of a page; `text`, the name on the page | The shoulder buttons turn the pages. The names are a row above, and the one with the focus is shown. |
| `text` | `text`, `look`: `title`, `heading`, `plain`, `quiet`, `warning` | |
| `button` | `text` | Confirm presses it |
| `switch` | `text`, `on` | Confirm turns it |
| `slider` | `text`, `value`, `least`, `most`, `step` | Left and right move it by a step. Where nothing is above or below, up and down lead to what stands beside it. |
| `choice` | `text`, `options`, `chosen` | Left and right take the next one, and confirm goes round. Up and down are as with a slider. |
| `field` | `text`, `value`, `most` letters | Confirm shows a keyboard on the screen. With a real keyboard one writes into the field itself. |
| `bar` | `text`, `value`, `most` | |

Every part can have `about`, a sentence that is shown while it has the focus, and `off`, when it cannot be used now, with all that is in it. Without `text` the fallback text counts. A value that nobody knows is no fault.

A kind that this engine does not know shows its fallback text with the parts in it below, and is a button when it has an action.

## What to know

- **The parts are a list and not a tree in a tree.** Each says by name which others are in it. The types of the interface for code mods cannot contain themselves, so the menus of mods come like that anyway, and data without a depth of its own cannot fill the stack.
- **What is open stays when something is refused.** `UiProblem` says why, for the run log. A mod does not get it: in a session the same mod runs on every machine, and only one of them has the menu.
- **Nothing here is a command.** A `UiAnswer` changes nothing, and a menu is neither saved nor hashed.
- **A menu says of which mod it is.** `Shown::of_mod` has the id of the mod, and whatever draws has to show it, also over the keyboard on the screen.
- **A menu of a mod comes below those of the engine**, and below the one in which the player is writing.
- **The value of a part is the new one at once.** The owner hears it, and can change it with a `UiPatch`.
- **A step back closes a menu**, and its owner hears it. A menu of the engine can say what it does instead: the action of its first part, the column or the list around all others. A menu of a mod cannot, so a player always gets out of it.
- **A text that is longer than the screen is read with the directions.** A step up or down that leads out of a list, or nowhere, first moves the list by half of what is seen, as long as there is more of it.
- **A button without an action** can have the focus, and nothing happens when it is pressed.
- **A page stays the one that the player turned to** when the owner makes the menu anew, unless the owner names another.

## How to add a part

1. An entry in `Kind` with its lines in `Kind::read`, and a function that makes one, all in `src/parts.rs`. From here on the compiler names what is missing.
2. In `src/host.rs`, what a controller does with it.
3. In `src/plain.rs`, its line of text, and in `pieces.rs` of `nvengine-ui-bevy` its boxes.
4. A test for the controller in `src/host/tests.rs`, a place in `every_kind` of `nvengine-ui-bevy`, and a row in the table above.

## Open

- The name of a mod is its id. A name from its manifest can come with the calls for mods.
- `PlayerId` is here until the simulation knows the players of a session.
- There is one table of texts, the English one.
- The keyboard on the screen has the letters of English only.
