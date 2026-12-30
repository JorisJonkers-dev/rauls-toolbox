# nvengine-ui

Every menu as one tree of parts: the menus of the engine, also as the menu files of a game show them, and those of mods. It knows what a menu is, which one is open and what has the focus. It draws nothing on a screen: [nvengine-ui-bevy](../nvengine-ui-bevy) does.

Role: `domain`. It holds rules over plain values and knows no Bevy, no device and no clock. That is why it is a crate of its own: `nvengine-codemod`, a `service`, will hand on the menus of mods, and a service cannot depend on anything that knows Bevy. The design is in [engine-side.md](../../../docs/design/engine-side.md#menus).

| Item | Is |
| --- | --- |
| `UiModel`, `Node` | A menu as its owner describes it: a list of parts, each with a name, a kind, values, a fallback text, the names of the parts in it, and an action |
| `Branch`, `parts` | How a menu is written in Rust, one function for each kind of part |
| `UiTree`, `Limits`, `UiProblem` | A menu that was checked, what a stranger can send at most, and why one is refused |
| `UiHost` | What is open for one player: `handle` does what an owner asks for, `navigate`, `turn`, `activate` and `back` are the steps of a player, `point`, `press`, `release` and `wheel` are the mouse, `write` and `erase` the letters of a keyboard |
| `UiAnswer` | What the player did, with the owner, the menu and the player |
| `Arrangement`, `Faces` | Where the parts of a menu stand, with the fills, pictures and words that are no part of it. Whoever says that for a menu is a `Faces`: `StandIns`, our own face of each menu, or `FileMenus`, which has the menu files of the game and its mods beside that. |
| `tiles` | The menus of the engine out of menu files: `FileMenus`, `WhichFace` for what the player chose, the seam `MenuFiles` through which it gets them, `Note` for the run log, `Atlas` for a picture with several ones in it, and `palette` for the colours in the settings files of a game |
| `bindings` | Which part of a menu is which tile of its file, as one small file for each menu and game, and `survey`, which counts how well a menu file fits |
| `UiRenderer`, `Shown`, `Places` | The seam for what draws. It says where the parts are, and the focus moves by that. |
| `PlainText`, `spoken` | A menu as lines of text, and the sentence for the part with the focus |
| `Theme`, `GameLook`, `DisplayColour` | Sizes and colours; the modern look for each of the two games, the one like each original and a plain one; and the colour that the player chose |
| `Tones`, `TONE_AT` | The five colours into which the light of a photograph goes over |
| `When`, `Moon` | A minute and a moon of the game, as the simulation says them |
| `Keys` | What is on the keys that the line at the lower end of a menu names |
| `Game`, `looks` | Which game is played, by the word of `nvplay-contract`, and all that depends on it in a menu: the look, the page for play, and the pictures of the first screen. No other file here asks which game it is |
| `Texts` | The engine's own texts, a table for each language |
| `screens` | The screens of the engine, one file each in `src/screens/` |

## The screens

A screen is a pure function: what the simulation says and what the player chose go in, a menu comes out. What the player does with it comes back as a wish, which the screen reads from the `UiAnswer`. It holds no state of the game, draws nothing and reads no file.

| File | Shows | Its owner gives it |
| --- | --- | --- |
| `in_front.rs` | What the player can use: one line, or nothing. It is no menu and stands beside the world, in every look without a box | The thing in front of the player, and what the line was about in the frame before |
| `conversation.rs` | Who speaks, the line, and then the answers. In a session also who leads, what each would answer, and how to get out. For who does not lead a press is a vote | The row of the conversation, the votes, the names of who is here, and a `Seen` that it calls in every frame |
| `start.rs` | The first screen: the name of the game or of the made-up world, the entries, a card with the last save, and behind them a picture | The name, what the player can do there, and what it knows about the last save |
| `pause.rs` | The pause with its entries, where the player is, his quest and how he stands; and as a second menu on top of it the question before he leaves | Whether he plays alone, as the host or as a guest; whether he can save and load; what is saved; a `Here` with what the simulation knows; how long the question is there |
| `settings.rs` | The pages of the original with its options, and those of ours below them, which of them are changed, and a panel about the one with the focus; the question before a page gets its defaults; and the preview on the whole screen. Beside an option that `is_seen` the panel has two pictures with a line between them, by the roles `BEFORE` and `AFTER`, and `preview` of the arrangement says how large they are, whoever made that | Each setting that the engine has, with its part and its default, and the game that is played |
| `load.rs` | The characters, and the saves of one, each with a panel about the row with the focus and its picture; what can be done with a save; the questions before something is deleted; the name of a save, and that of a new character | The characters with their saves, how much of the running game is saved, what is written, and how long a question is there |
| `loading.rs` | [The place that is loaded](#the-loading-screen), a hint, the day and the moon there, something that turns, and how far it is | A `Loading`, whenever more of it is there |

What is not known is `None` in all of them, and then the panel, the line or the card for it is not there. Nothing is made up.

**Its owner calls it in every frame** and keeps the last answer. When the new menu is another one, it gives the `UiHost` an `Update` with all of its parts, and only at first an `Open`: that one puts a menu on top of others, such as the pause. A part keeps its name as long as it means the same, so the focus stays where the player put it.

**What the engine cannot do yet is grey** and stays where the original has it. It can have the focus, so a player and a screen reader hear why. `May` says it for an entry; for an option of the settings it is enough that nobody declares the setting.

**The picture is a table** at the top of each file, `PICTURE`: for each part where it stands and how it looks. What a screen has and the order of it follow the menus of the original, as far as its manual and our specs say; the rest is marked `[hypothesis]`. What this engine adds, such as who leads and the votes, stands below that. The words are our own.

**A new one** is a file in that folder, which the build finds, and its words in `src/texts.rs`. No list changes. Its tests, in `src/screens/<name>/tests.rs`, read it as plain text. `cargo fmt` does not find these files, so format them with `rustfmt --edition 2024 <file>`.

## The loading screen

`loading.rs` has the menu, and two files of its folder what is behind it.

**`spinner.rs`** is the list of what can turn: nine spinners by their words, and `WhichSpinner`, what the player chose. An arrangement says where one stands, `Drawn::Spinner`, and `nvengine-ui-bevy` draws it.

**`hints.rs`** is the table of all hints. Each has its text, `only`, all that has to be so for it, and `from`, why it is true. `Hints::next` gives the next one that fits, and none twice before all were there. To add one, write a line in that table:

- one or two short sentences in plain English, in our own words, no longer than two lines on the smallest screen;
- the name of an action in braces where its key stands, such as `{body.jump}`. A hint about an action without a key is not shown;
- in `from` the setting or the crate that does it here, or the claims of `specs/` that say it of the games. A test looks whether those are `[documented]`.

The claims stand on these public pages. No sentence of any of them is in a hint.

- The manuals of [New Vegas](https://store.steampowered.com/manual/22380) and [Fallout 3](https://store.steampowered.com/manual/22300) on Steam
- The wiki of the Garden of Eden Creation Kit, [geckwiki.com](https://geckwiki.com/index.php?title=Settings): the page of settings and those of the script functions that the claims name
- The records of [weapons](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WEAP.html), [ammunition](https://tes5edit.github.io/fopdoc/FalloutNV/Records/AMEF.html) and [creatures](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CREA.html) at fopdoc
- The guides at [gamerguides.com](https://www.gamerguides.com/fallout-new-vegas/guide/character-creation/skills) and [gamepressure.com](https://www.gamepressure.com/fallout3/threats/z81689)
- Wikipedia on [New Vegas](https://en.wikipedia.org/wiki/Fallout:_New_Vegas) and [Fallout 3](https://en.wikipedia.org/wiki/Fallout_3)
- [Combat and difficulty in Fallout 3](https://gq-game-mods.blogspot.com/2012/03/fallout-3-combat-and-difficulty.html), [New Vegas beside Fallout 3](https://wuphonsreach.github.io/blog/2010/10/23/fonv-new-vegas-vs-fallout-3.html) and [companions in Fallout 3](https://www.thegamer.com/fallout-3-things-companions-no-sense/)
- The page of [a mod about noticing](https://www.nexusmods.com/newvegas/mods/66347?tab=docs)

**A screen from elsewhere**, such as one from the files of the player, gives a `Loading` its own `picture`, by its path in the game or by a role that somebody gave it before, its text as the `tip`, and `letters`, the colour of all that is written. Its picture keeps its own colours, and its text gets up to six lines.

## Where the parts stand

A menu says what is in it, and an arrangement where that stands. The host asks its `Faces` for one whenever a menu, the theme or the shape of the screen changes. Without an arrangement, as in the plain look, a menu is a card in the middle and what draws lays it out.

- **An arrangement has a screen of its own**, `units`, such as 1280 by 960, and what draws makes it as large as the real one. So a place is the same number on every screen, and the size of the menus changes the letters.
- **A part without a place stands in the one around it**, and is laid out there. Our own face gives a place to a list and none to its lines; a menu file of the game can give one to each part.
- **Pictures and letters are named by what they are for**: `Source::Game` is a path among the files of the player, `Source::Free` a role such as `first screen new-vegas`, and `Font::Display` the letters of the display. Which file that is, one table in `nvengine-ui-bevy` says.
- **A colour is a tint with a brightness**, `Paint`, so it follows the colour that the player chose. The text of the first screen and of the pause has a tint of its own.
- **What is seen around a menu** is `Around`: nothing of what is open below, only its pictures, or everything, as with a question over the pause.

`src/stand_in.rs` is our own face of the menus, in two looks:

- **The modern one**, which everybody gets. What its menus share is in `src/stand_in/modern.rs`: how far everything stays from the edges, the title, the entries, the line with the keys, and the shades that make a picture dark enough to read on. Its numbers are those of drawings that are 1080 high. On a small screen, or when the player makes the menus larger, the title gets smaller, then the panels beside the entries are left out, and a list scrolls. `src/stand_in/modern/tests.rs` looks at every page on six shapes of screen: nothing overlaps, nothing leaves the screen, and every text has a contrast of 4.5 on whatever is behind it.
- **The one like the original**, for `ui.look` = `original`. It arranges the menus by the shares of the screen in [the spec](../../../specs/menus/start-pause-settings.md). Each of those shares is a `[hypothesis]` that request `menu-layout-start-pause-settings` measures, and all of them are in `Shares`.

The first screen, the pause, the settings, the loading screen, a question, the conversation and the keyboard have their own places; every other menu, also that of a mod, is a box.

## Menus out of menu files

A menu of the engine has two faces, our own and that of its menu file. `WhichFace` says which one is shown:

| Value | Shows |
| --- | --- |
| `Auto` | The file when a mod brings it, or a piece that it puts in. Otherwise our own. |
| `Ours` | Always our own |
| `Files` | Always the file, also that of the game itself |

Who brings a file says `MenuFiles::is_of_a_mod`: one that a mod brings as the game has it is still that of the game. The two faces know nothing of each other: `FileMenus` gets ours as a `Faces`, so another design of our menus is another one of those.

The menu stays the one of `screens`, with its entries, its words and what follows from a press. Only where its parts stand and what is seen there comes from the file. So the ways of a controller, a screen reader and the tests are those of every other menu.

1. `FileMenus` looks for the binding of the menu, reads the file with its pieces (`nvdata-menu`) and makes its tiles (`nvsim-menu`). It keeps what it read as long as the same files are mounted.
2. Each part gives its text and its value to the traits that the binding names. A list makes a row from a template for each part in it.
3. The tiles are worked out, and the size of each text goes back into them, because other tiles count on it.
4. Every tile that is seen becomes a fill of the arrangement, and each bound one is the place of its part. Such a part is `hollow`: nothing of it is drawn again.
5. A tile that can be clicked and that nothing is bound to becomes a button (`with_added`). When it stands between the entries of a list, it is one of that list.

**A binding is data**, in `src/bindings/<game>/<menu>.toml`. The top of `src/bindings.rs` says how one is written. For the two games the first screen, the pause and the settings have one, all in the file of the first screen. The display while playing has one for both games in `src/bindings/display/`, because its file names the same tiles in both, and so has the wrist computer in `src/bindings/wrist/`: three, one for each section, because each is a file of its own (C43 of `specs/menus/wrist-computer.md`). Which tile is which part is in no public page: it was found in the files of both games by their ids and by how the tiles stand to each other (C49, C52), and request `menu-bound-traits` measures it in the running game. Whoever knows better changes only these files, with where it is from.

**The list of the games** (`src/tiles/face/list_box.rs`) is the one that both have in `menus/prefabs/list_box.xml`. What their program tells it, this engine does: how many rows there are, where each one stands, around which one the frame is, and how far it is scrolled. It shows only whole rows.

Where the options of this engine need more than those of the game, the row gets it: the arrows of a choice stand so far apart that its widest value has room (`aside`), the number of a slider stands at the end of its row (`number`), and the keys for a step are written as words, from the note of their part.

**The fonts of the game** (`src/tiles/fonts.rs`, `nvdata-font`): `FontFiles` says which number is which file, from the settings files of the game, and `GameFonts` holds those that a menu is written in. A text is measured and broken with the table of the font, so everything that counts on its size is where the file means it. `StandsIn` says how wide a letter is that the font lacks.

**The colours of the game**: `tiles::palette` reads them out of its settings files, and `looks.rs` has those of a game that says none.

**With a controller in the hand** (`Keys::pad`) the values that all menus share say so, and the file shows its pictures of the buttons (C56).

**The program of the game puts things into some files**, and a binding says what: `[[put]]` makes a tile out of a template, `[[stand]]` says where one stands for which the file has no place, and a place that a mod wrote into its file counts more. With `only` nothing is seen that no part of ours fills. `[[absent]]` names what the file shows and nobody can say yet: it is not seen, and the report on the files of a player counts it by that name.

**The settings wear the look of the file** (`src/outfit.rs`): with `[outfit]` in the binding, `WhichFace::Files` and a modern theme they keep the arrangement of `screens/settings.rs`. `tiles/face/outfit.rs` fills the tiles of the file with a page that is made up for it, with one full bar and one choice that has the focus, and takes the fonts and the pictures of the bar, the arrows and the line from those tiles. `Outfit::dress` makes the theme: `worn`, with the fonts and the colours of the game. `Outfit::veil` is the even dark behind the page. It lets through no more of white than the thinnest letters bear with a contrast of 4.5 to 1, and never more than a twentieth, so a white picture is as dark behind the letters of every look. Whoever draws has a shape of its own for each picture that is not there. The file itself is shown when a mod brings it, and with the look `original`. The saved games, every question and the loading screen wear the same (`wears` in `src/tiles.rs`), also when a mod brings the settings; `Outfit::on` arranges them.

`survey` counts what comes of a menu with the files of a player: pictures and fonts that are missing, parts that are outside the screen or over each other, and why a menu is refused. It names nothing of the files.

**The ground behind what is read** (`src/tiles/face/ground.rs`) lies there when the binding says `ground = true`. `src/contrast.rs` says how dark it is for a colour: a text without the focus keeps the contrast of 4.5 to 1 that the W3C asks for, with white behind the ground. No text on it is dimmer than that. The bindings of the three menus have it, because their texts stand on the picture or on the world.

**The preview of an option** (`src/tiles/face/preview.rs`) has no tile in any file of a game. It gets the largest place in the shape of a screen that nothing of the file is in, as near to the options as it can be, with its buttons and what it costs below it. A screen without such a place has none, and then the arrangement says so.

**Our own face is there** when a file that is wanted is missing or damaged, when a part that the menu needs has no tile, or when there is no room for the parts that the file lacks. `FileMenus::notes` says once which menu and why.

**What this engine draws in a menu out of a file**: a slider whose binding names no line; a switch, a choice, a field or a bar whose value the binding leaves out; what the file lacks; and a frame around the part with the focus when nothing in the file changes there or the player wants clear colours.

**Guesses** stand beside the code with their claims: the screen is 960 high and as wide as its shape says (C29), a font that is not there has one of eight sizes by its number, and which colour each word of a file means (C51).

## The parts

| Kind | Its values | With a controller |
| --- | --- | --- |
| `column`, `row` | `wide` of a column, for a menu that needs more room; `even` of a row, for parts that are equally wide | |
| `list` | `wide` | Scrolls to what has the focus. A page without a list gets one, and a menu without any is one. |
| `tabs`, `page` | `shown`, the name of a page; `text`, the name on the page; `steps`, when a step back leads from a page to its name | The shoulder buttons turn the pages. The names are a row above, or stand where the arrangement says, and the one with the focus is shown. |
| `text` | `text`, `look`: `title`, `heading`, `plain`, `quiet`, `warning` | |
| `button` | `text` | Confirm presses it |
| `switch` | `text`, `on` | Confirm turns it |
| `slider` | `text`, `value`, `least`, `most`, `step` | Left and right move it by a step. Where nothing is above or below, up and down lead to what stands beside it. |
| `choice` | `text`, `options`, `chosen` | Left and right take the next one, and confirm goes round. Up and down are as with a slider. |
| `field` | `text`, `value`, `most` letters | Confirm shows a keyboard on the screen. With a real keyboard one writes into the field itself. |
| `bar` | `text`, `value`, `most`. A `note` stands in place of its number | |
| `goal` | `text`, `done` | |
| `moon` | `text`, `lit` in percent, `grows` | |
| `picture` | `role`, or `file` for one of the game; `letters`, the colour of the letters that belong to it, as one number | |
| `spinner` | `turns`, the word of a spinner. It is seen where an arrangement says its place | |

The first part can have `across` and `down`: whether the menu stands at the `start`, in the `middle` or at the `end` of the screen, from left to right and from top to bottom. Nothing draws that yet: a menu without an arrangement is in the middle.

Every part can have a `note`, a few letters beside its text, `facts`, which the panel of the settings shows as names with values, `changed`, when its value is not the one at first, `beside`, when it is left out where everything is below each other, `about`, a sentence that is shown while it has the focus, `off`, when it cannot be used now, with all that is in it, and `locked`, a sentence that says why it cannot be used: such a part can have the focus and does nothing. With `starts` a part has the focus when its menu or its page opens. Without `text` the fallback text counts. A value that nobody knows is no fault.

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
- A menu file with more parts than its window has room for scrolls only in the lists that a binding makes from templates.
- A tile of a mod that lies over several entries of ours is reached with the mouse only, because the directions go by the middles of the places.
- Of a menu file with more than 500 tiles that can be clicked and are not bound, the first 500 are buttons, and the log does not say so.
- A menu file and its pieces are read once. Whoever changes one while the game runs has to mount the files anew.
- The size of the menus does not enlarge a menu out of a file: its places are those of the file.
- There is one table of texts, the English one. The name of the engine on the first screen is a placeholder.
- The keyboard on the screen has the letters of English only.
