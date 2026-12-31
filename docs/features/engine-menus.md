# The menus of the engine

Summary: see the main menu, the pause menu, the settings and the loading screen of the new engine, go through them with a keyboard, a mouse or a controller, and see how the menu of a mod looks (`cargo run -p nvengine-ui-bevy --example menus`).

Everything that the new engine shows beside the world is one kind of thing: a menu made of parts, such as a button, a slider or
a list. The first screen, the pause and the settings are made that way, and the menus of mods will be too. So the size of the
letters, the colours and the way of a controller are the same in all of them, and the author of a mod does nothing for it.

| | |
| --- | --- |
| ![The main menu for New Vegas: a large title and seven entries on the left, a photograph of a storm over the desert in warm tones, and a card with the last save](../pictures/menu-new-vegas-start.jpg) | ![The main menu for Fallout 3: the same in green tones, over a memorial with columns](../pictures/menu-fallout-3-start.jpg) |
| The main menu when you play New Vegas | The main menu when you play Fallout 3 |
| ![The pause menu for New Vegas: the entries on the left over the dark world, and on the right the place, the quest and the health](../pictures/menu-new-vegas-pause.jpg) | ![The pause menu for Fallout 3](../pictures/menu-fallout-3-pause.jpg) |
| The pause menu, over the world that stands still | The same for Fallout 3 |
| ![The settings: the pages at the top, the options on the left, and a panel about the chosen one with a picture](../pictures/menu-new-vegas-settings.jpg) | ![The settings for Fallout 3](../pictures/menu-fallout-3-settings.jpg) |
| The settings of the display, with one that was changed | The same for Fallout 3 |

Everything in these pictures is made up or free: the world, the quest and the names are made by code, and the photographs are free ones
of the National Park Service: the storm by Cathy Bell, the memorial by Victoria Stauffenberg and the evening beside the settings by Brad
Sutton ([all of them](../../notices/free-pictures/NOTICE.md)).

