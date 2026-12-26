---
topic: crime-and-owners
system: fallout3
status: draft
---

# Crime, owners and angry towns in Fallout 3

## Scope

What happens in Fallout 3 after a theft or an attack, where New Vegas does something else. The rules that the manuals of both games describe alike are in [actors/factions](../actors/factions.md), C18 to C21, and owners in [world/time-and-cell-reset](../world/time-and-cell-reset.md), C23 to C28.

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| Fallout: New Vegas, the manual of the PC version | https://store.steampowered.com/manual/22380 | read 2026-12-26 |
| Gamepressure, basics of combat in Fallout 3 | https://www.gamepressure.com/fallout3/basics/z91699 | read 2026-12-26 |
| GECK wiki, Settings | https://geckwiki.com/index.php?title=Settings&oldid=34339 | saved 2026-11-21 |
| Fallout 3, the manual of the PC version | https://store.steampowered.com/manual/22300 | read 2026-12-26 |
| Gamepressure, stealing in Fallout 3 | https://www.gamepressure.com/fallout3/dirty-deeds/z916a1 | read 2026-12-26 |
| GECK wiki, GetPCMiscStat | https://geckwiki.com/index.php?title=GetPCMiscStat&oldid=33681 | saved 2026-11-21 |

## Claims

### C1

- claim: The manual of Fallout 3 and that of New Vegas describe the same two kinds of crime: theft and trespass anger only the victim, attack and murder anger the friends of the victim too.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26; compared with the manual of New Vegas
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A theft in a town of Fallout 3 makes every person of the town attack.

### C2

- claim: After a crime a town of Fallout 3 can forget: when the player leaves and comes back a few days later, some towns are calm again, and some never.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A town that attacked the player still attacks him in every town after ten days away.

### C3

- claim: New Vegas keeps the anger of a town in its reputation. Fallout 3 has no such memory, so the anger can only be in the factions and the persons.
- tag: hypothesis
- source: none
- method: none; follows from C1 of [karma-and-reputation](karma-and-reputation.md) and from the claim before
- tried: rung 1: no page says where the anger is kept. rung 3: request fallout3-town-forgets, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: In Fallout 3 the anger of a town is kept in a value that the page of the player's state shows.

### C4

- claim: A person who is attacked can accept that the player gives up, when the player puts his weapon away. The person has to be one who can talk.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26; that only those who can think accept it is on the page of Gamepressure on the basics of combat
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An animal stops its attack when the player puts the weapon away.

### C5

- claim: A thief who is seen loses what he took, and may be attacked.
- tag: documented
- source: https://www.gamepressure.com/fallout3/dirty-deeds/z916a1
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person who sees a theft in Fallout 3 lets the thief keep the thing.

### C6

- claim: The name of a thing or of a container that belongs to somebody is red under the crosshair, in both games.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cup on the table of a private house is named in white in Fallout 3.

### C7

- claim: Fallout 3 has no money penalty and no prison: a crime has no price that can be paid.
- tag: hypothesis
- source: none
- method: none; the manual names the results of a crime and none of the two
- tried: rung 1: the page Settings names settings for a fine that both games keep from an older game, so the page alone does not decide. rung 3: request fallout3-town-forgets, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A guard of a town of Fallout 3 asks the player for caps after a theft.

### C8

- claim: A theft costs karma in Fallout 3 whether or not the owner has a reputation to lose. In New Vegas a theft costs karma too, and a theft that is seen costs reputation.
- tag: hypothesis
- source: none
- method: none; the part on Fallout 3 is C8 of [karma-and-reputation](karma-and-reputation.md); the part on reputation was not found on a page that was read
- tried: rung 1: the manual of New Vegas says only that bad deeds against a faction make its opinion worse. rung 3: request fallout3-karma-steps, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A theft that is seen leaves reputation with the faction of the owner unchanged in New Vegas.

### C9

- claim: Fallout 3 counts persons whom the player put into a trance and captives whom he set free among the numbers of the player. New Vegas has neither count.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPCMiscStat&oldid=33681
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page of the player's state in Fallout 3 has no line for persons put into a trance.

## Data or program

Where the rule of each claim lives: in the plugins that the player owns (a record or a setting), or in the program of the game. Only what is in the plugins comes right by reading them. The last column says how sure the place is, not how sure the claim is.

| Claim | Kept in | How sure |
| --- | --- | --- |
| C1 | factions and how they see each other are records (FACT); who becomes an enemy is in the program | [hypothesis] |
| C2 | records FACT and scripts of the plugins, with a time that may be in the program | [hypothesis]: no page that was read names a record or a setting for it |
| C3 | the program | [hypothesis] |
| C4 | settings and the aggression of the person; the rule is in the program | [hypothesis]: no page that was read names a record or a setting for it |
| C5 | the program | [hypothesis]: no page that was read names a record or a setting for it |
| C6 | records (the owner on the reference or the cell); the colour is in the program | [documented]: the page of the format lists the field for the owner |
| C7 | settings and records of factions that are left over from an older game | [hypothesis] |
| C8 | the program | [hypothesis]: no page that was read names a record or a setting for it |
| C9 | scripts and records of the plugins; the list of numbers is in the program | [hypothesis] |

## Open questions

- After how many days which town forgets. Request fallout3-town-forgets.
- Whether a person of Fallout 3 who ran from a fight comes back to his work.
