---
topic: hit-damage
system: combat
status: draft
---

# From a hit to lost health: the order of the steps

## Scope

What happens between the moment a weapon, a fist or an explosion hits an actor and the moment health, limb condition and fatigue go down. The steps are given in the order in which they run. Most of it comes from the reference pages of a script plugin that lets a script look at the damage between the steps. Whether a shot hits at all, the spread of a gun and the hit chance in V.A.T.S. are not here, and neither are falls and radiation. Actor values and their limits are in [actor-values](../actors/actor-values.md).

## Sources

Pages read for this file. Each is cited by its live address; the saved copies of the wiki pages are in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, One:OnDamageCalc | https://geckwiki.com/index.php?title=One:OnDamageCalc&oldid=41176 | 2026-11-21 |
| GECK Wiki, One:OnPreDamageCalc | https://geckwiki.com/index.php?title=One:OnPreDamageCalc&oldid=41168 | 2026-11-21 |
| GECK Wiki, GetOnDamageCalcFlag | https://geckwiki.com/index.php?title=GetOnDamageCalcFlag&oldid=41074 | 2026-11-21 |
| GECK Wiki, One:OnCritChanceCalc | https://geckwiki.com/index.php?title=One:OnCritChanceCalc&oldid=41166 | 2026-11-21 |
| GECK Wiki, SetConditionDamagePenalty | https://geckwiki.com/index.php?title=SetConditionDamagePenalty&oldid=38906 | 2026-11-21 |
| GECK Wiki, Settings | https://geckwiki.com/index.php?title=Settings&oldid=34339 | 2026-11-21 |
| GECK Wiki, Weapons | https://geckwiki.com/index.php?title=Weapons&oldid=41177 | 2026-11-21 |
| GECK Wiki, GetOnDamageCalcNumb | https://geckwiki.com/index.php?title=GetOnDamageCalcNumb&oldid=41104 | 2026-11-21 |
| GECK Wiki, SetOnHitEventHandler | https://geckwiki.com/index.php?title=SetOnHitEventHandler&oldid=29766 | 2026-11-21 |
| GECK Wiki, GetHitProjectile | https://geckwiki.com/index.php?title=GetHitProjectile&oldid=34585 | 2026-11-21 |
| GECK Wiki, Critical Tricks | https://geckwiki.com/index.php?title=Critical_Tricks&oldid=1202 | 2026-11-21 |
| GECK Wiki, Stats List | https://geckwiki.com/index.php?title=Stats_List&oldid=35783 | 2026-11-21 |
| GECK Wiki, One:OnCritDamageCalc | https://geckwiki.com/index.php?title=One:OnCritDamageCalc&oldid=41167 | 2026-11-21 |
| GECK Wiki, GetWeaponCritFlags | https://geckwiki.com/index.php?title=GetWeaponCritFlags&oldid=31614 | 2026-11-21 |
| GECK Wiki, One:OnDamageCalcDTCalc | https://geckwiki.com/index.php?title=One:OnDamageCalcDTCalc&oldid=41170 | 2026-11-21 |
| GECK Wiki, One:OnAfterArmorHitDamageCalc | https://geckwiki.com/index.php?title=One:OnAfterArmorHitDamageCalc&oldid=41174 | 2026-11-21 |
| GECK Wiki, SetArmorConditionPenalty | https://geckwiki.com/index.php?title=SetArmorConditionPenalty&oldid=33920 | 2026-11-21 |
| GECK Wiki, GetArmorDT | https://geckwiki.com/index.php?title=GetArmorDT&oldid=34303 | 2026-11-21 |
| GECK Wiki, GetArmorEffectiveDT | https://geckwiki.com/index.php?title=GetArmorEffectiveDT&oldid=38507 | 2026-11-21 |
| GECK Wiki, GetArmorEffectiveDR | https://geckwiki.com/index.php?title=GetArmorEffectiveDR&oldid=38508 | 2026-11-21 |
| GECK Wiki, GetAmmoEffectTraitNumeric | https://geckwiki.com/index.php?title=GetAmmoEffectTraitNumeric&oldid=31821 | 2026-11-21 |
| fopdoc, AMEF | https://tes5edit.github.io/fopdoc/FalloutNV/Records/AMEF.html | read 2026-12-24 |
| GECK Wiki, One:OnDamageLimbCalc | https://geckwiki.com/index.php?title=One:OnDamageLimbCalc&oldid=41175 | 2026-11-21 |
| GECK Wiki, DismemberLimb | https://geckwiki.com/index.php?title=DismemberLimb&oldid=21153 | 2026-11-21 |
| GECK Wiki, FakeHit | https://geckwiki.com/index.php?title=FakeHit&oldid=40339 | 2026-11-21 |
| GECK Wiki, GetWeaponLimbDamageMult | https://geckwiki.com/index.php?title=GetWeaponLimbDamageMult&oldid=30044 | 2026-11-21 |
| GECK Wiki, SetDamageToArmorMaxPercent | https://geckwiki.com/index.php?title=SetDamageToArmorMaxPercent&oldid=38701 | 2026-11-21 |
| GECK Wiki, GetWeaponOnHitSetting | https://geckwiki.com/index.php?title=GetWeaponOnHitSetting&oldid=20897 | 2026-11-21 |
| GECK Wiki, ITR:OnPreHitDamage | https://geckwiki.com/index.php?title=ITR:OnPreHitDamage&oldid=40986 | 2026-11-21 |
| GECK Wiki, OnHit | https://geckwiki.com/index.php?title=OnHit&oldid=32832 | 2026-11-21 |
| GECK Wiki, OnHitWith | https://geckwiki.com/index.php?title=OnHitWith&oldid=32847 | 2026-11-21 |
| GECK Wiki, GetHitExtendedFlag | https://geckwiki.com/index.php?title=GetHitExtendedFlag&oldid=36572 | 2026-11-21 |
| GECK Wiki, OnDeath | https://geckwiki.com/index.php?title=OnDeath&oldid=32842 | 2026-11-21 |
| GECK Wiki, SetJohnnyOnDyingEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnDyingEventHandler&oldid=30819 | 2026-11-21 |

