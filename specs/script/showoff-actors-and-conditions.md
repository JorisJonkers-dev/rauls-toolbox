---
topic: showoff-actors-and-conditions
system: script
status: draft
---

# ShowOff NVSE script functions: creature values, equipment, counting actors and conditions

## Scope

Early ShowOff functions filed under actor, weapon, condition and player families, taken from the family listing after the names already specified in the other showoff files. 21 names. The remaining ShowOff names are left for later sessions.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetCreatureFootWeight | https://geckwiki.com/index.php?title=GetCreatureFootWeight | 2026-11-21 |
| GECK Wiki, GetCreatureTurningSpeed | https://geckwiki.com/index.php?title=GetCreatureTurningSpeed | 2026-11-21 |
| GECK Wiki, SetCreatureFootWeight | https://geckwiki.com/index.php?title=SetCreatureFootWeight | 2026-11-21 |
| GECK Wiki, SetCreatureTurningSpeed | https://geckwiki.com/index.php?title=SetCreatureTurningSpeed | 2026-11-21 |
| GECK Wiki, SetCreatureBaseScale | https://geckwiki.com/index.php?title=SetCreatureBaseScale | 2026-11-21 |
| GECK Wiki, SetCreatureReach | https://geckwiki.com/index.php?title=SetCreatureReach | 2026-11-21 |
| GECK Wiki, GetCalculatedEquippedWeight | https://geckwiki.com/index.php?title=GetCalculatedEquippedWeight | 2026-11-21 |
| GECK Wiki, UnequipItems | https://geckwiki.com/index.php?title=UnequipItems | 2026-11-21 |
| GECK Wiki, IsWeaponMelee | https://geckwiki.com/index.php?title=IsWeaponMelee | 2026-11-21 |
| GECK Wiki, IsWeaponRanged | https://geckwiki.com/index.php?title=IsWeaponRanged | 2026-11-21 |
| GECK Wiki, IsEquippedWeaponMelee | https://geckwiki.com/index.php?title=IsEquippedWeaponMelee | 2026-11-21 |
| GECK Wiki, IsEquippedWeaponRanged | https://geckwiki.com/index.php?title=IsEquippedWeaponRanged | 2026-11-21 |
| GECK Wiki, GetNumActorsInRangeFromRef | https://geckwiki.com/index.php?title=GetNumActorsInRangeFromRef | 2026-11-21 |
| GECK Wiki, GetNumCombatActorsFromActor | https://geckwiki.com/index.php?title=GetNumCombatActorsFromActor | 2026-11-21 |
| GECK Wiki, GetNumCompassHostiles | https://geckwiki.com/index.php?title=GetNumCompassHostiles | 2026-11-21 |
| GECK Wiki, IsActorInvisibleToPlayer | https://geckwiki.com/index.php?title=IsActorInvisibleToPlayer | 2026-11-21 |
| GECK Wiki, GetHitLocationLingering | https://geckwiki.com/index.php?title=GetHitLocationLingering | 2026-11-21 |
| GECK Wiki, GetVATSTargetable | https://geckwiki.com/index.php?title=GetVATSTargetable | 2026-11-21 |
| GECK Wiki, IsAnimPlayingExCond | https://geckwiki.com/index.php?title=IsAnimPlayingExCond | 2026-11-21 |
| GECK Wiki, IsJumping | https://geckwiki.com/index.php?title=IsJumping | 2026-11-21 |

## Claims

**Creature values**

### C1

