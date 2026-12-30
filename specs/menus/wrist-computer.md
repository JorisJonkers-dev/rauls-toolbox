---
topic: wrist-computer
system: menus
status: draft
---

# The wrist computer and its pages, repair, and the parts of a weapon

## Scope

What the wrist computer of Fallout 3 and New Vegas shows: its three sections with their pages, what each list holds, which keys work, and what opens and closes it. Then the two small menus that open from its list of things: repair, and in New Vegas the parts of a weapon. A section, a page or a figure is named by a plain word for what it holds. The display while playing is in [display-while-playing](display-while-playing.md), containers and trade in [things-and-trade](things-and-trade.md).

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| Fallout: New Vegas, the manual of the PC version: the pages on the wrist computer, on levels, on the parts of weapons and on repair | https://store.steampowered.com/manual/22380 | read 2026-12-25 |
| Fallout 3, the manual of the PC version: the pages on the wrist computer and on repair | https://store.steampowered.com/manual/22300 | read 2026-12-25 |
| GECK wiki, pages of the script functions named in the claims | under https://geckwiki.com/index.php?title= | saved 2026-11-21 |
| The merged specs on a collection of tweaks and on faults of the original | [tweaks](../tweaks/), [original-faults](../original-faults/) | their own dates |

## Claims

**The whole**

### C1

- claim: The wrist computer has three sections, and each is a menu with a number of its own: the things the character carries (1002), the figures of the character (1003), and maps, quests, notes and radio (1023). All three are loaded all the time.
- tag: documented
- source: https://geckwiki.com/index.php?title=TogglePipBoy
- method: read; page saved 2026-11-21; and the pages MenuMode and Tutorial: Understanding XML
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu on the page of the skills is 1002.

### C2

- claim: The Tab key opens and closes it; held, the same key switches the light of the device on and off instead. It opens on the section it was closed on, and a script can open it on a chosen one.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the keys and on the wrist computer, with the page TogglePipBoy of the GECK wiki for the last sentence
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged game always opens the wrist computer on the same section.

### C3

- claim: Opening and closing take time: a script reads the state as closed, opening, open or closing.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPipBoyMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives the number for open in the frame in which the key was pressed.

### C4

- claim: A left click chooses things, pages and sections. The arrow keys up and down, the wheel and a bar that can be dragged move through a list.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The wheel does nothing in a list of the unchanged game.

### C5

- claim: A meter at the upper left of the device shows how much radiation the character has taken.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The meter of the unchanged game is at the lower right.

### C6

- claim: The unchanged game has no keys that lead to one section at once, and opens on the section used last; a collection of tweaks adds three function keys for the sections and a choice of the first page.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-1](../tweaks/settings-menus-1.md), C34, and [tweaks/settings-menus-3](../tweaks/settings-menus-3.md), C4, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The unchanged game opens the section of the things on a function key that the list of controls does not name.

### C7

- claim: The screen of the device fills the middle of the picture, with the arm and the device around it. The three sections are chosen by three marks at the lower edge of that screen, and the pages of a section by a row of words below its upper edge. A line with figures of the character or the place runs along the upper edge. The whole screen has one colour, that of the wrist computer in the settings.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-wrist-computer, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-wrist-computer puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C8

- claim: The world rests while the wrist computer is open, and is not seen behind it except at the edges.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-time-and-keys, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The hour of the game advances while the wrist computer of the unchanged game is open.

**Figures of the character**

### C9

- claim: The section has five pages, in this order: the state of the body, the seven attributes, the skills, the perks, and a general page.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 lists the same five
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged game has the perks before the skills.

### C10

- claim: Fallout 3: the upper line of this section always shows the level, the health now and at most, the action points now and at most, the experience, and the experience that the next level needs.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; the part on the figures of the character
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The line of the unchanged Fallout 3 lacks the action points.

### C11

- claim: New Vegas shows the same figures in that line.
- tag: hypothesis
- source: none
- method: none; a guess from the earlier game
- tried: rung 1: the manual of New Vegas does not describe this screen; the manual of Fallout 3 does, and that the later game kept it is a guess. rung 3: request menu-layout-wrist-computer, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The upper line of the unchanged New Vegas has other figures than that of Fallout 3.

