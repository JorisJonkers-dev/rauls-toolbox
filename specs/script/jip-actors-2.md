---
topic: jip-actors-2
system: script
status: draft
---

# JIP LN NVSE script functions: actors, part 2: velocity, perks, combat information, creature data, detection and dropped weapons

## Scope

The second part of the plugin's actor functions in register order: speed of movement, voice types, all perks of an actor, whether a hit got through armour, base values of actor bases (karma, faction rank, combat style, death item, creature data), who an actor fights or detects, the current AI package, ammunition in the equipped weapon and weapons dropped by an actor.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetActorVelocity | https://geckwiki.com/index.php?title=GetActorVelocity | 2026-11-21 |
| GECK Wiki, GetActorVelocityAlt | https://geckwiki.com/index.php?title=GetActorVelocityAlt | 2026-11-21 |
| GECK Wiki, GetActorVoiceType | https://geckwiki.com/index.php?title=GetActorVoiceType | 2026-11-21 |
| GECK Wiki, GetAllPerks | https://geckwiki.com/index.php?title=GetAllPerks | 2026-11-21 |
| GECK Wiki, GetArmourPenetrated | https://geckwiki.com/index.php?title=GetArmourPenetrated | 2026-11-21 |
| GECK Wiki, GetBaseActorValueAlt | https://geckwiki.com/index.php?title=GetBaseActorValueAlt | 2026-11-21 |
| GECK Wiki, GetBaseFactionRank | https://geckwiki.com/index.php?title=GetBaseFactionRank | 2026-11-21 |
| GECK Wiki, GetBaseKarma | https://geckwiki.com/index.php?title=GetBaseKarma | 2026-11-21 |
| GECK Wiki, GetCombatStyle | https://geckwiki.com/index.php?title=GetCombatStyle | 2026-11-21 |
| GECK Wiki, GetDeathItem | https://geckwiki.com/index.php?title=GetDeathItem | 2026-11-21 |
| GECK Wiki, GetCreatureDamage | https://geckwiki.com/index.php?title=GetCreatureDamage | 2026-11-21 |
| GECK Wiki, GetCreatureReach | https://geckwiki.com/index.php?title=GetCreatureReach | 2026-11-21 |
| GECK Wiki, GetCreatureModels | https://geckwiki.com/index.php?title=GetCreatureModels | 2026-11-21 |
| GECK Wiki, GetCreatureSoundsTemplate | https://geckwiki.com/index.php?title=GetCreatureSoundsTemplate | 2026-11-21 |
| GECK Wiki, GetCreatureWeaponList | https://geckwiki.com/index.php?title=GetCreatureWeaponList | 2026-11-21 |
| GECK Wiki, GetCreatureType | https://geckwiki.com/index.php?title=GetCreatureType | 2026-11-21 |
| GECK Wiki, GetCombatAllies | https://geckwiki.com/index.php?title=GetCombatAllies | 2026-11-21 |
| GECK Wiki, GetCombatTargets | https://geckwiki.com/index.php?title=GetCombatTargets | 2026-11-21 |
| GECK Wiki, GetCombatDisabled | https://geckwiki.com/index.php?title=GetCombatDisabled | 2026-11-21 |
| GECK Wiki, GetCurrentStablePackage | https://geckwiki.com/index.php?title=GetCurrentStablePackage | 2026-11-21 |
| GECK Wiki, GetDetectedActors | https://geckwiki.com/index.php?title=GetDetectedActors | 2026-11-21 |
| GECK Wiki, GetDetectingActors | https://geckwiki.com/index.php?title=GetDetectingActors | 2026-11-21 |
| GECK Wiki, GetDetectionValue | https://geckwiki.com/index.php?title=GetDetectionValue | 2026-11-21 |
| GECK Wiki, GetCurrentAmmo | https://geckwiki.com/index.php?title=GetCurrentAmmo | 2026-11-21 |
| GECK Wiki, GetCurrentAmmoRounds | https://geckwiki.com/index.php?title=GetCurrentAmmoRounds | 2026-11-21 |
| GECK Wiki, GetAshPileSource | https://geckwiki.com/index.php?title=GetAshPileSource | 2026-11-21 |
| GECK Wiki, GetDroppedRefs | https://geckwiki.com/index.php?title=GetDroppedRefs | 2026-11-21 |

