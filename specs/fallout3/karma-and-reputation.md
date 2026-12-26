---
topic: karma-and-reputation
system: fallout3
status: draft
---

# Karma in Fallout 3, which has no reputation

## Scope

What karma is and does in Fallout 3, and what New Vegas has instead of it or beside it. Crimes are in [crime-and-owners](crime-and-owners.md); reputation is in [actors/factions](../actors/factions.md), C25 to C27.

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| fopdoc for Fallout 3, Actor Values | https://tes5edit.github.io/fopdoc/Fallout3/Records/Values/Actor%20Values.html | read 2026-12-26 |
| fopdoc for New Vegas, FACT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html | read 2026-12-26 |
| fopdoc for Fallout 3, CTDA | https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/CTDA.html | read 2026-12-26 |
| fopdoc for New Vegas, CTDA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html | read 2026-12-26 |
| GameBanshee on Fallout 3, otherstatistics | https://www.gamebanshee.com/fallout3/otherstatistics.php | read 2026-12-26 |
| fopdoc for Fallout 3, FACT | https://tes5edit.github.io/fopdoc/Fallout3/Records/FACT.html | read 2026-12-26 |
| Wikipedia, Fallout 3 | https://en.wikipedia.org/wiki/Fallout_3 | read 2026-12-26 |
| GECK wiki, List of Fallout 3 Global Variables | https://geckwiki.com/index.php?title=List_of_Fallout_3_Global_Variables&oldid=34415 | saved 2026-11-21 |
| Fallout 3, the manual of the PC version | https://store.steampowered.com/manual/22300 | read 2026-12-26 |
| Gamepressure, stealing in Fallout 3 | https://www.gamepressure.com/fallout3/dirty-deeds/z916a1 | read 2026-12-26 |

## Claims

### C1

- claim: Fallout 3 has no reputation with factions or towns. The record for it (REPU), the field of a faction that names it and the three conditions that ask for it exist only in New Vegas.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/FACT.html
- method: read 2026-12-26; compared with the page of New Vegas and with the lists of record types and of conditions of both games
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of Fallout 3 holds a record of the type REPU.

### C2

- claim: Karma is one number of a person, value 23, in both games. It rises with good deeds and falls with bad ones.
- tag: documented
- source: https://en.wikipedia.org/wiki/Fallout_3
- method: read 2026-12-26; the number of the value is on the page Actor Values of fopdoc
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Giving water to a beggar leaves the karma of the player as it was in Fallout 3.

### C3

- claim: The files of Fallout 3 hold the limits of the ranks of karma as four global variables: very evil, evil, good and very good. Between evil and good the player is neutral.
- tag: documented
- source: https://geckwiki.com/index.php?title=List_of_Fallout_3_Global_Variables&oldid=34415
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The four global variables do not exist in the files of Fallout 3, or changing one changes nothing in a conversation.

### C4

- claim: The limits are 250 and 750 on both sides of 0, and karma stays between -1,000 and 1,000.
- tag: hypothesis
- source: none
- method: none; two wikis for players say so in the results of a search; the pages themselves were not opened
- tried: rung 1: the pages (StrategyWiki, Karma; the wiki of Fandom, Karma) refuse automated readers. rung 2 and 3: requests fallout3-setting-records and fallout3-karma-steps, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The page of the player's state shows the good rank at 249 karma, or the value goes above 1,000.

### C5

- claim: The page of the player's state shows the rank of karma as a word.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two characters with 0 and with 900 karma show the same word there.

### C6

- claim: With the rank goes a title, and the title depends on the level too.
- tag: hypothesis
- source: none
- method: none; a page for players says so in the results of a search, and GameBanshee names two such titles without the rule
- tried: rung 1: the page Karma of the wiki of Fandom refuses automated readers. rung 3: request fallout3-karma-steps, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two characters with 500 karma, one at level 2 and one at level 15, have the same title.

### C7

- claim: In Fallout 3 some companions join only with the karma that suits them, and some people speak or trade only with a good or only with a bad person. In New Vegas reputation has most of this place.
- tag: documented
- source: https://en.wikipedia.org/wiki/Fallout_3
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A companion of Fallout 3 who asks for good karma joins a very evil player.

### C8

- claim: Stealing costs a little karma each time, from a container as well as from a pocket.
- tag: documented
- source: https://www.gamepressure.com/fallout3/dirty-deeds/z916a1
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Stealing one thing from a private house leaves the karma as it was.

### C9

- claim: A mercenary band hunts a player with very good karma and another group one with very bad karma, from a certain level on.
- tag: hypothesis
- source: none
- method: none; remembered from play and not found on a page that was read
- tried: rung 1: the page Karma of the wikis for players refuses automated readers. rung 3: request fallout3-karma-steps, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A character with very good karma at level 10 meets no hunters in ten days of travel in Fallout 3.

### C10

- claim: A few perks of Fallout 3 ask for karma or give more with it, and some deeds give karma through a global variable that a perk or a quest reads.
- tag: documented
- source: https://geckwiki.com/index.php?title=List_of_Fallout_3_Global_Variables&oldid=34415
- method: read; page saved 2026-11-21; the manual names a perk that works only while karma is neutral
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The perk that needs neutral karma still gives its points with good karma.

## Data or program

Where the rule of each claim lives: in the plugins that the player owns (a record or a setting), or in the program of the game. Only what is in the plugins comes right by reading them. The last column says how sure the place is, not how sure the claim is.

| Claim | Kept in | How sure |
| --- | --- | --- |
| C1 | record REPU and FACT | [documented]: the page of the format lists the field |
| C2 | scripts and lines of the plugins give it; the value is in the program | [hypothesis] |
| C3 | records GLOB of the main file | [documented] are the names; the numbers wait for request fallout3-setting-records |
| C4 | records GLOB for the limits of the ranks; the ends of the scale in the program | [hypothesis] |
| C5 | texts of the program's settings (GMST) | [hypothesis] |
| C6 | texts in settings (GMST) of the main file | [hypothesis] |
| C7 | conditions on lines and scripts of the plugins | [hypothesis]: conditions can read value 23, and a companion joins by a line |
| C8 | a setting, by the name that a page for players gives, or the program | [hypothesis]; request fallout3-karma-steps |
| C9 | encounters and scripts of the plugins | [hypothesis] |
| C10 | record PERK with a condition on value 23, and records GLOB | [documented]: the page of the format lists the field for the condition |

## Open questions

- How much karma each deed costs or gives. Killing, stealing, freeing a slave. Request fallout3-karma-steps.
- Whether C8 holds when nobody sees the theft, when somebody sees it, or in both cases; the page does not say. [world/time-and-cell-reset](../world/time-and-cell-reset.md), C27 and C28, leave the same question open for New Vegas.
- Whether the program itself reads the four global variables, or only conditions do.
