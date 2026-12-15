---
topic: xnvse-equipment
system: script
status: draft
---

# xNVSE script functions: equipped items, loaded ammunition and armour fields

## Scope

The functions of the script extender on what an actor wears and has loaded, and the armour fields. Weapon fields are in xnvse-weapons-1 to 3; item condition, value, hotkeys and tokens are in xnvse-items; inventory references are in xnvse-inventory-refs.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetEquippedObject | https://geckwiki.com/index.php?title=GetEquippedObject | 2026-11-21 |
| GECK Wiki, EquipItem2 | https://geckwiki.com/index.php?title=EquipItem2 | 2026-11-21 |
| GECK Wiki, EquipMe | https://geckwiki.com/index.php?title=EquipMe | 2026-11-21 |
| GECK Wiki, UnequipMe | https://geckwiki.com/index.php?title=UnequipMe | 2026-11-21 |
| GECK Wiki, SetEquippedCurrentHealth | https://geckwiki.com/index.php?title=SetEquippedCurrentHealth | 2026-11-21 |
| GECK Wiki, GetEquippedWeaponCanUseAmmo | https://geckwiki.com/index.php?title=GetEquippedWeaponCanUseAmmo | 2026-11-21 |
| GECK Wiki, GetEquippedWeaponUsesAmmoList | https://geckwiki.com/index.php?title=GetEquippedWeaponUsesAmmoList | 2026-11-21 |
| GECK Wiki, HasAmmoEquipped | https://geckwiki.com/index.php?title=HasAmmoEquipped | 2026-11-21 |
| GECK Wiki, IsEquippedAmmoInList | https://geckwiki.com/index.php?title=IsEquippedAmmoInList | 2026-11-21 |
| GECK Wiki, GetPlayerCurrentAmmo | https://geckwiki.com/index.php?title=GetPlayerCurrentAmmo | 2026-11-21 |
| GECK Wiki, GetPlayerCurrentAmmoRounds | https://geckwiki.com/index.php?title=GetPlayerCurrentAmmoRounds | 2026-11-21 |
| GECK Wiki, SetPlayerCurrentAmmoRounds | https://geckwiki.com/index.php?title=SetPlayerCurrentAmmoRounds | 2026-11-21 |
| GECK Wiki, GetArmorDT | https://geckwiki.com/index.php?title=GetArmorDT | 2026-11-21 |
| GECK Wiki, SetArmorDT | https://geckwiki.com/index.php?title=SetArmorDT | 2026-11-21 |
| GECK Wiki, SetArmorArmorRating | https://geckwiki.com/index.php?title=SetArmorArmorRating | 2026-11-21 |
| GECK Wiki, IsPowerArmor | https://geckwiki.com/index.php?title=IsPowerArmor | 2026-11-21 |
| GECK Wiki, SetIsPowerArmor | https://geckwiki.com/index.php?title=SetIsPowerArmor | 2026-11-21 |

## Claims

**Equipping**

### C1

- claim: `GetEquippedObject`, short form `GetEqObj`, is called on an actor, takes SlotID (integer) and returns the base form of the item the actor wears in that slot, or 0 when the slot is empty. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedObject
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call for the weapon slot of an unarmed actor returns a form.

### C2

- claim: Equipment slots are numbered 0 to 19: 0 head, 1 hair, 2 upper body (the usual slot of armour and clothing), 3 left hand, 4 right hand, 5 weapon, 6 Pip-Boy, 7 backpack, 8 necklace, 9 headband, 10 hat, 11 eyeglasses, 12 nose ring, 13 earrings, 14 mask, 15 choker, 16 object in the mouth, 17 to 19 the three body add-ons. The same numbers are the bit numbers of the slot masks in xnvse-bits.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedObject
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The drawn weapon of an actor is returned for a slot other than 5.

### C3

- claim: `EquipItem2` is called on an actor and takes Object (the item), and two flags, NoUnequipFlag and HideEquipMessageFlag. It makes the actor equip the item and runs the item script's block for being equipped, which the game's own equip function does not do. The first flag forbids taking the item off again, the second hides the message. The page marks the function as outdated in favour of a function of another plugin that does the same.
- tag: documented
- source: https://geckwiki.com/index.php?title=EquipItem2
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The item's equip block does not run after the call.

### C4

