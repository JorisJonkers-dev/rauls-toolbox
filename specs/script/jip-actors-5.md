---
topic: jip-actors-5
system: script
status: draft
---

# JIP LN NVSE script functions: actors, part 5: setters for actor state and base data, pushing, models and combat exclusions

## Scope

The fifth part of the plugin's actor functions in register order: playing idles, pushing actors, reloading worn models, removing perks, effect lists of bases, fall and breath state, gravity, tilt and velocity, voice, faction rank and karma, combat switches, creature and skeleton data, ammunition in the clip, death items, equipping from stored data, the combat action mask, names and impact materials. The rest (events, perk ranks, races, speed, teleporting) is in the next part.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, PlayIdleEx | https://geckwiki.com/index.php?title=PlayIdleEx | 2026-11-21 |
| GECK Wiki, PushActorAwayAlt | https://geckwiki.com/index.php?title=PushActorAwayAlt | 2026-11-21 |
| GECK Wiki, PushActorNoRagdoll | https://geckwiki.com/index.php?title=PushActorNoRagdoll | 2026-11-21 |
| GECK Wiki, ReloadEquippedModels | https://geckwiki.com/index.php?title=ReloadEquippedModels | 2026-11-21 |
| GECK Wiki, RemoveAllPerks | https://geckwiki.com/index.php?title=RemoveAllPerks | 2026-11-21 |
| GECK Wiki, RemoveBaseEffectListEffect | https://geckwiki.com/index.php?title=RemoveBaseEffectListEffect | 2026-11-21 |
| GECK Wiki, ResetFallTime | https://geckwiki.com/index.php?title=ResetFallTime | 2026-11-21 |
| GECK Wiki, SetActorDiveBreath | https://geckwiki.com/index.php?title=SetActorDiveBreath | 2026-11-21 |
| GECK Wiki, SetActorGravityMult | https://geckwiki.com/index.php?title=SetActorGravityMult | 2026-11-21 |
| GECK Wiki, SetActorTiltAngle | https://geckwiki.com/index.php?title=SetActorTiltAngle | 2026-11-21 |
| GECK Wiki, SetActorVelocity | https://geckwiki.com/index.php?title=SetActorVelocity | 2026-11-21 |
| GECK Wiki, SetActorVoiceType | https://geckwiki.com/index.php?title=SetActorVoiceType | 2026-11-21 |
| GECK Wiki, SetBaseFactionRank | https://geckwiki.com/index.php?title=SetBaseFactionRank | 2026-11-21 |
| GECK Wiki, SetBaseKarma | https://geckwiki.com/index.php?title=SetBaseKarma | 2026-11-21 |
| GECK Wiki, SetCombatDisabled | https://geckwiki.com/index.php?title=SetCombatDisabled | 2026-11-21 |
| GECK Wiki, SetExcludedCombatActions | https://geckwiki.com/index.php?title=SetExcludedCombatActions | 2026-11-21 |
| GECK Wiki, GetExcludedCombatActions | https://geckwiki.com/index.php?title=GetExcludedCombatActions | 2026-11-21 |
| GECK Wiki, SetCreatureDamage | https://geckwiki.com/index.php?title=SetCreatureDamage | 2026-11-21 |
| GECK Wiki, SetCreatureSoundsTemplate | https://geckwiki.com/index.php?title=SetCreatureSoundsTemplate | 2026-11-21 |
| GECK Wiki, SetCRESkeletonModel | https://geckwiki.com/index.php?title=SetCRESkeletonModel | 2026-11-21 |
| GECK Wiki, SetNPCSkeletonModel | https://geckwiki.com/index.php?title=SetNPCSkeletonModel | 2026-11-21 |
| GECK Wiki, SetCurrentAmmoRounds | https://geckwiki.com/index.php?title=SetCurrentAmmoRounds | 2026-11-21 |
| GECK Wiki, SetDeathItem | https://geckwiki.com/index.php?title=SetDeathItem | 2026-11-21 |
| GECK Wiki, SetEquippedData | https://geckwiki.com/index.php?title=SetEquippedData | 2026-11-21 |
| GECK Wiki, SetActorLevelingData | https://geckwiki.com/index.php?title=SetActorLevelingData | 2026-11-21 |
| GECK Wiki, SetActorTemplateFlag | https://geckwiki.com/index.php?title=SetActorTemplateFlag | 2026-11-21 |
| GECK Wiki, SetFullNameAlt | https://geckwiki.com/index.php?title=SetFullNameAlt | 2026-11-21 |
| GECK Wiki, SetImpactMaterialType | https://geckwiki.com/index.php?title=SetImpactMaterialType | 2026-11-21 |

## Claims

**Idles and pushing**

### C1

