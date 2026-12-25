---
topic: character
system: menus
status: draft
---

# Making a character, rising a level, and changing the face

## Scope

The menus of Fallout 3 and New Vegas in which a character is made and grows: the face, the name, the seven attributes, the skills that are marked, in New Vegas the testing machine and the traits; the pages for rising a level; and the menus of the barber and the surgeon, which use the menu of the face again. What each shows, which keys work, and where the two games differ. The figures themselves are in [actors](../actors/); here is only what the screen shows.

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| Fallout: New Vegas, the manual of the PC version: the parts on levels and on the mode with hunger, thirst and sleep | https://store.steampowered.com/manual/22380 | read 2026-12-25 |
| Fallout 3, the manual of the PC version: the part on levels | https://store.steampowered.com/manual/22300 | read 2026-12-25 |
| GECK wiki, MenuMode and the pages of the script functions named in the claims | under https://geckwiki.com/index.php?title= | saved 2026-11-21 |
| The merged specs on a collection of tweaks and on faults of the original | [tweaks](../tweaks/), [original-faults](../original-faults/) | their own dates |

## Claims

**Making a character**

### C1

- claim: Both games have these menus for a new character: the face (1036), the making of the character (1048), and the book of the seven attributes (1060). New Vegas has two more: a testing machine that sets the attributes (1074) and the choice of traits (1084).
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu while the attributes of a new character are set in the unchanged New Vegas is 1060.

### C2

- claim: The camera of the menu of the face stays where it is: it cannot be moved sideways or nearer.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-2](../tweaks/settings-menus-2.md), C29, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The right mouse button moves the camera of the menu of the face in the unchanged game.

### C3

- claim: The menu of the face shows the character from near and lets the player choose the sex, the origin, the face in its parts, the hair with its colour, and the beard.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The menu of the face of the unchanged game has no choice for the colour of the hair.

### C4

- claim: The testing machine of New Vegas has one page for each of the seven attributes and a last page that shows all of them, on which they can still be changed.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-2](../tweaks/settings-menus-2.md), C16, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The machine of the unchanged New Vegas opens on the page that shows all attributes.

### C5

- claim: The seven attributes start at the same number each, with a few points to hand out, and none can go below 1 or above 10.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An attribute of a new character can be set to 11 in the unchanged game.

### C6

- claim: Three skills are marked at the start, from the full list of skills, and a marked skill starts higher.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The unchanged game lets a new character mark four skills.

### C7

- claim: New Vegas: the menu of traits lists the traits, of which none, one or two can be taken, with the text of the one with the focus beside the list.
- tag: hypothesis
- source: none
- method: none; a guess from what the menu is for
- tried: rung 1: the manual of New Vegas does not describe this screen; the manual of Fallout 3 does, and that the later game kept it is a guess. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The unchanged New Vegas lets a new character take three traits.

### C8

- claim: The name is written in the box for writing a text ([start-pause-settings](start-pause-settings.md), C41).
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The name of a new character is chosen from a list in the unchanged game.

### C9

- claim: New Vegas: after the character is made, the game offers once to switch on the mode with hunger, thirst and sleep.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on that mode
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged New Vegas never asks and has the choice in the settings only.

### C10

- claim: Before the player leaves the place where the game begins, the game offers once to change everything of the character again.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The unchanged game lets the player leave the first place without a question.

### C11

- claim: In the menus for attributes, skills and traits a list stands at the left, with a number and two arrows at each row where a number is set; a picture and a text for the row with the focus stand at the right; the points that are left stand above the list; and one button goes on when nothing is left to hand out.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-other-menus puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

**Rising a level**

### C12

- claim: The character rises a level by itself when the experience is enough, but not during a fight. With each level the health grows and there are points to hand out to the skills.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on levels; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The menu for a level opens during a fight in the unchanged game.

### C13

- claim: Fallout 3: a new perk is chosen at every level. New Vegas: at every second level.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on levels; the manual of Fallout 3 says it for its own game
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged New Vegas offers a perk at two levels in a row.

### C14

- claim: The numbers of the skills in this menu are the skills of the character without what things and drugs add for a time.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on levels; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A skill that a worn thing raises shows the raised number in this menu.

### C15

- claim: Rising a level is a menu with the number 1027. It has two pages, which a script reads as 0 for the skills and 1 for the perks, and a script reads how many points or perks there are to hand out and how many were handed out.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLevelUpMenuCurrentPage
- method: read; page saved 2026-11-21; and the pages MenuMode, for the number, and GetLevelUpMenuPoints
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function for the page gives 2 in the unchanged game.

### C16

- claim: A page cannot be left until all its points are handed out; a script extension can lift that.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetLevelUpMenuCanExitEarly
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page of the skills of the unchanged game is left with points to spare.

### C17

- claim: The page of the skills shows also when there are no points to hand out, and the page of the perks is left out at a level without a perk. The wheel does not change a skill.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-1](../tweaks/settings-menus-1.md), C9 and C43, and [tweaks/settings-menus-2](../tweaks/settings-menus-2.md), C26, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The wheel raises a skill in the menu of the unchanged game.

### C18

- claim: The row with the focus is lost when the arrow keys are used in this menu and in the menu of traits.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: the merged spec read the page, which states what the original game does; it was not opened again here; taken from the merged spec [original-faults/engine-bugs-tweaks-menus](../original-faults/engine-bugs-tweaks-menus.md), C18
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The focus stays on its row after an arrow key in the unchanged game.

### C19

- claim: A script reads the perk under the pointer on the page of the perks, and in the menu of traits.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuTargetRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives nothing while the pointer is on a perk.

### C20

- claim: The page of the skills lists all skills at the left with their numbers and two arrows at the row with the focus, the points left above the list, and a picture and a text for the skill with the focus at the right. The page of the perks lists the perks that the character can take, each with the level and the values it needs, and the text and picture of the one with the focus at the right. A perk with several ranks shows its rank.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-other-menus puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C21

- claim: The world rests while the menu for a level is open, and it fills the screen.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-time-and-keys, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The hour of the game advances while the menu of the unchanged game is open.

**The barber and the surgeon**

### C22

- claim: The menu of the face (1036) serves also the barber and the surgeon who changes a face; a surgery that changes something else has a menu of its own (1054).
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu at the barber of the unchanged game is 1048.

### C23

- claim: At the barber the menu of the face shows only the parts for hair and beard, and at the surgeon only those of the face.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The barber of the unchanged game lets the player change the sex of the character.

## Open questions

- The places of every part, and which choices each page offers: request menu-layout-other-menus.
- Whether the world rests, and the buttons of a controller: request menu-time-and-keys.
- The numbers of the attributes and skills at the start are a question for the specs of the actors, not of the menus.
