---
topic: actor-values
system: actors
status: draft
---

# Actor values: what they are, how they change and where they stop

## Scope

An actor value is one number of an actor or of the player: a primary statistic, a skill, a derived value such as health, or a hidden counter. This file says which there are, how a base value, modifiers and damage make the value a rule reads, which limits hold, and how effects and perks change a value. The way a hit takes health is in [hit-damage](../combat/hit-damage.md). The arithmetic of the derived values stands on no saved page; the open questions say what is missing.

## Sources

Pages read for this file. Each is cited by its live address; the saved copies of the wiki pages are in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Stats List | https://geckwiki.com/index.php?title=Stats_List&oldid=35783 | 2026-11-21 |
| fopdoc, NPC_ | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html | read 2026-12-24 |
| GECK Wiki, GetChallengeForm1 | https://geckwiki.com/index.php?title=GetChallengeForm1&oldid=24614 | 2026-11-21 |
| GECK Wiki, GetActorValueName | https://geckwiki.com/index.php?title=GetActorValueName&oldid=32352 | 2026-11-21 |
| GECK Wiki, ModActorValueAlt | https://geckwiki.com/index.php?title=ModActorValueAlt&oldid=30611 | 2026-11-21 |
| GECK Wiki, How to use the Add Actor Value Mult entry point | https://geckwiki.com/index.php?title=How_to_use_the_Add_Actor_Value_Mult_entry_point&oldid=34730 | 2026-11-21 |
| GECK Wiki, SetOnActorValueChangeEventHandler | https://geckwiki.com/index.php?title=SetOnActorValueChangeEventHandler&oldid=39784 | 2026-11-21 |
| GECK Wiki, GetPerkEligibility | https://geckwiki.com/index.php?title=GetPerkEligibility&oldid=40266 | 2026-11-21 |
| GECK Wiki, CrippleLimb | https://geckwiki.com/index.php?title=CrippleLimb&oldid=36098 | 2026-11-21 |
| GECK Wiki, IsLimbCrippled | https://geckwiki.com/index.php?title=IsLimbCrippled&oldid=34982 | 2026-11-21 |
| GECK Wiki, GetCrippledLimbsAsBitMask | https://geckwiki.com/index.php?title=GetCrippledLimbsAsBitMask&oldid=27381 | 2026-11-21 |
| fopdoc, DEHY | https://tes5edit.github.io/fopdoc/FalloutNV/Records/DEHY.html | read 2026-12-24 |
| GECK Wiki, GetHardcoreStageThreshold | https://geckwiki.com/index.php?title=GetHardcoreStageThreshold&oldid=41232 | 2026-11-21 |
| GECK Wiki, GetHardcoreStageEffect | https://geckwiki.com/index.php?title=GetHardcoreStageEffect&oldid=41231 | 2026-11-21 |
| GECK Wiki, GetHardcoreTracking | https://geckwiki.com/index.php?title=GetHardcoreTracking&oldid=41235 | 2026-11-21 |
| GECK Wiki, GetActorValueModifier | https://geckwiki.com/index.php?title=GetActorValueModifier&oldid=29341 | 2026-11-21 |
| GECK Wiki, DamageActorValueAlt | https://geckwiki.com/index.php?title=DamageActorValueAlt&oldid=30612 | 2026-11-21 |
| GECK Wiki, RestoreActorValueAlt | https://geckwiki.com/index.php?title=RestoreActorValueAlt&oldid=30610 | 2026-11-21 |
| GECK Wiki, GetActorValueDamage | https://geckwiki.com/index.php?title=GetActorValueDamage&oldid=29487 | 2026-11-21 |
| GECK Wiki, ForceActorValueAlt | https://geckwiki.com/index.php?title=ForceActorValueAlt&oldid=30613 | 2026-11-21 |
| GECK Wiki, SetActorValueAlt | https://geckwiki.com/index.php?title=SetActorValueAlt&oldid=30609 | 2026-11-21 |
| GECK Wiki, ModBaseActorValue | https://geckwiki.com/index.php?title=ModBaseActorValue&oldid=31161 | 2026-11-21 |
| GECK Wiki, GetThresholdedActorValue | https://geckwiki.com/index.php?title=GetThresholdedActorValue&oldid=30352 | 2026-11-21 |
| GECK Wiki, SetSpeedMult | https://geckwiki.com/index.php?title=SetSpeedMult&oldid=22297 | 2026-11-21 |
| GECK Wiki, GetEncumbranceRate | https://geckwiki.com/index.php?title=GetEncumbranceRate&oldid=29434 | 2026-11-21 |
| GECK Wiki, Settings | https://geckwiki.com/index.php?title=Settings&oldid=34339 | 2026-11-21 |
| GECK Wiki, GetNthEffectTraitNumeric | https://geckwiki.com/index.php?title=GetNthEffectTraitNumeric&oldid=20057 | 2026-11-21 |
| GECK Wiki, GetTempEffects | https://geckwiki.com/index.php?title=GetTempEffects&oldid=20872 | 2026-11-21 |
| GECK Wiki, GetActiveEffectsInfo | https://geckwiki.com/index.php?title=GetActiveEffectsInfo&oldid=38201 | 2026-11-21 |
| GECK Wiki, GetBaseEffectArchetype | https://geckwiki.com/index.php?title=GetBaseEffectArchetype&oldid=20049 | 2026-11-21 |
| GECK Wiki, GetBaseEffectAV | https://geckwiki.com/index.php?title=GetBaseEffectAV&oldid=20972 | 2026-11-21 |
| fopdoc, MGEF | https://tes5edit.github.io/fopdoc/FalloutNV/Records/MGEF.html | read 2026-12-24 |
| GECK Wiki, GetBaseEffectFlag | https://geckwiki.com/index.php?title=GetBaseEffectFlag&oldid=31582 | 2026-11-21 |
| GECK Wiki, GetActorEffectType | https://geckwiki.com/index.php?title=GetActorEffectType&oldid=22569 | 2026-11-21 |
| GECK Wiki, ITR:OnEffectApplied | https://geckwiki.com/index.php?title=ITR:OnEffectApplied&oldid=40979 | 2026-11-21 |
| fopdoc, PERK | https://tes5edit.github.io/fopdoc/FalloutNV/Records/PERK.html | read 2026-12-24 |
| GECK Wiki, GetNthPerkEntryFunction | https://geckwiki.com/index.php?title=GetNthPerkEntryFunction&oldid=29914 | 2026-11-21 |
| GECK Wiki, GetPerkModifier | https://geckwiki.com/index.php?title=GetPerkModifier&oldid=29952 | 2026-11-21 |
| GECK Wiki, HasPerkRank | https://geckwiki.com/index.php?title=HasPerkRank&oldid=34315 | 2026-11-21 |
| GECK Wiki, GetAltPerkRank | https://geckwiki.com/index.php?title=GetAltPerkRank&oldid=34033 | 2026-11-21 |
| GECK Wiki, GetPerkConditions | https://geckwiki.com/index.php?title=GetPerkConditions&oldid=40270 | 2026-11-21 |

