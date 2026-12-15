---
topic: jip-actors-3
system: script
status: draft
---

# JIP LN NVSE script functions: actors, part 3: equipment, factions, falling, the current hit and standing surfaces

## Scope

The third part of the plugin's actor functions in register order: what an actor has equipped, excluded combat actions, factions and followers, fall time, the ground under an actor, the functions that read the hit that is being processed in a hit script, the impact material, packages, poison, ragdoll, killers and kill experience, and merchant containers.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetEquippedData | https://geckwiki.com/index.php?title=GetEquippedData | 2026-11-21 |
| GECK Wiki, GetEquippedEx | https://geckwiki.com/index.php?title=GetEquippedEx | 2026-11-21 |
| GECK Wiki, GetEquippedItemRef | https://geckwiki.com/index.php?title=GetEquippedItemRef | 2026-11-21 |
| GECK Wiki, GetEquippedWeaponPoison | https://geckwiki.com/index.php?title=GetEquippedWeaponPoison | 2026-11-21 |
| GECK Wiki, GetExcludedCombatActions | https://geckwiki.com/index.php?title=GetExcludedCombatActions | 2026-11-21 |
| GECK Wiki, GetFactions | https://geckwiki.com/index.php?title=GetFactions | 2026-11-21 |
| GECK Wiki, GetInFactionList | https://geckwiki.com/index.php?title=GetInFactionList | 2026-11-21 |
| GECK Wiki, GetFollowers | https://geckwiki.com/index.php?title=GetFollowers | 2026-11-21 |
| GECK Wiki, GetFallTimeElapsed | https://geckwiki.com/index.php?title=GetFallTimeElapsed | 2026-11-21 |
| GECK Wiki, GetFallTimeRemaining | https://geckwiki.com/index.php?title=GetFallTimeRemaining | 2026-11-21 |
| GECK Wiki, GetGroundMaterial | https://geckwiki.com/index.php?title=GetGroundMaterial | 2026-11-21 |
| GECK Wiki, GetObjectUnderFeet | https://geckwiki.com/index.php?title=GetObjectUnderFeet | 2026-11-21 |
| GECK Wiki, GetImpactMaterialType | https://geckwiki.com/index.php?title=GetImpactMaterialType | 2026-11-21 |
| GECK Wiki, GetHitAttacker | https://geckwiki.com/index.php?title=GetHitAttacker | 2026-11-21 |
| GECK Wiki, GetHitWeapon | https://geckwiki.com/index.php?title=GetHitWeapon | 2026-11-21 |
| GECK Wiki, GetHitProjectile | https://geckwiki.com/index.php?title=GetHitProjectile | 2026-11-21 |
| GECK Wiki, GetHitHealthDamage | https://geckwiki.com/index.php?title=GetHitHealthDamage | 2026-11-21 |
| GECK Wiki, GetHitFatigueDamage | https://geckwiki.com/index.php?title=GetHitFatigueDamage | 2026-11-21 |
| GECK Wiki, GetHitLimbDamage | https://geckwiki.com/index.php?title=GetHitLimbDamage | 2026-11-21 |
| GECK Wiki, GetHitBaseWeaponDamage | https://geckwiki.com/index.php?title=GetHitBaseWeaponDamage | 2026-11-21 |
| GECK Wiki, GetHitExtendedFlag | https://geckwiki.com/index.php?title=GetHitExtendedFlag | 2026-11-21 |
| GECK Wiki, GetHit3DData | https://geckwiki.com/index.php?title=GetHit3DData | 2026-11-21 |
| GECK Wiki, GetInterruptPackage | https://geckwiki.com/index.php?title=GetInterruptPackage | 2026-11-21 |
| GECK Wiki, GetIsPoisoned | https://geckwiki.com/index.php?title=GetIsPoisoned | 2026-11-21 |
| GECK Wiki, GetIsRagdolled | https://geckwiki.com/index.php?title=GetIsRagdolled | 2026-11-21 |
| GECK Wiki, GetKiller | https://geckwiki.com/index.php?title=GetKiller | 2026-11-21 |
| GECK Wiki, GetKillXP | https://geckwiki.com/index.php?title=GetKillXP | 2026-11-21 |
| GECK Wiki, GetLeveledActorBase | https://geckwiki.com/index.php?title=GetLeveledActorBase | 2026-11-21 |
| GECK Wiki, GetMerchantContainer | https://geckwiki.com/index.php?title=GetMerchantContainer | 2026-11-21 |

