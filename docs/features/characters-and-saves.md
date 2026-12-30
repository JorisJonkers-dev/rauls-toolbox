# Characters and their saves

Summary: every character you play in the engine has its own saves: load any of them from the main menu or the pause menu, save by key, let the game save at a door, name a save, and delete one or a whole character.

Whoever plays several characters does not have to look for a save among those of the others. **Load game** shows the characters
first, and then the saves of the one that you choose. A character is one play from **New game** on. Two characters can have the same
name and are still two.

These are the saves of the new engine. The saves of the original games, and what Raul does with them, are on [another page](saves.md).

## State

Built, and to be seen in [the first walk](engine-first-walk.md). Missing: the level of a character, because the simulation has no levels
yet, a page that brings back what you deleted, and play with others, for which the saves are ready and the menus are not.

## How to use it

| What you want | How |
| --- | --- |
| Begin with a new character | **New game** in the main menu. The name is **Character 1**, **Character 2** and so on until you write another one. **Start** has the focus, so one press begins. |
| Go on | **Continue** in the main menu loads the newest save of the character that you played last. The card beside it says whose it is. |
| Load any save of any character | **Load game**, in the main menu or in the pause menu. Choose the character, then the save, then **Load**. |
| Save | **Save game** in the pause menu. Every time it is a new save. |
| Save and load without a menu | F5 makes a quicksave, and F9 loads the newest save of the character that you play. Both keys can be changed in the settings under **Controls**. |
| Give a save a name | Choose the save, then **Rename**. An empty name takes it away again. |
| Delete a save | Choose the save, then **Delete**. A question comes first. |
| Delete a character | **Delete character** is the last line of its saves. The question says how many saves go with it. |

All of it works with the keyboard, the mouse and a controller, as in [every other menu](engine-menus.md).

The numbers are in the settings under **Gameplay**:

| Setting | Values | Default |
| --- | --- | --- |
| **Quicksaves per character** (`save.quicksaves`) | 1 to 50 | 3 |
| **Autosaves per character** (`save.autosaves`); 0 turns autosaves off | 0 to 50 | 3 |

## What happens

- **The characters stand in the order in which you played them**, the last one first. While a game runs, its character is on top and has
  the words **Playing now**.
- **The saves of a character stand in the order in which they were made**, the newest first. Each says what it is, **Save**, **Quicksave** or
  **Autosave** with its number, and when it was made. Beside the list you see the picture, the place, the day and the clock of the game, and
  how long you had played.
- **The picture is what you saw** when the save was made, without the menus. A save without a picture is as good as one with it.
- **Each character has quicksaves and autosaves of its own.** When it has as many as the setting says, the next one replaces its oldest.
  It never replaces one of another character, and never one that you made in the menu.
- **The game saves by itself** about a second after you went through a door into another place.
- **Before another save is loaded in a running game**, you read since when nothing was saved. The keys do not ask.
- **What you delete is not gone at once.** It goes to the folder `deleted` beside the saves, which keeps the last 100. To get one back, move
  the file from there into the folder of the saves.
- **A damaged save** stays in the list and says that it is damaged. The others are not touched by it. You can only delete it.
- **A save from before there were characters** is under **Unknown character**. Load it, and with the next save it goes on as a character of
  its own. The old file stays where it is.
- **When several play**, the save belongs to whoever runs the game, and it names everybody who was there.
- **The time of a save** is that of the clock of your computer: today and yesterday with the hour, and before that the number of days.

## Where the files are

The folder of the saves belongs to the program that starts the game. In it every character has a folder with its number, 16 digits and
letters, and there are the saves with their pictures. The number is random. The name is only in the saves, so you can copy a folder to
another computer and the character is there too.

A list reads only the start of each file, on a thread of its own, so no picture waits for it. 500 saves of 1 MB each were listed in about
10 ms when the files had been read before, and in 233 ms from the disk, read once on a busy machine (Ryzen 7 5800X3D, Samsung SSD 980).

## Limits and known faults

- The game does not save by itself when you rest, wait or travel, because the engine cannot do these yet.
- Everybody's characters are in one list, also when several people use the same account of the computer.
- The name of a character is chosen at **New game** and cannot be changed later.
- F9 loads without a question, so what was not saved is lost.

## Where it lives

- The file and the list: [`nvsim-save`](../../crates/nvsim-save/README.md). What writes it beside the game: `Saves` in
  [`nvengine-loop`](../../engine/crates/nvengine-loop/README.md).
- The pages: `src/screens/load.rs` in [`nvengine-ui`](../../engine/crates/nvengine-ui/README.md), and `src/load_menus.rs` in
  [`nvengine-ui-bevy`](../../engine/crates/nvengine-ui-bevy/README.md).
- The number of a new character, the keys and the settings: `src/session.rs` in [`nvengine-app`](../../engine/crates/nvengine-app/README.md).
- Design: [docs/design/data-and-identity.md](../design/data-and-identity.md#saves).
