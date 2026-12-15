---
topic: jip-actors-4
system: script
status: draft
---

# JIP LN NVSE script functions: actors, part 4: perks, status checks, service flags, aggro and base values

## Scope

The fourth part of the plugin's actor functions in register order: the perk modifier and perk rank, power armour use, radiation, service flags, state checks (attacking, fleeing, in air, in water, in combat with), scoped and silenced weapons, effect targeting, the companion wheel, templates, aggro radius, changing base values and moving away from a reference. The remaining actor functions (setters, events, idles, pushing) are in the next part.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetPerkModifier | https://geckwiki.com/index.php?title=GetPerkModifier | 2026-11-21 |
| GECK Wiki, HasPerkRank | https://geckwiki.com/index.php?title=HasPerkRank | 2026-11-21 |
| GECK Wiki, GetPCCanUsePowerArmor | https://geckwiki.com/index.php?title=GetPCCanUsePowerArmor | 2026-11-21 |
| GECK Wiki, GetRadiationLevelAlt | https://geckwiki.com/index.php?title=GetRadiationLevelAlt | 2026-11-21 |
| GECK Wiki, GetWaterImmersionPerc | https://geckwiki.com/index.php?title=GetWaterImmersionPerc | 2026-11-21 |
| GECK Wiki, IsInAir | https://geckwiki.com/index.php?title=IsInAir | 2026-11-21 |
| GECK Wiki, IsInWater | https://geckwiki.com/index.php?title=IsInWater | 2026-11-21 |
| GECK Wiki, IsAttacking | https://geckwiki.com/index.php?title=IsAttacking | 2026-11-21 |
| GECK Wiki, IsFleeing | https://geckwiki.com/index.php?title=IsFleeing | 2026-11-21 |
| GECK Wiki, IsInCombatWith | https://geckwiki.com/index.php?title=IsInCombatWith | 2026-11-21 |
| GECK Wiki, GetPlayedIdle | https://geckwiki.com/index.php?title=GetPlayedIdle | 2026-11-21 |
| GECK Wiki, IsIdlePlayingEx | https://geckwiki.com/index.php?title=IsIdlePlayingEx | 2026-11-21 |
| GECK Wiki, GetTargetUnreachable | https://geckwiki.com/index.php?title=GetTargetUnreachable | 2026-11-21 |
| GECK Wiki, MoveAwayFrom | https://geckwiki.com/index.php?title=MoveAwayFrom | 2026-11-21 |
| GECK Wiki, IsEquippedWeaponScoped | https://geckwiki.com/index.php?title=IsEquippedWeaponScoped | 2026-11-21 |
| GECK Wiki, IsEquippedWeaponSilenced | https://geckwiki.com/index.php?title=IsEquippedWeaponSilenced | 2026-11-21 |
| GECK Wiki, EquippedWeaponHasModType | https://geckwiki.com/index.php?title=EquippedWeaponHasModType | 2026-11-21 |
| GECK Wiki, IsRaceInList | https://geckwiki.com/index.php?title=IsRaceInList | 2026-11-21 |
| GECK Wiki, IsSpellTargetAlt | https://geckwiki.com/index.php?title=IsSpellTargetAlt | 2026-11-21 |
| GECK Wiki, IsSpellTargetList | https://geckwiki.com/index.php?title=IsSpellTargetList | 2026-11-21 |
| GECK Wiki, GetTeammates | https://geckwiki.com/index.php?title=GetTeammates | 2026-11-21 |
| GECK Wiki, GetWheelDisabled | https://geckwiki.com/index.php?title=GetWheelDisabled | 2026-11-21 |
| GECK Wiki, GetActorValueModifier | https://geckwiki.com/index.php?title=GetActorValueModifier | 2026-11-21 |
| GECK Wiki, GetServiceFlag | https://geckwiki.com/index.php?title=GetServiceFlag | 2026-11-21 |
| GECK Wiki, GetSkeletonModel | https://geckwiki.com/index.php?title=GetSkeletonModel | 2026-11-21 |
| GECK Wiki, LNGetAggroRadius | https://geckwiki.com/index.php?title=LNGetAggroRadius | 2026-11-21 |
| GECK Wiki, LNSetAggroRadius | https://geckwiki.com/index.php?title=LNSetAggroRadius | 2026-11-21 |
| GECK Wiki, LNSetActorTemplate | https://geckwiki.com/index.php?title=LNSetActorTemplate | 2026-11-21 |
| GECK Wiki, ModBaseActorValue | https://geckwiki.com/index.php?title=ModBaseActorValue | 2026-11-21 |

