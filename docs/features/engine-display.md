# The display while you play

Summary: see your health, your action points, a compass, a crosshair, what you can use and short messages while you play, in the display of your game or of a mod that changes it.

While you play, the engine shows the display of the game: it reads the menu file of it out of your game, with its frames, its marks and
its letters. A mod that brings another file for the display gets that one shown. In a world without such a file you see a display of our
own.

## State

Partly built. Shown are health, action points, the direction in which you look, the crosshair, what you can do with the thing in front of
you, and messages. Everything else that the display of the game has is left out, because the simulation of this engine does not know it
yet: ammunition and the state of the weapon, the health of somebody you aim at, whether you are hidden, effects, radiation, broken limbs,
experience, objectives and places on the compass. Nothing is made up in its place.

Tried with the files of New Vegas and with Tale of Two Wastelands. No mod for the display was tried yet.

## How to use it

Play, for instance with [a walk in a town](engine-town-walk.md). The display is there as long as no menu is open.

| Setting, on the page **Interface** | Values | Default |
| --- | --- | --- |
| **HUD opacity** (`ui.display-solid`): how strong the display is, in percent. With 0 there is none | 0 to 100 | 80 |
| **HUD shadow** (`ui.display-shade`): a soft dark shade behind the marks and the letters, so that you can read them over bright ground. The original has none | on or off | off, and on in the graphics style [Enhanced](graphics.md) |
| **Crosshair** (`ui.crosshair`): whether there is one in the middle of the screen | on or off | on |
| **HUD colour** (`ui.colour.display`): the colour of the display and of the menus | `auto`, that of the game; `amber`; `green`; `blue`; `white` | `auto` |
| **Menus** (`ui.menu-files`): whether the display is that of the game or ours | `game`; `mods`, ours except where a mod brings one; `ours` | `game` |

All of them count at once.

## What happens

- **A bar has whole marks**, as in the game: as many as the share of what you have, and one as long as there is anything.
- **The compass turns with you.** Its picture is the band of the game.
- **When you can use something**, the crosshair changes, and a line says the key that you chose, what it does and the name of the thing.
  The name is that of your plugins. Something that belongs to somebody else is in the second colour of the game.
- **A message stays for some seconds**, and three are seen at once. Over an open menu the newest one
  stands at the upper end.
- **The display belongs to the edges of your screen**, so on a wide one it is as far out as on any other.
- **With Tale of Two Wastelands** the display is that of New Vegas in both wastelands, in the same colour.
- **A display of a mod** can lack a part or have it somewhere else. Then the part is missing or there, and the rest is as it was. A file
  that is damaged gives you the display of our own, and the run log says why.

## What it costs

It is drawn in every frame, so it changes nothing while no value changes: turning moves the band of the compass on the card alone. The
shade is made once, when the pictures are read, and is a part of them: nothing more is drawn for it. The
README of `nvengine-ui-bevy` says how that is measured.

## Limits and known faults

- What a script or an extender puts into the display is not shown.
- In front of a door that leads somewhere stands **Open**. One that only closes a wall says nothing, because nobody can open it yet (#616).
- The display cannot be moved or made larger; **Menu size** is for the menus.
- One key to hide it is not there yet.

## Where it lives

- Crates: [`nvengine-ui`](../../engine/crates/nvengine-ui/README.md) with the parts and which tile of the file is which
  (`src/bindings/display/`), [`nvengine-ui-bevy`](../../engine/crates/nvengine-ui-bevy/README.md) for the screen,
  [`nvengine-app`](../../engine/crates/nvengine-app/README.md) for what there is to show.
- What is known of the original: [specs/menus/display-while-playing.md](../../specs/menus/display-while-playing.md).
- Design: row M9 of [docs/design/menus-like-the-original.md](../design/menus-like-the-original.md).
