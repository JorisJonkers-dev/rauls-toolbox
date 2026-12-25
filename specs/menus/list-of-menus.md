---
topic: list-of-menus
system: menus
status: draft
---

# The menus of Fallout 3 and New Vegas: their numbers, and which game has which

## Scope

Which menus the two games have, the number by which scripts and menu files know each, which of them only New Vegas has, and what "a menu is open" means for the game. Where the parts of each menu stand and what is in them is in the other files of this folder:

| Menus | File |
| --- | --- |
| First screen, new game, pause, save, load, settings, message and question boxes, writing a text | [start-pause-settings](start-pause-settings.md) |
| Loading screens and films | [loading-and-films](loading-and-films.md) |
| The display while playing, with the line for what can be used, and targeting | [display-while-playing](display-while-playing.md) |
| The wrist computer with all its pages, repair and weapon parts | [wrist-computer](wrist-computer.md) |
| Container, trade, the box for a number, repair by a merchant, recipes, the wheel for a companion | [things-and-trade](things-and-trade.md) |
| Conversation, reading, waiting and sleeping | [talk-read-wait](talk-read-wait.md) |
| Making a character, rising a level, surgery and the barber | [character](character.md) |
| Locks, computers and their word game, gambling | [locks-computers-games](locks-computers-games.md) |
| The format of the files | [menu-files](menu-files.md) |

A menu is named here by the name that the page MenuMode of the GECK wiki gives it, or by a plain word.

## Sources

| Page | Address | Saved |
| --- | --- | --- |
| GECK wiki, MenuMode (last edited 9 January 2024) and the pages of the script functions named in the claims | https://geckwiki.com/index.php?title=MenuMode | 2026-11-21 |

## Claims

### C1

- claim: The game is either in play or in menu mode, and a script can ask for menu mode in general, by a type or by the number of one menu. The display while playing has a number as well; whether the general question counts it is not on the page, and request menu-time-and-keys records it.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script block for menu mode that runs while no menu is on the screen.

### C2

- claim: The types are: 1 for the menus of the character (the wrist computer), 2 for any other menu such as a message box or a container, and 3 for the console. An extender adds 4 for the first screen of New Vegas.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A container menu that counts as type 1.

### C3

- claim: Every menu has a number from 1001 on. Both games have: 1001 message, 1002 inventory, 1003 stats, 1004 the display while playing, 1007 loading, 1008 container, 1009 dialogue, 1012 sleeping and waiting, 1013 pause, 1014 picking a lock, 1016 quantity, 1023 the data pages of the wrist computer, 1027 rising a level, 1035 repair in the wrist computer, 1036 the face of a character, which also serves the barber and the surgeon, 1047 credits, 1048 making a character, 1051 writing a text, 1053 barter, 1054 surgery, 1055 the word game of a computer, 1056 targeting, 1057 computers, 1058 repair by a merchant, 1059 the box that explains something once, and 1060 the book of the seven attributes.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A menu of the unchanged game for which a script reads another number than the one listed.

### C4

- claim: The page marks these as New Vegas only: 1061 parts of a weapon, 1074 the testing machine at the start, 1075 the wheel for a companion, 1076 a list of medical questions that is not used, 1077 recipes, 1080 slot machine, 1081 blackjack, 1082 roulette, 1083 the card game of the caravans, and 1084 traits when a character is made.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of these numbers is the top menu in the unchanged Fallout 3.

### C5

- claim: The list of the page has gaps: numbers between 1001 and 1084 that it does not name. 1026 is a menu for books that a plugin brings back, and 1069 belongs to a plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A later version of the page names a menu for every number from 1001 to 1084.

### C6

- claim: A script can read the number of the menu that is on top and gets what the player does.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActiveMenuMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With a message box over the pause menu the function gives 1013.

### C7

- claim: The first screen and the pause are one menu with the number 1013, from one file in the folder of options below the folder of menus.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: the merged spec read the guide; it was not opened again here; taken from the merged spec [mcm/menu-protocol](../mcm/menu-protocol.md), C9 to C11
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A part that a mod adds to the pause menu is missing on the first screen although nothing hides it there.

### C8

- claim: In Fallout 3 the first screen has no number of its own: three numbers answer true while it shows, those of the display while playing, of loading and of the pause.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the unchanged Fallout 3 a script at the first screen reads false for 1007.

### C9

- claim: The pause menu can be opened by a script on one of four pages of its own: load, save, settings and help. On the first screen the same call opens those pages.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowPauseMenu
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with the number for help shows the list of saves.

### C10

- claim: Without a mod that changes it, the function that asks whether a menu holds the game still answers yes for every menu.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsMenuPaused
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function answers no for the container menu in the unchanged game without such a mod. Whether time in fact stands in each menu is a question of its own, which request menu-time-and-keys measures.

### C11

- claim: The files of Fallout 3 and New Vegas for one menu have the same parts with the same names and ids wherever both games have the menu.
- tag: hypothesis
- source: none
- method: none; a guess, because the later game was built on the earlier one
- tried: rung 1: no saved page and neither manual says. rung 2: request menu-folder-inventory, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Request menu-folder-inventory finds a menu of both games whose two files differ in more than a tenth of their named parts.

## Open questions

- Which numbers stand in the gaps of the list: request menu-bound-traits notes the top number in each menu that it visits.
- Whether time stands still in each menu, and which key closes it: request menu-time-and-keys.
- The page "Menu Classes" of the GECK wiki, which the tutorial on menu files links, is not saved; it is asked for in [the design page](../../docs/design/menus-like-the-original.md#pages-to-save).