- claim: `GetCreatureFootWeight` and `GetCreatureTurningSpeed` are called on an optional reference, take creatureBase (a form) and return a float for that creature base form, or for the base form of the reference; they return -1 when the form is not a creature. Both work in scripts and as conditions, the latter since version 1.25.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCreatureFootWeight
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetCreatureTurningSpeed (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetCreatureFootWeight` on an NPC base form returns a value other than -1.

### C2

- claim: `SetCreatureFootWeight`, `SetCreatureTurningSpeed`, `SetCreatureBaseScale` and `SetCreatureReach` take newVal and a creature base form, or are called on a reference, and return 1 on success. The value must be 0 or more. Foot weight, turning speed and scale are floats and reach is an integer. Reach is how far a melee attack carries; the page limits its relevance to creatures that carry no weapon and strike with their own bodies.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetCreatureFootWeight
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCreatureTurningSpeed (saved 2026-11-21), https://geckwiki.com/index.php?title=SetCreatureBaseScale (saved 2026-11-21), https://geckwiki.com/index.php?title=SetCreatureReach (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A negative newVal is accepted and `GetCreatureFootWeight` then returns it.

**Equipment**

### C3

- claim: `GetCalculatedEquippedWeight` is called on an actor and takes minWeight (float, default 0) and flagsMask; it returns the total weight of the equipped items as a float. Items lighter than minWeight are left out. The total reflects the light-items perk entry point, the heavy-weapon-weight perk entry point and the weapon mod effect that lowers weight, though the page says the last one is wrong when more than one mod with it is fitted. An item that fills several slots counts once.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCalculatedEquippedWeight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor with a weapon mod that lowers weight shows the unmodified weight in the total.

### C4

- claim: The `flagsMask` of `GetCalculatedEquippedWeight` and `UnequipItems` has one bit per equipment slot, in the same order as the slot list of `ToggleBipedSlotVisibility`: bit 0 head, 1 hair, 2 upper body, 3 left hand, 4 right hand, 5 weapon, 6 Pip-Boy, 7 backpack, 8 necklace, 9 headband, 10 hat, 11 eyeglasses, 12 nose ring, 13 earrings, 14 mask, 15 choker, 16 mouth object, 17 to 19 body add-ons 1 to 3. Three more bits are filters: bit 20 leaves out unplayable items, bit 21 quest items, bit 22 items that occupy no slot. A mask of 0 or no mask means every playable equipped item; the page's example with slot bits alone still counts an unplayable item in those slots.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCalculatedEquippedWeight
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=UnequipItems (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Mask 4 on `UnequipItems` removes the hat, or a mask with slot bits and bit 20 still acts on an unplayable item.

### C5

- claim: `UnequipItems` is called on an actor and takes flagsMask, noEquip (0 or 1, default 0), hideMessage (0 or 1, default 0) and triggerOnUnequip (0 or 1, default 1). With no arguments it unequips every playable equipped item. With noEquip set, the actor, the player too, cannot put the item on again until it is equipped through `EquipItem`, after which it behaves normally. hideMessage hides the unequip message shown to the player. triggerOnUnequip decides whether the OnUnequip script block runs.
- tag: documented
- source: https://geckwiki.com/index.php?title=UnequipItems
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With noEquip set to 1 the player can re-equip the item from the inventory menu.

**Weapon kind**

### C6

- claim: `IsWeaponMelee` and `IsWeaponRanged` are called on an optional reference, take weapon (a base form) and return 1 or 0, also as conditions; without weapon they use the base form of the caller. The page ties melee to weapon types 0 to 2 and ranged to types 3 to 13, so the result equals a test on the weapon type.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsWeaponMelee
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsWeaponRanged (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon of type 5 gives 1 from `IsWeaponMelee`.

### C7

- claim: `IsEquippedWeaponMelee` and `IsEquippedWeaponRanged` are called on an actor and tell whether its equipped weapon is melee, respectively ranged, in scripts and in conditions. With no weapon equipped, the melee one returns 1, the unarmed fists counting as melee, and the ranged one returns 0. The page advises against them in perk entry points such as the weapon damage calculation, because they also change the damage preview of weapons that are not equipped.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsEquippedWeaponMelee
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsEquippedWeaponRanged (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An unarmed actor gets 0 from `IsEquippedWeaponMelee`.

**Counting actors**

### C8

- claim: `GetNumActorsInRangeFromRef` is called on a reference and takes maxDistance (float, game units) and flagsBitMask; it returns how many actors are at or closer than that distance, in scripts and conditions. Bit 0 (value 1) excludes dead actors, bit 1 (value 2) excludes invisible ones, bit 2 (value 4) keeps only actors the caller detects; the last bit came in version 1.25. Invisible means that the Invisibility or Chameleon actor value is above 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumActorsInRangeFromRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With bit 0 set, a dead actor within range is still counted.

### C9

- claim: `GetNumCombatActorsFromActor` is called on an actor and takes maxDistance (float, default 0, meaning no distance check) and flagsBitMask; it returns how many actors in combat are its allies or its enemies. Bit 0 (1) includes combat allies, bit 1 (2) combat targets, bit 2 (4) excludes invisible actors and bit 3 (8) keeps only detected ones, the last from version 1.25. A mask of 0 or none counts both allies and targets. It works in conditions too.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumCombatActorsFromActor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the mask omitted only enemies are counted.

### C10

- claim: `GetNumCompassHostiles` takes maxRange (float, 0 or none means no limit) and flags, and returns how many hostile actors the compass shows, within maxRange game units when given. Flag value 1 excludes invisible actors. `IsActorInvisibleToPlayer` (version 1.80) is called on an actor, in scripts and conditions, and returns 1 when the compass hides it: its Invisibility or Chameleon actor value is above 0 and the player lacks the perk entry point that sees through that.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumCompassHostiles
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsActorInvisibleToPlayer (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor with Chameleon above 0 stays on the compass and `IsActorInvisibleToPlayer` returns 1 for a player without the perk effect.

**Conditions and state**

### C11

- claim: `GetHitLocationLingering` (version 1.80) is called on a reference and works only as a condition. It returns the hit location as an integer like `GetHitLocation`, but the value stays available after the hit, which suits conditions on the perk entry point for weapon damage, where the plain function expires too soon.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHitLocationLingering
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In a damage-calculation perk condition `GetHitLocation` and `GetHitLocationLingering` give the same result.

### C12

- claim: `GetVATSTargetable` (version 1.80) is called on a reference and returns 1 when VATS could target it at all. This covers more than the setting made by `SetVATSTargetable`: a disabled reference gives 0. It works in scripts and conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetVATSTargetable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A disabled reference returns 1.

### C13

- claim: `IsAnimPlayingExCond` is called on a reference and takes category and subType (the page heads the second as optional); it is the form of `IsAnimPlayingEx` for conditions, which allow two arguments. The categories are 1 miscellaneous, 2 movement, 3 attack, 4 reload and 5 weapon jam. The page advises `IsAnimPlayingEx` in scripts.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsAnimPlayingExCond
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function returns 1 for category 3 while the actor attacks, and a script using `IsAnimPlayingEx` with the same two values disagrees.

### C14

- claim: `IsJumping` (version 1.65) is called on an actor; its page marks it as deprecated and as broken. The intent was a test that is true during a jump and false from the moment of landing, sooner than a test on the jump animation, so that a held jump key shows as separate jumps. What it does instead, per the page: it is true for an airborne player who did not jump as well, which makes it no different from `IsInAir`.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsJumping
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: `IsJumping` returns 0 for a player who walked off a ledge and is falling.

## Compatibility notes

Nothing here relies on form width. The slot masks use bits 0 to 19 of a 32-bit integer and stay valid for the extender versions of record.

## Open questions

- What are the extra flag bits after bit 19 for `GetCalculatedEquippedWeight` and `UnequipItems`? The saved pages list them in a table that this file did not read in full.
- Does `IsAnimPlayingExCond` accept the same sub-types as `IsAnimPlayingEx`? The saved page lists them per category and this file did not take them over.