## Claims

**The order**

### C1

- claim: The damage of a hit is worked out in this order: raw damage, critical chance, critical damage, the base for the lowest damage, the target's Damage Threshold, the reduction by Damage Resistance and Damage Threshold, the corrections that need a pierced armour, the corrections of the whole, limb damage. After that the hit is applied.
- tag: documented
- source: https://geckwiki.com/index.php?title=One:OnDamageCalc&oldid=41176
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=One:OnPreDamageCalc&oldid=41168 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two of these steps that show their results in the other order in a script that reads the damage at each of them.

### C2

- claim: An explosion is different: its critical chance and critical damage are worked out after the corrections of the whole, so after the armour.
- tag: documented
- source: https://geckwiki.com/index.php?title=One:OnDamageCalc&oldid=41176
- method: read; page saved 2026-11-21; the page states this order itself, for a game in which the setting bExplosionCrit of the plugin is not turned on
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A critical hit by an explosion whose added damage is reduced by the Damage Threshold of the target.

### C3

- claim: A damage that is only predicted, such as the one shown in V.A.T.S., follows the same rules as a hit and never contains a critical hit.
- tag: documented
- source: https://geckwiki.com/index.php?title=One:OnDamageCalc&oldid=41176
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetOnDamageCalcFlag&oldid=41074 (saved 2026-11-21), https://geckwiki.com/index.php?title=One:OnCritChanceCalc&oldid=41166 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A prediction for V.A.T.S. that contains the critical damage.

**Raw damage**

### C4

- claim: Raw damage is built in four steps. First the damage of the weapon times the factor of its condition, times the factor of the skill, times the factor of a power attack. Second, the sum of the damage that weapon mods add and the melee or unarmed bonus of the attacker, times the factor of the condition. Third, the two are added. Fourth, the sum is multiplied by the factor of a special attack in V.A.T.S., by a scale that the page does not explain, and by the factor of the player's nerve for followers.
- tag: documented
- source: https://geckwiki.com/index.php?title=One:OnCritChanceCalc&oldid=41166
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon mod that adds damage and whose part grows with the skill of the attacker.

### C5

- claim: The damage from an explosion that a projectile carries belongs to the raw damage only in a prediction for V.A.T.S.; there it is added to the weapon damage before the skill.
- tag: documented
- source: https://geckwiki.com/index.php?title=One:OnCritChanceCalc&oldid=41166
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A real hit of an explosive round in which the damage of the direct hit contains that of the explosion.

### C6

- claim: The condition of a weapon lowers its damage below 75 percent. The factor is 1 at 75 percent and above. Below, it is 1 minus 0.67 times the distance to 0.75, with the condition as a number from 0 to 1. At a condition of 0 the factor is 0.4975. The page says that no setting of the game changes this.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetConditionDamagePenalty&oldid=38906
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon at half condition that does not do 0.8325 times the damage of a new one, everything else equal.

