---
topic: things-and-trade
system: menus
status: draft
---

# Containers, trade, the box for a number, repair by a merchant, and recipes

## Scope

The menus of Fallout 3 and New Vegas in which things change hands or are made: a container, which is also what a companion or a dead body carries; trade with a merchant; the small box that asks how many; repair that a merchant does; and in New Vegas the places for recipes. What each shows, in which order, which keys work, and where the two games differ. The list of things of the wrist computer is in [wrist-computer](wrist-computer.md).

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| Fallout: New Vegas, the manual of the PC version: the parts on containers and on trade | https://store.steampowered.com/manual/22380 | read 2026-12-25 |
| Fallout 3, the manual of the PC version: the parts on containers and on trade | https://store.steampowered.com/manual/22300 | read 2026-12-25 |
| GECK wiki, pages of the script functions named in the claims | under https://geckwiki.com/index.php?title= | saved 2026-11-21 |
| The merged specs on a collection of tweaks | [tweaks](../tweaks/) | their own dates |

## Claims

**A container**

### C1

- claim: A container is a menu with the number 1008. It opens when the player uses a thing that holds things: a box, a desk, a locker, a dead body. A script reads which container or person it shows.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuTargetRef
- method: read; page saved 2026-11-21; and the manuals of both games, the part on containers
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu while a box is open is 1002.

### C2

- claim: What the player carries is at the left, and what the container holds is at the right. The mouse changes between the two lists.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on containers; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The player's things are at the right in the unchanged game.

### C3

- claim: Each list has six filters, in this order: all, weapons, things to wear, aid, other things, ammunition. The arrow keys left and right, or a click on the arrows beside the name of the container, go from one filter to the next. A script reads the filter of each side as a number from 0 for all to 5.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuItemFilter
- method: read; page saved 2026-11-21; and the manuals of both games, the part on containers
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives 6 for a filter of the unchanged game.

### C4

- claim: The two sides choose their filters apart from each other in the unchanged game.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-2](../tweaks/settings-menus-2.md), C39, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Changing the filter at the left changes the one at the right in the unchanged game.

### C5

- claim: A left click on a thing moves it to the other side. The wheel or the arrow keys up and down move through a list.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on containers; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A click on a thing of the unchanged game only gives it the focus.

### C6

- claim: The key A takes everything out of the container, without a question. The menu closes with E in New Vegas and with X in Fallout 3. There is no key that puts everything in.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on containers, with the manual of Fallout 3 for its key and [tweaks/settings-menus-2](../tweaks/settings-menus-2.md), C19 and C21, for what the unchanged game lacks
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged game asks before it takes everything.

### C7

- claim: When the thing moved is a pile of several, the box for a number asks how many.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A click on a pile of ten moves all ten at once in the unchanged game.

### C8

- claim: Each side is a list in a frame, the two side by side, each a little less than half of the screen wide. The name of the side and its filters stand above the list, and the weight that is carried against the weight that can be carried below the player's. The figures of the thing with the focus stand in a row below the lists. The world is seen behind the menu.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-other-menus puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C9

- claim: Taking from a container that belongs to somebody is a theft when it is noticed; the display says so before the container is opened by the colour of its line.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on containers; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The line for a box that somebody owns has the colour of the display.

**Trade**

### C10

- claim: Trade is a menu with the number 1053, with the same two lists as a container and the same keys for going through them and moving a thing. Whether the key that empties a container (C6) does anything here is not said. A script reads who the player trades with.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read; the manual of the PC version of Fallout 3 as the store serves it, read 2026-12-25; the part on trade, with the page GetMenuTargetRef of the GECK wiki for the number
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu during a trade of the unchanged game is not 1053, trade shows one list only, or a key that goes through the lists or moves a thing in a container does something else in trade.

### C11

- claim: A click moves a thing to the other side, as something to sell or to buy. Money moves by itself with the things, and a large arrow between the two sides shows to whom it flows.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on trade; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Nothing between the lists changes in the unchanged game when a thing is offered.

### C12

- claim: The arrow is dark when one of the two cannot pay. The player cannot close the trade while lacking the money, and can close it when the merchant lacks it, which gives things away.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on trade; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unchanged game closes a trade that the player cannot pay.

### C13

- claim: Prices follow the skill for trade.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the part on trade; the manual of Fallout 3 says the same
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two characters with different skill for trade see the same price in the unchanged game.

### C14

- claim: When the sum is more than the merchant can pay, the unchanged game does not show the sum. The box for a number does not show the price of the number chosen.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-2](../tweaks/settings-menus-2.md), C46, and [tweaks/settings-menus-3](../tweaks/settings-menus-3.md), C2, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The box for a number of the unchanged game shows a price in trade.

### C15

- claim: The money of each side stands below its list, and the sum of the trade at the arrow. One key closes the trade and one leaves without it.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-other-menus puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

**The box for a number**

### C16

- claim: The box for a number is a menu with the number 1016. A script can open one with a largest number and a number to start with, and learns the number chosen, or -1 when the player left. A script reads which pile it is for.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowQuantityMenu
- method: read; page saved 2026-11-21; and the page GetMenuTargetRef
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Leaving the box gives 0 to the script.

### C17

- claim: The box stands in the middle of the screen with a slider from 1 to the size of the pile, the number chosen above it, and two buttons, to take the number and to leave. The arrow keys left and right and the wheel move the slider by one.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-other-menus puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

**Repair by a merchant**

### C18

- claim: Repair by a merchant is a menu with the number 1058. A script reads whose skill does the repair.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuTargetRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu during repair by a merchant is 1053.

### C19

- claim: One entry of the menu repairs everything at once, and the unchanged game does not ask before it does.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-3](../tweaks/settings-menus-3.md), C35, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The unchanged game asks before everything is repaired.

### C20

- claim: The menu of the merchant's repair lists what the player carries that can be repaired. It looks like one side of a container: one list in a frame, with the state now and the price for each row, and the money of the player below.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-other-menus puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

**Recipes**

### C21

- claim: New Vegas only: making things by a recipe is a menu with the number 1077. It serves several kinds of place, each with its own group of recipes, and a script reads the group that the open menu shows and whose skill counts.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRecipeMenuCategory
- method: read; page saved 2026-11-21; and the page GetMenuTargetRef
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A bench and a fire of the unchanged New Vegas show the same recipes.

### C22

- claim: The menu lists the recipes of the group at the left. For the recipe with the focus it shows at the right what is needed, with how many of each the character carries against how many are needed, the skill that is needed, and what is made. A recipe that cannot be made now is dark.
- tag: hypothesis
- source: none
- method: none; a guess from what the menu is for
- tried: rung 1: the manual of New Vegas does not describe this screen; the manual of Fallout 3 does, and that the later game kept it is a guess. rung 3: request menu-layout-other-menus, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The menu of the unchanged New Vegas hides a recipe whose parts are missing.

### C23

- claim: Fallout 3 has no menu for recipes: a bench makes one of a few things through a box with a question.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manual of Fallout 3 does not describe a bench, and the list of menus gives the number for recipes as one of those that came with New Vegas ([list-of-menus](list-of-menus.md), C4). rung 3: request menu-time-and-keys, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Using a bench in the unchanged Fallout 3 opens a list of recipes.

## Open questions

- The places of every part: request menu-layout-other-menus.
- Whether the world rests in each of these menus, and the buttons of a controller: request menu-time-and-keys.
- What a companion's things look like in Fallout 3, where there is no wheel: the same request.
