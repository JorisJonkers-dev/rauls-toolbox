---
topic: weapons-and-repair
system: fallout3
status: draft
---

# Weapons, ammunition, repair and making things in Fallout 3

## Scope

What a weapon and its ammunition are in Fallout 3 where the record or the use differs from New Vegas, how things are repaired, and how things are made. Damage is in [damage-and-condition](damage-and-condition.md).

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| GECK wiki, SetOptionalPatch | https://geckwiki.com/index.php?title=SetOptionalPatch&oldid=29202 | saved 2026-11-21 |
| fopdoc for New Vegas, WEAP | https://tes5edit.github.io/fopdoc/FalloutNV/Records/WEAP.html | read 2026-12-26 |
| fopdoc for New Vegas, AMMO | https://tes5edit.github.io/fopdoc/FalloutNV/Records/AMMO.html | read 2026-12-26 |
| fopdoc for Fallout 3, Records | https://tes5edit.github.io/fopdoc/Fallout3/Records.html | read 2026-12-26 |
| fopdoc for New Vegas, Records | https://tes5edit.github.io/fopdoc/FalloutNV/Records.html | read 2026-12-26 |
| Fallout: New Vegas, the manual of the PC version | https://store.steampowered.com/manual/22380 | read 2026-12-26 |
| fopdoc for Fallout 3, WEAP | https://tes5edit.github.io/fopdoc/Fallout3/Records/WEAP.html | read 2026-12-26 |
| GECK wiki, GetWeaponAnimType | https://geckwiki.com/index.php?title=GetWeaponAnimType&oldid=30028 | saved 2026-11-21 |
| fopdoc for Fallout 3, AMMO | https://tes5edit.github.io/fopdoc/Fallout3/Records/AMMO.html | read 2026-12-26 |
| Gamepressure, storing equipment and doing repairs in Fallout 3 | https://www.gamepressure.com/fallout3/storing-equipment-and-doing-repairs/z5169e | read 2026-12-26 |
| Fallout 3, the manual of the PC version | https://store.steampowered.com/manual/22300 | read 2026-12-26 |
| W. Phons, New Vegas compared with Fallout 3 | https://wuphonsreach.github.io/blog/2010/10/23/fonv-new-vegas-vs-fallout-3.html | read 2026-12-26 |
| Gamer Guides on New Vegas, repair | https://www.gamerguides.com/fallout-new-vegas/guide/character-creation/skills/repair | read 2026-12-26 |
| GECK wiki, TTW Mod Conversion Package and Guidelines | https://geckwiki.com/index.php?title=TTW_Mod_Conversion_Package_and_Guidelines&oldid=38484 | saved 2026-11-21 |
| Gamepressure, schematics of unique weapons in Fallout 3 | https://www.gamepressure.com/fallout3/unique-weapon-schematics/z6169f | read 2026-12-26 |

## Claims

**The record of a weapon**

### C1

- claim: A weapon of Fallout 3 cannot be improved with parts. The record of a part (IMOD) and all fields of a weapon that name parts, their effects and their models exist only in New Vegas.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/WEAP.html
- method: read 2026-12-26; compared with the page of New Vegas and with the lists of record types of both games
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of Fallout 3 holds a record of the type IMOD.

### C2

- claim: The number for the grip of the hand differs. In Fallout 3 the grips 1, 2 and 3 are 171, 172 and 173; in New Vegas they are 230, 231 and 232, and there are three more up to 235.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/WEAP.html
- method: read 2026-12-26; compared with the page of New Vegas
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon of Fallout 3 that is held with grip 1 has 230 in this field.

### C3

- claim: The number for the animation of the attack differs too. In Fallout 3 placing a mine is 97 and 103, and throwing is 109, 115, 121, 127 and 133. In New Vegas placing is 102 and 108, and throwing is 114, 120, 126, 132 and 138; it has more kinds up to 162.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/WEAP.html
- method: read 2026-12-26; compared with the page of New Vegas
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mine of Fallout 3 has 102 in this field.

### C4

- claim: The animations for reloading end at K (number 10) in Fallout 3. New Vegas goes on from L.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/WEAP.html
- method: read 2026-12-26; compared with the page of New Vegas
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon of Fallout 3 has 11 in this field.

### C5

- claim: A weapon of Fallout 3 has no field for a rate at which it gets ammunition back by itself, none for the push of a kill, and no block for a special attack in V.A.T.S.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/WEAP.html
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon of Fallout 3 fills itself.

### C6

- claim: Fallout 3 has 13 kinds of holding a weapon and New Vegas has 14. The one that was added is for weapons that are thrown as weapons.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAnimType&oldid=30028
- method: read; page saved 2026-11-21; the record page of fopdoc for Fallout 3 ends at 12
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon of Fallout 3 has the kind 13.

**Ammunition**

### C7

- claim: Ammunition of Fallout 3 has no effects of its own, no weight in its record, no projectile, no number of projectiles and no case that stays. New Vegas added these with the field DAT2 and with a record for the effect of ammunition (AMEF).
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/AMMO.html
- method: read 2026-12-26; compared with the page of New Vegas
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record of ammunition of Fallout 3 has a weight.

### C8

- claim: Ammunition weighs nothing for the player in Fallout 3.
- tag: documented
- source: https://www.gamepressure.com/fallout3/storing-equipment-and-doing-repairs/z5169e
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The load of the player rises when 1,000 rounds are picked up in Fallout 3.

### C9

- claim: Fallout 3 has no key to change the kind of ammunition of a weapon. New Vegas has one.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26; it gives all eight number keys to things that the player picks; the manual of New Vegas keeps one of them for changing the ammunition
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A key changes the kind of ammunition of the pistol of Fallout 3.

**Repair**

### C10