**When you play New Vegas or Fallout 3, you see the main menu, the pause menu and the settings of that game**: the engine reads them
out of the files of your game, with its pictures, its letters and its colour. [The settings](#the-settings-of-your-game) keep the
arrangement of ours in that look. There is no picture of them here, because nothing of
the games is in this project. What the pictures above show are the menus of our own, which you see in a world without such files, when a
file cannot be used, and when you choose them in the settings.

Those are nearly white on nearly black. Amber for New Vegas and green for Fallout 3 are kept for what you have chosen,
what you have changed and how full something is. They have the entries of both games, in the same order, and the words that you know from
other games. Whoever wants menus closer to those of the originals takes **Original** as the menu style in the settings.

A mod that brings its own main menu, pause menu or settings gets that one shown, as its maker made it.

## State

Partly built, as an example for whoever works on the engine. The menus work and change real settings. The main menu, the pause menu and
the settings were drawn out of the files of New Vegas and of Fallout 3, without mods; no menu of a real mod was tried yet. Missing: the
calls with which a mod asks for a menu, the model behind the pause menu of the two games, sharp letters of the games on a high screen,
and every other menu of theirs.

[The display while you play](engine-display.md) is out of the same files, and has a page of its own.

[The loading screen](loading-screens.md) opens in every game that the engine plays. What the simulation does not have is left out and never made up:
in a game that the engine runs, the pause menu shows the day, the clock, the moon, health and action points, and no level and no quest.
The card of the last save in the main menu has no moon and no level. The example shows all of it, for a world that has it.

## How to use it

In a checkout, in the folder `engine`:

```sh
mise exec -- cargo run -p nvengine-ui-bevy --example menus
```

The first time it builds Bevy's renderer, which takes some minutes. Then a window opens with the main menu of a made-up world.
`--look fallout-3` after `--` shows the look of Fallout 3, `--look original` the one that is closer to the original menus, and
`--look plain` a plain one. Such a run keeps
nothing that you choose in it, so the look that you chose before is there again the next time. With `--files` the game has menu files,
and a made-up mod adds a button to each of them, so those menus are shown out of the files. With `--data` and the folder `Data` of a game that
you have, the menus are those of that game; nothing is written there.

| | Keyboard | Mouse | Controller |
| --- | --- | --- | --- |
| Go to another part | arrows | point at it | directions or left stick |
| Use it | Enter | left button | lower button |
| Move a slider, take another word of a choice | left and right | pull the line of the slider, press one of the two arrows | left and right |
| Leave a slider that stands beside something else | up and down | point at the other part | up and down |
| Open a page of the settings | Page Up and Page Down, or Enter on its name | press its name | the shoulder buttons, or the lower button on its name |
| Give a setting its default | R | | left button |
| Back to the names of the pages | left, and Escape after you went to another page | press another name | right button or left |
| Scroll | goes along with the arrows | wheel | goes along |
| Leave a text as it was, leave the menu | Escape | Back | right button |
| Open the menu again | Escape | | Start |

**New game** and **Load game** lead into the village, and there Escape opens the pause menu. **Settings** is in both. **Resume** in the pause menu opens
the menu of a made-up mod about bells, with a part in it that the engine does not know. There is no game in this program, so nothing is
saved. **Load game** has three made-up characters, and [what you do with them](characters-and-saves.md) is forgotten when the program ends.

For a controller, start it with `--features controller` after `-p nvengine-ui-bevy`. On Linux that needs the package with the
headers of libudev (`libudev-dev` or `systemd-devel`) and `pkg-config`.

What you choose is kept in the folder `nvengine-menus-example` in the folder for temporary files, so it is there when you
start the example again. The program names the folder.

Without a window, this writes pictures of the menus into a folder, in the looks of both games and for screens of 16:9, 21:9 and
4:3. It needs a graphics driver:

```sh
mise exec -- cargo run -p nvengine-ui-bevy --example menus -- --pictures <folder>
```

## The settings of the menus

They are on the page **Interface**, but for the last one, which is under **Controls**.

| Setting | Values | Default | A new value counts |
| --- | --- | --- | --- |
| **Menu size** (`ui.size`): how large the letters and parts of every menu are, in percent | 50 to 200 | 100 | at once |
| **High contrast** (`ui.clear-colours`): white letters on black, and a frame around the line that you are on | on or off | off | at once |
| **Menu style** (`ui.look`): how the menus look | `auto`, the modern one in the colours of the game that you play; `original`, closer to the menus of that game, with its own arrangement of the settings; `new-vegas`; `fallout-3`; `plain` | `auto` | at once |
| **HUD colour** (`ui.colour.display`): the one colour of the menus, and that of what you see while you play | `auto`, that of the game; `amber`; `green`; `blue`; `white` | `auto` | at once |
| **HUD opacity** (`ui.display-solid`), **HUD shadow** (`ui.display-shade`) and **Crosshair** (`ui.crosshair`): how strong the display is while you play, whether a dark shade is behind it, and whether it has a crosshair | see [the display](engine-display.md#how-to-use-it) | 80, off, on | at once |
| **Menus** (`ui.menu-files`): whether the main menu, the pause menu, the settings and the display while you play are those of the game or ours | `game`, those of the game that you play, or of a mod that changes them; `mods`, ours except where a mod brings a menu; `ours`, always our own | `game` | at once |
| **Reduce motion** (`ui.less-motion`): nothing fades, nothing moves by itself, and no lightning flashes | on or off | off | at once |
| **Lightning flashes** (`ui.lightning`): whether [lightning](engine-sky.md#rain-snow-and-lightning) lights the land and the clouds up in a storm. It never flashes more than twice in a second | on or off | on | at once |
| **Loading spinner** (`ui.loading-spinner`) and **Loading screen hints** (`ui.loading-hints`): what turns while a place loads, and whether hints are shown | see [the loading screen](loading-screens.md#the-settings) | `auto`, on | with the next one |
| `input.bind.ui.menu`: opens the pause menu while you play | keys and buttons | Escape; Start on a controller | at once |

The settings have the pages **Gameplay**, **Display**, **Audio** and **Controls**, with the options of the originals in their order. An
option that this engine does not have yet is grey and says "Not available yet", and none of them shows a value, because none is in force.
Below them, under **More options**, are the settings that are new in this engine, such as **V-Sync** on the page Display. **Interface** and
**Advanced** have those that belong to none of the four, and each mod with settings has a page of its own. The last line of a page gives all
its settings their defaults, after a question. How the file with them works is in [Settings and keys of the engine](engine-settings.md).

## What happens

- **One part has the focus.** In a list of entries it is a full bar with dark letters on it, and in the settings a row with a line around
  it, so you see it without its colour too. What it is for stands below the entries, and in the settings in the panel on the right, with
  its value, its default and when a new value counts. While a new value waits for a restart or for a save to be loaded, the panel
  says the value that is in force until then. A menu and each of its pages begin with the first part with which something happens,
  and not with one that is not available yet.
- **What you changed has a dot** in the settings, and at the lower right end stands how many settings are not at their defaults.
- **The line at the lower end says which keys do what.** It has the names of the keys that you chose, and those of a controller while you
  use one.
- **An entry that cannot be used now is grey.** You can go there, and a sentence says why.
- **A name that is too long** ends with three dots.
- **The main menu of Fallout 3 shows one picture after the other**, and that of New Vegas keeps one. They are free photographs whose light
  gets tones of the game, from black to nearly white. The picture of a place comes when it is read; until then its place is dark, and
  nothing moves when it comes. A photograph whose maker wants to be named has the name beside it, as on the loading screen of Fallout 3.
- **On a small screen the panels go first**: the entries keep their size, and what does not fit beside them is left out.
- **Before you leave a game**, a question says what is not saved. Only an answer after a moment counts, so a key that you pressed
  for something else cannot be it.
- **The menu grows with the window**, and scrolls when there is more in it than fits.
- **You write a text** with your keyboard after Enter on its field. Enter keeps it, Escape leaves it as it was. When you use a
  controller, a keyboard comes up on the screen.
- **A setting that does not take what you wrote** says why, below its field, and keeps the value from before.
- **A setting that counts later** says so in its last line. One that belongs to a saved game can be changed when a game runs.
- **What is below the pages of a menu keeps its place** when you turn to another page, such as the button Back of the settings.
- **A menu of a mod says of which mod it is**, above its title, and so does the page with the settings of a mod. The engine
  writes that, so no mod can pass its menu off as one of the engine.
- **The menu of a mod never covers one of the engine**, and never the field in which you are writing. Escape closes every
  menu.
- **A menu of a mod that is damaged or far too large** is not shown. What is open stays, and the run log says why.
- **A part that this engine is too old for** is seen as its text, and as a button when it does something.

## Menus out of the files of a game

- **The menus are those of your game.** With `game` the main menu, the pause menu and the settings come out of the file that wins, that of
  the game or that of a mod, so a mod that makes only the pictures anew counts too. With `mods` a menu is ours until a mod replaces its
  file or adds something to a piece that the file puts in.
- **The entries are those of this engine**, in the lists of the game. The keys for a step have the names that are on them, such as
  Num Enter and Page Down.
- **The letters are those of the game**, by the numbers that its settings files give them. A letter that such a font does not have, for a
  language that the game was not made for, is one of the free fonts of this engine.
- **What you installed by hand counts as a mod too**, for `mods`: a loose file in the folder of the game that covers one in an archive of
  the game. A loose file that covers nothing counts as the game's.
- **You can read everything over any picture.** A dark ground with soft edges lies behind the entries, the pages and the sentence about
  one of them, as dark as the colour of the letters needs it: over plain white each text still has a contrast of 4.5 to 1. The settings
  are evenly darker over the whole screen instead.
  The games have no such ground, and beside it their picture is as it was.
- **An entry that you cannot choose now, and a page that is not open, are dim** in the main menu and the pause menu, but never so dim that you cannot read them. In the games
  they are dimmer.
- **With a controller in the hand** a menu shows the pictures of its buttons where the file has a place for them, such as beside Back in
  the settings.
- **What a mod adds can be used.** Everything in a menu file that can be clicked is an entry of the menu, so the directions of a
  controller lead to it and it has a text for a screen reader. The file itself shows what follows from the click. A mod whose button
  runs a script needs the script functions, which are not there yet.
- **What the file does not have stands beside it**, at the lower end on the side that is free, such as the line that says that the others play on. An entry that
  the file has beyond the edge of the screen stands there too, so you always see where the focus is.
- **A menu file that is missing, damaged or not known yet** gives you our own menu. The run log has one line that says which menu and why:
  "file missing", "the file is damaged" with the line in it, "the file has no tile for the part" when a mod took it out, or "not built
  yet" when this engine does not know which tile is which part. A piece that a file puts in and that is missing or damaged costs the menu
  only that piece.
- **The menu style is that of our own menus and of the settings.** The main menu and the pause menu out of a file keep the look of it.
- **The colours are those of the file**, and where it names the colour of the display, the one that you chose. With `auto` that is the one in
  the settings files of the game. The main menu of Fallout 3 has a paler green of its own, which is in those files too.

### The settings of your game

The settings have more options than those of the game, and a preview. So their **arrangement is ours and their look is that of the
game**:

- **The arrangement:** the title with the pages beside it, a wide list of the options with a mark at each one that you changed, and on
  the right the preview with **Full screen** and **Apply** below it, then what the option does, its value, its default and what it costs.
- **The look:** the letters, the colour, the bars of notches, the arrows and the lines come out of the files of your game while the
  engine runs. What is behind the menu stays in sight, evenly darker over the whole screen, and a white place in it is as dark for both
  games. A switch is a word with a box beside it whose right half is full when it is on; the games have no such thing.
- **The title is sharper than in the file.** Its letters are more than twice as large as there, so the engine gives them more pixels with
  a clear edge, and half of their glow.
- **What stands out:** a value is a little brighter than its name, and an option that you cannot use has letters without a glow.
- **What your files do not have** is drawn by this engine in the same shape: a bar of notches, two arrows, plain lines. Only without the
  letters of the game are the settings ours in everything.
- **When you want the settings of the original**, take **Original** or **Plain** as the menu style. Then they stand as in the file of the game: the
  options in its list with its lines, and the preview in the place that the file leaves free.
- **When a mod brings another file for them**, you get the settings of the mod, whatever menu style you have.

**The saved games, each question and the loading screen** are arranged by us too, and have the same look. Those of the game itself are
not shown: it has no page with characters, and its loading screen knows nothing of the hints and of how much is loaded here. They keep the look of
the game also when a mod brings the settings.

### What comes from where

Your mods lie over the game in the order that Raul gives them, and of each file one copy counts, whoever brought the others. So one mod
can change the picture behind the main menu and another one its letters. Which copy that is follows the rule for all files of the game: a
loose file goes before one in an archive, of two loose ones the later one counts, and of two archives the one that loads first, unless the
other has an `.override` file beside it ([more](mod-conflicts-view.md#the-override-file-of-a-pack)).

| What you see | Where it comes from | What a mod does to change it |
| --- | --- | --- |
| Where everything stands, but in the settings as this engine arranges them | the menu file, `menus/options/start_menu.xml` for all three menus, with the pieces that it puts in | brings that file or a piece, loose or in an archive |
| The picture behind the main menu | `textures/interface/main/main_background.dds` | brings that picture |
| The name of the game, frames, lines, bars and arrows, also those of the settings | the pictures that the menu file names | brings those pictures, or a menu file that names others |
| The letters | the font files that the settings files of the game name under `[Fonts]`, each with its picture | brings those files, or a settings file that names others |
| The colours | the settings files of the game, unless you chose a colour here | brings a settings file |
| The entries, the options and their texts | this engine | adds an entry of its own, which is a button of its file |
| The ground behind what you read, the preview of an option and the line with the keys | this engine | nothing |

**Tale of Two Wastelands** is one game: New Vegas, with both wastelands in it. So its menus are those of New Vegas, with every file in
the table that Tale of Two Wastelands or another mod lays over them. It brings larger archives with the names of those of New Vegas,
and they win: from them come all menu files, all fonts and nearly all pictures of the menus, among them its name and its ground. The
add-ons of New Vegas give the rest, a few pictures of their own. The menu files in them are those of New Vegas to the byte, so they
count as the game's and not as those of a mod. `[observed]` in an installation of it: `town_walk --menus` says which archive each
file is read from ([how to](engine-town-walk.md)).

**No music plays in the main menu yet**, neither that of the game nor that of a mod.

## For who makes a menu

A menu is a list of parts, each with a name and a kind. [The README of `nvengine-ui`](../../engine/crates/nvengine-ui/README.md) has
every kind with its values, and says how to add one. `examples/menus/bells.rs` of `nvengine-ui-bevy` is a whole menu of a mod, with
what it does when the player uses it.

## Limits and known faults

- A direction that you hold makes one step. For a long way on a slider, press again or use the mouse.
- To change a key you write its name. Pressing the new key is not there yet.
- The texts are English, and the keyboard on the screen has only English letters.
- The menu of a mod has no pictures.
- The size of the menus in the settings does not make a menu out of a file larger.
- Something that a mod lays over several entries of a menu is reached with the mouse only.
- Entries for what the engine cannot do yet, such as Multiplayer and Help, are grey.
- Beside an option of the picture is [its preview](graphics-previews.md). The picture beside any other setting is a photograph that
  fits its page and does not show what the setting does.
- The text for a screen reader is there (`spoken` in `nvengine-ui`), and nothing reads it aloud yet.
- On Linux the window goes through X11, as in [the first picture](engine-first-picture.md).

## Where it lives

- Crates: [`nvengine-ui`](../../engine/crates/nvengine-ui/README.md) for the parts and the focus,
  [`nvengine-ui-bevy`](../../engine/crates/nvengine-ui-bevy/README.md) for the screen, with the example in `examples/menus/`.
- Design: [docs/design/engine-side.md](../design/engine-side.md#menus), and decision D39 in
  [docs/design/code-mods.md](../design/code-mods.md#menus-d39).
- Tests: in both crates, and `engine/crates/nvengine-ui-bevy/tests/drawn.rs` for what is drawn.
