---
topic: base-game-functions
system: script
status: draft
---

# Base game script functions: the player's misc statistics, the weapon animation type, menu mode and music

## Scope

The four functions of the game itself whose pages are saved: `GetPCMiscStat`, which reads a number the game counts for the player; `GetWeaponAnimType`, which gives the animation type of the weapon an actor holds; `MenuMode`, which reports whether any menu is open; and `PlayMusic`, which starts a music type. These are functions of the original game, not of an extender. What the script language does with them is in the language files of this folder; the menus themselves are in [list-of-menus](../menus/list-of-menus.md).

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetPCMiscStat | https://geckwiki.com/index.php?title=GetPCMiscStat&oldid=33681 | 2026-11-21 |
| GECK Wiki, GetWeaponAnimType | https://geckwiki.com/index.php?title=GetWeaponAnimType&oldid=30028 | 2026-11-21 |
| GECK Wiki, MenuMode (Function) | https://geckwiki.com/index.php?title=MenuMode_(Function)&oldid=39341 | 2026-11-21 |
| GECK Wiki, PlayMusic | https://geckwiki.com/index.php?title=PlayMusic&oldid=28903 | 2026-11-21 |

## Claims

**GetPCMiscStat**

### C1

- claim: `GetPCMiscStat` takes one argument, the name of a statistic as a string, and returns that statistic's value for the player as an integer. The page gives the names each game knows, as plain lists. Fallout 3 knows 26 names: "Bobbleheads Found", "Books Read", "Captives Rescued", "Chems Taken", "Computers Hacked", "Contracts Completed", "Corpses Eaten", "Creatures Killed", "Locations Discovered", "Locks Picked", "Mines Disarmed", "Mysterious Stranger Visits", "Pants Exploded", "Paralyzing Punches", "People Killed", "People Mezzed", "Pockets Picked", "Quests Completed", "Rad-X Taken", "RadAway Taken", "Robots Disabled", "Sandman Kills", "Speech Successes", "Stimpaks Taken", "Times Addicted", "Weapons Created". New Vegas knows 43 names: "Barter Amount Traded", "Blackjack Games Played", "Books Read", "Caravan Games Lost", "Caravan Games Won", "Challenges Completed", "Chems Taken", "Computers Hacked", "Corpses Eaten", "Creatures Killed", "Disintegrations", "Dismembered Limbs", "Doctor Bags Used", "Have Limbs Crippled", "Health From Food", "Health From Stimpaks", "Items Crafted", "Items Repaired", "Locations Discovered", "Locks Picked", "Mines Disarmed", "Miss Fortunate Occurrences", "Mysterious Stranger Visits", "Pants Exploded", "Paralyzing Punches", "People Killed", "Pockets Picked", "Quests Completed", "Rad-X Taken", "RadAway Taken", "Robots Disabled", "Roulette Games Played", "Sandman Kills", "Slots Games Played", "Speech Failures", "Speech Successes", "Stimpaks Taken", "Times Addicted", "Times Slept", "Total Things Killed", "Water Consumed", "Weapon Modifications", "Weapons Created".
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPCMiscStat&oldid=33681
- method: read; page saved 2026-11-21; the names counted from the two lists on the page
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that passes one of the listed names gets an error or a value that is not a whole number.

**GetWeaponAnimType**

### C2

- claim: `GetWeaponAnimType` is called on an actor reference and returns an integer from 0 to 11 for the animation type of the weapon the actor holds at that moment. The games have 13 (Fallout 3) or 14 (New Vegas) internal animation types, but the function tells only 11 apart and merges some into one value: 0 for an unset or unrecognised type, 1 hand-to-hand, 2 one-hand melee, 3 two-hand melee, 4 one-hand pistol (normal and energy together), 5 two-hand rifle (normal and energy together), 6 two-hand automatic, 7 two-hand handle, 8 two-hand launcher, 9 one-hand grenade (grenade and thrown together), 10 one-hand mine, 11 one-hand lunchbox mine. The page notes that the function was written for the VATS camera conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAnimType&oldid=30028
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function returns 12 or higher for a weapon of the unchanged game, or it tells an energy pistol and a normal pistol apart.

