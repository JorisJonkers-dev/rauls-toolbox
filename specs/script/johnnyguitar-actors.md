---
topic: johnnyguitar-actors
system: script
status: draft
---

# JohnnyGuitar NVSE script functions: actors, actor values, animation state, armour textures, arrays and numbers

## Scope

The first families of the JohnnyGuitar plugin in register order: functions on actors and their movement, actor values by code number, animation state, alternate textures of armour, array helpers, and small numeric helpers.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetLifeState | https://geckwiki.com/index.php?title=GetLifeState | 2026-11-21 |
| GECK Wiki, GetRunSpeed | https://geckwiki.com/index.php?title=GetRunSpeed | 2026-11-21 |
| GECK Wiki, Jump | https://geckwiki.com/index.php?title=Jump | 2026-11-21 |
| GECK Wiki, PathToPoint | https://geckwiki.com/index.php?title=PathToPoint | 2026-11-21 |
| GECK Wiki, PathToRef | https://geckwiki.com/index.php?title=PathToRef | 2026-11-21 |
| GECK Wiki, GetCurrentFurnitureRef | https://geckwiki.com/index.php?title=GetCurrentFurnitureRef | 2026-11-21 |
| GECK Wiki, GetNearestCompassHostile | https://geckwiki.com/index.php?title=GetNearestCompassHostile | 2026-11-21 |
| GECK Wiki, GetCompassHostiles | https://geckwiki.com/index.php?title=GetCompassHostiles | 2026-11-21 |
| GECK Wiki, GetAvailablePerks | https://geckwiki.com/index.php?title=GetAvailablePerks | 2026-11-21 |
| GECK Wiki, FaceGenRefreshAppearance | https://geckwiki.com/index.php?title=FaceGenRefreshAppearance | 2026-11-21 |
| GECK Wiki, Update3DAlt | https://geckwiki.com/index.php?title=Update3DAlt | 2026-11-21 |
| GECK Wiki, GetThresholdedActorValue | https://geckwiki.com/index.php?title=GetThresholdedActorValue | 2026-11-21 |
| GECK Wiki, GetCreatureCombatSkill | https://geckwiki.com/index.php?title=GetCreatureCombatSkill | 2026-11-21 |
| GECK Wiki, UnsetAV | https://geckwiki.com/index.php?title=UnsetAV | 2026-11-21 |
| GECK Wiki, UnforceAV | https://geckwiki.com/index.php?title=UnforceAV | 2026-11-21 |
| GECK Wiki, GetActorValueAlt | https://geckwiki.com/index.php?title=GetActorValueAlt | 2026-11-21 |
| GECK Wiki, SetActorValueAlt | https://geckwiki.com/index.php?title=SetActorValueAlt | 2026-11-21 |
| GECK Wiki, ModActorValueAlt | https://geckwiki.com/index.php?title=ModActorValueAlt | 2026-11-21 |
| GECK Wiki, ForceActorValueAlt | https://geckwiki.com/index.php?title=ForceActorValueAlt | 2026-11-21 |
| GECK Wiki, DamageActorValueAlt | https://geckwiki.com/index.php?title=DamageActorValueAlt | 2026-11-21 |
| GECK Wiki, RestoreActorValueAlt | https://geckwiki.com/index.php?title=RestoreActorValueAlt | 2026-11-21 |
| GECK Wiki, GetSequenceAnimGroup | https://geckwiki.com/index.php?title=GetSequenceAnimGroup | 2026-11-21 |
| GECK Wiki, RefreshIdle | https://geckwiki.com/index.php?title=RefreshIdle | 2026-11-21 |
| GECK Wiki, GetArmorAltTextures | https://geckwiki.com/index.php?title=GetArmorAltTextures | 2026-11-21 |
| GECK Wiki, GetAltTexturesEx | https://geckwiki.com/index.php?title=GetAltTexturesEx | 2026-11-21 |
| GECK Wiki, SetArmorAltTexture | https://geckwiki.com/index.php?title=SetArmorAltTexture | 2026-11-21 |
| GECK Wiki, ClearArmorAltTexture | https://geckwiki.com/index.php?title=ClearArmorAltTexture | 2026-11-21 |
| GECK Wiki, Ar Shuffle | https://geckwiki.com/index.php?title=Ar_Shuffle | 2026-11-21 |
| GECK Wiki, Ar SortEditor | https://geckwiki.com/index.php?title=Ar_SortEditor | 2026-11-21 |
| GECK Wiki, GetFormRecipesAlt | https://geckwiki.com/index.php?title=GetFormRecipesAlt | 2026-11-21 |
| GECK Wiki, GetWeaponsForMod | https://geckwiki.com/index.php?title=GetWeaponsForMod | 2026-11-21 |
| GECK Wiki, GetBufferedCellsAlt | https://geckwiki.com/index.php?title=GetBufferedCellsAlt | 2026-11-21 |
| GECK Wiki, Clamp | https://geckwiki.com/index.php?title=Clamp | 2026-11-21 |
| GECK Wiki, Lerp | https://geckwiki.com/index.php?title=Lerp | 2026-11-21 |
| GECK Wiki, Remap | https://geckwiki.com/index.php?title=Remap | 2026-11-21 |
| GECK Wiki, Sign | https://geckwiki.com/index.php?title=Sign | 2026-11-21 |
| GECK Wiki, GetVector3DDistance | https://geckwiki.com/index.php?title=GetVector3DDistance | 2026-11-21 |

