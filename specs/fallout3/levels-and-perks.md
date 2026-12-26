---
topic: levels-and-perks
system: fallout3
status: draft
---

# Experience, levels, skill points and perks in Fallout 3

## Scope

How a character grows in Fallout 3 and where New Vegas has other numbers or other rules: the experience for a level, the highest level, the skill points and the perks of a level, books and figures that raise a skill, and what a perk can change. What the menu shows is in [menus/character](../menus/character.md), C12 and C13. The skills of a new character are in [actor-values](actor-values.md).

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| fopdoc for New Vegas, PERK | https://tes5edit.github.io/fopdoc/FalloutNV/Records/PERK.html | read 2026-12-26 |
| fopdoc for Fallout 3, BOOK | https://tes5edit.github.io/fopdoc/Fallout3/Records/BOOK.html | read 2026-12-26 |
| GameBanshee on New Vegas, attributes | https://www.gamebanshee.com/falloutnewvegas/attributes.php | read 2026-12-26 |
| Fallout: New Vegas, the manual of the PC version | https://store.steampowered.com/manual/22380 | read 2026-12-26 |
| GECK wiki, Settings | https://geckwiki.com/index.php?title=Settings&oldid=34339 | saved 2026-11-21 |
| GameBanshee on Fallout 3, otherstatistics | https://www.gamebanshee.com/fallout3/otherstatistics.php | read 2026-12-26 |
| Wikipedia, Fallout 3 downloadable content | https://en.wikipedia.org/wiki/Fallout_3_downloadable_content | read 2026-12-26 |
| Gamer Guides on New Vegas, perks | https://www.gamerguides.com/fallout-new-vegas/guide/character-creation/perks | read 2026-12-26 |
| Fallout 3, the manual of the PC version | https://store.steampowered.com/manual/22300 | read 2026-12-26 |
| Gamer Guides on Fallout 3, intelligence | https://www.gamerguides.com/fallout-3/guide/introduction/special-attributes/intelligence | read 2026-12-26 |
| Gamer Guides on Fallout 3, perks | https://www.gamerguides.com/fallout-3/guide/introduction/perks | read 2026-12-26 |
| GECK wiki, ShowPerkMenu | https://geckwiki.com/index.php?title=ShowPerkMenu&oldid=35088 | saved 2026-11-21 |
| fopdoc for Fallout 3, PERK | https://tes5edit.github.io/fopdoc/Fallout3/Records/PERK.html | read 2026-12-26 |
| Gamer Guides on Fallout 3, skills | https://www.gamerguides.com/fallout-3/guide/introduction/skills | read 2026-12-26 |
| Gamer Guides on New Vegas, skills | https://www.gamerguides.com/fallout-new-vegas/guide/character-creation/skills | read 2026-12-26 |

## Claims

**Levels**

### C1

- claim: The player needs 200 experience in all for level 2, 550 for level 3, 1,050 for level 4 and 29,450 for level 20. Each step is 150 larger than the one before.
- tag: documented
- source: https://www.gamebanshee.com/fallout3/otherstatistics.php
- method: read 2026-12-26; the numbers fit 75 times the square of the level, less 25 times the level, less 50
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A character of Fallout 3 with 549 experience is at level 3, or one with 550 is still at level 2.

### C2

- claim: The highest level is 20, and 30 with the add-on Broken Steel. The other four add-ons do not change it.
- tag: documented
- source: https://en.wikipedia.org/wiki/Fallout_3_downloadable_content
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A character without Broken Steel reaches level 21 in Fallout 3 by playing.

### C3

- claim: New Vegas ends at level 50 with its four add-ons.
- tag: documented
- source: https://www.gamerguides.com/fallout-new-vegas/guide/character-creation/perks
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A character of New Vegas with all add-ons stops at another level.

### C4

- claim: A level comes by itself when the experience is enough, but not during a fight, in both games.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26; the manual of New Vegas says the same
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The menu for a new level opens while enemies fight the player in Fallout 3.

### C5

- claim: A level gives 10 skill points and 1 more for each point of Intelligence. New Vegas gives 10 and half a point for each point of Intelligence, and carries a half over to the next level.
- tag: documented
- source: https://www.gamerguides.com/fallout-3/guide/introduction/special-attributes/intelligence
- method: read 2026-12-26; the 10 are on the page on skills of the same guide; the half point of New Vegas is on the page on attributes of GameBanshee and in the guide on New Vegas
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A character with Intelligence 5 gets other than 15 points at a level in Fallout 3.

### C6

- claim: More Intelligence later gives nothing for the levels that are already reached.
- tag: documented
- source: https://www.gamerguides.com/fallout-3/guide/introduction/special-attributes/intelligence
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One more point of Intelligence at level 10 gives points at once.

### C7

- claim: The points of a level are handed out on the natural value of a skill, without what clothing or a drug adds, in both games.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26; the manual of New Vegas says the same
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The menu of a new level shows a skill with the addition of the clothing that is worn.

**Perks**

### C8