## Claims

**Which values there are**

### C1

- claim: Seven primary statistics exist: Strength, Perception, Endurance, Charisma, Intelligence, Agility and Luck. Each actor has a base value for each of them in its record, on a scale of 0 to 10.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html (read 2026-12-24); the record page gives one unsigned byte per statistic
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An NPC_ record in the data files without the seven bytes, or with a value above 10 that the original shows as it stands.

### C2

- claim: Thirteen skills are in use in New Vegas: Barter, Energy Weapons, Explosives, Guns, Lockpick, Medicine, Melee Weapons, Repair, Science, Sneak, Speech, Survival and Unarmed. They are on a scale of 0 to 100 and are read as a percentage. Big Guns of Fallout 3 still exists and still works, but nothing uses it. Guns took the place of Small Guns, and Survival the place of Throwing.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A fourteenth skill in the original's own list of skills, or a skill that a script cannot raise above 0.

### C3

- claim: Luck helps every skill. Each skill also has one statistic of its own: Perception for Energy Weapons, Explosives and Lockpick; Endurance for Survival, Unarmed and Big Guns; Charisma for Barter and Speech; Intelligence for Medicine, Repair and Science; Agility for Guns and Sneak; Strength for Melee Weapons.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A skill of the player that does not move when its statistic here is changed, or that moves when another one than this and Luck is changed.

### C4

- claim: The derived values depend on the statistics as follows: Strength on carry weight and melee damage; Endurance on health, the healing rate, and the resistances to poison and radiation; Agility on action points; Luck on the critical chance. In New Vegas Agility also changes how fast a weapon is reloaded, drawn and put away. Intelligence decides the skill points of a level.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change of one of these statistics that leaves the value named with it as it was.