## Claims

**Perks and power armour**

### C1

- claim: `GetPerkModifier` is called on an actor and takes entryFunction (integer), baseValue (float), form1 and form2. It returns a float: baseValue as changed by those active perk effects of the calling actor that use the given entry function and whose conditions hold. The owner conditions of a perk entry are tested against the caller. Entry functions with further condition tabs test those against form1 and form2; the page lists, per entry function number, which things they stand for (a weapon, a target, an attacker, an item, in that role), and tells the script to pass some reference even where it would not change the outcome. The right baseValue differs per entry function, which the page shows with three cases: for 10 (skill points gained) the number of points before perks; for 34 (gun spread, weapon as form1) a starting factor of 1, or better the real spread worked out first; for 28 (a switch that perks turn on) 0. On NPCs the function is useless, the page says, since perks sit on the player; active companions are the exception, and for them the answer follows the perks the player holds for companions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPerkModifier
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A perk entry that applies to the owner is not included in the result.

### C2

- claim: `HasPerkRank` takes perk and forTeammates, optional, and returns the rank of the perk on the actor, 0 when it has none. On the player, a non-zero forTeammates returns the rank the player's teammates have. On any other actor it works properly only when the optional plugin feature for NPC perks is switched on in the plugin's INI file. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=HasPerkRank
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the feature off, an NPC with the perk returns its rank.

### C3

- claim: `GetPCCanUsePowerArmor` takes nothing and returns whether the player can equip power armour. Per its page the training perk is only a display stand-in: the power armour right is set from a stage of a quest of the game itself. A JohnnyGuitar release, 5.24, makes it usable as a condition. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPCCanUsePowerArmor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function returns 0 for a player who equips power armour.

**World and body state**

### C4

- claim: `GetRadiationLevelAlt` returns the radiation at the actor's position in rads per second; unlike the plain command, it works for any NPC and in conditions. `GetWaterImmersionPerc` returns a float from 0 to 1 for how much of the body is in water; above 0.875 means the actor is diving and holding its breath. It works in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRadiationLevelAlt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetWaterImmersionPerc (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The immersion of a swimmer who dives reads below 0.875 while holding breath.

### C5

