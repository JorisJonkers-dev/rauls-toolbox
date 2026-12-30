---
topic: display-while-playing
system: menus
status: draft
---

# The display while playing, targeting, and the wheel for a companion

## Scope

What the screen shows on top of the world while the game is played in Fallout 3 and New Vegas: the bars and numbers, the compass and its marks, the line that says what can be used, messages, and what a script can hide. Then the two menus that are laid over the world without leaving it: targeting, and in New Vegas the wheel with orders for a companion. A part is named by a plain word for what it shows. The numbers of the menus are in [list-of-menus](list-of-menus.md).

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| Fallout: New Vegas, the manual of the PC version: the parts on the screen of the game, on targeting, on companions and on stealth | https://store.steampowered.com/manual/22380 | read 2026-12-25 |
| Fallout 3, the manual of the PC version: the parts on the screen of the game, on targeting and on stealth | https://store.steampowered.com/manual/22300 | read 2026-12-25 |
| GECK wiki, pages of the script functions named in the claims | under https://geckwiki.com/index.php?title= | saved 2026-11-21 |
| The merged specs on a collection of tweaks and on faults of the original | [tweaks](../tweaks/), [original-faults](../original-faults/) | their own dates |

## Claims

**The parts**

### C1

- claim: The display while playing is a menu with the number 1004. It is loaded all the time, and it is the top menu while no other one is open.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21; and the page MenuMode
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu in play is not 1004.

### C2

- claim: Both games show these parts: the health of the player; a compass; the action points; the state of the weapon in the hand, as a bar that is shorter the worse the weapon is; the ammunition, as two numbers, the rounds before the next reload and the rest; and the health of the enemy that is aimed at, as a bar.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the screen of the game; the manual of Fallout 3 lists the same parts
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged game shows the ammunition as one number, or no bar for the state of the weapon.

### C3

- claim: Two parts are seen only for a while: a meter for radiation, while radiation does harm, and a bar for experience, when experience was earned.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the screen of the game; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The meter for radiation stays on the screen of the unchanged game away from all radiation.

### C4

- claim: New Vegas only: a sign in the form of a shield shows when the weapon does less damage than the armour of the enemy stops.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the screen of the game
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The sign shows in the unchanged New Vegas against an enemy without armour, or the unchanged Fallout 3 has it.

### C5

- claim: A script can show and hide 17 parts of the display one by one: action points; health; the meter for radiation; the health of an enemy; the reminder of a quest; the name of the region or place; the middle of the crosshair; the meter for sneaking; messages; the facts of what is aimed at; subtitles; the hotkeys; the meter for experience; the meter for breath; the placing of an explosive; the sign for a crippled limb; and the meters of the mode with hunger, thirst and sleep.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHUDVisibilityFlags
- method: read; page saved 2026-11-21; and the pages SetHUDVisibilityFlags and GetHUDVisibilityOverride
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Hiding the ninth part by a script leaves the messages on the screen, or hiding one part hides another one with it.

### C6

- claim: Health and the compass are in the lower left corner, with the compass below the bar for health. Action points, the state of the weapon and the ammunition are in the lower right corner. Both bars are rows of small marks, not solid bars.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-display-while-playing puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C7

- claim: The health of an enemy is a bar in the middle above the lower edge, with the name of the enemy over it. The meter for radiation and the bar for experience appear in the middle of the lower third.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-display-while-playing puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C8

- claim: Every part has the main colour of the display, which the player chooses in the settings, and is drawn with some of the world showing through, as far as the setting for how solid the display is says.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on the settings for the display, with the page GetSystemColor of the GECK wiki for the colour
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change of the colour in the settings of the unchanged game leaves a bar in the old colour.

**The compass**

### C9

- claim: The compass shows the direction the player looks in, and marks on it: a triangle that is empty for a place not yet found and filled for a place that was found; a solid arrow for the target of the active quest, which blinks faster the nearer the player comes; an arrow that is not filled for a mark the player set on the map; and upright bars for people and creatures that the player perceives.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the screen of the game; the manual of Fallout 3 has the same marks
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The mark of a place that was found is the same as that of one not found in the unchanged game.