### C7

- claim: Four settings take part in the damage of a worn weapon: fDamageGunWeapCondBase and fDamageGunWeapCondMult for guns, fDamageMeleeWeapCondBase and fDamageMeleeWeapCondMult for melee weapons.
- tag: documented
- source: https://geckwiki.com/index.php?title=Settings&oldid=34339
- method: read; page saved 2026-11-21; the page lists them under the formula for weapon damage, which is not saved; it contradicts C6; the request [combat-skill-and-condition](../observations/combat-skill-and-condition.md) settles it
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change of fDamageGunWeapCondMult that leaves the damage of a gun at half condition as it was.

### C8

- claim: The skill that a weapon names gives the factor of the skill, and the settings fDamageSkillBase and fDamageSkillMult take part in it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Settings&oldid=34339
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Weapons&oldid=41177 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change of the attacker's skill in the weapon that leaves the damage as it was.

### C9

- claim: The factor of the skill is fDamageSkillBase plus fDamageSkillMult times the skill divided by 100, and the damage of the weapon is multiplied by fDamageWeaponMult before the armour.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [combat-skill-and-condition](../observations/combat-skill-and-condition.md)
- tried: rung 1: the page on settings lists the names under the formula for weapon damage; the page with the formula is not saved
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A reading of the damage at the skills 0, 50 and 100 that does not lie on this line.

### C10

- claim: When a weapon fires several projectiles or a burst in V.A.T.S., the damage is worked out for one projectile and then multiplied by their number.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetOnDamageCalcNumb&oldid=41104
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A shotgun in V.A.T.S. against a target with a Damage Threshold, whose pellets have different damage.

### C11

- claim: Outside V.A.T.S. a script is told of every pellet of a shotgun as a hit of its own, with the damage of that pellet.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnHitEventHandler&oldid=29766
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetHitProjectile&oldid=34585 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A shotgun with seven pellets on one target at arm's length, for which fewer hits are reported than pellets.

### C12

- claim: Every pellet outside V.A.T.S. goes through the armour on its own: each loses the threshold and is reduced by the resistance.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [combat-threshold-and-resistance](../observations/combat-threshold-and-resistance.md)
- tried: rung 1: the pages report the damage of each pellet and do not say how the armour works on it
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shotgun with seven pellets on a target with a Damage Threshold, which loses the threshold once and not seven times.

**Critical hits**

### C13

- claim: The critical chance of a hit is worked out with all its corrections, and the bonus for a sneak attack comes last. The setting fCombatSneakAttackBonusMult multiplies the chance of a sneak attack.
- tag: documented
- source: https://geckwiki.com/index.php?title=One:OnCritChanceCalc&oldid=41166
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sneak attack whose chance changes when a perk of the attacker is applied after this factor.

### C14

- claim: The weapon has a factor for the critical chance. At 0 the weapon never does a critical hit, not even in a sneak attack. A factor of 100 is given as the way to make every hit of a thrown weapon critical.
- tag: documented
- source: https://geckwiki.com/index.php?title=Weapons&oldid=41177
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Critical_Tricks&oldid=1202 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A critical hit with a weapon whose factor is 0, or a thrown weapon with a factor of 100 that hits without one.

### C15

- claim: For an automatic weapon the factor of the critical chance is divided by its fire rate. A factor of 1 at 8 shots in a second gives 0.125 for each shot.
- tag: documented
- source: https://geckwiki.com/index.php?title=Weapons&oldid=41177
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An automatic weapon with the critical chance per shot of a single-shot weapon that has the same factor.

### C16

- claim: Luck is the statistic behind the critical chance. In New Vegas the condition of the weapon does not take part.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Settings&oldid=34339 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A worn weapon with another critical chance than a new one.

### C17

- claim: The critical damage of the weapon is added to the damage of the hit. It is part of the damage that the armour then reduces, except for an explosion.
- tag: documented
- source: https://geckwiki.com/index.php?title=Weapons&oldid=41177
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=One:OnCritDamageCalc&oldid=41167 (saved 2026-11-21), https://geckwiki.com/index.php?title=One:OnPreDamageCalc&oldid=41168 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A critical hit on a target with a Damage Resistance of 50 whose added damage arrives in full.

### C18