- claim: Fallout 3 gives one perk at each level from level 2 on. New Vegas gives one at every second level.
- tag: documented
- source: https://www.gamerguides.com/fallout-3/guide/introduction/perks
- method: read 2026-12-26; New Vegas from its manual
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A character of Fallout 3 gets no perk at level 3.

### C9

- claim: The setting iLevelsPerPerk is 2 in New Vegas when nothing changes it.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowPerkMenu&oldid=35088
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: New Vegas with the value 1 still gives a perk only at every second level.

### C10

- claim: A perk asks for a level and can ask for attributes, skills, a sex or karma. In Fallout 3 new ones open at the even levels.
- tag: documented
- source: https://www.gamerguides.com/fallout-3/guide/introduction/perks
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A perk of Fallout 3 opens at an uneven level.

### C11

- claim: The effects of a perk work at places in the rules that have a number, the entry points. Fallout 3 has the numbers 0 to 36. New Vegas has the same ones at the same numbers and adds 37 to 73.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/PERK.html
- method: read 2026-12-26; compared line by line with the page of New Vegas
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A perk of Fallout 3 names an entry point above 36, or number 20 means another place than in New Vegas.

### C12

- claim: Fallout 3 has no traits to choose. Its record of a perk has the mark for a trait all the same.
- tag: hypothesis
- source: none
- method: none; the manual of Fallout 3 has no traits and the manual of New Vegas has them; the page of the format lists the mark for both games
- tried: rung 1: no page says it for Fallout 3 in so many words. rung 2: request fallout3-record-fields, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A perk in the files of Fallout 3 that can be played has the mark for a trait.

**Other growth**

### C13

- claim: A skill book gives 1 point, and 2 with the perk for it. In New Vegas it gives 3, and 4 with the perk.
- tag: documented
- source: https://www.gamerguides.com/fallout-3/guide/introduction/skills
- method: read 2026-12-26; New Vegas from the page on skills of the same guide
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A first skill book of Fallout 3 raises its skill by 3.

### C14

- claim: Each of the figures that stand in the world gives 10 points to a skill or 1 point to an attribute.
- tag: documented
- source: https://www.gamerguides.com/fallout-3/guide/introduction/skills
- method: read 2026-12-26; the attributes are on the page on Intelligence and on the page GameBanshee, attributes
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A figure for a skill raises it by other than 10.

### C15

- claim: There are no magazines for skills in Fallout 3. In New Vegas a magazine gives 10 points for a time, and 20 with a perk.
- tag: documented
- source: https://www.gamerguides.com/fallout-new-vegas/guide/character-creation/skills
- method: read 2026-12-26; the guide on Fallout 3 lists what raises a skill and has no magazine
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A thing of Fallout 3 raises a skill for a time by reading.

### C16

- claim: A harder game gives more experience for combat, in both games.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26; New Vegas from its manual; the numbers for Fallout 3 are in the spec of damage, C18
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The same enemy gives the same experience at very easy and at very hard.

## Data or program

Where the rule of each claim lives: in the plugins that the player owns (a record or a setting), or in the program of the game. Only what is in the plugins comes right by reading them. The last column says how sure the place is, not how sure the claim is.

| Claim | Kept in | How sure |
| --- | --- | --- |
| C1 | settings iXPBase and iXPBumpBase | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C2 | setting iMaxCharacterLevel, which the add-on would set again in its own file | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C3 | setting iMaxCharacterLevel in the main file and in each add-on | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C4 | the program | [hypothesis]: no page that was read names a record or a setting for it |
| C5 | not known; the page of a plugin for New Vegas shows a base and a factor as options of its own and not as settings of the game | [hypothesis]: no page that was read names a record or a setting for it |
| C6 | the program | [hypothesis]: no page that was read names a record or a setting for it |
| C7 | the program | [hypothesis]: no page that was read names a record or a setting for it |
| C8 | setting iLevelsPerPerk; it is 2 in New Vegas | [documented] is the setting for New Vegas (page ShowPerkMenu of the GECK wiki); that Fallout 3 has it waits for request fallout3-setting-records |
| C9 | setting | [documented] by the page of the claim |
| C10 | record PERK: the lowest level, and conditions | [documented]: the page of the format lists the field |
| C11 | record PERK; the places are in the program | [documented]: the page of the format lists the field |
| C12 | record PERK has the mark; the menu that offers traits is in the program of New Vegas | [documented]: the page of the format lists the field for the mark |
| C13 | record BOOK names only the skill; how many points is not in the record | [documented] is that the record holds no number (fopdoc, BOOK); the number is in a setting or the program, request fallout3-setting-records |
| C14 | scripts of the plugins | [hypothesis]: it is a thing that is picked up |
| C15 | records and effects of the plugins | [hypothesis] |
| C16 | settings | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |

## Open questions

- Which settings hold the skill points of a level and the points of a book. The names on the page of the copy of the editor's wiki of Fallout 3 cannot be read (it refuses automated readers). Request fallout3-setting-records.
- Whether New Vegas needs more experience for a high level than Fallout 3. A page for players gives 71,250 for level 30 of New Vegas, and the rule of C1 gives 66,700. Request fallout3-setting-records covers both games.
- Whether the experience for opening a lock, a computer or a conversation comes from settings that both games have.