### C5

- claim: Every actor value has a number from 0 to 76. The saved pages name these: 1 Confidence, 5 Strength, 8 Charisma, 10 Agility, 16 Health, 25 to 31 the conditions of the limbs, 34 Energy Weapons and 41 Guns.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetChallengeForm1&oldid=24614
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetActorValueName&oldid=32352 (saved 2026-11-21), https://geckwiki.com/index.php?title=ModActorValueAlt&oldid=30611 (saved 2026-11-21), https://geckwiki.com/index.php?title=How_to_use_the_Add_Actor_Value_Mult_entry_point&oldid=34730 (saved 2026-11-21), https://geckwiki.com/index.php?title=SetOnActorValueChangeEventHandler&oldid=39784 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetPerkEligibility&oldid=40266 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function GetActorValueName gives another name for one of these numbers, or a name for 77.

### C6

- claim: Ten values, Variable01 to Variable10, have no meaning for the game itself. Scripts and package conditions use them as counters on an actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A rule of the game that changes when one of them is set and no script or condition reads it.

**Limbs and states**

### C7

- claim: Seven values hold the condition of the parts of the body, each with a base of 100: 25 head (Perception Condition), 26 torso (Endurance Condition), 27 left arm and 28 right arm (Left and Right Attack Condition), 29 left leg and 30 right leg (Left and Right Mobility Condition), 31 brain (Brain Condition).
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CrippleLimb&oldid=36098 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetActorValueName&oldid=32352 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A limb of a person whose condition at full health is not 100, or one of these numbers that names another part.

### C8

- claim: A limb is crippled when its condition is at or below 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsLimbCrippled&oldid=34982
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetCrippledLimbsAsBitMask&oldid=27381 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A limb with a condition above 0 that the original treats as crippled, or one at 0 that it does not.

### C9

- claim: An actor whose Brain Condition reaches 0 becomes frenzied: it no longer looks at factions and attacks everyone.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor of a friendly faction whose Brain Condition is set to 0 and who stays peaceful.

### C10

- claim: An actor with a value other than 0 in Ignore Crippled Limbs walks, moves and aims as if no limb were crippled.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor with this value set who limps, or whose spread grows, after a leg or an arm is crippled.

### C11

- claim: These values are switches, on when they are not 0: Paralysis, Invisibility, Water Breathing, Night Eye, Bloody Mess and Turbo. Chameleon is a percentage of invisibility.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor whose Paralysis is 1 and who still moves.

### C12

- claim: Hardcore mode uses four values that build up: radiation, dehydration, hunger and sleep deprivation. For each need there are records of its stages, and a stage is a threshold and one actor effect. The pages do not say whether the stage begins at the threshold or above it, nor whether a higher stage replaces the effect of a lower one.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/DEHY.html (read 2026-12-24), https://geckwiki.com/index.php?title=GetHardcoreStageThreshold&oldid=41232 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetHardcoreStageEffect&oldid=41231 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetHardcoreTracking&oldid=41235 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stage record that holds no threshold or no effect, or a need whose effect starts at another value than the threshold in its record.

**The base value and what stands on it**

### C13

- claim: The base value of a derived value is worked out from the statistics. Some derived values also have a field in the record of the actor, and then the number in the field is added to the result.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html (read 2026-12-24); the first page says that the number typed in the editor is added to the derived one; the record page has the field for base health
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two actors with the same statistics and level and another number in the health field, whose base health does not differ by the difference of the fields.

### C14

- claim: Setting the base value of an actor value that has no field in the editor changes nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that sets the base of such a value and then reads the new number back.

### C15

- claim: On top of the base value stand three modifiers: a permanent one, a temporary one, and damage. Effects that act on the actor make up the permanent and the temporary modifier.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorValueModifier&oldid=29341
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=DamageActorValueAlt&oldid=30612 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change of an actor value by a running effect that none of the three modifiers shows.

### C16

- claim: The damage modifier is 0 or below 0. Damaging an actor value lowers it, and restoring raises it, up to 0 at most.
- tag: documented
- source: https://geckwiki.com/index.php?title=DamageActorValueAlt&oldid=30612
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RestoreActorValueAlt&oldid=30610 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetActorValueDamage&oldid=29487 (saved 2026-11-21); the third page returns the same number as a positive one
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor value that stands above its value without damage after a restore of more than the damage taken.