### C12

- claim: The page for the state of the body has three parts, reached with the arrow keys up and down: the state of each part of the body, as a bar that is shorter the more it is hurt and a dotted line when it is crippled; radiation, with how well the character resists it and how much was taken; and the effects that work on the character now.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged game shows the effects on a page of their own in the row of pages.

### C13

- claim: Keys on that page use healing things. In both games the key S uses the common healing thing, on the whole body or on the part that is chosen, and on the part for radiation the key A uses the thing that takes radiation away and X the one that raises the resistance. New Vegas only: the key E uses the thing that heals all limbs.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 gives S, A and X
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The key S does nothing on that page of the unchanged game with such a thing carried.

### C14

- claim: The page of the attributes lists seven. A minus or a plus at the right of a number says that something lowers or raises that attribute now.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An attribute that a thing raises shows no sign in the unchanged game.

### C15

- claim: The general page of Fallout 3 lists what the character has done, counted, with the moral standing and the rank within it. That of New Vegas lists the standing with each group, and the key X changes between that and the list of Fallout 3.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 describes its own page
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The general page of the unchanged New Vegas has one list only.

### C16

- claim: On the pages of the skills, the perks and the attributes a list stands at the left, and at the right a picture and a text for the row with the focus.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-wrist-computer, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-wrist-computer puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C17

- claim: In the part for the state of the body a figure of the character stands in the middle with a bar at the head, at each arm, at each leg and at the body, six bars.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-wrist-computer, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-wrist-computer puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

**Things**

### C18

- claim: The section has five lists, in this order: weapons, things to wear, aid, other things, ammunition. A script reads the list that is chosen as a number: 1 to 5 in this order, and 0 when no list is chosen. In a container the same 0 is the filter that shows everything ([things-and-trade](things-and-trade.md), C3), because this section has no such list.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuItemFilter
- method: read; page saved 2026-11-21; and the manuals of both games, the part on the things
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives 3 for the list of the ammunition.

### C19

- claim: For the thing with the focus the section shows figures, as far as the thing has them. New Vegas: damage, damage in a second, how much damage it stops, weight, value, state, and effects on who wears or uses it. Fallout 3: damage, the share of damage it resists in percent, weight, value, state, and effects. For a weapon both show the kind of ammunition, the rounds loaded and the rounds left.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 lists its own figures
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged Fallout 3 shows a figure for damage in a second.

### C20

- claim: A left click uses the thing with the focus, puts it on or takes it off. A right click drops it. The key R repairs it. New Vegas only: the key X opens the parts of the weapon.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 gives the first three
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A right click on a thing uses it in the unchanged game.

### C21

- claim: Holding a number key while clicking a weapon, a thing to wear or a thing of aid gives it that key for play. The pages can be changed while the key is held. Fallout 3 uses the keys 1 to 8, New Vegas the key 1 and the keys 3 to 8.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 gives the eight keys
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The key 2 can be given to a thing in the unchanged New Vegas.

### C22

- claim: A thing that is worn or held has a mark before its name, and several things of one kind are one row with their number.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-wrist-computer, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-wrist-computer puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C23

- claim: The list stands at the left. At the right stands a picture of the thing with the focus, and below it its figures in a row of small boxes. The weight carried against the weight that can be carried, the health, and the money stand in the line at the upper edge.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-wrist-computer, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-wrist-computer puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

**Maps, quests, notes and radio**

### C24

- claim: The section has five pages, in this order: the map of the place, the map of the world, quests, notes, radio. Its upper line always shows the place, the date and the time.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 lists the same five
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged game has the quests before the maps.

### C25

- claim: The map of the place shows the surroundings from above, with the doors. The map of the world shows the whole land with a mark for each place that was found. The wheel zooms, holding the left button moves the map, and a right click sets or takes away the player's own mark.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The wheel moves the map of the unchanged game up and down.

### C26

- claim: A left click on the mark of a place that was visited takes the player there at once.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A click on such a mark of the unchanged game only shows its name.

### C27

