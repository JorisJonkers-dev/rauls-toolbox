---
topic: rest-radiation-healing
system: fallout3
status: draft
---

# Rest, radiation, healing and the hard mode that Fallout 3 lacks

## Scope

What sleeping, waiting, radiation, drugs and crippled limbs do in Fallout 3, and what New Vegas adds as its hard mode. The menu for sleeping and waiting is in [menus/talk-read-wait](../menus/talk-read-wait.md), C16 to C22. How time passes is in [world/time-and-cell-reset](../world/time-and-cell-reset.md).

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| fopdoc for Fallout 3, Records | https://tes5edit.github.io/fopdoc/Fallout3/Records.html | read 2026-12-26 |
| fopdoc for Fallout 3, RADS | https://tes5edit.github.io/fopdoc/Fallout3/Records/RADS.html | read 2026-12-26 |
| Gamepressure, storing equipment and doing repairs in Fallout 3 | https://www.gamepressure.com/fallout3/storing-equipment-and-doing-repairs/z5169e | read 2026-12-26 |
| fopdoc for New Vegas, Records | https://tes5edit.github.io/fopdoc/FalloutNV/Records.html | read 2026-12-26 |
| GECK wiki, Settings | https://geckwiki.com/index.php?title=Settings&oldid=34339 | saved 2026-11-21 |
| Wikipedia, Fallout: New Vegas | https://en.wikipedia.org/wiki/Fallout:_New_Vegas | read 2026-12-26 |
| Fallout 3, the manual of the PC version | https://store.steampowered.com/manual/22300 | read 2026-12-26 |
| Gamepressure, threats in Fallout 3 | https://www.gamepressure.com/fallout3/threats/z81689 | read 2026-12-26 |
| Fallout: New Vegas, the manual of the PC version | https://store.steampowered.com/manual/22380 | read 2026-12-26 |

## Claims

**What Fallout 3 does not have**

### C1

- claim: Fallout 3 has no hard mode: no thirst, no hunger, no lack of sleep. The three records for their steps (DEHY, HUNG, SLPD), the three values (73 to 75) and the two conditions that ask for the mode exist only in New Vegas.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records.html
- method: read 2026-12-26; compared with the list of record types and with the conditions of Fallout 3
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of Fallout 3 holds a record of the type DEHY.

### C2

- claim: The speeds of thirst, hunger and lack of sleep are settings that only New Vegas has.
- tag: documented
- source: https://geckwiki.com/index.php?title=Settings&oldid=34339
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of Fallout 3 holds the setting fHCDehydrationRate.

### C3

- claim: In the hard mode of New Vegas ammunition has weight, a crippled limb needs a doctor, a bed of the player's own or a medicine for it, and what heals does so bit by bit. Fallout 3 works as New Vegas without that mode in all three.
- tag: documented
- source: https://en.wikipedia.org/wiki/Fallout:_New_Vegas
- method: read 2026-12-26; the manual of Fallout 3 says that a stimpak heals a limb, and the guide of Gamepressure that ammunition weighs nothing there; the article speaks of healing items and does not say whether food is one of them
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In Fallout 3 a stimpak on a crippled limb does nothing.

**Radiation**

### C4

- claim: Radiation makes the player weaker in steps, the same in both games: from 200 on 1 Endurance less; from 400 on 2 Endurance and 1 Agility less; from 600 on 3 Endurance, 2 Agility and 1 Strength less; from 800 on 3 Endurance, 2 Agility and 2 Strength less. At 1,000 the player dies.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26; compared with the manual of New Vegas
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A player of Fallout 3 with 450 radiation and no other effect has lost another number of points of Endurance than 2.

### C5

- claim: Radiation comes from places, from water that the player stands in or drinks, and from most food.
- tag: documented
- source: https://www.gamepressure.com/fallout3/threats/z81689
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Drinking from a pool of plain water in Fallout 3 gives no radiation.

### C6

- claim: A drug against radiation lowers what comes in for a time, another takes away what is there. How much they do rises with Medicine.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The drug takes away the same radiation with Medicine 10 as with Medicine 90 in Fallout 3.