### C17

- claim: The value that a script and a rule read is the sum of the base value, the permanent modifier, the temporary modifier and the damage modifier, in floating point, before a limit is applied.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-value-sum-and-functions](../observations/actor-value-sum-and-functions.md)
- tried: rung 1: the pages of the functions on actor values name the four parts and give one example with a base value and damage; none says that nothing else goes in
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A reading of the four parts and of the current value of one actor value in which the sum differs by more than 0.01.

### C18

- claim: The points that a skill book gives are not applied as an effect. The function that returns the modifiers of an actor value leaves them out. The page does not say which part of the value holds them.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorValueModifier&oldid=29341
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A permanent modifier of a skill, read before and after a skill book, that goes up by the points of the book.

### C19

- claim: Actor values are floating point numbers. A script event about a change gets them rounded to a whole number unless it asks for the full number; the page does not say in which direction.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnActorValueChangeEventHandler&oldid=39784
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetActorValueDamage&oldid=29487 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A damage of 0.5 that leaves an actor value as it was.

**What the script functions change**

### C20

- claim: Set changes the base value. Force makes the current value the number that was given. Mod adds to the current value for good, and the number may be below 0. Damage and restore touch the damage modifier alone.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForceActorValueAlt&oldid=30613
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetActorValueAlt&oldid=30609 (saved 2026-11-21), https://geckwiki.com/index.php?title=ModActorValueAlt&oldid=30611 (saved 2026-11-21), https://geckwiki.com/index.php?title=ModBaseActorValue&oldid=31161 (saved 2026-11-21), https://geckwiki.com/index.php?title=DamageActorValueAlt&oldid=30612 (saved 2026-11-21); the pages describe variants that take a number in place of a name, and say what the original functions do
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A Force that changes the base value, or a Set after which the damage modifier is another one than before.

### C21

- claim: Force and Mod reach their result through the permanent modifier: Force sets it so that the sum gives the wanted number, and Mod adds to it.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-value-sum-and-functions](../observations/actor-value-sum-and-functions.md)
- tried: rung 1: the pages say what comes out and not which part holds it
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A Force or a Mod after which the permanent modifier is unchanged and the current value is not.

### C22

- claim: No event comes when the load of an actor changes. An event about Inventory Weight can come only after something has read the value.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnActorValueChangeEventHandler&oldid=39784
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An event about a change of Inventory Weight when an item is picked up and nobody has read the value.

### C23

- claim: A skill that rises because its statistic rose does not count as a change of that skill: no event is sent for it. An event is sent when the skill itself is raised.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnActorValueChangeEventHandler&oldid=39784
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An event about Guns after a script raises Agility and nothing else.

**Limits**

### C24

- claim: Actor values have a lowest and a highest value, for example 0 and 100 for Barter. The stored number can lie outside. Rules of the game, such as the one for detection, use the number cut to these limits.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetThresholdedActorValue&oldid=30352
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A Sneak skill of 150 with which the player is seen from a shorter distance than with 100, everything else equal.

### C25

- claim: The lowest value of Charisma that a rule uses is 1, and the highest is 10. The list of statistics has 0 as the lower end of the scale (C1).
- tag: documented
- source: https://geckwiki.com/index.php?title=GetThresholdedActorValue&oldid=30352
- method: read; page saved 2026-11-21; the request [actor-value-limits](../observations/actor-value-limits.md) settles the lower end
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A Charisma forced to 0 for which the function that cuts a value returns 0.

### C26

- claim: Critical Chance and the resistances (damage, electricity, EMP, energy, fire, frost, poison, radiation) are percentages on a scale of 0 to 100. The game works with the resistances to electricity, EMP, energy and frost, but nothing in the original uses them.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A resistance of 50 against fire that takes away another part of the damage than half.

### C27

- claim: Below 0 the two protections differ. A negative Damage Resistance adds damage to a hit, so 0 is not its lowest value there. A negative Damage Threshold adds none and counts as 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A target with a Damage Threshold of -10 that loses more health than one with 0.

**Values that change something on their own**

### C28

