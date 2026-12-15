---
topic: jip-actors-1
system: script
status: draft
---

# JIP LN NVSE script functions: actors, part 1: effects, appearance, limbs, detection, breath, movement and processing levels

## Scope

The first part of the plugin's actor functions in register order: holstering, effects on actors, copying a look, creature models, crippling and dismembering, detection values, facing a target, breath, gravity, light, movement flags, templates and leveling data, and the processing level of actors. Later parts hold combat, hits, equipment, perks and factions, idles and events.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, HolsterWeapon | https://geckwiki.com/index.php?title=HolsterWeapon | 2026-11-21 |
| GECK Wiki, ActorHasEffect | https://geckwiki.com/index.php?title=ActorHasEffect | 2026-11-21 |
| GECK Wiki, AddBaseEffectListEffect | https://geckwiki.com/index.php?title=AddBaseEffectListEffect | 2026-11-21 |
| GECK Wiki, CopyFaceGenFrom | https://geckwiki.com/index.php?title=CopyFaceGenFrom | 2026-11-21 |
| GECK Wiki, CreatureHasModel | https://geckwiki.com/index.php?title=CreatureHasModel | 2026-11-21 |
| GECK Wiki, CrippleLimb | https://geckwiki.com/index.php?title=CrippleLimb | 2026-11-21 |
| GECK Wiki, DismemberLimb | https://geckwiki.com/index.php?title=DismemberLimb | 2026-11-21 |
| GECK Wiki, DonnerReedKuruParty | https://geckwiki.com/index.php?title=DonnerReedKuruParty | 2026-11-21 |
| GECK Wiki, FaceObject | https://geckwiki.com/index.php?title=FaceObject | 2026-11-21 |
| GECK Wiki, ForceActorDetectionValue | https://geckwiki.com/index.php?title=ForceActorDetectionValue | 2026-11-21 |
| GECK Wiki, GetActorAlpha | https://geckwiki.com/index.php?title=GetActorAlpha | 2026-11-21 |
| GECK Wiki, GetActorDiveBreath | https://geckwiki.com/index.php?title=GetActorDiveBreath | 2026-11-21 |
| GECK Wiki, GetActorGravityMult | https://geckwiki.com/index.php?title=GetActorGravityMult | 2026-11-21 |
| GECK Wiki, GetActorLightAmount | https://geckwiki.com/index.php?title=GetActorLightAmount | 2026-11-21 |
| GECK Wiki, GetActorTiltAngle | https://geckwiki.com/index.php?title=GetActorTiltAngle | 2026-11-21 |
| GECK Wiki, GetActorLeveledList | https://geckwiki.com/index.php?title=GetActorLeveledList | 2026-11-21 |
| GECK Wiki, GetActorLevelingData | https://geckwiki.com/index.php?title=GetActorLevelingData | 2026-11-21 |
| GECK Wiki, GetActorTemplate | https://geckwiki.com/index.php?title=GetActorTemplate | 2026-11-21 |
| GECK Wiki, GetActorTemplateFlag | https://geckwiki.com/index.php?title=GetActorTemplateFlag | 2026-11-21 |
| GECK Wiki, GetActorMovementFlags | https://geckwiki.com/index.php?title=GetActorMovementFlags | 2026-11-21 |
| GECK Wiki, GetActorProcessingLevel | https://geckwiki.com/index.php?title=GetActorProcessingLevel | 2026-11-21 |
| GECK Wiki, GetActorsByProcessingLevel | https://geckwiki.com/index.php?title=GetActorsByProcessingLevel | 2026-11-21 |

## Claims

**Weapon and effects**

### C1

- claim: `HolsterWeapon` is called on an actor. An actor with a drawn weapon puts it away; nothing is said for an actor that has none out. The player does not stay holstered: the weapon is drawn again almost at once. The page names `SetWeaponOut` with 0 as the call that does not have this problem.
- tag: documented
- source: https://geckwiki.com/index.php?title=HolsterWeapon
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The player stays holstered after the call.

### C2

- claim: `ActorHasEffect` is called on an actor, takes baseEffect (a magic effect) and returns 1 when that base effect is applied to it, else 0. It works in scripts and in conditions. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActorHasEffect
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 0 for an actor under the effect.

### C3

- claim: `AddBaseEffectListEffect` takes actorEffect and baseActor; the examples show it either with baseActor or called on a reference without it. The actor effect joins the effects carried by the base form (of baseActor, or of the caller), not by one placed reference. Script use only: it is not a condition function.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddBaseEffectListEffect
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The effect appears on one placed actor only and not on another of the same base form.