## Claims

**Velocity**

### C1

- claim: `GetActorVelocity` is called on an actor, was added in version 36.00 and takes axis (X, Y or Z), optional. It returns a float. With an axis the result is the speed along that axis, signed by direction, so a falling actor has a negative Z. With no axis the result is one unsigned figure for all three axes together, which the page calls their product. The page states the unit both as 0.1 metre per second and as 7 units per second.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorVelocity
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A falling actor returns a positive Z velocity.

### C2

- claim: `GetActorVelocityAlt` is called on an actor and takes three script variables and getLocal (0 or 1, optional). It returns 1 on success and writes the actor's linear velocity into the variables, one per axis in the order X, Y, Z. The axes are the world's by default and the actor's own when getLocal is non-zero. Its page carries the same notes on sign and unit as the page of `GetActorVelocity`.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorVelocityAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With getLocal set, the values of an actor walking straight ahead are not the same as those of the same actor facing another way.

**Voice and perks**

### C3

- claim: `GetActorVoiceType` is called on a reference, takes baseForm and returns the voice type of that actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorVoiceType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns the voice type of the caller when a different base form is passed.

### C4

- claim: `GetAllPerks` is called on an actor, takes forTeammates and includeHidden (each 0 or 1, optional) and returns an array of perks. Player as caller: forTeammates 0 gives the perks the player has, non-zero gives the perks the player holds for active teammates. Other caller, with the plugin's optional NPC-perk feature (`uNPCPerks`) switched on: the actor's perks, both those it began with and those a script gave it, plus the player's teammate perks when the caller is a teammate and forTeammates is non-zero. Other caller, feature switched off: an empty array, except for a teammate with forTeammates non-zero. Hidden perks that apply are left out unless includeHidden is non-zero.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAllPerks
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the feature off, a non-teammate returns a non-empty array.

**Hits**

### C5

- claim: `GetArmourPenetrated` takes nothing and may be called from a hit block of an actor script (or the same events of the extender), or from the start block of a script effect in the impact script of an ammo form. It returns 1 when the damage of the current hit got through the actor's threshold and 0 when it was wholly absorbed. The page notes that after threshold and resistance at most 80 percent of the damage can be taken off by default, so some damage passes even when the answer is 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetArmourPenetrated
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 1 for a hit whose damage the target's threshold absorbed completely, or 0 for one that got through.

**Base data of actors and creatures**

### C6

- claim: `GetBaseActorValueAlt`, short form `GetBaseAVAlt`, is a variant of the game's `GetBaseActorValue`. It takes actorValue and baseForm (optional) and returns the base value of that actor value as a float. The actor is either the calling reference or the base form given.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseActorValueAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns the current value instead of the base value for a weakened actor.

### C7

