---
topic: start-pause-settings
system: menus
status: draft
---

# The first screen, the pause, saving, loading, the settings, and boxes with a message or a question

## Scope

What the first screen, the pause menu, the lists of saved games, the pages of the settings, a box with a message or a question, and the box for writing a text hold in Fallout 3 and New Vegas: their entries in order, their options, where the parts stand, how a player goes through them, and what opens and closes them. An entry is named by a plain word for what it does, never by the word on the screen. Loading screens and films are in [loading-and-films](loading-and-films.md); the numbers of the menus in [list-of-menus](list-of-menus.md).

Places are shares of the screen: "the right third" is a share of its width, "the lower half" of its height. A place that nobody published is a hypothesis with the request that measures it.

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| Fallout: New Vegas, the manual of the PC version, pages 2, 3 and 24 | https://store.steampowered.com/manual/22380 | read 2026-12-25 |
| Fallout 3, the manual of the PC version, pages 5 and 40 | https://store.steampowered.com/manual/22300 | read 2026-12-25 |
| GECK wiki, pages of the script functions named in the claims | under https://geckwiki.com/index.php?title= | saved 2026-11-21 |
| The merged specs on a collection of tweaks, on faults of the original and on the mod configuration menu | [tweaks](../tweaks/), [original-faults](../original-faults/), [mcm](../mcm/) | their own dates |

## Claims

**The first screen**

### C1

- claim: New Vegas: the first screen has these entries, in this order: go on with the newest saved game; a new game; load, which leads to the list of saved games; settings; credits; and the content that was bought in addition.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; page 3
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged New Vegas shows the same six in another order, or lacks one.

### C2

- claim: Fallout 3: the first screen has the same six entries in the same order: go on, new game, load, settings, credits, added content.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; page 5
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged Fallout 3 shows the six in another order, or lacks one.

### C3

- claim: The first screen has a seventh entry, the last, which ends the program, and choosing it asks a question first.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-2](../tweaks/settings-menus-2.md), C25, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Choosing the entry that ends the program closes the unchanged game without a question.

### C4

- claim: Choosing to go on with the newest saved game asks a question first.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-1](../tweaks/settings-menus-1.md), C13, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The unchanged game loads at once.

### C5

- claim: The entry that goes on is not there, or cannot be chosen, while no saved game exists.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-start-pause-settings, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: With an empty folder of saved games the entry can be chosen and does something.

### C6

- claim: A film plays behind or before the first screen while the game loads its data, and the name of the game fades in before the entries can be used.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-1](../tweaks/settings-menus-1.md), C15 and C19, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The entries of the unchanged game can be used from the first frame in which they are seen.

### C7

- claim: The entries are lines of text without boxes, below each other, in the right third of the screen and in its lower half; the line under the pointer or with the focus is brighter, and nothing else marks it.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-start-pause-settings, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-start-pause-settings puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C8

- claim: Fallout 3: behind the entries a picture fills the screen and gives way to another one every few seconds. New Vegas: one picture stays.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-start-pause-settings, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: In Fallout 3 one picture stays for a minute, or in New Vegas the picture changes.

### C9

- claim: The pictures behind the first screen are those loading screens whose record has the mark for the first screen.
- tag: hypothesis
- source: none
- method: none; read the merged layout crates/nvdata-records/layouts/fnv/lscr.json, which is a lead; the projects it comes from were not opened
- tried: rung 1: no saved page says where these pictures come from. rung 2: the layout of the record of a loading screen, as this repository has it from two other projects, names a mark with that meaning; request menu-layout-start-pause-settings compares the pictures with those records by counting them.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A picture behind the first screen whose texture no loading screen record with that mark names, or a record with the mark whose picture never shows in ten minutes.

### C10

- claim: The text of the first screen and of the pause has a colour of its own among the five colours of the interface.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSystemColor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Setting the fifth colour by a script changes nothing on the first screen.

### C11

- claim: A piece of music plays while the first screen shows, and it starts again when it ends.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-start-pause-settings, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The first screen of the unchanged game is silent.

**The pause**

### C12

- claim: The pause menu opens with the Escape key at any time while playing, and it is the way to the settings from inside a game.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; page 24; the manual of Fallout 3 says the same on its page 40
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Escape in play does nothing in the unchanged game.

### C13

- claim: The pause menu has pages of its own for loading, saving, the settings and help.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowPauseMenu
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function with the number for help opens no page of the pause in the unchanged game.

### C14