**Appearance and models**

### C4

- claim: `CopyFaceGenFrom` is called on an actor and takes sourceNPC. Afterwards the caller looks like that NPC. What is taken over: sex and race, the shape of the face, the tone of the skin, the eyes, the hair with its style, length and colour, and the other parts of head and face. No separate refresh of the look is needed. The write goes to the caller's base form, so all references of that base form change together. On the player the new look is stored in the save and belongs to that game alone. On any other NPC nothing is stored: the look holds until the game is closed and is the old one again after a restart. The plugin remembers the look from before the change, and a call that leaves sourceNPC out puts it back. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=CopyFaceGenFrom
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a call without sourceNPC the actor keeps the copied look.

### C5

- claim: `CopyFaceGenFrom` has a fault in the original: once it has been used, the game's INI setting `bLoadFaceGenHeadEGTFiles` is held at 1. The page says JohnnyGuitar NVSE 5.21 repairs this.
- tag: documented
- source: https://geckwiki.com/index.php?title=CopyFaceGenFrom
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The setting stays unchanged after the call on a version from 5.21 on.
- engine: do not reproduce: the fixed behaviour is the target

### C6

- claim: `CreatureHasModel` takes modelPath (string) and baseForm; the examples show it either called on a reference or with baseForm. It returns 1 when the mesh file named is in the creature's list of models, else 0. Letter case in modelPath does not matter, the `.nif` ending has to be written out, and only files in the meshes folder of that creature count.
- tag: documented
- source: https://geckwiki.com/index.php?title=CreatureHasModel
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The same path in another letter case returns 0.

**Limbs**

### C7

- claim: `CrippleLimb` is called on a reference and takes limb (integer) and source (a reference, optional). It cripples the limb by taking the condition value of the limb to 0, with the source named as responsible. The limb numbers are the actor value codes of the limbs minus 25: 0 head, 1 torso, 2 left arm, 3 right arm, 4 left leg, 5 right leg, 6 brain. It does not count towards crippling challenges; the page points at `IncrementScriptedChallenge`.
- tag: documented
- source: https://geckwiki.com/index.php?title=CrippleLimb
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The challenge for crippling counts after the call, or limb 6 cripples a leg.

### C8

- claim: `DismemberLimb` is called on an actor and takes bodyPartID, 0 to 13, and explode (0 or 1, optional). The part is cut off by default and blown apart when explode is non-zero. The part numbers are 0 torso, 1 and 2 the heads, 3 and 4 left arm parts, 5 and 6 right arm parts, 7 to 9 left leg parts, 10 to 12 right leg parts and 13 brain. The page warns against calling it on an actor that is alive: the game uses dismemberment when an actor dies, and although the call does take effect on a living one, glitches of unstated kind may follow.
- tag: documented
- source: https://geckwiki.com/index.php?title=DismemberLimb
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Part 13 dismembers a leg.

**Corpses, facing, detection**

### C9

- claim: `DonnerReedKuruParty`, also `TheOtherOtherWhiteMeat`, is called on a dead actor and takes isEaten (0 or 1). It sets or clears the eaten state of the corpse, the state the Cannibal perk leaves behind. While the state is set the corpse cannot be consumed; after it is cleared it can be.
- tag: documented
- source: https://geckwiki.com/index.php?title=DonnerReedKuruParty
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A corpse marked eaten can still be fed on.

### C10

- claim: `FaceObject` is called on an actor and takes object (a reference). The caller rotates until it looks toward that reference, and the rotation is animated, not instant.
- tag: documented
- source: https://geckwiki.com/index.php?title=FaceObject
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The actor ends the call facing away from the object.

### C11

- claim: `ForceActorDetectionValue` is called on an actor and takes detectionValue (integer) and asModifier (0 or 1, optional). Without asModifier the given number replaces, and stays in place of, the detection value every other actor would work out for the caller; none of the usual inputs to that value count any more. The page's examples of the two ends: at -100 nobody can detect the caller, and a large positive number leaves it detected by everyone. With asModifier non-zero the number is instead added to (or, when negative, taken from) each detection value as it is worked out. Detection goes back to normal after a call with 0 or with no argument.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForceActorDetectionValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With -100 an actor in plain view of a guard is still noticed.

**Breath, gravity, light, alpha**

### C12