- claim: A weapon can name an effect for a critical hit. It is applied to whoever is hit directly. One flag of the weapon limits it to a hit that kills.
- tag: documented
- source: https://geckwiki.com/index.php?title=Weapons&oldid=41177
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Critical_Tricks&oldid=1202 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWeaponCritFlags&oldid=31614 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A critical hit without the flag after which the target does not have the effect.

**The armour**

### C19

- claim: The lowest damage of a hit is a share, the setting fMinDamMultiplier, of its damage after the critical damage and before the armour. The armour cannot take the hit below it. The pages do not say whether a later correction can.
- tag: documented
- source: https://geckwiki.com/index.php?title=One:OnPreDamageCalc&oldid=41168
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetOnDamageCalcNumb&oldid=41104 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A hit on a target with a Damage Threshold far above the damage, which takes less health than this product.

### C20

- claim: Damage Resistance is a percentage. A negative one adds damage to the hit, so it has no lower end at 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A target with a resistance of -50 that loses as much health as one with 0.

### C21

- claim: The resistance is cut to the setting fMaxArmorRating before it is used.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [combat-threshold-and-resistance](../observations/combat-threshold-and-resistance.md)
- tried: rung 1: the page of one damage event warns that its numbers are wrong when the resistance and this setting are both 100 or more; none states the cut
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A resistance above the setting that takes away more than a resistance equal to the setting.

### C22

- claim: The threshold is taken off the damage first, and the rest is multiplied by 1 minus the resistance (50 percent as 0.5). A threshold below 0 counts as 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=One:OnDamageCalcDTCalc&oldid=41170
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Stats_List&oldid=35783 (saved 2026-11-21); the first page describes it with both numbers already multiplied by 1 minus the resistance, which gives the same result
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A hit of 100 on a threshold of 20 and a resistance of 50 percent that takes another amount than 40, before the corrections of the whole.

### C23

- claim: The result is compared with the lowest damage. Above it the armour counts as pierced. Below it the target takes the lowest damage and the armour counts as not pierced. The pages do not say what an equal result counts as.
- tag: documented
- source: https://geckwiki.com/index.php?title=One:OnDamageCalcDTCalc&oldid=41170
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=One:OnPreDamageCalc&oldid=41168 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetOnDamageCalcNumb&oldid=41104 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A hit whose damage after the armour is above the lowest damage and that the original shows as stopped.

### C24

- claim: Some corrections work only when the armour is pierced, and they come after the comparison. A hit that is stopped does not get them.
- tag: documented
- source: https://geckwiki.com/index.php?title=One:OnAfterArmorHitDamageCalc&oldid=41174
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetOnDamageCalcFlag&oldid=41074 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A hit that is stopped and still gets a correction of this kind, so that it does more than the lowest damage.

### C25

- claim: Armour in New Vegas works mostly with the threshold. The worn condition of an armour lowers both its threshold and its resistance below 50 percent: the factor is 1 at 50 percent and above, and 1 minus the distance to 0.5 below. At a condition of 0 the armour gives half.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetArmorConditionPenalty&oldid=33920
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetArmorDT&oldid=34303 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetArmorEffectiveDT&oldid=38507 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetArmorEffectiveDR&oldid=38508 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An armour at a condition of 0.25 that does not give 0.75 of its threshold.

### C26

- claim: The threshold is the one of the whole actor, whichever part of the body is hit.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [combat-threshold-and-resistance](../observations/combat-threshold-and-resistance.md)
- tried: rung 1: the page of the event names an option of another plugin that makes the threshold depend on the place; no page describes the game without that option
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A hit on the bare head of an actor who wears body armour, which is not reduced by the threshold of the armour.

### C27

- claim: Ammunition has a list of effects. Each changes one of these: the damage (0), the target's resistance (1), the target's threshold (2), the spread (3), the wear of the weapon (4) or the fatigue damage (5). It adds (0), multiplies (1) or subtracts (2).
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAmmoEffectTraitNumeric&oldid=31821
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/AMEF.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An ammunition effect in the data files with a kind above 5 or an operation above 2.

### C28

- claim: The effects of ammunition on threshold and resistance change the target's values between reading them and using them, and an effect cannot bring a threshold or a resistance from above 0 to below 0. The effect on the damage changes the damage of the weapon before the armour.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [combat-threshold-and-resistance](../observations/combat-threshold-and-resistance.md)
- tried: rung 1: the pages give the kinds and the operations and not the step at which each is used
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A hollow point round whose factor on the damage works after the threshold was taken off.

