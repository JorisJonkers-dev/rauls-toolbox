---
topic: damage-and-condition
system: fallout3
status: draft
---

# Damage, armour and worn things in Fallout 3

## Scope

What a hit does in Fallout 3 where New Vegas does something else: the armour, the lowest damage, the critical hit, the settings of difficulty, and what a worn weapon or armour loses. The steps that both games share are in [combat/hit-damage](../combat/hit-damage.md) and are not repeated here. Repair is in [weapons-and-repair](weapons-and-repair.md).

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| fopdoc for New Vegas, ARMO | https://tes5edit.github.io/fopdoc/FalloutNV/Records/ARMO.html | read 2026-12-26 |
| fopdoc for New Vegas, WEAP | https://tes5edit.github.io/fopdoc/FalloutNV/Records/WEAP.html | read 2026-12-26 |
| Fallout: New Vegas, the manual of the PC version | https://store.steampowered.com/manual/22380 | read 2026-12-26 |
| GECK wiki, Stats List | https://geckwiki.com/index.php?title=Stats_List&oldid=35783 | saved 2026-11-21 |
| GECK wiki, GetArmorDT | https://geckwiki.com/index.php?title=GetArmorDT&oldid=34303 | saved 2026-11-21 |
| fopdoc for Fallout 3, DNAM (ARMO, ARMA) | https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/DNAM%20(ARMO,%20ARMA).html | read 2026-12-26 |
| Fallout 3, the manual of the PC version | https://store.steampowered.com/manual/22300 | read 2026-12-26 |
| GECK wiki, Settings | https://geckwiki.com/index.php?title=Settings&oldid=34339 | saved 2026-11-21 |
| fopdoc for Fallout 3, WEAP | https://tes5edit.github.io/fopdoc/Fallout3/Records/WEAP.html | read 2026-12-26 |
| GECK wiki, Weapons | https://geckwiki.com/index.php?title=Weapons&oldid=41177 | saved 2026-11-21 |
| GQ Game Mods, combat and difficulty of Fallout 3 | https://gq-game-mods.blogspot.com/2012/03/fallout-3-combat-and-difficulty.html | read 2026-12-26 |

## Claims

**Armour**

### C1

- claim: Fallout 3 has no Damage Threshold. Its armour works with Damage Resistance alone, a percentage of the damage that is kept away.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetArmorDT&oldid=34303
- method: read; page saved 2026-11-21; the manual describes the armour of Fallout 3 only as a percentage
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The same armour keeps away another share of a hit of 20 points than of a hit of 100 points in Fallout 3.

### C2

- claim: The field DNAM of ARMO and ARMA has only the resistance (a whole number, 100 times the value) and flags of 16 bits in Fallout 3, 4 bytes together. New Vegas adds the threshold as a float and 4 more bytes.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/DNAM%20(ARMO,%20ARMA).html
- method: read 2026-12-26; compared with the page ARMO of New Vegas
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The field of an armour of Fallout 3 is longer than 4 bytes.

### C3

- claim: The resistance of the player is the sum of all that is worn and stops at 85 percent.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page of the player's state shows more than 85 percent with any clothing.

### C4

- claim: The resistance to damage that an armour gives falls with its condition.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The resistance shown for an armour is the same at full condition and at a tenth of it.

### C5

- claim: How fast it falls is another line than in New Vegas, where an armour loses nothing down to half of its condition.
- tag: hypothesis
- source: none
- method: none; the two settings of the condition of armour are not on the list of settings that only one game has, and the page on the damage of New Vegas says that the numbers there are not settings
- tried: rung 1: the page Weapon Damage Formula of the wiki of the editor of Fallout 3 refuses automated readers. rung 3: request fallout3-damage, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An armour of Fallout 3 at 60 percent of its condition gives the same resistance as at 100 percent.

### C6

- claim: There is no lowest damage in Fallout 3: a hit is multiplied by 1 minus the resistance, and because the resistance stops at 85 percent, 15 percent always comes through.
- tag: hypothesis
- source: none
- method: none; the setting for the lowest damage exists only in New Vegas (page Settings) and the resistance stops at 85 percent
- tried: rung 1: no page that was read gives the order of the steps for Fallout 3. rung 3: request fallout3-damage, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A hit on a target with 85 percent resistance does other than 0.15 of its damage before armour.

### C7

- claim: The setting fMinDamMultiplier, the share of the damage that always comes through, was added by New Vegas.
- tag: documented
- source: https://geckwiki.com/index.php?title=Settings&oldid=34339
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of Fallout 3 holds a setting with this name that changes a hit.

**The weapon**

### C8

- claim: The skill for the kind of weapon decides how much damage is done and how well a shot goes where it is aimed. The condition of the weapon also decides how much damage is done.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In Fallout 3 one of these pairs of shots does the same damage or spreads as wide: Small Guns 10 and 90 with the same weapon at the same condition (damage and spread), or the same skill with the weapon at full condition and at a tenth of it (damage).

### C9

- claim: A weapon that names Big Guns as its skill gets its damage from that skill in Fallout 3: the missile launcher and the launcher for small nuclear bombs, the minigun and the gatling laser. In New Vegas no weapon of its files does.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26; New Vegas from the page Stats List of the GECK wiki, which says that the skill is without use there
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The damage of the minigun of Fallout 3 follows Small Guns.

### C10

- claim: The record of a weapon of Fallout 3 has no field for a Strength or a skill that the weapon asks for. New Vegas added both.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/WEAP.html
- method: read 2026-12-26; compared with the page of New Vegas, which has both fields
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record of a weapon in the files of Fallout 3 holds a number for a needed Strength or a needed skill.

### C11