- claim: `GetActorAlpha` is called on an actor and returns its opacity as a float from 0 (invisible) to 1 (opaque). `GetActorDiveBreath` returns, for an actor under water, the seconds left until it begins to drown. `GetActorGravityMult` returns a float that is 1 unless it was changed: the factor on how fast the actor gains speed downward in a fall.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorAlpha
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetActorDiveBreath (saved 2026-11-21), https://geckwiki.com/index.php?title=GetActorGravityMult (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The multiplier of an unmodified actor is not 1.

### C13

- claim: `GetActorLightAmount` is called on an actor and returns a float that grows with the light reaching it. The page gives the scale as 0.0 with no light at all up to 100.0 under strong light.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorLightAmount
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor in a lit room returns the same value as one in a sealed dark room.

### C14

- claim: `GetActorTiltAngle` is called on an actor and takes axis, X for tilt front to back and Y for tilt left to right, and returns the angle as a float.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorTiltAngle
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Axis X returns the sideways tilt.

**Leveling, templates**

### C15

- claim: `GetActorLeveledList` is called on an actor reference. For an actor that a leveled list produced it returns that list's form; for any other actor it returns 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorLeveledList
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns a form for an actor placed by hand.

### C16

- claim: `GetActorLevelingData` is called on a reference, takes dataType and baseForm, and returns a float: type 0 the fixed level or level multiplier, 1 the calculated minimum, 2 the calculated maximum.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorLevelingData
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Type 1 returns the maximum.

### C17

- claim: `GetActorTemplate` is called on a reference and takes baseForm and returns the template of that actor. `GetActorTemplateFlag` takes flagID and actorBase and returns 1 when that template flag is set on the base form; it works for actors and creatures and came from the older Lutana plugin. The flags are 1 traits, 2 stats, 4 factions, 8 effect list, 16 AI data, 32 AI packages, 64 model and animation, 128 base data, 256 inventory and 512 script.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorTemplate
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetActorTemplateFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Flag 256 reports on the script instead of the inventory.

**Movement and processing**

### C18

- claim: `GetActorMovementFlags` is called on an actor and returns a bit mask: 1 forward, 2 backward, 4 left, 8 right, 16 turn left, 32 turn right, 256 walking, 512 running, 1024 sneaking, 2048 swimming, 4096 jumping, 8192 flying, 16384 falling and 32768 sliding.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorMovementFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A running actor has no 512 bit.

### C19

- claim: `GetActorProcessingLevel` is called on an actor and returns the level at which the game processes it: 0 high (each frame), 1 mid-high (about every 18 seconds), 2 mid-low (the page does not know how often), 3 low (about every 120 seconds). It returns -1 when no processing information is present for the actor, which can happen when it is disabled.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorProcessingLevel
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A disabled actor returns 0.

### C20

- claim: `GetActorsByProcessingLevel` takes processingLvl (0 to 3) and returns an array of the actors now at that level. The page describes who is at each level. Level 0: actors of the loaded area, meaning the interior the player is in or the exterior cells around the player, without the player; for actors this gives what `GetRefs` gives, at far lower cost. Level 1: actors of exterior cells the player left a short while ago, unloaded but still held in memory, as after walking from an exterior into an interior. Level 2: actors of interiors the player has not entered that a door inside the loaded grid leads to; the page has not seen an actor fall back from level 2 to level 3 within a session unless the player visits its cell. Level 3: all the rest, which is most actors of the game, several thousand, so the page advises against asking for it without need.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorsByProcessingLevel
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Level 3 returns only a few actors.

**Compatibility notes**

### C21

- claim: The two processing-level pages use the same four numbers, 0 to 3, with the same four names, and `GetActorProcessingLevel` alone adds -1. Neither page says how often an actor at level 2 is processed. How an engine that keeps distant actors cheap by other means should assign the levels is not answered by these pages and stays an open question.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorProcessingLevel
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page of the family describes a level other than 0 to 3 and -1, or states an interval for level 2.

## Open questions

- The effect of `HolsterWeapon` on actors other than the player beyond what the page says.
- Which body part numbers of the dismember function are valid for creatures.
- What `GetActorAlpha` returns while the actor is fading in or out.
- Whether `ForceActorDetectionValue` is stored in the save.
- The unit of `GetActorTiltAngle`, and the meaning of the processing level 2 beyond the page's remark.
- Which processing level an engine that keeps distant actors cheap by other means should report, and how often level 2 is processed.
- The opcodes of these functions. The reference pages state none.