- claim: `EquipMe` and `UnequipMe` take nothing and are called on an item: the item is put on, or taken off, the actor in whose inventory it is. `EquipMe` also works on an inventory reference; the page of `UnequipMe` does not say so.
- tag: documented
- source: https://geckwiki.com/index.php?title=EquipMe
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=UnequipMe (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `EquipMe` called on an inventory reference of an item in an actor's inventory leaves the item unequipped.

### C5

- claim: `SetEquippedCurrentHealth`, short form `SetEqCurHealth`, is called on an actor and takes newHealth (float) and equipmentSlotID (integer). It sets the condition of the item worn in that slot. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEquippedCurrentHealth
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call the item's condition shown in the inventory is unchanged.

**What is equipped and loaded**

### C6

- claim: `GetEquippedWeaponCanUseAmmo` is called on an actor, takes Ammo (form) and returns 1 when the actor's equipped weapon can be loaded with that ammunition, else 0. It can be a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedWeaponCanUseAmmo
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 1 for ammunition outside the weapon's list.

### C7

- claim: `GetEquippedWeaponUsesAmmoList` is called on an actor, takes ammoList (form list) and returns 1 when the actor's equipped weapon uses that list as its ammunition, else 0. It can be a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedWeaponUsesAmmoList
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 1 for a list that merely shares one entry with the weapon's list.

### C8

- claim: `HasAmmoEquipped`, short form `IsAmmoEquipped`, is called on an actor, takes Ammo (form) and returns 1 when the actor has that ammunition equipped now, else 0. It can be a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=HasAmmoEquipped
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 1 for ammunition that is in the inventory but not loaded.

### C9

- claim: `IsEquippedAmmoInList` is called on an actor, takes ammoList (form list) and returns 1 when the ammunition the actor has equipped is a member of the list, else 0. It can be a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsEquippedAmmoInList
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 0 while the equipped ammunition is a member of the list.

### C10

- claim: `GetPlayerCurrentAmmo` takes nothing and returns the base form of the ammunition loaded in the player's weapon.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPlayerCurrentAmmo
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns the weapon's ammunition list instead of one ammunition form.

### C11

- claim: `GetPlayerCurrentAmmoRounds` takes nothing and returns, as an integer, how many rounds are in the clip of the player's weapon. `SetPlayerCurrentAmmoRounds` takes count (integer) and sets that number; it returns nothing. The syntax lines show a calling reference on both, which the descriptions do not use: they always mean the player.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPlayerCurrentAmmoRounds
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetPlayerCurrentAmmoRounds (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting 3 the getter returns a value other than 3.

**Armour**

### C12

- claim: `GetArmorDT` returns the damage threshold as an integer. Its one argument, Armor (a base form of armour), is optional: without it the function reads the base form of the reference it is called on. It was added by the New Vegas extender. It can be a condition. The setter's page takes a float for the same field.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetArmorDT
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some armour and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C13

- claim: `SetArmorDT` sets the damage threshold. It takes DT (float) first and then Armor (a base form of armour), which is optional: without it the base form of the reference it is called on is changed. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetArmorDT
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetArmorDT` on the same base form returns a value other than the one set.

### C14

- claim: `SetArmorArmorRating`, short form `SetArmorAR`, sets the damage resistance, also called armour rating. It takes newDR (integer) first and then Armor (a base form of armour), which is optional: without it the base form of the reference it is called on is changed. It was added by the New Vegas extender. The value is a hundred times the resistance that takes effect: 2000 stands for a resistance of 20.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetArmorArmorRating
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C15

- claim: `IsPowerArmor`, short form `IsPA`, returns whether the item counts as power armour as 0 or 1. Its one argument, form (a base form of armour or another wearable item), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender. It can be a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsPowerArmor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some armour or another wearable item and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C16

- claim: `SetIsPowerArmor`, short form `SetIsPA`, sets whether the item counts as power armour. It takes isPA (0 or 1) first and then form (a base form of armour), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetIsPowerArmor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `IsPowerArmor` on the same base form returns a value other than the one set.

## Open questions

- Whether `EquipItem2` with NoUnequipFlag also blocks unequipping by script.
- What `GetEquippedObject` returns for a slot number above 19.
- Whether `GetArmorDT` cuts a fractional threshold, since it returns an integer and the setter takes a float.
- Whether `SetPlayerCurrentAmmoRounds` accepts a number above the clip size.
- The opcodes of these functions. The reference pages state none.