**Healing and drugs**

### C7

- claim: A stimpak heals more with more Medicine, and can be put on one limb. A crippled limb is healed by a bed, a doctor or a stimpak.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The same stimpak heals the same with Medicine 10 as with Medicine 90 in Fallout 3.

### C8

- claim: Food and drink heal, and their effect does not follow a skill in Fallout 3. In New Vegas Survival makes it stronger.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-26; the manual of Fallout 3 names no skill for food, and Fallout 3 has no Survival
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The same food heals more in Fallout 3 after one skill was raised.

### C9

- claim: Food heals at once in Fallout 3, and over some seconds in New Vegas, there also without the hard mode.
- tag: hypothesis
- source: none
- method: none; remembered from play and not found on a page that was read
- tried: rung 1: neither manual says how long it takes. rung 2: the length of an effect stands in the record; request fallout3-record-fields, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The record of a food in the files of Fallout 3 that heals has an effect longer than 0 seconds.

### C10

- claim: Each drug has its own chance to make the player depend on it. The chance rises with use and falls after a time without it. Dependence lowers attributes, never ends by itself, stops for a time when the same drug is taken, and a doctor ends it.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The dependence on a drug ends in Fallout 3 after a week without it.

### C11

- claim: Sleeping in a bed heals the player and his limbs. Waiting is a key of its own and needs no bed.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A night in a bed leaves a crippled limb as it was in Fallout 3.

### C12

- claim: One hour of sleep heals everything in Fallout 3, in any bed.
- tag: hypothesis
- source: none
- method: none; remembered from play and not found on a page that was read
- tried: rung 1: the manual says that a bed heals and not how much an hour does. rung 3: request fallout3-rest-and-healing, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: After one hour in a bed the health of the player is below its highest value.

### C13

- claim: Sleep in a bed of his own or in one that is paid for gives the player a tenth more experience for some hours.
- tag: hypothesis
- source: none
- method: none; pages for players name such an effect in the results of a search; the pages were not opened
- tried: rung 1: neither manual names it. rung 3: request fallout3-rest-and-healing, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The list of effects is empty after sleep in the player's own house in Fallout 3.

## Data or program

Where the rule of each claim lives: in the plugins that the player owns (a record or a setting), or in the program of the game. Only what is in the plugins comes right by reading them. The last column says how sure the place is, not how sure the claim is.

| Claim | Kept in | How sure |
| --- | --- | --- |
| C1 | records DEHY, HUNG and SLPD; the mode itself is in the program of New Vegas | [documented]: the page of the format lists the field |
| C2 | settings, only New Vegas | [documented] by the page of the claim |
| C3 | the mode is in the program of New Vegas | [hypothesis]: no page that was read names a record or a setting for it |
| C4 | record RADS: a limit and an effect for each step; the death at 1,000 may be in the program | [documented]: the page of the format lists the field |
| C5 | records (the place, WATR, ALCH); the speed in water is in the settings fSwimRadiationDamageMult and fWadeRadiationDamageMult | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C6 | records ALCH and MGEF; the part of the skill in the settings fMagicMedicineSkillBase and fMagicMedicineSkillMult | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C7 | records ALCH and MGEF; the part of the skill in settings | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C8 | records ALCH; the settings fMagicSurvivalSkillBase and fMagicSurvivalSkillMult | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C9 | record ALCH, the length of the effect | [documented]: the page of the format lists the field |
| C10 | record ALCH holds the chance and the effect; how the chance grows is in the program | [documented]: the page of the format lists the field |
| C11 | the program | [hypothesis]: no page that was read names a record or a setting for it |
| C12 | the program or a setting | [hypothesis]: no page that was read names a record or a setting for it |
| C13 | record SPEL, given by the program after sleep | [hypothesis] |

## Open questions

- Whether food in the plain mode of New Vegas heals at once or over time, and with which numbers. Request fallout3-record-fields.
- What an hour of waiting heals. Request fallout3-rest-and-healing.
- Whether time that is slept or waited lets radiation or a drug run on in the same way in both games.