- claim: The entries of the pause are, in this order: go on playing, save, load, settings, help, added content, leave to the first screen, and end the program. They stand where the entries of the first screen stand, in the same letters.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-start-pause-settings, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-start-pause-settings puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C15

- claim: While the pause is open the world stands still and is seen behind the menu, darker than in play.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-time-and-keys, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The hour of the game goes on while the pause is open, or the screen behind it is black.

### C16

- claim: A mod can add an entry to the pause menu; the mod configuration menu adds one, and choosing it opens a window with a list of mods.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: the merged spec read the guide; it was not opened again here; taken from the merged spec [mcm/menu-protocol](../mcm/menu-protocol.md), C8
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With that mod installed, the pause menu of the original game has no added entry.

### C17

- claim: In the unchanged game the Tab key does not go one step back in the first screen and the pause, and a change of the settings is lost when the menu is closed in another way than by its own entry for going back.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: the merged spec read the page, which states what the original game does; it was not opened again here; taken from the merged spec [original-faults/engine-bugs-tweaks-menus](../original-faults/engine-bugs-tweaks-menus.md), C21, and [tweaks/settings-menus-1](../tweaks/settings-menus-1.md), C8
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A setting changed in the unchanged game and left with Escape is still changed after a restart.

**Saving and loading**

### C18

- claim: A quick save and a quick load have keys of their own in play, by default F5 and F9.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; page 2; the manual of Fallout 3 shows the same two keys
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged game saves on another key with the settings as shipped.

### C19

- claim: The game saves by itself when the player rests, waits or travels fast, each of which can be switched off, and all three start on.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; page 24
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A new install of New Vegas does not save on a fast travel.

### C20

- claim: The list of saved games shows one row for each save. A picture of the save is shown for the row under the pointer only. A save can be deleted from the list after a question. The game handles at most 1000 saves.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: the merged spec read the page, which states what the original game does; it was not opened again here; taken from the merged spec [original-faults/engine-bugs-tweaks-menus](../original-faults/engine-bugs-tweaks-menus.md), C19, C20 and C29
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged game shows the picture of a save that only has the focus of the keyboard.

### C21

- claim: A row of the list names the save by its number, the name of the character, the level, the place and how long the game was played; the picture and those facts stand to the left of the list, which is in the right half of the screen.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-start-pause-settings, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-start-pause-settings puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C22

- claim: The page for saving has a first row for a new save, and choosing a row with a save asks before it is written over.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-start-pause-settings, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The page for saving has no row for a new save, or writes over a save without a question.

### C23

- claim: Loading a save that needs a plugin that is missing shows a box first, which does not say which plugins are missing. A quick load without any save does nothing and says nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: the merged spec read the page, which states what the original game does; it was not opened again here; taken from the merged spec [original-faults/engine-bugs-tweaks-menus](../original-faults/engine-bugs-tweaks-menus.md), C27 and C28
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The box of the unchanged game lists the missing plugins.

**The settings**

### C24

- claim: The settings have four pages in both games: play, display, sound and controls. They are reached from the first screen and from the pause.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; page 24; the manual of Fallout 3 names the same four on its page 40
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged game has a fifth page, or lacks one of the four.

### C25

- claim: New Vegas, the page for play: how the camera shows a kill, with three values (a camera that moves round the scene, which is the default, the player's own view, and none); the mode with hunger, thirst and sleep, on or off; the difficulty, in five steps from very easy to very hard; saving on rest, on wait and on travel, three switches that start on; and whether aiming looks along the sights of the weapon.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; page 24
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page of the unchanged New Vegas lacks one of these or gives the camera another number of values.

### C26

- claim: Fallout 3, the page for play: the difficulty, and switches for single features that the manual does not name.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; page 40
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page of the unchanged Fallout 3 has no difficulty, or nothing on it can be switched on and off.

### C27

- claim: The page for display, in both games: a slider for brightness, the colours of the wrist computer, how solid the display while playing is, and subtitles.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; page 24; the manual of Fallout 3 lists the same on its page 40
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page of the unchanged game lacks one of the four.

### C28

- claim: The page for sound, in both games: sliders for loudness, and one of its own for the radio of the wrist computer.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; page 24; the manual of Fallout 3 says the same on its page 40
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page has no slider for the radio.

### C29

- claim: The page for controls, in both games: how fast the view turns up and down and sideways, whether up and down are swapped, and a list in which each action gets its key.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; page 24; the manual of Fallout 3 says the same on its page 40
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page lacks the list of actions.

### C30

- claim: In the list of actions the key 2 cannot be given to an action, and Escape while a key is asked for does not take a key away.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: the merged spec read the page, which states what the original game does; it was not opened again here; taken from the merged spec [original-faults/engine-bugs-tweaks-menus](../original-faults/engine-bugs-tweaks-menus.md), C25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged game binds an action to the key 2.

### C31

- claim: The page for display has no free sliders for red, green and blue of the colour of the display while playing; a plugin adds them.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-1](../tweaks/settings-menus-1.md), C29, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The unchanged game has three sliders for that colour.