- claim: `PlayIdleEx` is called on an actor and takes idleAnim (optional), an idle animation form named by its editor id; the game's `PlayIdle` wants the animation's name as text instead. What it does depends on the form. An idle that has other idles beneath it is treated as a group: one of those beneath it whose conditions hold is chosen and played. The page describes the choice both as random and as the first that passes, and does not settle which. An idle with nothing beneath it is played regardless of its conditions. Without an argument the function does what `PickIdle` does.
- tag: documented
- source: https://geckwiki.com/index.php?title=PlayIdleEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An idle with nothing beneath it and failing conditions is not played, or a group plays an idle whose conditions fail.

### C2

- claim: `PushActorAwayAlt` (version 54.50) is called on an actor and takes force (integer) and posXmod, posYmod, posZmod (floats, optional, default 0). It throws the actor into a ragdoll fall and applies a physics push: a positive force sends it away from an origin point, a negative force draws it toward that point. The origin is the actor's own world position shifted by the three offsets. The page says it does not work on dead actors.
- tag: documented
- source: https://geckwiki.com/index.php?title=PushActorAwayAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A negative force pushes the actor away from the origin.

### C3

- claim: `PushActorNoRagdoll` (version 55.26) takes force (integer), directionAng (float, a global angle about the vertical axis) and originRef (optional reference). It pushes the actor without knocking it down. A positive force pushes, a negative one pulls the other way; with originRef the direction is taken relative to that reference instead.
- tag: documented
- source: https://geckwiki.com/index.php?title=PushActorNoRagdoll
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The actor ends up ragdolled after the call.

### C4

- claim: `ReloadEquippedModels`, short form `ReloadModels`, is called on an actor and takes equipSlot (0 to 19, optional). The game loads afresh the models of what the actor has equipped, weapon as well as armour and clothing, which is how a script makes visible a model or texture it changed on such an item with another function. A slot number limits this to that slot; without it every slot is redone. The page recommends it over `Update3D` for this job, on three grounds: it disturbs the actor less, it looks better, and it behaves correctly on the player. The slot numbers are those of the equipped-item functions. The page adds that JohnnyGuitar NVSE 5.24 repairs a fault of this function, which broke animated textures and models.
- tag: documented
- source: https://geckwiki.com/index.php?title=ReloadEquippedModels
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Without the argument only the weapon slot is reloaded.

**Perks and effects of bases**

### C5

- claim: `RemoveAllPerks` is called on an actor and takes forTeammates, optional. On the player it removes all perks, or with the argument set only the perks given for teammates. On any other actor it works only with the plugin's NPC perk feature switched on in its INI file, and has no effect otherwise; the argument has no effect there.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveAllPerks
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the feature off, an NPC loses its perks.

### C6

- claim: `RemoveBaseEffectListEffect` is called on a reference, takes actorEffect and baseActor and removes the effect from the effect list of that base form or the caller's, when present.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveBaseEffectListEffect
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call the effect is still in the list of the base.

**Falling, breath, gravity, tilt, velocity**

### C7

- claim: `ResetFallTime` is called on an actor and sets the time it has been falling back to nothing, so the damage at landing counts only the fall from that moment on. The page adds that the game's own `ResetFallDamageTimer`, meant for the same job, does not work.
- tag: documented
- source: https://geckwiki.com/index.php?title=ResetFallTime
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call a long fall still deals damage for the full fall.

### C8