- claim: A mark on the map has a kind as a number, which decides its picture. A script reads the mark under the pointer.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMapMarkerType
- method: read; page saved 2026-11-21; and the page GetMenuTargetRef
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two marks of different kinds show the same picture in the unchanged game.

### C28

- claim: The page of the quests has a list of quests at the left: bright ones are running, dark ones are done or failed, and a small box marks the active one. At the right are the objectives of the quest with the focus: bright ones are open and stand at the top, dark ones are done and stand at the bottom.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The objectives that are done stand above the open ones in the unchanged game.

### C29

- claim: The page of the notes lists the notes that were found, written ones and those with sound. A left click plays a note with sound, and it goes on playing after the wrist computer is closed. One click changes between all notes and those of the active quest.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The sound of a note stops when the wrist computer of the unchanged game closes.

### C30

- claim: Fallout 3: a note that was not read or heard yet is bright in the list, and one that was is dark.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; the part on maps, quests, notes and radio
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A note that was read is as bright as a new one in the unchanged Fallout 3.

### C31

- claim: Fallout 3: on the page of the quests the player can make any quest the active one, and can jump to the map of the world at the target of the active quest when its place is known. The map of the world shows the way to that target as a dotted line, both maps show the targets of the active quest only, and pointing at the mark of a door on the map of the place shows where the door leads.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; the part on maps, quests, notes and radio
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The map of the unchanged Fallout 3 shows the targets of a quest that is not the active one.

### C32

- claim: New Vegas does all of that as Fallout 3 does.
- tag: hypothesis
- source: none
- method: none; a guess from the earlier game
- tried: rung 1: the manual of New Vegas does not describe this screen; the manual of Fallout 3 does, and that the later game kept it is a guess. rung 3: request menu-layout-wrist-computer, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The unchanged New Vegas shows no dotted line to the target of the active quest.

### C33

- claim: A note is one of four kinds: sound, text, picture or voice. The game remembers for each note whether it was read.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNoteType
- method: read; page saved 2026-11-21; and the page GetNoteRead
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A note of the unchanged game for which the function gives 4.

### C34

- claim: The page of the radio lists the stations that were found. Bright ones can be heard where the player is; dark ones were found and are out of reach now.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the wrist computer; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A station out of reach is missing from the list of the unchanged game.

### C35

- claim: The clock on this section shows the time in one fixed form, and the date in the order month, day, year; the unchanged game offers no choice.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-1](../tweaks/settings-menus-1.md), C36, C37 and C40, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The settings of the unchanged game have a choice for the form of the clock.

### C36

- claim: On the maps the picture fills the screen of the device below the row of pages. On the pages of the quests, the notes and the radio a list stands at the left and the text of the row with the focus at the right; for the radio a moving line of the sound stands at the right.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-wrist-computer, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-wrist-computer puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

**Repair, and the parts of a weapon**

### C37

- claim: Repair is a menu with the number 1035 and is loaded all the time. A script reads which thing is being repaired.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuTargetRef
- method: read; page saved 2026-11-21; and the page Tutorial: Understanding XML
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu while the list for repair shows is 1002.

### C38

- claim: It opens with the key R on a thing in the list of things, and a thing can be repaired only while the character carries similar things to use up for it.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on repair; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The key R repairs a thing in the unchanged game while nothing similar is carried.

### C39

- claim: The menu lists the similar things that are carried. Choosing one uses it up, and the state of the first thing rises by a share that follows the skill for repair.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-wrist-computer, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The thing that was chosen is still carried after a repair in the unchanged game.

### C40

- claim: The menu of repair stands over the list of things as a box in the middle, with the thing and its state now and after the repair at the top and the list of things to use below.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-wrist-computer, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-wrist-computer puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C41

- claim: New Vegas only: the parts of a weapon are a menu with the number 1061, loaded all the time, opened with the key X on a weapon. The player chooses the weapon in the list of things and then the part to put on. A weapon takes up to three different parts, a part fits one kind of weapon only, a part that was put on cannot be taken off, and a weapon with a part has a plus sign in the list.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on the parts of weapons, with the pages GetMenuTargetRef and Tutorial: Understanding XML of the GECK wiki for the number
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A fourth part can be put on a weapon in the unchanged New Vegas, or a part can be taken off.