## Claims

**Equipment**

### C1

- claim: `GetEquippedData`, short form `GetEqData`, is called on an actor, takes equipSlot (0 to 19) and returns an array holding the item form and, where they apply, its health and its weapon-mod flags. It resembles the extender's function that returns the equipped object. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedData
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The array holds only the form.

### C2

- claim: `GetEquippedEx` takes itemList (a form list) and returns the first item of the list that the actor has equipped, or 0 when none is.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With two listed items equipped it returns an item that is not on the list.

### C3

- claim: `GetEquippedItemRef` takes equipSlotID (0 to 19) and returns the inventory reference of the item worn in that slot. The page gives the slots: 0 head, 1 hair, 2 upper body, 3 left hand, 4 right hand, 5 weapon, 6 Pip-Boy, 7 backpack, 8 necklace, 9 headband, 10 hat, 11 glasses, 12 nose ring, 13 earrings, 14 mask, 15 choker, 16 mouth object, 17 to 19 body add-ons 1 to 3.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedItemRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Slot 5 returns the reference of the worn armour.

### C4

- claim: `GetEquippedWeaponPoison` returns the ingestible applied as poison to the weapon the actor has equipped, if any.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedWeaponPoison
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns the weapon.

### C5

- claim: `GetExcludedCombatActions` returns a bit mask of the kinds of combat AI action that the actor is barred from doing. The page points at `SetExcludedCombatActions` for the setting.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetExcludedCombatActions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The mask of an actor with no exclusions is not 0.

**Factions and followers**

### C6

