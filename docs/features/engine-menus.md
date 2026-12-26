# The menus of the engine

Summary: see the first screen, the pause and the settings of the new engine in the look of New Vegas and of Fallout 3, go through them with a keyboard, a mouse or a controller, and see how the menu of a mod looks (`cargo run -p nvengine-ui-bevy --example menus`).

Everything that the new engine shows beside the world is one kind of thing: a menu made of parts, such as a button, a slider or
a list. The first screen, the pause and the settings are made that way, and the menus of mods will be too. So the size of the
letters, the colours and the way of a controller are the same in all of them, and the author of a mod does nothing for it.

They look like those of the game that you play: amber for New Vegas and green for Fallout 3, with the same entries in the same
order. The words are our own, the photographs and the letters are free ones, and nothing of a game is in this repository. Where the parts stand is
a first guess by [our spec](../../specs/menus/start-pause-settings.md) until somebody measures it in the original.

## State

Partly built, as an example for whoever works on the engine. The menus work and change real settings. Missing: a program
that plays a game with them, the calls with which a mod asks for a menu, and the menu files of the original game, which will
take the place of these.

## How to use it

In a checkout, in the folder `engine`:

```sh
mise exec -- cargo run -p nvengine-ui-bevy --example menus
```

The first time it builds Bevy's renderer, which takes some minutes. Then a window opens with the first screen, over a made-up
village. `--look fallout-3` after `--` shows the look of Fallout 3, and `--look plain` the plain one of our own. Such a run keeps
nothing that you choose in it, so the look that you chose before is there again the next time.

| | Keyboard | Mouse | Controller |
| --- | --- | --- | --- |
| Go to another part | arrows | point at it | directions or left stick |
| Use it | Enter | left button | lower button |
| Move a slider, take another word of a choice | left and right | pull the line of the slider, press one of the two arrows | left and right |
| Leave a slider that stands beside something else | up and down | point at the other part | up and down |
| Open a page of the settings | Enter or right on its name | press its name | lower button, right or the shoulder buttons |
| Back to the names of the pages | Escape or left | press another name | right button or left |
| Scroll | goes along with the arrows | wheel | goes along |
| Leave a text as it was, leave the menu | Escape | the button Back | right button |
| Open the menu again | Escape | | Start |

**New game** leads into the village, and there Escape opens the pause. **Settings** is in both. **Go on** in the pause opens the
menu of a made-up mod about bells, with a part in it that the engine does not know. There is no game in this program, so nothing is
saved or loaded.

For a controller, start it with `--features controller` after `-p nvengine-ui-bevy`. On Linux that needs the package with the
headers of libudev (`libudev-dev` or `systemd-devel`) and `pkg-config`.

What you choose is kept in the folder `nvengine-menus-example` in the folder for temporary files, so it is there when you
start the example again. The program names the folder.

Without a screen, this writes pictures of the menus into a folder, in the looks of both games and for screens of 16:9, 21:9 and
4:3:

```sh
mise exec -- cargo run -p nvengine-ui-bevy --example menus -- --pictures <folder>
```

## The settings of the menus

| Setting | Values | Default | A new value counts |
| --- | --- | --- | --- |
| `ui.size`: how large the letters and parts of every menu are, in percent | 50 to 200 | 100 | at once |
| `ui.clear-colours`: white letters on black, and a frame around the line that you are on | on or off | off | at once |
| `ui.look`: how the menus look | `auto`, that of the game that you play; `new-vegas`; `fallout-3`; `plain` | `auto` | at once |
| `ui.colour.display`: the colour of the menus and of what you see while you play | `auto`, that of the game; `amber`; `green`; `blue`; `white` | `auto` | at once |
| `ui.less-motion`: nothing fades, and nothing moves by itself | on or off | off | at once |
| `input.bind.ui.menu`: opens the pause menu while you play | keys and buttons | Escape; Start on a controller | at once |

The settings have the four pages of the original, for play, the display, the sound and the controls, with its options in its
order. An option that this engine does not have yet is grey, and says so when you go there. Below them, under a line, are the
settings that are new in this engine, on the page that they belong to. Two pages more have those that belong to none of the
four, and each mod with settings has a page of its own. The last line of a page gives all its settings their defaults, after
a question. How the file with them works is in [Settings and keys of the engine](engine-settings.md).

## What happens

- **One part has the focus**. It is brighter than the others, and in the plain look and with clear colours it has a line around
  it. What it is for is the last line of the menu.
- **An entry that cannot be used now is grey.** You can go there, and the last line says why.
- **The first screen of Fallout 3 shows one picture after the other**, and that of New Vegas keeps one. They are free photographs in
  the colour of the menus, and [this list](../../notices/free-pictures/NOTICE.md) says who made them.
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

## For who makes a menu

A menu is a list of parts, each with a name and a kind. [The README of `nvengine-ui`](../../engine/crates/nvengine-ui/README.md) has
every kind with its values, and says how to add one. `examples/menus/bells.rs` of `nvengine-ui-bevy` is a whole menu of a mod, with
what it does when the player uses it.

## Limits and known faults

- A direction that you hold makes one step. For a long way on a slider, press again or use the mouse.
- To change a key you write its name. Pressing the new key is not there yet.
- The texts are English, and the keyboard on the screen has only English letters.
- The menu of a mod has no pictures.
- Entries of the pause for what the engine cannot do yet, such as help, are grey.
- The text for a screen reader is there (`spoken` in `nvengine-ui`), and nothing reads it aloud yet.
- On Linux the window goes through X11, as in [the first picture](engine-first-picture.md).

## Where it lives

- Crates: [`nvengine-ui`](../../engine/crates/nvengine-ui/README.md) for the parts and the focus,
  [`nvengine-ui-bevy`](../../engine/crates/nvengine-ui-bevy/README.md) for the screen, with the example in `examples/menus/`.
- Design: [docs/design/engine-side.md](../design/engine-side.md#menus), and decision D39 in
  [docs/design/code-mods.md](../design/code-mods.md#menus-d39).
- Tests: in both crates, and `engine/crates/nvengine-ui-bevy/tests/drawn.rs` for what is drawn.