### C10

- claim: The bars for enemies are red. The bars for friends are yellow in New Vegas and green in Fallout 3. How well the player perceives decides whether a bar shows.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the screen of the game; the manual of Fallout 3 names green
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The bar of a friend is red in the unchanged game.

### C11

- claim: A script can read which people and creatures are on the compass, and which of them are enemies or were noticed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCompassTargets
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives nothing while bars show on the compass.

### C12

- claim: The compass is a band about a sixth of the screen wide that shows about a third of the full circle, with the four directions as letters.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-display-while-playing puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

**What can be used, and the crosshair**

### C13

- claim: The crosshair changes when the thing it points at can be used, and the key E uses that thing.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the screen of the game; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The crosshair of the unchanged game stays the same over a door.

### C14

- claim: A line of text says what would be done and to what. It is red when the thing belongs to somebody, so that taking it is a theft.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on containers; the manual of Fallout 3 says the same of red text
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The line over a thing that somebody owns has the colour of the display.

### C15

- claim: The line stands below the middle of the screen, set in the middle, as two lines: what the key does, and the name of the thing. For a thing that can be taken, its weight and its value stand beside it.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-display-while-playing puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C16

- claim: A script can make the game work that line out again.
- tag: documented
- source: https://geckwiki.com/index.php?title=UpdateCrosshairPrompt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function does nothing that can be seen after a script changed the name of the thing aimed at.

**Sneaking**

### C17

- claim: While the player crouches, the display shows the state of stealth as one of a few words: nobody notices the player; somebody searches; an enemy has noticed. Fallout 3 has a fourth state, for somebody who sees the player and is no enemy; the manual of New Vegas names three.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on stealth; the manual of Fallout 3 names four states
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged New Vegas shows a fourth state.

### C18

- claim: The word stands above the middle of the screen, set in the middle, with a sign on each side that opens wider the more the player is noticed.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-display-while-playing puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

**Messages**

### C19

- claim: Messages of the game, such as those about a thing that was added or taken away, a critical hit or a crippled limb, show for 2 seconds each unless a script changes that time. Messages with a picture show in the upper left corner, one at a time, and the others wait in a row.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDefaultMessageTime
- method: read; page saved 2026-11-21; and the page GetNumQueuedCornerMessages
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A message of the unchanged game stays for 10 seconds, or two messages with a picture show at once.

### C20

- claim: A message of a plugin is either a box that waits for an answer or a line on the display, by a mark in its record.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMessageFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A message record without that mark opens a box.

### C21

- claim: The name of a place shows for a few seconds when the player first comes to it, and a reminder of the active quest shows when its state changes.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The unchanged game shows no name on first coming to a place.

### C22

- claim: Subtitles of what people say stand in the middle of the lower third, set in the middle, and the settings switch them off.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-display-while-playing puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

**Throwing**

### C23

- claim: The fifteenth of the parts that a script can hide belongs to explosives. It shows while a thing that is thrown or laid down is held ready: a mark for where it would land or lie, and the crosshair gives way to it.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the page of the function names the part and says nothing of what it shows; the manuals say only that a thrown weapon aims at the whole body in targeting. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Holding a thing to throw ready changes nothing on the display of the unchanged game.

### C24

- claim: A thing to throw is thrown further the longer the key for the attack is held, and the display shows nothing for how long it was held.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A bar on the display of the unchanged game grows while the key is held.

**Hotkeys and the pointer**

### C25

- claim: A thing can be given one of eight places for hotkeys; a script reads the place of a thing as a number from 1 to 8, with 0 for none.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHotkeySlot
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives 9 for a thing in the unchanged game.

### C26

- claim: New Vegas: the number keys choose seven things, because the key 2 changes the kind of ammunition instead. Fallout 3: eight.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on hotkeys; the manual of Fallout 3 gives eight keys
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The key 2 of the unchanged New Vegas draws a weapon.

### C27

- claim: In play the mouse turns the view. A script extension can switch on a pointer for the display while playing, so that the mouse moves that pointer instead; opening any menu ends that mode, because a menu has the pointer of the menus.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleHUDCursor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The pointer of the display is still there after a menu was opened and closed.

