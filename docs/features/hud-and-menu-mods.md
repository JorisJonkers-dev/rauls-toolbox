# HUD and menu mods, several at once

Summary: play with several mods that change the display or the menus at the same time, without joining their files by hand, and read in the run log what of each mod is not there and why.

A mod can change a menu in two ways. It brings the whole menu file, and then the last mod in your list that has the file wins. Or it
brings a small piece and a text file that says into which menu the piece goes, which is how mods for the User Interface Organizer
(UIO) are made. The engine reads those text files itself, puts the pieces of all your mods into the menus, and leaves out what does not
belong there. UIO itself is not needed: its program is never loaded.

## State

Partly built. The pieces of mods are joined into the display while you play, the wrist computer, the first screen, the pause and the
settings. Tried with real mods in three sets: a mod that makes all menus anew together with others, three mods that replace the
file of the display, and nine that only add pieces.

Missing:

- What a mod does to a menu by a script: a piece that a script puts in, a value that a script sets. Such a mod shows its pieces with the
  values of its files.
- The pages of the Mod Configuration Menu.
- Pieces for menus that this engine does not draw out of their files yet, such as a trade, a repair or a lock.

## How to use it

Install the mods in Raul and put them in order; the last one counts. For example: a mod that makes all menus anew first, then the
small ones. Start the game. There is nothing to switch on. The setting [Menus](engine-menus.md) counts here too: with `ours` you see no
menu of any mod, and with `mods` only the menus that a mod changes come from files.

## What happens

- **The order of your list decides.** Two mods that set the same thing in one tile: the last one counts, and the run log names both and
  says which one won. The same is said of a menu file that two mods bring whole.
- **A piece can ask for something**: for a file, for a plugin, or for another menu mod. When that is not there, the piece stays out and
  the run log says what it asked for.
- **UIO brings a list of its own** for mods that have none. Those of its mods that you have are joined like all others, and one line says
  how many you have not.
- **A piece is there once**, also when two mods name it, or when the menu file has it already.
- **A damaged or missing piece costs only itself.** The menu is shown without it, and the run log names the mod, the file and the line.
  The same is said of a file that a menu of a mod puts in and that is damaged or not there, for example because it belongs to another mod
  that you do not have.
- **A mod can put a part of the display into a frame of its own** to move it. The engine finds the part there, as the original does.
- **A file that is not written cleanly is read as the original reads it**: a closing tag with another name, one that is missing, or one
  too many. Several files of the games themselves are written so.
- **A menu can read what another one says**, as in the original: one well known mod keeps the size of the wrist computer in the file of the
  display.
- **Without such mods nothing is looked for** beside one look into the folder where the text files would be.
- **It costs little time.** The wrist computer opens in 10 ms the first time and in 5 ms later, on a Ryzen 7 5800X3D, with the files of New
  Vegas and also with nine mods that add pieces. With a mod that makes all menus anew it is 31 and 10 ms.

The lines in the run log look like this, with the mods of a made-up player:

```
a menu has not all that mods bring what="Bells: the piece bells/ring.xml is not in hudmainmenu: its condition does not hold: ?bells.esp"
a menu has not all that mods bring what="the _color of the tile HitPoints is set by Bells and Whistles; that of Whistles counts"
```

What a mod wanted itself is information, and what is wrong is a warning. Both are in the bundle that `raul report bundle` makes.

## Limits and known faults

- Where a piece goes when its tile is there twice, and what the words for other mods in a condition mean, is worked out from the files of
  mods and not measured: [the request](../../specs/observations/menu-mod-conditions.md).
- A list with a condition that the engine does not know leaves its piece out and says so.

## Where it lives

- Crates: [`nvsim-menu`](../../crates/nvsim-menu/README.md) with the lists, the conditions and the order (`src/join/`),
  [`nvdata-menu`](../../crates/nvdata-menu/README.md), which reads the files, and
  [`nvengine-ui`](../../engine/crates/nvengine-ui/README.md), which joins them for its menus (`src/tiles/joined.rs`).
- What is known of the files: C66 to C77 of [specs/menus/menu-files.md](../../specs/menus/menu-files.md), and C45 of
  [specs/menus/display-while-playing.md](../../specs/menus/display-while-playing.md).
- Design: "Our display and menus beside a HUD mod" in [docs/design/existing-mods.md](../design/existing-mods.md).