- claim: The condition of the weapon takes part in the critical chance in Fallout 3, through the setting fWeaponConditionCriticalChanceMult. New Vegas does not have this setting.
- tag: hypothesis
- source: none
- method: none; the page Settings of the GECK wiki lists the setting and says that New Vegas does not have it; what it does is read from its name
- tried: rung 1: no page that was read says what the setting does. rung 3: request fallout3-damage, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: In Fallout 3 the share of critical hits is the same at full condition and at a tenth of it with the setting as shipped, or it still differs when the setting is 0 while nothing else changed.

### C12

- claim: A weapon in bad condition jams on reload, in both games. Ten settings hold the chance for ten steps of the condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=Settings&oldid=34339
- method: read; page saved 2026-11-21; the manual of Fallout 3 says that the chance to jam rises with wear
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon at full condition jams as often as one that is nearly broken.

### C13

- claim: The settings fGunSpreadCondBase and fGunSpreadCondMult can bring the field Spread of a weapon into use in Fallout 3 when they are above 0. In New Vegas that field stays without use.
- tag: documented
- source: https://geckwiki.com/index.php?title=Weapons&oldid=41177
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Changing the field Spread of a weapon has an effect in Fallout 3 while both settings are 0.

### C14

- claim: A power attack does double damage, and blocking gives a large addition to the resistance, in both games.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26; the manual of New Vegas says the same of both
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A power attack without a perk does other than twice the damage of a plain attack, or a blocked blow does as much as one that is not blocked, in one of the two games.

### C15

- claim: The flag of a weapon that says to pass by the armour does nothing in either game as shipped.
- tag: documented
- source: https://geckwiki.com/index.php?title=Weapons&oldid=41177
- method: read; page saved 2026-11-21; repaired in both games only by extensions
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon of Fallout 3 with this flag does more damage to an armoured person than the same weapon without it.

**V.A.T.S. and difficulty**

### C16

- claim: While attacks chosen in V.A.T.S. run, the player takes 10 percent of the damage in Fallout 3.
- tag: documented
- source: https://gq-game-mods.blogspot.com/2012/03/fallout-3-combat-and-difficulty.html
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An enemy's hit does its full damage to the player during V.A.T.S. in Fallout 3.

### C17

- claim: V.A.T.S. adds 15 percent to the critical chance in Fallout 3 and 5 percent in New Vegas.
- tag: hypothesis
- source: none
- method: none; a page of a wiki for players says so in the results of a search; the page itself was not opened
- tried: rung 1: the page refuses automated readers. rung 2: request fallout3-setting-records, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The setting of the files of Fallout 3 holds another number than 15.

### C18

- claim: The difficulty of Fallout 3 changes the damage that enemies do to 50, 75, 100, 150 and 200 percent, the damage of the player to 200, 150, 100, 75 and 50 percent, and the experience for combat to 50, 75, 100, 125 and 150 percent, from very easy to very hard.
- tag: documented
- source: https://gq-game-mods.blogspot.com/2012/03/fallout-3-combat-and-difficulty.html
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With nothing else changed, a shot of the player at an enemy does at very hard other than a quarter of what it does at very easy, or a shot of an enemy at the player does other than four times as much.

## Data or program

Where the rule of each claim lives: in the plugins that the player owns (a record or a setting), or in the program of the game. Only what is in the plugins comes right by reading them. The last column says how sure the place is, not how sure the claim is.

| Claim | Kept in | How sure |
| --- | --- | --- |
| C1 | record ARMO and ARMA hold the resistance; what is done with it is in the program | [documented]: the page of the format lists the field for the resistance; the rest [hypothesis] |
| C2 | record ARMO and ARMA | [documented]: the page of the format lists the field |
| C3 | setting fMaxArmorRating | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C4 | settings fArmorRatingConditionBase and fArmorRatingConditionMult | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C5 | settings fArmorRatingConditionBase and fArmorRatingConditionMult | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C6 | the program | [hypothesis]; that fMinDamMultiplier exists only in New Vegas is [documented] |
| C7 | setting, only New Vegas | [documented] by the page of the claim |
| C8 | settings fDamageSkillBase, fDamageSkillMult, fDamageGunWeapCondBase, fDamageGunWeapCondMult, fDamageMeleeWeapCondBase, fDamageMeleeWeapCondMult | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C9 | record WEAP, the number of the skill (33) | [documented]: the page of the format lists the field |
| C10 | record WEAP, two fields only New Vegas has | [documented]: the page of the format lists the field |
| C11 | setting fWeaponConditionCriticalChanceMult; the formula in the program | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C12 | settings fWeaponConditionReloadJam1 to fWeaponConditionReloadJam10 | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C13 | settings and record WEAP; the formula in the program | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C14 | not known; the record WEAP has no factor for it | [hypothesis]: no page that was read names a record or a setting for it |
| C15 | record WEAP has the flag, the program does not follow it | [documented]: the page of the format lists the field for the flag |
| C16 | setting fVATSPlayerDamageMult | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C17 | setting fVATSCriticalChanceBonus | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C18 | settings; the page Settings names only fDifficultyDamageMultiplier | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |

## Open questions

- Whether Strength changes how a weapon is held or how hard it hits in Fallout 3 without such a field, for all weapons alike. Request fallout3-damage.
- The formula of the damage of a weapon from skill and condition in Fallout 3, and whether condition works below a limit as in New Vegas. The page Weapon Damage Formula of the wiki of the editor of Fallout 3 refuses automated readers and is asked for. Request fallout3-damage.
- What New Vegas does with difficulty for experience. Its manual says that a harder game gives more experience for combat; no page that was read gives the numbers.
- Whether the critical damage of Fallout 3 comes before or after the resistance.