## Claims

**Actors**

### C1

- claim: `GetLifeState` is called on an actor, takes nothing and returns the actor's life state as an integer: 0 alive, 1 dying, 2 dead, 3 unconscious, 4 reanimated (not used by the game), 5 restrained, 6 unconscious and essential. The dying state begins when health reaches 0 and lasts as long as the game setting fDyingTimer says.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLifeState
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A dead actor returns a number other than 2.

### C2

- claim: `GetRunSpeed` is called on an actor, takes nothing and returns the actor's running speed as a float.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRunSpeed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns the same number for two actors with different speed multipliers.

### C3

- claim: `Jump` is called on an actor, takes nothing and makes the actor jump.
- tag: documented
- source: https://geckwiki.com/index.php?title=Jump
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The actor stays on the ground.

### C4

- claim: `PathToPoint` is called on an actor and takes X, Y, Z, TargetRadius and TargetAngle (floats). It makes the actor walk to that point without changing the AI package the actor runs. It works in scripts only; its page gives a float as result without saying what it holds.
- tag: documented
- source: https://geckwiki.com/index.php?title=PathToPoint
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The actor's current package changes after the call.

### C5

- claim: `PathToRef` is called on an actor and takes TargetReference, TargetRadius (float) and FaceTarget (integer). It makes the actor walk to the reference without changing the running package; with the third argument set the actor faces the target. It works in scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=PathToRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The actor's current package changes after the call.

### C6

- claim: `GetCurrentFurnitureRef` is called on a character, takes nothing and returns the furniture reference the character is using. It works in scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentFurnitureRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a seated character the call returns 0.

### C7