### C29

- claim: The weapon names the resistance that works against it, for example the one against fire. The page does not say whether the Damage Resistance of the target then works as well. A flag of the weapon is meant to ignore the resistance of the target; in the original it does nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=Weapons&oldid=41177
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon with this flag that does more damage to an armoured target in the unmodified original.

**Limbs, fatigue and things**

### C30

- claim: The place of a hit is known before the damage is worked out. The numbers 0 to 13 are parts of the body and 14 is the weapon in the hands of the target.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetOnDamageCalcNumb&oldid=41104
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=One:OnDamageLimbCalc&oldid=41175 (saved 2026-11-21), https://geckwiki.com/index.php?title=DismemberLimb&oldid=21153 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A shot at the weapon of an actor that reports another number than 14.

### C31

- claim: By the page of one function the numbers are 0 torso, 1 head, 2 left arm, 3 right arm, 4 left leg, 5 right leg, 6 brain. Its own example calls number 3 the torso.
- tag: documented
- source: https://geckwiki.com/index.php?title=FakeHit&oldid=40339
- method: read; page saved 2026-11-21; it contradicts C32; the request [combat-hit-location-numbers](../observations/combat-hit-location-numbers.md) settles it
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A hit on the left leg that reports another number than 4.

### C32

- claim: By the page of another function they are 0 torso, 1 and 2 head, 3 and 4 left arm, 5 and 6 right arm, 7 to 9 left leg, 10 to 12 right leg, 13 brain.
- tag: documented
- source: https://geckwiki.com/index.php?title=DismemberLimb&oldid=21153
- method: read; page saved 2026-11-21; it contradicts C31; this list fits the number 14 for the weapon; the request [combat-hit-location-numbers](../observations/combat-hit-location-numbers.md) settles it
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A hit on the left leg that reports another number than 7, 8 or 9.

### C33

- claim: Limb damage is worked out last. The weapon has a factor for it. One more factor changes the damage to health at the end and does not touch the limb.
- tag: documented
- source: https://geckwiki.com/index.php?title=One:OnDamageCalc&oldid=41176
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=One:OnDamageLimbCalc&oldid=41175 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWeaponLimbDamageMult&oldid=30044 (saved 2026-11-21); the pages call the last factor the damage multiplier and do not say what goes into it
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change of this last factor by a script that changes the damage to the limb.

### C34

- claim: Limb damage is the damage to health after the armour, before that last factor, times the factor of the weapon.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [combat-limb-damage](../observations/combat-limb-damage.md)
- tried: rung 1: the pages give the step and the name of the factor and not the number that the factor is applied to
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A limb factor of 2 with which the damage to the limb is not twice the damage after the armour.

### C35

- claim: A hit on the weapon of the target takes no health: the damage is moved from the health to the place of the limb damage.
- tag: documented
- source: https://geckwiki.com/index.php?title=One:OnDamageLimbCalc&oldid=41175
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor whose weapon is shot and who loses health.

### C36

- claim: The damage of such a hit lowers the condition of the weapon that was hit.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [combat-limb-damage](../observations/combat-limb-damage.md)
- tried: rung 1: the page says where the number goes in the data of the hit and not what it does there
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A rifle that is shot in the hands of its owner and has the same condition as before.

### C37

- claim: Fatigue damage is worked out next to the damage. After the armour it is multiplied by the damage that is left divided by the damage before the armour, the base of the lowest damage. The pages do not say what happens when that base is 0. A hit with fatigue damage does no damage to the armour of the target.
- tag: documented
- source: https://geckwiki.com/index.php?title=One:OnPreDamageCalc&oldid=41168
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetOnDamageCalcNumb&oldid=41104 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A hit with fatigue damage after which the condition of the target's armour is lower.

### C38

- claim: A hit lowers the condition of the armour that is worn, by an amount in which the setting fDamageToArmorPercentage takes part. One hit takes at most a share of the full condition of a piece; the pages do not give the share the game comes with.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetDamageToArmorMaxPercent&oldid=38701
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change of this setting that leaves the wear of the armour as it was.

### C39

- claim: The effect of a weapon on its target is applied only when the weapon has a damage of 1 or more.
- tag: documented
- source: https://geckwiki.com/index.php?title=Weapons&oldid=41177
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon with a damage of 0 whose effect reaches the target.

### C40