**Targeting**

### C28

- claim: Targeting is a menu with the number 1056. A script can read the target that is chosen and all targets that can be chosen.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuTargetRef
- method: read; page saved 2026-11-21; and the page GetVATSTargets
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu during targeting is 1004.

### C29

- claim: Holding the key V stops the game and looks for targets; letting go zooms on the one chosen. A left click chooses a part of the body, a click on an arrow at the left or right goes to another target, E starts the attacks, and a right click takes back the last attack or leaves.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the pages on the keys and on targeting; the manual of Fallout 3 gives the same keys
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Letting go of V in the unchanged game leaves targeting.

### C30

- claim: The screen of targeting shows: for each part of the body of the target a small bar for its state, which is gone when the part is crippled; a bar for the action points, of which the part that the next attack needs blinks; and the health of the target. Fallout 3 shows beside each part of the body the chance to hit it in percent, and makes the part of the health blink that the attack would take.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; the part on targeting; the manual of New Vegas names the same three bars
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged Fallout 3 shows no number at a part of the body.

### C31

- claim: New Vegas shows the chance in percent at each part of the body as Fallout 3 does.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manual of New Vegas does not describe this screen; the manual of Fallout 3 does, and that the later game kept it is a guess. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The unchanged New Vegas shows no chance at a part of the body.

### C32

- claim: An attack with the fists, with a weapon for close fighting or with something thrown aims at the whole body, and no part can be chosen. New Vegas lists a special attack on this screen when the skill for close fighting is high enough.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on targeting; the manual of Fallout 3 says the first sentence
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A part of the body can be chosen with a thrown weapon in the unchanged game.

### C33

- claim: In targeting the action points are in the lower right, the health of the target in the middle above the lower edge, and the parts of the body have their bars beside them on the picture of the target, with lines to them.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-display-while-playing puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

**The wheel for a companion**

### C34

- claim: New Vegas only: using a companion opens a wheel of orders, a menu with the number 1075. A script reads whose wheel it is.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuTargetRef
- method: read; page saved 2026-11-21; and the manual of New Vegas, the part on companions
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Using a companion in the unchanged New Vegas opens a conversation at once.

### C35

- claim: The wheel has eight orders: fight at once or only after the player; give a healing thing, with the health of the companion and the number of such things the player has; wait here or follow; talk; step back; keep far or stay near; open what the companion carries; and fight from far or close.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on companions
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The wheel of the unchanged New Vegas has another number of orders.

### C36

- claim: The eight orders stand in a circle in the middle of the screen, each as a picture, and the name of the one under the pointer shows in the middle. The world goes on being seen behind the wheel.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-display-while-playing puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C37

- claim: Fallout 3 has no such wheel: every order to a companion is given in a conversation.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manual of Fallout 3 does not describe companions, and the list of menus gives the number of the wheel as one of those that came with New Vegas ([list-of-menus](list-of-menus.md), C4). rung 3: request menu-time-and-keys, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Using a companion in the unchanged Fallout 3 opens a wheel.

**The file, and what the program adds**

### C38

- claim: The menu file of the display (menus/main/hud_main_menu.xml) has a group for each part of the screen, with a size and without a place: health, action points, sneaking, the crosshair, the health of the enemy, reminders of quests, messages, subtitles, the line for what can be used, hotkeys and the name of a region. Nearly nothing is in the groups. Beside them the file has templates: for a frame at the left and one at the right, for the marks of a bar, for a line of text at each side and in the middle, for the picture of the directions, for the frame of a message, for the crosshair and for the bars of radiation, breath and experience. So the program makes the rows and says where the groups stand. What is the same in the files of both games is written in the same way; New Vegas has in addition the kind of ammunition, hunger, thirst and sleep, signs for armour, a crippled limb and the name of a region.
- tag: observed
- source: observation:menu-folder-inventory
- method: read as data in the unchanged archives of both games: the names of the tiles, their kinds and their numbers
- tried: rung 1: no page describes this file. rung 2: this reading.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A group of the file has a place of its own.

### C39