**MenuMode**

### C3

- claim: `MenuMode` takes an optional integer argument and returns 1 or 0. Asked without an argument, it returns 1 when any menu is open, that is, when the game is not in game mode. Asked with an argument, it returns 1 when the menu with that number is open. The argument can also name a menu type: 1 for the four menus of the character (stats, magic, inventory and the quest log), 2 for any other menu such as message boxes and containers, 3 for the console, and 4 for the title screen main menu, which the JIP LN plugin adds. The page notes that type 3 works only through a hook: the Lutana NVSE plugin hooks the function so that the console is recognised, and Lutana was merged into the JIP LN NVSE plugin from its version 40; the plain function on its own does not detect the console.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode_(Function)&oldid=39341
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: MenuMode without an argument returns 1 while no menu is on the screen, or the plain function detects the console without any hook.

### C4

- claim: The page warns that as a condition it can give wrong answers for a single menu type or for a group of menus, so that only the general question (whether any menu is open) may be dependable; the console of C3 is one of these cases and needs the hook named there. For effect scripts the function never returns true while the pause menu is open. The main menu that Fallout 3 shows at start has no menu code of its own, but 1004, 1007 and 1013, and only these three, return true while it shows. In New Vegas the main menu has its own code under the JIP LN plugin and returns 4. The three functions `ShowRaceMenu`, `ShowPlasticSurgeonMenu` and `ShowBarberMenu` each return true for menu 1036.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode_(Function)&oldid=39341
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: MenuMode 1013 returns false while the Fallout 3 main menu is open, or an effect script gets true while the pause menu is open.

### C5

- claim: The page lists menu numbers from 1001 up. Both games share: 1001 message, 1002 inventory, 1003 stats, 1004 the HUD menu, 1007 loading, 1008 container, 1009 dialog, 1012 sleep/wait, 1013 pause, 1014 lockpick, 1016 quantity, 1023 Pip-Boy data, 1027 level-up, 1035 Pip-Boy repair, 1036 the race, barber and plastic surgery menus, 1047 credits, 1048 character generation, 1051 text edit, 1053 barter, 1054 surgery, 1055 hacking, 1056 VATS, 1057 computers, 1058 vendor repair, 1059 tutorial, 1060 the SPECIAL book. New Vegas adds: 1061 item mod menu, 1074 love tester, 1075 companion wheel, 1076 the medical questionnaire, which is not used, 1077 recipe, 1080 slot machine, 1081 blackjack, 1082 roulette, 1083 caravan, 1084 character creation traits. The page also lists 1026, the book menu of the Book Menu Restored plugin, and 1069, the tweaks menu of lStewieAl's Tweaks.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode_(Function)&oldid=39341
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script reads a different number for one of these menus in the unchanged game.

**PlayMusic**

### C6

- claim: `PlayMusic` takes one argument, a music type base form, and plays it. It does not stop the music that a music marker is playing; the page marks this note as New Vegas only.
- tag: documented
- source: https://geckwiki.com/index.php?title=PlayMusic&oldid=28903
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: PlayMusic stops the music of a marker in New Vegas.

## Open questions

- What `GetPCMiscStat` returns for a name the game does not know; the page gives no error value.
- Whether the lists of misc stat names are complete; the page says nothing about names it leaves out.
- Which menu numbers fill the gaps in the list of C5 (for example 1005, 1006, 1010, 1011, 1015, 1017 to 1022, 1024, 1025, 1028 to 1034, 1037 to 1046, 1049, 1050, 1052, 1062 to 1073, 1078, 1079, 1085 and above).
- Whether `PlayMusic` returns anything; the page shows no result type.
- The opcodes of these functions as script calls; the reference pages state none, but [game-function-numbers](../observations/game-function-numbers.md) counted them from compiled scripts.