- claim: What happens to a limb on a deadly hit depends on the weapon: 0 the usual rule for cutting off and blowing up, 1 only cutting off, 2 only blowing up, 3 neither. Losing a limb belongs to death; limbs of the living are crippled.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponOnHitSetting&oldid=20897
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=DismemberLimb&oldid=21153 (saved 2026-11-21), https://geckwiki.com/index.php?title=Weapons&oldid=41177 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A living actor who loses a limb without a script.

**Applying the hit**

### C41

- claim: A hit takes health, limb condition and fatigue together, after its damage has been worked out in full.
- tag: documented
- source: https://geckwiki.com/index.php?title=ITR:OnPreHitDamage&oldid=40986
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that answers this event with 0, after which one of the three still goes down.

### C42

- claim: The difficulty of the game multiplies the health that a hit takes, by settings of which fDiffMultHPByPC is one. It does so for a hit between two other actors as well, and it leaves limb and fatigue alone.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [combat-limb-damage](../observations/combat-limb-damage.md)
- tried: rung 1: the page of a plugin describes an option that stops this for hits between others; no page describes the game without that option
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A hit between two actors who are not the player that takes the same health at every difficulty.

### C43

- claim: A script block OnHit or OnHitWith on the target runs after the damage. It runs on the dead too. For a shotgun whose pellets hit at once it runs once for the shot, and once more when a limb blows up.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnHit&oldid=32832
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=OnHitWith&oldid=32847 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An OnHit block that reads the health of the target from before the hit.

### C44

- claim: One explosive round can hit up to three times: by the projectile, by the explosion, and once without either. Only the hit of the projectile and the hit of the explosion have a damage that can be trusted.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnHitEventHandler&oldid=29766
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetHitProjectile&oldid=34585 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A single rocket for which more than three hits are reported.

### C45

- claim: A hit is deadly when it kills the target; for an essential actor, when it knocks the actor out. The script block OnDeath runs when the time in the setting fDyingTimer has passed, 2 seconds in the original.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHitExtendedFlag&oldid=36572
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=OnDeath&oldid=32842 (saved 2026-11-21), https://geckwiki.com/index.php?title=SetJohnnyOnDyingEventHandler&oldid=30819 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An OnDeath block that runs in the moment of the deadly hit.

### C46

- claim: Only the player does a critical hit out of a sneak attack, and only while crouching.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [combat-critical-chance](../observations/combat-critical-chance.md)
- tried: rung 1: the page of a plugin describes one option that lets others do it and one that lifts the crouching; no page describes the game without them
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An actor who is not the player and whose shot out of hiding has the chance of a sneak attack in the unmodified original.

## Open questions

- The formula of the skill factor and of the critical chance. The pages Weapon Damage Formula and Critical Hit Chance Formula are not saved. Requests: [combat-skill-and-condition](../observations/combat-skill-and-condition.md) and [combat-critical-chance](../observations/combat-critical-chance.md).
- Whether anything in the rule for the armour is rounded, and whether it holds as it is written here. No page speaks of rounding. Request: [combat-threshold-and-resistance](../observations/combat-threshold-and-resistance.md).
- What the corrections are. The pages speak of those that need a pierced armour, of direct ones and of a last factor on the damage to health, and list none of them. So it is open where the difficulty and a perk on weapon damage work.
- Where fDamageWeaponMult works, what the scale and the factor of the player's nerve are, and whether the damage in the record of a shotgun is that of a pellet or of the shot. An automatic melee weapon has a calculation of its own that the pages mention and do not describe.
- Whether the condition of a weapon works by C6 or by the settings of C7. Request: [combat-skill-and-condition](../observations/combat-skill-and-condition.md).
- Whether a direct hit of a round that explodes does damage of its own. C44 counts it as a hit with a damage; [jip-utility](../script/jip-utility.md) C19 describes a repair for the fault that only the explosion hurts, so in the original the damage of the direct hit is lost.
- What a block with a weapon or a shield does to the damage. The pages say at which step the game looks whether the target blocks, and not what follows.
- The factor of a power attack, of a special attack in V.A.T.S., and what the wear of a weapon is for each shot.
- How the damage of an explosion falls off with the distance. The page of the tweaks shows that an option changes it and does not say what the original does.
- What a limb factor of 0 or below does. The page on weapons says that it falls back to a default and calls this unconfirmed. Request: [combat-limb-damage](../observations/combat-limb-damage.md).
- The numbers of the parts of the body (C31 and C32). Request: [combat-hit-location-numbers](../observations/combat-hit-location-numbers.md).