- claim: A thing is repaired from the wrist computer with a second thing of a like kind, in both games. In Fallout 3 the second thing is used up.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26; the manual of New Vegas says the same of the like thing, and not what becomes of it
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon is repaired from the wrist computer in one of the two games while the player has no like thing and no perk for it, or the second thing is still there afterwards in Fallout 3.

### C11

- claim: In Fallout 3 the repair skill of the player is the highest condition that a repair can reach, in percent. In New Vegas a repair reaches full condition with any skill.
- tag: documented
- source: https://wuphonsreach.github.io/blog/2010/10/23/fonv-new-vegas-vs-fallout-3.html
- method: read 2026-12-26; it compares both rules; that the limit is the skill in percent is on the page SetOptionalPatch of the GECK wiki, which describes how the rule of Fallout 3 is brought back; the manual of Fallout 3 says that the skill limits a repair
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With Repair 50 the player brings a weapon of Fallout 3 to more than 50 percent, or with Repair 50 and enough like things does not bring one of New Vegas to full condition.

### C12

- claim: New Vegas adds two ways to repair without a like thing: a perk for Repair 90 with which things of one kind repair each other, and kits that are made with Repair 50.
- tag: documented
- source: https://www.gamerguides.com/fallout-new-vegas/guide/character-creation/skills/repair
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Fallout 3 offers a repair with a kit or with another weapon of the same kind that is not in the list.

### C13

- claim: A trader of Fallout 3 repairs only up to the repair skill of that trader.
- tag: documented
- source: https://wuphonsreach.github.io/blog/2010/10/23/fonv-new-vegas-vs-fallout-3.html
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A trader of Fallout 3 whose Repair is below 100 repairs a thing to full condition.

**Making things**

### C14

- claim: Fallout 3 has no record for a recipe (RCPE) and none for its category (RCCT). Its work benches run scripts.
- tag: documented
- source: https://geckwiki.com/index.php?title=TTW_Mod_Conversion_Package_and_Guidelines&oldid=38484
- method: read; page saved 2026-11-21; the page says that Fallout 3 used things with a script for making and that New Vegas no longer does; that both types of records are missing is on the list of record types of fopdoc for Fallout 3
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of Fallout 3 holds a record of the type RCPE, or a bench of Fallout 3 makes a thing without a script.

### C15

- claim: A weapon that is made in Fallout 3 starts in a better condition when the repair skill is higher.
- tag: documented
- source: https://store.steampowered.com/manual/22300
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The same weapon is made at the same condition with Repair 20 and Repair 90.

### C16

- claim: The more copies of the same plan the player has, the better the condition of what is made. There are three or four copies of each of the seven plans.
- tag: documented
- source: https://www.gamepressure.com/fallout3/unique-weapon-schematics/z6169f
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: What is made with three copies of a plan has the same condition as with one.

**Kinds of ammunition for one weapon**

### C17

- claim: No weapon in the files of Fallout 3 names a list of kinds of ammunition, though its field for ammunition could name one, as in New Vegas.
- tag: hypothesis
- source: none
- method: none; the page WEAP of fopdoc allows one kind or a list in both games; no page says what the files hold
- tried: rung 1: no page that was read says it. rung 2: request fallout3-record-fields counts both, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A weapon in the files of Fallout 3 names a list.

## Data or program

Where the rule of each claim lives: in the plugins that the player owns (a record or a setting), or in the program of the game. Only what is in the plugins comes right by reading them. The last column says how sure the place is, not how sure the claim is.

| Claim | Kept in | How sure |
| --- | --- | --- |
| C1 | record WEAP and IMOD | [documented]: the page of the format lists the field |
| C2 | record WEAP; what a number means is in the program of each game | [documented]: the page of the format lists the field |
| C3 | record WEAP; what a number means is in the program of each game | [documented]: the page of the format lists the field |
| C4 | record WEAP | [documented]: the page of the format lists the field |
| C5 | record WEAP | [documented]: the page of the format lists the field |
| C6 | record WEAP | [documented]: the page of the format lists the field |
| C7 | record AMMO | [documented]: the page of the format lists the field |
| C8 | record AMMO, which has no weight | [documented]: the page of the format lists the field |
| C9 | the program | [documented] by the manuals |
| C10 | record WEAP and ARMO name a list of what repairs them (REPL) | [documented]: the page of the format lists the field |
| C11 | settings fRepairMax and fRepairMin may hold the ends of the line; which of the two rules is used is in the program | [documented] is only the name of the setting (the page Settings of the GECK wiki); whether a file of Fallout 3 holds it waits for request fallout3-setting-records |
| C12 | record WEAP and ARMO name the list (REPL); the perk of New Vegas is an entry point that Fallout 3 does not have; kits are things with a script | [documented]: the page of the format lists the field for the list |
| C13 | record NPC_ has the skill and the service; the rule is in the program | [hypothesis]: no page that was read names a record or a setting for it |
| C14 | scripts, messages and form lists of the plugins | [documented] by the page of the claim |
| C15 | scripts of the plugins | [hypothesis]: benches are scripts, so this should be in them too |
| C16 | scripts of the plugins | [hypothesis] |
| C17 | record WEAP, the field for ammunition | [documented]: the page of the format lists the field |

## Open questions

- What the scripts of a bench show to the player, and how an add-on of Fallout 3 that brings a new bench does it.
- Whether the repair of Fallout 3 brings back the average, the sum or another figure of the two conditions. The page Item Repair Formula of its editor's wiki refuses automated readers and is asked for. Request fallout3-repair-limit.
- Which numbers for grips and attacks the weapons in the files of Fallout 3 really hold. Request fallout3-record-fields.
- Whether a companion of Fallout 3 who repairs is bound to a limit like a trader (C13). Request fallout3-repair-limit.