- claim: Speed Mult is divided by 100. For a person it multiplies the base speed (the setting fMoveBaseSpeed) before the load is taken into account; for a creature it changes the speed of the animation. It does not change how fast an actor reloads or attacks. A value below 0 stops the actor; for exactly 0 the page gives nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetSpeedMult&oldid=22297 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person with a Speed Mult of 200 who does not walk about twice as far in the same time as with 100.

### C29

- claim: An actor carries too much when Inventory Weight is greater than Carry Weight.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21; another page gives another bound, see the next claim
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A player with a load above the limit who can still run.

### C30

- claim: By another page the player carries too much only when the load is above 100.66 percent of the limit.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEncumbranceRate&oldid=29434
- method: read; page saved 2026-11-21; it contradicts the claim before this one for a load between 100 and 100.66 percent; the request [actor-value-carry-limit](../observations/actor-value-carry-limit.md) settles it
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A player at 100.3 percent who cannot run.

### C31

- claim: Fatigue is what knocks an actor unconscious. In New Vegas some weapons do fatigue damage, and that damage heals by itself, 1 point in a second.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor with 20 points of fatigue damage who needs much less or more than 20 seconds to lose it.

### C32

- claim: Heal Rate is the health that comes back in one hour.
- tag: documented
- source: https://geckwiki.com/index.php?title=Stats_List&oldid=35783
- method: read; page saved 2026-11-21; the page does not say which of the two hours it means
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor with a Heal Rate of 10 who gains 10 points neither in an hour of game time nor in an hour of the player's clock.

### C33

- claim: Settings hold the numbers of the formulas. Action points: fAVDActionPointsBase and fAVDActionPointsMult. Carry weight: fAVDCarryWeightsBase and fAVDCarryWeightMult. Health of the player: fAVDHealthEnduranceMult and fAVDHealthLevelMult; of others: fAVDNPCHealthEnduranceMult, fAVDNPCHealthLevelMult and fAVDNPCHealthEnduranceOffset, which the page does not explain. Skills: fAVDSkillPrimaryBonusMult, fAVDSkillLuckBonusMult, fAVDTagSkillBonus, and a base for each skill of Fallout 3, for example fAVDSkillBarterBase and fAVDSkillSmallGunsBase. Critical chance: fAVDCritLuckBase and fAVDCritLuckMult. Melee damage: fAVDMeleeDamageStrengthMult and fAVDMeleeDamageStrengthOffset; unarmed damage: fAVDUnarmedDamageBase and fAVDUnarmedDamageMult. The page names no base for the health of the player, no setting for the healing rate and for the resistances to poison and radiation, and none for Survival.
- tag: documented
- source: https://geckwiki.com/index.php?title=Settings&oldid=34339
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change of one of these settings that leaves its value as it was.

### C34

- claim: Each of these formulas is linear: a base, plus the statistic times a factor; health adds the level times a factor, and a skill adds Luck times a factor and the bonus of a tagged skill. Only the part of Luck in a skill is rounded, and it is rounded up.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-value-derived-formulas](../observations/actor-value-derived-formulas.md)
- tried: rung 1: the page on settings names a base and a factor per value; the pages with the formulas are not saved
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A series of readings with the statistic from 1 to 10 whose steps are not equal. Luck in a skill is the exception: at a factor of 0.5 its steps are 0 and 1 in turn.

**Effects and perks**

### C35

- claim: An effect in a list of effects has a magnitude, an area, a duration in seconds and a range (0 self, 1 touch, 2 target). A temporary effect that runs also has the time that is left and the actor who caused it. The time left is never more than the duration.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNthEffectTraitNumeric&oldid=20057
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetTempEffects&oldid=20872 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetActiveEffectsInfo&oldid=38201 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A running effect with more time left than its duration.

### C36

- claim: The base effect says what an effect does by its archetype. The archetype Value Modifier names one actor value. Others act in their own way, among them Script, Paralysis, Invisibility, Cure Addiction, Cure Poison, Concussion, Limb Condition and Turbo.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseEffectArchetype&oldid=20049
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetBaseEffectAV&oldid=20972 (saved 2026-11-21), https://tes5edit.github.io/fopdoc/FalloutNV/Records/MGEF.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A base effect of the archetype Value Modifier in the data files that names no actor value and still changes one.

### C37

- claim: A base effect carries flags. Those that matter for a value are Hostile (0), Recover (1), Detrimental (2), No Duration (7) and No Magnitude (8), by the number of the bit.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseEffectFlag&oldid=31582
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/MGEF.html (read 2026-12-24); the pages give the names of the flags alone
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A base effect in the data files that takes health away and has the bit 2 clear.