- claim: `GetBaseFactionRank` takes faction and baseActor and returns the rank of the base actor in the faction, or -1 when it is not a member. `GetBaseKarma` takes actorBase and returns its base karma as a float; it came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseFactionRank
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetBaseKarma (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A base actor outside the faction returns 0.

### C8

- claim: `GetCombatStyle` takes actorBase and returns the combat style that the actor uses; it came from the older Lutana plugin. `GetDeathItem` takes baseActor and returns the death item of an actor or creature base form.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCombatStyle
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetDeathItem (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The death item function returns a form for an actor base without one.

### C9

- claim: `GetCreatureDamage` takes baseForm and returns the unarmed attack damage of a creature as an integer, and `GetCreatureReach` takes creature and returns its attack reach as an integer. Both matter only for creatures whose attacks come from their own bodies, not from a weapon.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCreatureDamage
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetCreatureReach (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result for a creature with a weapon equals its weapon damage.

### C10

- claim: `GetCreatureModels` takes baseForm and returns an array with those model paths of the creature's model list that are enabled. `GetCreatureSoundsTemplate` takes baseCreature and returns the creature form, if there is one, that serves it as sounds template. `GetCreatureWeaponList` takes baseActor and returns the creature's weapon list, which is a form list.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCreatureModels
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetCreatureSoundsTemplate (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCreatureWeaponList (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The model array includes models that are switched off.

### C11

- claim: `GetCreatureType` takes creatureBase and returns the creature type number, or -1 for an NPC. The page gives 0 animal, 1 mutated animal, 2 mutated insect, 3 abomination, 4 super mutant, 5 feral ghoul, 6 robot and 7 giant. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCreatureType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A super mutant returns 3.

**Combat and detection**

### C12

- claim: `GetCombatAllies` and `GetCombatTargets` each return an array for a caller that is in combat: the first holds the actors on the caller's side, the second the actors it may attack, both as the game judges them when the call is made. `GetCombatDisabled` is called on an actor and returns 1 when that actor has combat switched off.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCombatAllies
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetCombatTargets (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCombatDisabled (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The ally array of an actor in combat holds the actor's target.

### C13

- claim: `GetCurrentStablePackage` is called on an actor and returns its AI package with interrupt packages left out of consideration; the page gives combat and dialogue as examples of those and sets the function against `GetCurrentPackage`.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentStablePackage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: During combat it returns the combat package.

### C14

- claim: `GetDetectedActors` returns an array of the actors the caller currently detects and `GetDetectingActors` an array of the actors that currently detect the caller. `GetDetectionValue` takes targetActor and returns an integer for how well the caller perceives the target: below zero the target is undetected, above zero it is detected, and the distance from zero measures how well hidden or how plainly seen it is. For a dead caller the value is frozen; the one thing that changes it afterwards is leaving that actor's cell, which makes it -100.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDetectedActors
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetDetectingActors (saved 2026-11-21), https://geckwiki.com/index.php?title=GetDetectionValue (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The value for a visible target is negative.

**Ammunition, piles and dropped items**

### C15

- claim: `GetCurrentAmmo` is called on an actor and returns the base form of the ammunition held in its equipped weapon; `GetCurrentAmmoRounds` returns the number of rounds in that weapon's clip as an integer.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentAmmo
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetCurrentAmmoRounds (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The round count is the total of the ammunition in the inventory.

### C16

- claim: `GetAshPileSource` is called on an ash pile or goo pile and returns the actor that the pile was made from.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAshPileSource
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns the pile itself.

### C17

- claim: `GetDroppedRefs` returns an array of the world references of the weapons the actor dropped when it died or was hit in VATS. Those weapons still show in the actor's inventory, yet the item count and removal commands cannot see them, as the page notes.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDroppedRefs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The item count of the actor includes the dropped weapons.

**Compatibility notes**

### C18

- claim: Two facts about `GetDetectionValue` are fixed by its page, and scripts can depend on them: the sign rule (below zero undetected, above zero detected) and the value -100 once the cell of a dead caller has been left. The pages do not say how the game arrives at the value or at the two combat arrays; for an engine that decides detection its own way those are open questions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDetectionValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page of the family gives another reset value or another sign rule.

## Open questions

- What `GetActorVelocity` returns when called without an axis beyond the page's description of a product of the three axes, which would be odd for a speed; the page also gives its unit two ways.
- Whether the uNPCPerks feature that `GetAllPerks` depends on is on by default.
- What `GetCombatStyle` returns when no argument is given and the caller is not an actor.
- What the creature type function returns for creature types beyond the eight the page lists.
- How the game arrives at the detection value and at the arrays of combat allies and targets.
- The opcodes of these functions. The reference pages state none.
