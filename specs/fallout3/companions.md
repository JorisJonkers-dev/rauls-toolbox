---
topic: companions
system: fallout3
status: draft
---

# Companions in Fallout 3

## Scope

Who can come along in Fallout 3, how many, what they do, and what New Vegas added. How a person follows is a package in both games and is in [actors/tasks-of-a-person](../actors/tasks-of-a-person.md).

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| GECK wiki, TTW Mod Conversion Package and Guidelines | https://geckwiki.com/index.php?title=TTW_Mod_Conversion_Package_and_Guidelines&oldid=38484 | saved 2026-11-21 |
| Fallout 3, the manual of the PC version | https://store.steampowered.com/manual/22300 | read 2026-12-26 |
| GameBanshee on New Vegas, attributes | https://www.gamebanshee.com/falloutnewvegas/attributes.php | read 2026-12-26 |
| GECK wiki, MenuMode | https://geckwiki.com/index.php?title=MenuMode&oldid=34323 | saved 2026-11-21 |
| fopdoc for Fallout 3, CTDA | https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/CTDA.html | read 2026-12-26 |
| TheGamer, companions of Fallout 3 | https://www.thegamer.com/fallout-3-things-companions-no-sense/ | read 2026-12-26 |
| Wikipedia, Fallout: New Vegas | https://en.wikipedia.org/wiki/Fallout:_New_Vegas | read 2026-12-26 |
| Fallout: New Vegas, the manual of the PC version | https://store.steampowered.com/manual/22380 | read 2026-12-26 |
| Wikipedia, Fallout 3 | https://en.wikipedia.org/wiki/Fallout_3 | read 2026-12-26 |

## Claims

### C1

- claim: A companion of Fallout 3 can die, and is then gone for good.
- tag: documented
- source: https://www.thegamer.com/fallout-3-things-companions-no-sense/
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A companion of Fallout 3 whose health is 0 stands up again after the fight.

### C2

- claim: In New Vegas a companion who is struck down gets up after the fight, except in the hard mode, where he dies.
- tag: documented
- source: https://en.wikipedia.org/wiki/Fallout:_New_Vegas
- method: read 2026-12-26; the article says that a companion can die for good in that mode
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A companion of New Vegas dies in the plain mode.

### C3

- claim: New Vegas has a wheel with eight orders for a companion. Fallout 3 has no such menu: its orders are answers in a conversation.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-26; the manual of Fallout 3 describes no menu for companions; the page of TheGamer says that they can be told to wait and to go home
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A key in Fallout 3 opens a menu with orders for a companion.

### C4

- claim: At most one person and the dog can come along at the same time in Fallout 3. New Vegas allows one person and one that is not a person.
- tag: hypothesis
- source: none
- method: none; the part on New Vegas is in its manual; for Fallout 3 pages for players say so in the results of a search, and the pages were not opened
- tried: rung 1: the pages on companions of the wikis for players refuse automated readers. rung 3: request fallout3-companions, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two persons follow the player at the same time in Fallout 3 without a mod.

### C5

- claim: Some companions of Fallout 3 join only when the karma of the player suits them.
- tag: documented
- source: https://en.wikipedia.org/wiki/Fallout_3
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A companion who asks for good karma joins a player whose karma is very evil.

### C6

- claim: A companion left waiting goes home after a time. Most wait a week or longer, and one waits a day.
- tag: documented
- source: https://www.thegamer.com/fallout-3-things-companions-no-sense/
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A companion of Fallout 3 who was told to wait stands at the same place after 30 days.

### C7

- claim: A perk of the add-on Broken Steel brings a young dog in the place of the dead dog, about a week later.
- tag: documented
- source: https://www.thegamer.com/fallout-3-things-companions-no-sense/
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With this perk the dog does not come back within two weeks.

### C8

- claim: A companion of Fallout 3 gives the player nothing as long as he is there. In New Vegas each has a perk for the player, and Charisma makes them stronger.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-26; the effect of Charisma is on the page on attributes of GameBanshee for New Vegas; the manual of Fallout 3 has no such perk
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The player of Fallout 3 has another carry weight or skill while a companion is there.

### C9

- claim: The command that makes a person a companion of the player exists in both games: such a person does not become an enemy when the player hits him by accident, and does not count as a witness.
- tag: hypothesis
- source: none
- method: none; the condition that asks for it has the same number in both games
- tried: rung 1: no page of the command is saved. rung 2: request fallout3-function-list has the calls and says nothing of what the command does. rung 3: request fallout3-companions, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: After a companion of Fallout 3 is hit once by accident he attacks the player, or the condition that asks for it says no for each companion.

## Data or program

Where the rule of each claim lives: in the plugins that the player owns (a record or a setting), or in the program of the game. Only what is in the plugins comes right by reading them. The last column says how sure the place is, not how sure the claim is.

| Claim | Kept in | How sure |
| --- | --- | --- |
| C1 | record NPC_ and CREA have a mark for one who cannot die, which these persons would not have | [documented]: the page of the format lists the field for the mark; that they lack it is said by the page of the claim and is a [hypothesis] |
| C2 | records and scripts of the plugins; the mode is in the program | [hypothesis] |
| C3 | lines, packages and scripts of the plugins; the wheel is a menu of the program of New Vegas | [documented] is that the menu is only in New Vegas (page MenuMode of the GECK wiki) |
| C4 | scripts and conditions of the plugins | [hypothesis] |
| C5 | conditions on lines, and scripts | [hypothesis] |
| C6 | scripts of the plugins | [hypothesis] |
| C7 | record PERK and scripts of the add-on | [hypothesis] |
| C8 | records PERK of the plugins of New Vegas; the effect of Charisma may be in the program | [hypothesis] |
| C9 | scripts of the plugins call it, the rule is in the program | [hypothesis] |

## Open questions

- What opens the wheel for a companion of New Vegas (C3): the page on converting mods says that lines for the wheel are added to the quest of a companion, and that a further function keeps the wheel away from some. So the program may open it for every companion. Request fallout3-companions.
- Whether a companion of Fallout 3 heals by himself after a fight, and uses stimpaks that he carries.
- Whether his ammunition is used up when he has the weapon that he came with.
- Which level a companion of Fallout 3 has as the player grows. The record of a person holds it.