- claim: `SetActorDiveBreath` takes breathSeconds (float) and, for an actor under water, sets the time left until it begins to drown. `SetActorGravityMult` takes gravityMult (float) and sets the actor's gravity multiplier, 1 by default.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorDiveBreath
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetActorGravityMult (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The breath stays unchanged after the call on a swimmer.

### C9

- claim: `SetActorTiltAngle` takes axis (X or Y) and angle (float). On X, an angle above 0 tilts the actor to the front and below 0 to the back; on Y, above 0 to the left and below 0 to the right.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorTiltAngle
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A positive angle on Y tilts the actor to the right.

### C10

- claim: `SetActorVelocity` is called on an actor and takes axis (X, Y or Z) and velocity (float); it sets that one component of the actor's velocity, signed by direction, with a negative Z pointing down. The page gives four limits. The value holds for one frame. Gravity is still added, so holding an actor still along an axis takes at least the value `GetLocalGravity` reports for that axis. Friction can stop a grounded actor from moving sideways at all. The unit is given as 0.1 metre per second, or 7 units per second.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorVelocity
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The velocity set holds over several frames without another call.

**Voice, factions, karma, combat**

### C11

- claim: `SetActorVoiceType` takes newVoice and baseForm and sets the voice type of an actor. `SetBaseFactionRank` takes faction, rank (integer) and baseActor and sets the rank of the base actor in the faction. `SetBaseKarma` takes baseKarma (float) and actorBase and sets the base karma; it came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorVoiceType
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBaseFactionRank (saved 2026-11-21), https://geckwiki.com/index.php?title=SetBaseKarma (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting a rank the base actor reads the old rank.

### C12

- claim: `SetCombatDisabled` is called on an actor and takes combatDisabled (1 disables, 0 enables). While disabled the actor does not enter combat with anyone; others may attack it all the same. Two notes limit this: loading a save puts every actor back to enabled, and an actor made to fire by a use-weapon package or by the `UseWeapon` function still does so.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetCombatDisabled
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A disabled actor attacks a hostile actor, or the state survives a load.

### C13

- claim: `SetExcludedCombatActions` is called on an actor and takes a bit mask of up to 27 bits. A set bit bars the actor from doing that kind of combat action. The bits are, from 0: ranged explosive attack, the same from cover, ranged attack, ranged attack from cover, grenade attack, grenade to flush the target, grenade from cover, melee attack, hand-to-hand attack, move, move then switch to melee, move then ranged attack, move then ranged explosive attack, move then grenade attack, draw weapon, switch weapon, avoid threat, search, investigate, dodge, ignore a blocked target, flee, activate a combat item, use a combat item, acquire line of sight, hide, approach the target. The mask is reset on loading a game. `GetExcludedCombatActions` reads it.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetExcludedCombatActions
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetExcludedCombatActions (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor with bit 7 set makes a melee attack, or the mask is still set after loading.

**Creatures, skeletons, ammunition, death items**

### C14

- claim: `SetCreatureDamage` takes damage (integer) and baseForm, or is called on a reference, and sets the melee attack damage of a creature. As with the reading function, the value matters only for creatures that carry no weapon and strike with their own bodies.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetCreatureDamage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A creature with a weapon changes its damage.

### C15

- claim: `SetCreatureSoundsTemplate` takes baseCreature and soundsTemplate and sets the sounds template creature; leaving soundsTemplate out clears it.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetCreatureSoundsTemplate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Without the second argument the previous template remains.

### C16

- claim: `SetCRESkeletonModel` takes creature and modelPath and sets the skeleton path of a creature. `SetNPCSkeletonModel` takes npc and modelPath, optional; without it the path goes back to the default of the two game settings for the male and female NPC model. For either, the change shows on loaded references only after the 3D is updated.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetCRESkeletonModel
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNPCSkeletonModel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An NPC reference in the loaded cell changes its look at once without an update.

### C17

- claim: `SetCurrentAmmoRounds` takes ammoRounds (integer) and sets the rounds in the clip of the equipped weapon. `SetDeathItem` takes itemID and baseActor and sets the death item of an actor or creature base.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetCurrentAmmoRounds
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetDeathItem (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The clip count reads the old number afterwards.

### C18

- claim: `SetEquippedData`, short form `SetEqData`, takes equippedData, an array made by `GetEquippedData`, with noUnequip and noMessage, and equips that item on the actor. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEquippedData
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An array from the getter is refused.

### C19

- claim: `SetActorLevelingData` takes dataType (0 fixed level or multiplier, 1 calculated minimum, 2 calculated maximum), newValue and baseForm and sets that value. `SetActorTemplateFlag` takes flagID, newState and actorBase and sets one template flag, with the same flag numbers as `GetActorTemplateFlag`; it came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorLevelingData
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetActorTemplateFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Setting flag 256 changes the script flag.

**Names and materials**

### C20

- claim: `SetFullNameAlt`, also `SetActorFullNameAlt`, takes newName (string) and baseForm, or is called on a reference. The game's `SetActorFullName` and `SetCellFullName` need a message form for the name; this variant is given the text directly. The name is written to the base form even when a reference is the caller, so all references of that NPC or creature show it. Talking activators and cells are accepted too. The new name stays for good and goes into the save; for a name that should not last the page points to `SetName` and `LNSetName`.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetFullNameAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name returns after the game is reloaded.

### C21

- claim: `SetImpactMaterialType` takes materialType (0 to 11, as in the reader function) and baseActor and sets the impact material used when that actor is hit.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetImpactMaterialType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Material 11 is refused.

**Compatibility notes**

### C22

- claim: Of the setters in this file that write to a base form, only `SetFullNameAlt` has a page that states how long the change lasts: for good, in the save. The pages for voice type, skeleton model, base faction rank, base karma, death item, leveling data, template flags, sounds template, creature damage and impact material say nothing about the save, so the lifetime of those changes is an open question. Two per-actor settings are stated to end at the next load: `SetCombatDisabled` and `SetExcludedCombatActions`.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetFullNameAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: One of the pages named as silent states a lifetime, or a name set with `SetFullNameAlt` is gone after saving and loading.

## Open questions

- What `PlayIdleEx` does when the actor cannot play the animation (wrong skeleton or no conditions that pass).
- Whether `SetActorVelocity` can be applied for more than one frame by calling it again each frame, and how the unit relates to game units.
- Whether the changes to voice type, skeleton model, base faction rank, base karma, death item, leveling data, template flags, sounds template, creature damage and impact material are stored in the save. Their pages do not say.
- Whether `PlayIdleEx`, given an idle with others beneath it, picks at random among those whose conditions hold or takes the first that passes. The page says both.
- The opcodes of these functions. The reference pages state none.
