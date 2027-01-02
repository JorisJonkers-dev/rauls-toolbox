# The wrist computer

Summary: look at what you carry, how you are and where you are, follow one of your quests, drop things and light your way, in the wrist computer of your game or of a mod that changes it.

A key opens the wrist computer while you play, and the world waits. The engine reads its three menu files out of your game, with their
frames, their marks and their letters, and draws them in front of the world. In a world without such files you see pages of our own with
the same content.

## State

Partly built. It has all pages of the original, and those for which the simulation knows something are filled:

| Section | Filled | Says "Not available yet" |
| --- | --- | --- |
| **Stats** | your name, health, action points, the state of the limbs, radiation, attributes, skills | effects, perks, general |
| **Items** | the five lists, how many, weight, value, the picture of a thing, what you carry and what you can carry, your money | using, wearing and repairing |
| **Data** | the world map with you on it, the place and the time, the quests on your list with the objectives of the one whose row you are on, and the one you follow | local map, notes, radio, places on the map |

Nothing is made up: a page without content says so. Your level and your experience, which the original has at the upper end of
**Stats**, are missing, because nothing in this engine has a level yet.

It is a flat picture in front of the world, which is dark meanwhile. The device on the arm needs the arm of the player, which this
engine does not show yet.

Tried with Tale of Two Wastelands. No mod for the wrist computer was tried yet.

## How to use it

| What | Key | Controller |
| --- | --- | --- |
| Open it (`input.bind.play.wrist`) | Tab | East |
| Light on and off | hold the same key | hold the same button |
| Close it (`input.bind.menu.wrist`) | Tab, or Escape | East |
| Another page | Page Up and Page Down | the shoulder buttons |
| Along the pages of the body, in **Status** | the arrows | the directions |
| Another section | the words at the lower end | the same |
| Follow a quest | choose its row on the page **Quests** | the same |
| Drop a thing (`input.bind.menu.drop`) | Q, or the right mouse button | the left trigger |

All of it works with the mouse alone, with the keys alone and with a controller alone. The settings
[HUD colour and Menus](engine-menus.md) count here too: `ours` gives you our own pages.

## What happens

- **It opens where you closed it**: at the same section and the same page.
- **A list can be sorted** by name, weight or value. The original has only the first; **Sort by** stands below the list, and each press
  goes on to the next order.
- **What stands beside a list** is about the row that you are on. A text that is too long for its place gets smaller letters, so there
  is nothing to scroll.
- **A thing that you drop** lies at your feet, and is gone from the list.
- **The page of the quests** lists the quests on your list, the running ones first, and the done and failed ones dark in our own
  pages. Beside the list stand the objectives of the quest whose row you are on, the open ones at the top and the done ones at the
  bottom. They stay while you walk over them, so that the directions reach every one of them, and the way back leads to the row of
  that quest. A list that you scroll stays where you put it while you stay with the same quest, and begins at its top when you take
  another one. One quest is followed: choose its row, by a click or a key, and it is kept in the save, for each player on his own. A
  save from before is still read.
- **A new objective** of a quest gives a message on the display, and so does a quest that is completed.
- **The world map** is the picture that the file of the land names, and the mark is where you are. A land without a map of its own shows
  that of the land that its record names, and in a house you see the last one.
- **The light** is the lamp that the files of the game have for the device. It is where you look from, and only you see it.
- **With Tale of Two Wastelands** there is one wrist computer for both wastelands, and each has its own map.
- **A menu of a mod** that lacks a part, or has it somewhere else, is shown as it is. A damaged file gives you our own page, and the run
  log says why.

## What it costs

Closed, nothing: no box of it is there, and nobody asks what you carry. While it is open, a page is made anew only when something it
shows changes. The light costs what one lamp without a shadow costs.

## Limits and known faults

- What nobody can use yet says so when you try.
- The money is counted, but caps are no row of the list, as in the original.
- Others who play with you do not see your light.
- How the followed quest is marked and the done and failed ones are darkened in the file of your game is not known yet: that is a
  hypothesis, with the request `menu-quest-marks`. In our own pages the followed one has a mark beside its name, the done and
  failed ones are quiet, and so are the objectives that are done; in the file of the game nothing reads that yet. The order of the
  quests within the running ones and within the done ones is a hypothesis too, with the request `quest-list-order`.
- The mark of the followed quest on the compass, and the jump to the map at its target, are not built yet.

## Where it lives

- Crates: [`nvengine-ui`](../../engine/crates/nvengine-ui/README.md) with the pages (`src/screens/wrist.rs`) and which tile of the files is
  which (`src/bindings/wrist/`), [`nvengine-ui-bevy`](../../engine/crates/nvengine-ui-bevy/README.md) for the keys and the screen,
  [`nvengine-app`](../../engine/crates/nvengine-app/README.md) for what there is to show and the light.
- What is known of the original: [specs/menus/wrist-computer.md](../../specs/menus/wrist-computer.md).
- Design: row M10 of [docs/design/menus-like-the-original.md](../design/menus-like-the-original.md).