### C32

- claim: The pages for play, display and sound hold more options than the manuals name: a switch for the crosshair, subtitles for conversations and for other speech apart, how solid the display is as a slider, the colour of the display and of the wrist computer as a choice among a few fixed colours, and sliders for the whole loudness, for effects, steps, voices and music.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals name the pages of the settings and only some of the options; the pages of PCGamingWiki on both games may list more, refuse automated readers and are asked for. rung 3: request menu-settings-options, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Request menu-settings-options lists the options of each page and finds none of these beyond what the manuals name.

### C33

- claim: A page of the settings is a list of rows in the left two thirds of the screen: the word of an option at the left, its value at the right as a slider, a switch or a word with an arrow on each side. The pages are chosen from the column of entries, which holds them as long as the settings are open, whether they were opened from the first screen or from the pause, and one entry puts every option of the page back to its default.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-start-pause-settings, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-start-pause-settings puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C34

- claim: The size of the picture, the quality of the picture and whether the game fills the screen are not in the settings of the game: a program of its own, shown before the game starts, sets them.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals name the pages of the settings and only some of the options; the pages of PCGamingWiki on both games may list more, refuse automated readers and are asked for. rung 3: request menu-settings-options, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Request menu-settings-options finds an option for the size of the picture inside the game.

**Going through these menus**

### C35

- claim: With a keyboard the arrow keys move the focus up and down, Enter chooses and Escape goes back; with a mouse a row is chosen by a click, and the pointer on a row gives it the focus; with a controller the stick or the directions move, one button chooses and one goes back. The mouse wins over the focus of the keys after it moves.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals show the keys of play and of the wrist computer and not those of these menus; [original-faults/engine-bugs-tweaks-menus](../original-faults/engine-bugs-tweaks-menus.md) C37 says only that the mouse takes the lead again after the arrow keys were used. rung 3: request menu-time-and-keys, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A row of the pause cannot be reached with the arrow keys, or Escape does not go back from a page of the settings.

### C36

- claim: A slider of the settings moves with left and right, and a choice takes its next value with left and right or with a click on one of its arrows.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-time-and-keys, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A slider of the settings does not move with the arrow keys.

**A box with a message or a question**

### C37

- claim: A box shows a text and waits for the player. A script can give it up to 10 buttons, and learns which one was pressed as a number from 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=MessageBoxEx
- method: read; page saved 2026-11-21; and [script/xnvse-ui](../script/xnvse-ui.md), the claims on MessageBoxEx
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A box of a script with eleven labels shows eleven buttons.

### C38

- claim: When a box opens, the game puts the pointer on its first button.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-1](../tweaks/settings-menus-1.md), C20, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The pointer stays where it was when a box opens in the unchanged game.

### C39

- claim: The box stands in the middle of the screen, as wide as about a third of it and as high as its text needs, with a thin frame in the colour of the interface; the text is at the top, the buttons below it under each other and in the middle. What was on the screen stays visible around it, and nothing behind it can be used.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-start-pause-settings, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-start-pause-settings puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C40

- claim: A box that explains something once has a number of its own among the menus, and so has the box for writing a text.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu while such a box shows is 1001.

### C41

- claim: The box for writing a text has a title at its top and a button that takes the text. By default it is in the middle of the screen, the text must have at least one letter and may have 32,767, and Enter starts a new line. A script can change the place, both limits, allow digits only, and let Enter take the text.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetTextInputExtendedProps
- method: read; page saved 2026-11-21; and the page ShowTextInputMenu
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A text of no letters is taken by the unchanged box.

## Open questions

- The places of every part named here, for both games: request menu-layout-start-pause-settings.
- Every option of every page of the settings, with its kind, its values and its default: request menu-settings-options. The pages of PCGamingWiki on both games may answer part of it and are asked for in [the design page](../../docs/design/menus-like-the-original.md#pages-to-save).
- Which keys and buttons move through these menus, and whether time stands still: request menu-time-and-keys.
- The default colours of the interface in both games: request menu-default-colours.