- claim: `IsInAir` (version 36.00) returns whether the actor is off solid ground. `IsInWater` returns 1 when the actor is at least partly submerged, wading, swimming or diving; it does not work on objects or dead actors. Both work in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsInAir
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsInWater (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `IsInWater` returns 1 for a dead actor in water.

### C6

- claim: The page of `IsInWater` lists as a bug that the function gives no usable answer for a reference that is not an actor, nor for a dead actor. Whether a rebuild repeats this is open.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsInWater
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The function answers correctly for a dead actor in water.
- engine: do not reproduce: the fixed behaviour is the target

**Actions**

### C7

- claim: `IsAttacking` returns 1 while the actor is attacking another actor. `IsFleeing` returns 1 when the actor flees from combat or runs a flee package. `IsInCombatWith` takes target and returns 1 when the actor fights that reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsAttacking
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsFleeing (saved 2026-11-21), https://geckwiki.com/index.php?title=IsInCombatWith (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A fleeing actor returns 0 for the flee check.

### C8

- claim: `GetPlayedIdle` returns the idle animation now playing on the actor; `IsIdlePlayingEx` takes idleAnim and returns 1 when that idle plays on it, in scripts and in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPlayedIdle
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsIdlePlayingEx (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The two disagree for a playing idle.

### C9

- claim: `GetTargetUnreachable` returns 1 when the actor is stuck and cannot find a path to the target of its AI package.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTargetUnreachable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stuck actor returns 0.

### C10

- claim: `MoveAwayFrom` is called on an actor and takes target (reference), maxDistance (float, in game units) and flags (integer, optional). The actor is made to walk off from the target to a reachable spot no farther than maxDistance. The flags are 1 for running all the way, 2 for sneaking all the way and 3 for both.
- tag: documented
- source: https://geckwiki.com/index.php?title=MoveAwayFrom
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The actor moves toward the target.

**Weapon checks**

### C11

- claim: `IsEquippedWeaponScoped` and `IsEquippedWeaponSilenced` are called on an actor and return 0 when the equipped weapon has no scope or silencer, 1 when it has one by default and 2 when one is attached as a weapon mod. Both work in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsEquippedWeaponScoped
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsEquippedWeaponSilenced (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon with a scope mod returns 1.

### C12

- claim: `EquippedWeaponHasModType` (version 56.08) is called on an actor and takes modType, 1 to 16, and returns 1 when the equipped weapon has an attached weapon mod of that effect type. The page lists the types as 1 increase damage, 2 increase clip size, 3 decrease spread, 4 decrease weight, 5 regenerate ammo by shots, 6 regenerate ammo by seconds, 7 decrease equip time, 8 increase rate of fire, 9 increase projectile speed, 10 increase maximum condition, 11 silencer, 12 split beam, 13 VATS bonus, 14 increase zoom (scope) and 16 suppressor; 15 is not listed. It may serve as a condition where that applies.
- tag: documented
- source: https://geckwiki.com/index.php?title=EquippedWeaponHasModType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon with a silencer mod returns 0 for type 11.

**Races, effects and the companion wheel**

### C13

- claim: `IsRaceInList` takes formList and returns 1 when the actor's race is in it; it came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsRaceInList
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A race on the list returns 0.

### C14

- claim: `IsSpellTargetAlt` takes effectForm, an actor effect, object effect or ingestible, and returns 1 when the reference is under it now. The page calls it a version of the plain command that works reliably. It works in conditions. `IsSpellTargetList` takes effectList, a form list, and returns 1 when the actor is under any of the effects of the list.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsSpellTargetAlt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsSpellTargetList (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The list function returns 0 for an actor under a listed ingestible.

### C15

- claim: `GetTeammates` takes nothing and returns an array of the actors currently marked as the player's teammates. `GetWheelDisabled` is called on a reference, in scripts only, and returns 1 or 0. It reads back a mark that this plugin keeps per actor and that `SetWheelDisabled` writes: 1 when the mark is on, which stops the companion wheel from opening for that actor. A caller that is no actor gives 0. The answer says nothing about being a teammate.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTeammates
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetWheelDisabled (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The wheel function returns 1 for a teammate whose wheel was never disabled.

### C16

- claim: `GetActorValueModifier`, short form `GetAVMod`, is called on an actor and takes actorValue and typeFilter (integer, optional). It returns as a float how far the effects now on the actor, whatever their kind, shift that actor value in sum. typeFilter 1 counts the permanent share alone, 2 the temporary share alone, 3 (the default) both. Skill books are the stated gap: what they give does not arrive through effects, so the function does not see it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorValueModifier
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A skill book's permanent gain appears in the result with filter 1.

**Base data**

### C17

- claim: `GetServiceFlag` takes NPC and flagID and returns 1 when that service flag is set on the NPC form. The flags are 1 weapons, 2 armour, 4 alcohol, 8 books, 16 food, 32 chems, 64 stimpacks, 1024 miscellaneous items and 131072 repair. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetServiceFlag
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Flag 131072 reports on the sale of armour.

### C18

- claim: `GetSkeletonModel` takes actorBase and returns the skeleton model path of an NPC or creature as a string.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSkeletonModel
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns the body model.

### C19

- claim: `LNGetAggroRadius` takes actorBase and returns the aggro radius as an integer; `LNSetAggroRadius` takes aggroRadius and actorBase and sets it. `LNSetActorTemplate` takes actorTemplate and actorBase and sets the template of an actor base. All three work on an NPC or creature form or on a reference, and came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=LNGetAggroRadius
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=LNSetAggroRadius (saved 2026-11-21), https://geckwiki.com/index.php?title=LNSetActorTemplate (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting 500 the getter returns another number.

### C20

- claim: `ModBaseActorValue`, short form `ModBaseAV`, takes actorValue, modifier (float, positive or negative) and actorBase. It changes the base value of the stat, not the current one as the plain modify command does, and the change applies to all instances of that base form.
- tag: documented
- source: https://geckwiki.com/index.php?title=ModBaseActorValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The change appears on one placed actor and not on another of the same base form.

**Compatibility notes**

### C21

- claim: The service flag numbers on the page of `GetServiceFlag` are single bits. The highest, 131072, is the bit with index 17, so a flag value does not fit in 16 bits. The page names no flag between 64 and 1024, nor between 1024 and 131072.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetServiceFlag
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page lists a service flag above 131072.

## Open questions

- What the optional argument of `HasPerkRank` does beyond the page's remark on the command extender, and whether the NPC perk feature is on by default.
- The rest of the explanation on the page of `GetPerkModifier` about how the base value is read for different entry functions.
- Whether `GetServiceFlag` accepts several flags added together.
- The opcodes of these functions. The reference pages state none.