- claim: The upright line of the left frame is 55 units from the left edge of the screen, and that of the right frame 56 from the right edge. The marks of the bars are 848 to 866 units from the upper edge, the double line below them is at 871 to 874, and the line below the compass at 899. The marks for health begin at 60 from the left. The short words for health and for action points stand above the bars, with capitals from 813 to 836, the one for health at the left end of its bar and the one for action points at the right end of its own.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: measured in the pictures of the manual of the PC version of New Vegas, which the store serves to everybody; the pictures have a shape of 16:10, and the numbers are for a screen that is 960 units high
- tried: rung 1: these pictures. They do not show how full a bar is when it is full, nor other shapes of the screen.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A part stands more than 10 units away from there in a picture of the running game at 16:10.

### C40

- claim: On a screen of another shape the groups stay as far from the edge that they stand at, and the crosshair and the line for what can be used stay in the middle.
- tag: hypothesis
- source: none
- method: none; a guess: C39 has pictures of one shape only
- tried: rung 1: the manual has no other shape. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The left frame stands elsewhere on a screen of 16:9 than 55 units from its edge.

### C41

- claim: The picture of the directions is drawn in its own size, and a quarter of the way around is 256 units of it. So 1024 units are the whole way. A person that was noticed is a short upright line above the strip, and a known place is a small triangle below it.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: measured in the pictures of the manual of the PC version of New Vegas, which the store serves to everybody; the pictures have a shape of 16:10, and the numbers are for a screen that is 960 units high; the distance between two directions in four of the pictures
- tried: rung 1: these pictures. The file gives the picture a size of 1024 (C38).
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: East and south are not 256 units apart in a picture of the running game.

### C42

- claim: The direction in which the player looks is below the small triangle in the frame of health, 145 units from the left end of the window of the directions.
- tag: hypothesis
- source: none
- method: none; a guess from the picture of the frame, which has a triangle there and no other mark
- tried: rung 1: the manual does not say it, and no picture in it says where the player looks. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Somebody who looks straight to the north sees the letter for it more than 10 units beside the triangle.

### C43

- claim: The crosshair is exactly in the middle of the screen. When something there can be used, the picture with a frame around the middle is shown in place of the other one. The line for it is two lines set in the middle: the key and what it does, with a base line at 808 units from the upper edge, and the name of the thing 41 below. The words of the first line are in the middle, and the key stands to the left of them, with a bracket after it.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: measured in the pictures of the manual of the PC version of New Vegas, which the store serves to everybody; the pictures have a shape of 16:10, and the numbers are for a screen that is 960 units high
- tried: rung 1: these pictures. The file has both pictures of the crosshair as properties of one tile, and the crosshair as a template.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name of a thing that can be used stands above what the key does.

### C44

- claim: A mark of a bar is 8 units wide with the space after it, so a bar has 37 of them, and as long as any health is left there is one.
- tag: hypothesis
- source: none
- method: none; the width is that in the picture of the marks, whose tile goes on to the end of its place (C57 of [menu-files](menu-files.md)). How many there are at the most is a guess from the inner width of the frame
- tried: rung 1: no picture in the manual says that the player is in full health. rung 3: request menu-layout-display-while-playing, not run.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A player with full health has another number of marks in the running game.

### C45

- claim: The program finds the groups of the display also when another element is around them, and the elements that it makes from the templates keep the names that they have there. They stand in their group: the words for action points are less than 10 units below its upper edge and the bar less than 60, and those for the weapon are further down.
- tag: observed
- source: observation:menu-mod-files
- method: read as data in the file of a much used mod that lets the player move each group. It puts four groups into elements of its own, and beside each element of a template it has copies that name the one of the game and tell action points and weapon apart by these numbers
- tried: rung 1: the tutorial and the pages about the script extender do not say it. rung 2: this reading. Whether the program finds a group by its name or by its place in the file is not known.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With that mod health or action points are not on the screen of the running game.

## Open questions

- The places of every part: request menu-layout-display-while-playing.
- Whether the world rests in targeting and behind the wheel, and which keys work there: request menu-time-and-keys.
- What targeting does when several people play is not a question of the original: it is an open point of [the design page](../../docs/design/menus-like-the-original.md#open-points).