- claim: `GetFactions` is called on a reference and takes baseActor, optional, and returns an array of factions. With baseActor it gives the default factions of that base actor; without it, every faction the calling actor reference belongs to now. `GetInFactionList` takes factionList, a form list, and returns 1 when the actor is in at least one of its factions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFactions
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetInFactionList (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Without the argument the array holds only the default factions of the base.

### C7

- claim: `GetFollowers` is called on a reference and returns an array of the actors that follow it at this moment.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFollowers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The array holds actors the caller follows.

**Falling and the ground**

### C8

- claim: `GetFallTimeElapsed` returns how long the actor has been falling, as a float; `GetFallTimeRemaining` returns how long until it will hit the ground if it is falling.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFallTimeElapsed
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetFallTimeRemaining (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The elapsed time of a falling actor does not grow.

### C9

- claim: `GetGroundMaterial` is called on an actor and returns the material of the surface under it as an integer, or -1 when the caller is not an actor or is in the air. The page lists 0 stone, 1 dirt, 2 grass, 3 glass, 4 metal, 5 wood, 6 organic, 7 cloth, 8 water, 9 hollow metal. `GetObjectUnderFeet` returns the object reference the actor stands on.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGroundMaterial
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetObjectUnderFeet (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor standing on grass returns 1.

### C10

- claim: `GetImpactMaterialType` takes baseActor and returns the impact material used when that actor is hit. It has the numbers of the ground material list and adds 10 organic bug and 11 organic glow.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetImpactMaterialType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A bug creature returns 6.

**The hit being processed**

### C11

- claim: The functions of this group may be called only from a hit block of an actor script, from the extender's hit event handlers, or from the start block of a script effect in the impact script of an ammo form. Each page says so in the same terms. Outside them the pages promise no result.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHitAttacker
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: One of these functions returns the details of the latest hit when called from an ordinary script.

### C12

- claim: `GetHitAttacker` returns the actor that struck the current hit, if any. `GetHitWeapon` returns the base weapon form it was struck with, if any. `GetHitProjectile` returns the projectile or explosion reference of the hit, if any.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHitAttacker
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetHitWeapon (saved 2026-11-21), https://geckwiki.com/index.php?title=GetHitProjectile (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetHitWeapon` returns an inventory reference.

### C13

- claim: `GetHitProjectile` also tells apart the firings of the extender's hit event, which may come several times for one apparent hit. Its result is then one of three kinds, which the page numbers 1 (no valid reference), 2 (a projectile reference) and 3 (an explosion reference), and the page names a user-defined function, `GetHitTypeUDF`, that reports the kind. The numbers are not an order in time: for an explosion that strikes an actor directly the page gives the order projectile, no reference, explosion. Per kind the page records where the health damage of C14 can be trusted. Kind 1: trustworthy for an ordinary melee hit, which fires once; not trustworthy when it comes just before an explosion firing, nor for the several firings of a flamethrower-like weapon. Kind 2: trustworthy; a thrown weapon fires it once, a shotgun-like weapon once per pellet with the damage of that pellet, and a flamethrower-like weapon once. Kind 3: the firing to read explosion damage from, with one stated exception, two explosions set off together, where the total is wrong.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHitProjectile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The hit event runs only once for an explosion that hits directly, or a shotgun-like weapon fires the handler once for all pellets.

### C14

- claim: `GetHitHealthDamage`, `GetHitFatigueDamage` and `GetHitLimbDamage` return as floats the damage the current hit did to health, fatigue and limb. A hit from an explosion always gives 0 for the limb damage, even when the explosion damaged limbs. The page for the health damage advises checking the kind of hit event with `GetHitProjectile` before relying on its value. The limb that was hit is read with another function, `GetHitLocation`.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHitHealthDamage
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetHitFatigueDamage (saved 2026-11-21), https://geckwiki.com/index.php?title=GetHitLimbDamage (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The limb damage of an explosion hit is above 0.

### C15

- claim: `GetHitBaseWeaponDamage` returns the base damage of the hitting weapon as a float, with the effect of the shooter's skill and the weapon's condition included.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHitBaseWeaponDamage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The value ignores the weapon's condition.

### C16

- claim: `GetHitExtendedFlag` takes flagID, 0 to 8, and returns 1 when that flag holds for the current hit, else 0. The flags: 0 the target was blocking; 1 critical hit; 2 fatal hit, which for an essential target means knocked out and otherwise killed; 3 a limb was dismembered; 4 a limb exploded; 5 a limb was crippled; 6 the target's weapon broke; 7 sneak attack; 8 hit by an explosion. Flag 3 is unreliable with automatic melee weapons: once a limb has been cut off, every later hit of such a weapon on that limb reports it as set.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHitExtendedFlag
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Flag 1 is set on a non-critical hit.

### C17

- claim: `GetHit3DData` takes dataType, 0 to 2, and returns an array that describes the point of the hit in world space: type 0 gives x, y, z as elements 0 to 2, type 1 the three angles as elements 0 to 2, type 2 both, position first and angles as elements 3 to 5. For a hit from an explosion all elements are 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHit3DData
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Type 2 returns an array of three elements.

**Status, packages and kills**

### C18

- claim: `GetInterruptPackage` returns the interrupt AI package the actor follows now. `GetIsPoisoned` returns 1 when the actor is under a poison effect and may serve as a condition. `GetIsRagdolled` returns 1 when the actor is in ragdoll mode, for instance thrown by an explosion or pushed away; it works in scripts and conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInterruptPackage
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetIsPoisoned (saved 2026-11-21), https://geckwiki.com/index.php?title=GetIsRagdolled (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A knocked-down actor in ragdoll mode returns 0.

### C19

- claim: `GetKiller` returns the actor that killed the caller, if any; a disabled actor loses its killer data. `GetKillXP` returns the experience the player gets for killing the actor, as a float. A companion's kill also gives it unless a setting of lStewieAl's Tweaks is on. The function leaves out the perk entry point that adjusts experience; the page shows applying it with `GetPerkModifier` and mode number 9.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetKiller
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetKillXP (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The experience of a companion's kill is 0 when the setting is off.

### C20

- claim: `GetLeveledActorBase` is called on a reference to a leveled actor and returns the base form that lies beneath it; its page is one line and says no more than that. `GetMerchantContainer` is called on an actor and returns the reference of the container that holds its wares as a merchant; the page points to `SetMerchantContainer` and `RemoveMerchantContainer`, and the function came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLeveledActorBase
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetMerchantContainer (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The leveled base is the leveled list.

**Compatibility notes**

### C21

- claim: The pages of this file give their numbers as plain integers that scripts pass and compare as written: equipment slots 0 to 19, ground materials 0 to 9, impact materials 0 to 11, hit flags 0 to 8, position data types 0 to 2. The hit functions are defined only for the contexts named in C11.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHitExtendedFlag
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page of the family gives a number outside one of these ranges.

## Open questions

- Which slot numbers the equipment functions accept above 19; the pages give 0 to 19 only.
- Which values the excluded combat actions mask uses; its page points at the setter.
- Whether the hit functions return the values of the last hit when called outside a hit script.
- What `GetFallTimeRemaining` returns for an actor that is not falling.
- The opcodes of these functions. The reference pages state none.
