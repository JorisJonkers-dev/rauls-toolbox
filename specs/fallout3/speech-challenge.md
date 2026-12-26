---
topic: speech-challenge
system: fallout3
status: draft
---

# Persuading in Fallout 3: a chance, not a limit

## Scope

How an answer that tries to persuade is decided in Fallout 3, and what New Vegas does instead. What the lines of a conversation are and how conditions choose them is in [dialogue/conditions-and-topics](../dialogue/conditions-and-topics.md); what the menu shows is in [menus/talk-read-wait](../menus/talk-read-wait.md), C3.

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| fopdoc for New Vegas, INFO | https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html | read 2026-12-26 |
| Fallout 3, the manual of the PC version | https://store.steampowered.com/manual/22300 | read 2026-12-26 |
| Fallout: New Vegas, the manual of the PC version | https://store.steampowered.com/manual/22380 | read 2026-12-26 |
| fopdoc for Fallout 3, INFO | https://tes5edit.github.io/fopdoc/Fallout3/Records/INFO.html | read 2026-12-26 |
| Gamer Guides on Fallout 3, speech | https://www.gamerguides.com/fallout-3/guide/introduction/skills/speech | read 2026-12-26 |
| GECK wiki, List of Fallout 3 Global Variables | https://geckwiki.com/index.php?title=List_of_Fallout_3_Global_Variables&oldid=34415 | saved 2026-11-21 |

## Claims

### C1

- claim: In Fallout 3 an answer with Speech works with a chance that is shown in percent. The chance rises with the skill.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An answer with Speech shows no number in Fallout 3.

### C2

- claim: In New Vegas an answer with a skill works always when the value is high enough and never when it is not. The menu shows the value and the value that is needed, for Speech, Barter and every other skill.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An answer with Speech 50 of 50 fails in New Vegas.

### C3

- claim: A line has a field for a step of difficulty: none, very easy, easy, average, hard, very hard, and a mark that it is a challenge. Both games have the field and the mark at the same places.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/INFO.html
- method: read 2026-12-26; compared with the page of New Vegas
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The line of an answer with Speech in the files of Fallout 3 has 0 in the field.

### C4

- claim: No line of the files of New Vegas uses the field in play.
- tag: hypothesis
- source: none
- method: none; the manual shows only answers with a needed value
- tried: rung 1: no page says it. rung 2: request fallout3-record-fields counts it in both games, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Lines of the main file of New Vegas have the mark and a step from 1 to 5.

### C5

- claim: The chance is worked out by the program from the skill in Speech, Charisma and the step of the line.
- tag: hypothesis
- source: none
- method: none; pages for players give two formulas in the results of a search that do not agree
- tried: rung 1: the pages with the settings of this rule on the copy of the editor's wiki of Fallout 3 refuse automated readers. rung 3: request fallout3-speech-challenge, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two characters with the same Speech and with Charisma 1 and 10 see different numbers of the same line, or the same number at two steps of difficulty.

### C6

- claim: Loading a saved game before the answer can change the result, so the number is a real chance.
- tag: documented
- source: https://www.gamerguides.com/fallout-3/guide/introduction/skills/speech
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The same answer from the same saved game gives the same result in 30 tries, at a number between 20 and 80.

### C7

- claim: Each such answer can be tried once. A failure makes the next ones with the same person harder.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a failure the number of another answer to the same person is the same as before.

### C8

- claim: An answer that names an attribute, another skill or a perk without a number always works in Fallout 3. It is there because a condition of the line lets it be.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An answer in Fallout 3 that names Science without a number fails.

### C9

- claim: The files of Fallout 3 hold six global variables for the limits of such answers: a low, a middle and a high value for a skill, and the same for an attribute.
- tag: documented
- source: https://geckwiki.com/index.php?title=List_of_Fallout_3_Global_Variables&oldid=34415
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line that names Science compares with a number and not with one of these variables.

### C10

- claim: A success with Speech gives experience.
- tag: documented
- source: https://www.gamerguides.com/fallout-3/guide/introduction/skills/speech
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The experience of the player is the same before and after an answer that worked.

## Data or program

Where the rule of each claim lives: in the plugins that the player owns (a record or a setting), or in the program of the game. Only what is in the plugins comes right by reading them. The last column says how sure the place is, not how sure the claim is.

| Claim | Kept in | How sure |
| --- | --- | --- |
| C1 | record INFO holds the step of difficulty; the chance is in the program | [documented]: the page of the format lists the field for the step |
| C2 | conditions of the lines (CTDA) in the plugins | [documented]: the page of the format lists the field |
| C3 | record INFO, field DNAM and flag 0x80 | [documented]: the page of the format lists the field |
| C4 | record INFO has the field in both games; whether a file of New Vegas uses it is not known | [hypothesis] |
| C5 | settings for each step and the program | [hypothesis]: the names of the settings could not be read |
| C6 | the program | [hypothesis]: no page that was read names a record or a setting for it |
| C7 | the program, which has to keep it for each person in the saved game | [hypothesis]: no page that was read names a record or a setting for it |
| C8 | conditions of the line (CTDA) | [documented]: the page of the format lists the field |
| C9 | records GLOB, read by conditions | [documented] are the names; the numbers wait for request fallout3-setting-records |
| C10 | not known | [hypothesis]: no page that was read names a record or a setting for it |

## Open questions

- The formula of the chance. Request fallout3-speech-challenge.
- How much harder a failure makes the next one, and whether it wears off.
- Whether the answer after a failure comes from the linked topic as [dialogue/conditions-and-topics](../dialogue/conditions-and-topics.md), C33, says for both games.