- claim: `GetNearestCompassHostile` takes an optional flag skipInvisibleHostiles and returns the nearest hostile actor that the compass shows. `GetCompassHostiles` takes an optional flag skipInvisible and returns an array of all hostile actors on the compass. With the flag set, invisible ones are left out.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNearestCompassHostile
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetCompassHostiles (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With one hostile on the compass the array has another size than 1.

### C8

- claim: `GetAvailablePerks` takes nothing and returns an array of the perks the player could choose at the current level: the same ones the level-up menu would offer.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAvailablePerks
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The array contains a perk whose level requirement the player does not meet.

### C9

- claim: `FaceGenRefreshAppearance`, short form `FaceGRefresh`, is called on a reference, takes nothing and rebuilds the generated face of that actor. It works in scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=FaceGenRefreshAppearance
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change to the actor's face data does not show after the call.

### C10

- claim: `Update3DAlt` is called on a reference and takes Flags (integer), a mask of what to rebuild: 1 the model, as the extender's function does but without a flicker; 2 the skin; 4 the head; 8 the face; 16 the scale; 32 the lights cast on the model; 64 the position. The values 2, 4 and 8 act on characters only, the player included, and 2 needs 1 as well. It works in scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=Update3DAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With flag 16 alone the model is reloaded.

### C11

- claim: The model is rebuilt in the frame of the call, so the function can run often without the object turning invisible. With the model flag on a character it makes the character go through its inventory again.
- tag: documented
- source: https://geckwiki.com/index.php?title=Update3DAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An object on which the function runs every frame turns invisible.

**Actor values**

### C12

- claim: `GetThresholdedActorValue`, short form `GetThresholdAV`, is called on an actor and takes an actor value by name. It returns the value held within the limits that the actor value defines, for example 1 to 10 for an attribute or 0 to 100 for a skill, while the stored value may lie outside. The game uses the limited value in its formulas, detection among them.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetThresholdedActorValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a skill raised to 120 the call returns 120.

### C13

- claim: `GetCreatureCombatSkill` takes a creature base form and returns its combat skill as an integer.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCreatureCombatSkill
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns the same number for creatures with different combat skill.

### C14

- claim: `UnsetAV` is called on a reference and takes an actor value by name; it puts the value back to what it was before the game's set function was used on it. `UnforceAV` takes the same and is meant to undo the game's force function, but its page says it is broken and does nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=UnsetAV
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=UnforceAV (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `UnforceAV` restores the value after a force.

### C15

- claim: Six functions repeat the game's actor value functions with the actor value given as a code number instead of a name: `GetActorValueAlt` (short form `GetAVAlt`) returns the current value; `SetActorValueAlt` (`SetAVAlt`) sets the base value; `ModActorValueAlt` (`ModAVAlt`) changes the value for good by a signed amount. Each is called on an actor and takes ActorValueCode (integer) and, except the getter, Value. All are marked outdated.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorValueAlt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetActorValueAlt (saved 2026-11-21), https://geckwiki.com/index.php?title=ModActorValueAlt (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetActorValueAlt` with the code of strength returns another number than the game's getter with the name.

### C16

- claim: `ForceActorValueAlt` (short form `ForceAVAlt`) sets the current value, not the base value. `DamageActorValueAlt` (`DamageAVAlt`) lowers and `RestoreActorValueAlt` (`RestoreAVAlt`) raises the damage part of the value, which is zero or negative, by the given amount. Each is called on an actor and takes ActorValueCode (integer) and Value. All are marked outdated.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForceActorValueAlt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=DamageActorValueAlt (saved 2026-11-21), https://geckwiki.com/index.php?title=RestoreActorValueAlt (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After damaging health by 5 on an actor with 10, the game's getter still returns 10.

**Animation state**

### C17

- claim: `GetSequenceAnimGroup` is called on a reference and takes sequenceID (integer 0 to 7): 0 idle, 1 movement, 2 left arm, 3 left hand, 4 weapon, 5 weapon up, 6 weapon down, 7 special idle. It returns the number of the animation group that plays in that sequence.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSequenceAnimGroup
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a walking actor the call with 1 returns the group number of an idle.

### C18

- claim: `RefreshIdle` is called on an actor and takes an optional flag stopAnimation. After a script made the actor play an idle, the actor stops choosing idles by itself; this function lifts that state. Before it existed, scripts lifted the state by making the actor use furniture or play another dynamic idle.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefreshIdle
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a forced idle and the call, the actor still plays no idles of its own.

**Alternate textures of armour**

### C19

- claim: Armour has four models, numbered for these functions: 1 the male worn model, 2 the female worn model, 3 the male world model, 4 the female world model. `GetArmorAltTextures` takes an armour base form and modelID (integer) and returns an array of the alternate texture set forms of that model.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetArmorAltTextures
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Model number 3 returns the textures of the female worn model.

### C20

- claim: `GetAltTexturesEx` takes a base form of armour or a weapon and, for armour, modelID (integer). It returns a number-keyed array: each value is an alternate texture set form and its key is the index of the model part it replaces.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAltTexturesEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The keys run from 0 without gaps for a model whose second and fifth parts are replaced.

### C21

- claim: `SetArmorAltTexture` takes armor (base form), modelID (integer), index3D (integer) and textureSet (base form) and returns 1 on success. It sets the alternate texture for that part of that model. Before version 5.07 of the plugin it only changed entries that existed and could not add one.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetArmorAltTexture
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: On version 5.07 a call for a part with no entry leaves the list unchanged.

### C22

- claim: `ClearArmorAltTexture` takes armor (base form), modelID (integer 1 to 4) and index3D (integer) and returns 1 on success. It removes the alternate texture of that part, or all of that model's when index3D is -1. Its description says weapon where the arguments say armour.
- tag: documented
- source: https://geckwiki.com/index.php?title=ClearArmorAltTexture
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With -1 only the first entry is removed.

**Arrays**

### C23

- claim: `Ar_Shuffle` takes an array and returns a copy with the elements in random order.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Shuffle
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The source array's order changes.

### C24

- claim: `Ar_SortEditor` takes an array of forms and an optional flag sortReverse and returns a new array with the forms ordered alphabetically by editor id, or in reverse order with the flag.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_SortEditor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The source array itself is reordered and nothing is returned.

### C25

- claim: `GetFormRecipesAlt` takes outputItem (base form) and returns an array of the recipes that produce that item.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFormRecipesAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A recipe that only consumes the item is in the array.

### C26

- claim: `GetWeaponsForMod` takes a weapon mod form and returns an array of the base forms of all weapons that accept that mod.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponsForMod
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon that lists the mod is missing from the array.

### C27

- claim: `GetBufferedCellsAlt` takes a flag getInteriors and returns an array of the cells held in memory: interiors with the flag, exteriors without. It is marked outdated in favour of the function of the same name without Alt.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBufferedCellsAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the flag set the array holds an exterior cell.

**Numbers**

### C28

- claim: `Clamp` takes value, min and max (floats) and returns the value held within min and max.
- tag: documented
- source: https://geckwiki.com/index.php?title=Clamp
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `Clamp 12 0 10` returns a number other than 10.

### C29

- claim: `Lerp` takes v0, v1 and t (floats) and returns the point between v0 and v1 at the share t, where t runs from 0 to 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=Lerp
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `Lerp 10 20 0.5` returns a number other than 15.

### C30

- claim: `Remap` takes value, min1, max1, min2 and max2 (floats) and returns the value moved from the first range into the second, keeping its relative place.
- tag: documented
- source: https://geckwiki.com/index.php?title=Remap
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `Remap 5 0 10 0 100` returns a number other than 50.

### C31

- claim: `Sign` takes a float and returns 1 or -1 by the sign of the value. The page lists no third result, so what 0 gives is not documented.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sign
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `Sign -3` returns 1.

### C32

- claim: `GetVector3DDistance` takes x1, y1, z1, x2, y2 and z2 (floats) and returns the distance between the two points.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetVector3DDistance
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with 0 0 0 and 3 4 0 returns a number other than 5.

## Open questions

- Whether `Lerp` and `Remap` hold the result inside the target range for inputs outside the source range.
- What `Sign` returns for 0.
- What the float results of `PathToPoint` and `PathToRef` mean, and the unit of TargetAngle.
- Whether changes to alternate textures are stored in the save.
- The opcodes of these functions. The reference pages state none.