### C38

- claim: Detrimental turns the sign, so the magnitude is taken off the value. With Recover the change stands in the temporary modifier and goes away when the effect ends. Without Recover the magnitude is applied once for each second of the duration, as damage or as a restore, and stays.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-value-effect-end](../observations/actor-value-effect-end.md)
- tried: rung 1: the two pages on base effects name the flags and do not say what they do
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An effect with Recover whose change stays after its end, or one without Recover whose change goes away.

### C39

- claim: An actor effect is one of these kinds: actor effect (0), disease (1), ability (4), poison (5) or addiction (10). Powers (2 and 3) are not used. An effect that is resisted, reflected or absorbed is not applied at all. The pages do not say whether a resistance of 50 percent halves an effect or stops it half of the time.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorEffectType&oldid=22569
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ITR:OnEffectApplied&oldid=40979 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record of the kind 2 or 3 in the data files of the game, or an event about an effect that was resisted.

### C40

- claim: A perk is a list of entries, and each entry does one of three things: it sets a stage of a quest, it gives an ability, or it changes a number at an entry point. An entry point is a place in a rule where the game asks the perks for a correction, such as weapon damage (0), the critical chance (1), the gun spread (34) or the carry weight (22). There are 74, numbered from 0 to 73.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/PERK.html
- method: read 2026-12-24; also read https://geckwiki.com/index.php?title=GetNthPerkEntryFunction&oldid=29914 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An entry in the data files with a kind other than 0, 1 and 2, or with an entry point above 73.

### C41

- claim: At an entry point a perk starts from the number the rule has at that moment. An entry can add to it, multiply it, or set it. The conditions of an entry are tested on the owner of the perk, and for some entry points also on a weapon, a target, an attacker or an item.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPerkModifier&oldid=29952
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/PERK.html (read 2026-12-24); the page has an example of each of the three; the one for setting turns a feature on from 0
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An entry whose condition on the weapon fails and that still changes the number.

### C42

- claim: Only the player has perks, and the followers of the player use a second list that the player also holds.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPerkModifier&oldid=29952
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=HasPerkRank&oldid=34315 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetAltPerkRank&oldid=34033 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stranger who is not a follower and for whom an entry of a perk changes a number.

### C43

- claim: The operation that adds an actor value times a factor is broken in the original. It takes the factor as the number of an actor value, and the number of the named actor value as the factor. A factor that is not a whole number of an actor value makes the entry do nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=How_to_use_the_Add_Actor_Value_Mult_entry_point&oldid=34730
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/PERK.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An entry with Charisma (8) and a factor of 10 that adds ten times the Charisma of the owner, and not eight times the Agility (10).

### C44

- claim: The menu for a new level never offers a perk with a lowest level of 0. The conditions of the perk itself decide whether it can be taken; the conditions of its entries decide only when an entry works.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPerkConditions&oldid=40270
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetPerkEligibility&oldid=40266 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A perk with a lowest level of 0 in the menu for a new level.

## Open questions

- The formulas of the derived values and of the skills. The pages Derived Statistics, Derived Skill Settings and the pages of the single settings are not saved. Request: [actor-value-derived-formulas](../observations/actor-value-derived-formulas.md).
- The lower limit of a primary statistic: 0 by C1, 1 by C25. Request: [actor-value-limits](../observations/actor-value-limits.md).
- The load at which the player carries too much (C29 and C30). Request: [actor-value-carry-limit](../observations/actor-value-carry-limit.md).
- Which rules use the cut value. The page of the function names the rule for detection as an example.
- The order in which two perks work at the same entry point, when one adds and the other multiplies. The record holds a priority and a rank for each entry; no saved page says how they are used.
- What the values 0, 2 and 3 and the other numbers up to 76 are. The page Actor Value Codes is not saved.
- At which value of Fatigue an actor falls and gets up again. The settings page names fMinimumFatigue and does not explain it.
- What the edge values do: a Brain Condition below 0, a Speed Mult of exactly 0, an effect with a duration of 0 or a part of a second, and whether the first second of an effect counts at its start or at its end. The last is part of the request [actor-value-effect-end](../observations/actor-value-effect-end.md).
- Whether effects of the same base effect add up or replace each other. No saved page says it.