**One game out of both**

### C42

- claim: With Tale of Two Wastelands the player has the same wrist computer and the same colours in both lands: those of New Vegas. There is one thing for the wrist computer of the player, with the number 00015038 and one pair of models. The main file of New Vegas has it, and the plugin of Tale of Two Wastelands has it again with the same models; its copy of the main file of Fallout 3 has none. The golden one is a thing of its own (0011BACB), which is only worn when somebody got it. No script in the three files sets a colour of the display or of the wrist computer. The 125 menu files are those of New Vegas, byte for byte, and it brings no other picture of the display.
- tag: observed
- source: observation:tale-of-two-wastelands-interface
- method: read as data in the plugins, the archives and the loose files of an installation of Tale of Two Wastelands beside those of New Vegas: the records of things that are worn on the arm, the names of the functions that scripts call, and the files under menus and textures/interface
- tried: rung 1: its pages say that both games are played in the engine of New Vegas, and not what the wrist computer looks like. rung 2: this reading.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The wrist computer or the colour of the display changes when the player goes from one land to the other in the unchanged Tale of Two Wastelands.

**The files of the three sections**

### C43

- claim: Each section has a menu file of its own: menus/main/inventory_menu.xml for the things, stats_menu.xml for the figures of the character and map_menu.xml for maps, quests, notes and radio. All three draw into one tile of 1024 by 768 with a background of its own (interface/shared/background/pipboy.dds). In the files for the things and for the maps the names of the pages are rows made from a template: a row says itself how wide it is, the program puts them beside each other, and the line between them has the width of the gap, so the gaps are equal. The file for the figures has a tile for each of its five names. In all three a number in one trait says which page is shown.
- tag: observed
- source: observation:menu-folder-inventory
- method: read as data in the unchanged archives of both games: the names, the numbers and the operators of the traits, no text
- tried: rung 1: the pages on menu files say how a menu is built and not what these three hold. rung 2: this reading. That the gaps are equal is worked out from the one width that the file has for all of them, and not measured.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A picture of the running game in which the gaps between the names of the pages differ.

### C44

- claim: The picture of the map of the world is named by the record of the worldspace, so with Tale of Two Wastelands each land has its own: 2048 by 2048 for both, from the cells -35, 35 to 25, -25 for the Mojave and from -30, 30 to 20, -20 for the Capital Wasteland. A worldspace inside a larger one uses the map of that when its record says so. Every such record has as many cells from the west to the east as from the north to the south, or nearly.
- tag: observed
- source: observation:tale-of-two-wastelands-interface
- method: the fields ICON, MNAM and ONAM of the records of worldspaces, read as data in the plugins of an installation of Tale of Two Wastelands and in the main file of New Vegas; what the fields are called is in the layouts of nvdata-records
- tried: rung 1: the documentation of the format names the fields and not how a place becomes a point of the picture. rung 2: this reading. That the two cells are the corners of the picture, and that a place is multiplied and moved by the numbers in ONAM first, is a guess that fits the numbers and that the engine is built on.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the running game the mark of the player stands somewhere else on the map of the world than this gives for his place.

### C45

- claim: The main file of each of the two games has a record of a lamp whose editor id says that it is the light of the wrist computer: 768 units far, of a pale green (194, 245, 209), with an exponent of 1 for how it falls off, a fade of 1.2 and no marks. Its number and its values are the same in both. With Tale of Two Wastelands the one of New Vegas counts, and no plugin changes it.
- tag: observed
- source: observation:tale-of-two-wastelands-interface
- method: the records of lamps read as data in the main files of both games and in the plugins of an installation of Tale of Two Wastelands; what the fields are called is in the layouts of nvdata-records
- tried: rung 1: no page names the record that the light uses. rung 2: this reading. That the game uses this record for the light, and that the light is where the player looks from, are guesses by its id that the engine is built on.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin that changes this record changes nothing of the light of the wrist computer in the running game.

## Open questions

- The places on every page: request menu-layout-wrist-computer.
- Whether the world rests, and the buttons of a controller: request menu-time-and-keys.
- Which figures stand in the upper line of each section in New Vegas: the same request for the places.
