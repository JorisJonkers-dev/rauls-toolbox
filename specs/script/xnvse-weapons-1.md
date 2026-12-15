---
topic: xnvse-weapons-1
system: script
status: draft
---

# xNVSE script functions: weapon fields, part 1: shared rules, damage and ammunition

## Scope

The functions of the script extender that read and write the fields of a weapon's base form, as their reference pages give them. Part 1 holds the rules all of them share and the fields for damage, critical hits, ammunition and clip. Part 2 holds range, accuracy, animation and timing; part 3 holds type, requirements, flags, rumble and weapon mods.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetWeaponClipRounds | https://geckwiki.com/index.php?title=GetWeaponClipRounds | 2026-11-21 |
| GECK Wiki, SetWeaponClipRounds | https://geckwiki.com/index.php?title=SetWeaponClipRounds | 2026-11-21 |
| GECK Wiki, GetArmorDT | https://geckwiki.com/index.php?title=GetArmorDT | 2026-11-21 |
| GECK Wiki, SetAttackDamage | https://geckwiki.com/index.php?title=SetAttackDamage | 2026-11-21 |
| GECK Wiki, GetWeaponRegenRate | https://geckwiki.com/index.php?title=GetWeaponRegenRate | 2026-11-21 |
| GECK Wiki, GetAttackDamage | https://geckwiki.com/index.php?title=GetAttackDamage | 2026-11-21 |
| GECK Wiki, GetWeaponCritChance | https://geckwiki.com/index.php?title=GetWeaponCritChance | 2026-11-21 |
| GECK Wiki, SetWeaponCritChance | https://geckwiki.com/index.php?title=SetWeaponCritChance | 2026-11-21 |
| GECK Wiki, GetWeaponCritDamage | https://geckwiki.com/index.php?title=GetWeaponCritDamage | 2026-11-21 |
| GECK Wiki, SetWeaponCritDamage | https://geckwiki.com/index.php?title=SetWeaponCritDamage | 2026-11-21 |
| GECK Wiki, GetWeaponCritEffect | https://geckwiki.com/index.php?title=GetWeaponCritEffect | 2026-11-21 |
| GECK Wiki, SetWeaponCritEffect | https://geckwiki.com/index.php?title=SetWeaponCritEffect | 2026-11-21 |
| GECK Wiki, GetWeaponLimbDamageMult | https://geckwiki.com/index.php?title=GetWeaponLimbDamageMult | 2026-11-21 |
| GECK Wiki, SetWeaponLimbDamageMult | https://geckwiki.com/index.php?title=SetWeaponLimbDamageMult | 2026-11-21 |
| GECK Wiki, GetWeaponResistType | https://geckwiki.com/index.php?title=GetWeaponResistType | 2026-11-21 |
| GECK Wiki, SetWeaponResistType | https://geckwiki.com/index.php?title=SetWeaponResistType | 2026-11-21 |
| GECK Wiki, GetWeaponAmmo | https://geckwiki.com/index.php?title=GetWeaponAmmo | 2026-11-21 |
| GECK Wiki, SetWeaponAmmo | https://geckwiki.com/index.php?title=SetWeaponAmmo | 2026-11-21 |
| GECK Wiki, GetWeaponAmmoUse | https://geckwiki.com/index.php?title=GetWeaponAmmoUse | 2026-11-21 |
| GECK Wiki, SetWeaponAmmoUse | https://geckwiki.com/index.php?title=SetWeaponAmmoUse | 2026-11-21 |
| GECK Wiki, GetWeaponNumProjectiles | https://geckwiki.com/index.php?title=GetWeaponNumProjectiles | 2026-11-21 |
| GECK Wiki, SetWeaponNumProjectiles | https://geckwiki.com/index.php?title=SetWeaponNumProjectiles | 2026-11-21 |
| GECK Wiki, GetWeaponProjectile | https://geckwiki.com/index.php?title=GetWeaponProjectile | 2026-11-21 |
| GECK Wiki, SetWeaponProjectile | https://geckwiki.com/index.php?title=SetWeaponProjectile | 2026-11-21 |
| GECK Wiki, SetWeaponRegenRate | https://geckwiki.com/index.php?title=SetWeaponRegenRate | 2026-11-21 |
| GECK Wiki, GetWeaponCanUseAmmo | https://geckwiki.com/index.php?title=GetWeaponCanUseAmmo | 2026-11-21 |
| GECK Wiki, GetAmmoSpeed | https://geckwiki.com/index.php?title=GetAmmoSpeed | 2026-11-21 |
| GECK Wiki, GetAmmoCasing | https://geckwiki.com/index.php?title=GetAmmoCasing | 2026-11-21 |
| GECK Wiki, GetAmmoConsumedPercent | https://geckwiki.com/index.php?title=GetAmmoConsumedPercent | 2026-11-21 |
| GECK Wiki, SetAmmoConsumedPercent | https://geckwiki.com/index.php?title=SetAmmoConsumedPercent | 2026-11-21 |

## Claims

**Rules the whole family shares**

### C1

- claim: Every function of this family works on a base form. The form is the last argument and is optional. When it is left out the function must be called on a reference, and it then uses that reference's base form.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponClipRounds
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeaponClipRounds (saved 2026-11-21), https://geckwiki.com/index.php?title=GetArmorDT (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A getter called with no argument and on no reference returns the field of some weapon.

### C2

- claim: A setter changes the base form, so the new value holds for every reference of that base form at once, whichever reference the call was made on. When a base form is given as argument, a reference the call is made on is ignored.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAttackDamage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a setter is called on one placed weapon, a second placed weapon of the same base form still reads the old value.

### C3

- claim: A setter called on a reference whose base form has no such field does nothing; the page's example is setting attack damage on the player.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAttackDamage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Such a call changes a value that a getter can read back.

### C4

- claim: The pages file most getters of this family as condition functions as well, so they can stand in the editor's condition lists.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponRegenRate
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetAttackDamage (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A getter filed as a condition function is refused in a condition list by the editor with the extender loaded.

**Damage and critical hits**

### C5

- claim: `GetAttackDamage`, short form `GetDamage`, returns the attack damage as an integer. Its one argument, BaseForm (a base form of a weapon, a creature or a water type), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender. The page names those three kinds of form as the ones it works on.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAttackDamage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon, a creature or a water type and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C6

- claim: `SetAttackDamage`, short form `SetDamage`, sets the attack damage. It takes damage (integer) first and then BaseForm (a base form of a weapon, a creature or a water type), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender. For a creature this is the damage of its unarmed attack.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAttackDamage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetAttackDamage` on the same base form returns a value other than the one set.

### C7

- claim: `GetWeaponCritChance`, short form `GetCritPerc`, returns the weapon's chance of a critical hit as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponCritChance
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C8

- claim: `SetWeaponCritChance`, short form `SetCritPerc`, sets the weapon's chance of a critical hit. It takes critChance (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponCritChance
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponCritChance` on the same base form returns a value other than the one set.

### C9

- claim: `GetWeaponCritDamage`, short form `GetCritDam`, returns the weapon's critical damage as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponCritDamage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C10

- claim: `SetWeaponCritDamage` sets the weapon's critical damage. It takes critDam (integer) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender. Its page lists no short form, and gives the value as an integer where the getter's page gives a float.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponCritDamage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponCritDamage` on the same base form returns a value other than the one set.

### C11

- claim: `GetWeaponCritEffect`, short form `GetCritEffect`, returns the actor effect that the weapon applies on a critical hit as a base form. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponCritEffect
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C12

- claim: `SetWeaponCritEffect`, short form `SetCritEffect`, sets the actor effect that the weapon applies on a critical hit. It takes magicItem (base form) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponCritEffect
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponCritEffect` on the same base form returns a value other than the one set.

### C13

- claim: `GetWeaponLimbDamageMult`, short form `GetLimbDamageMult`, returns the weapon's multiplier for damage to limbs as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponLimbDamageMult
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C14

- claim: `SetWeaponLimbDamageMult`, short form `SetLimbDamageMult`, sets the weapon's multiplier for damage to limbs. It takes limbDamageMult (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponLimbDamageMult
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponLimbDamageMult` on the same base form returns a value other than the one set.

### C15

- claim: `GetWeaponResistType`, short form `GetWeaponResist`, returns the weapon's resistance type, which is an actor value and is given by its actor value code as an integer. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponResistType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C16

- claim: `SetWeaponResistType`, short form `SetWeaponResist`, sets the weapon's resistance type, given as an actor value code. It takes ResistanceCode (integer) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponResistType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponResistType` on the same base form returns a value other than the one set.

**Ammunition and clip**

### C17

- claim: `GetWeaponAmmo`, short form `GetAmmo`, returns what the weapon is loaded with as a base form. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAmmo
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C18

- claim: The form `GetWeaponAmmo` returns is either one ammunition form (type code 41) or a form list of several ammunition forms (type code 85); in New Vegas a weapon may hold either. A weapon that uses no ammunition gives 0. A script tells the two apart by asking for the type of the result.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAmmo
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a weapon whose record names a list of ammunition, the result has type code 41.

### C19

- claim: `SetWeaponAmmo`, short form `SetAmmo`, sets what the weapon is loaded with, one ammunition form or a form list of them. It takes newAmmo (base form) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponAmmo
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponAmmo` on the same base form returns a value other than the one set.

### C20

- claim: `GetWeaponAmmoUse`, short form `GetAmmoUse`, returns how much ammunition one shot of the weapon uses as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAmmoUse
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C21

- claim: `SetWeaponAmmoUse`, short form `SetAmmoUse`, sets how much ammunition one shot of the weapon uses. It takes ammoUse (integer) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponAmmoUse
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponAmmoUse` on the same base form returns a value other than the one set.

### C22

- claim: `GetWeaponClipRounds`, short form `GetClipSize`, returns the weapon's clip size as an integer. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponClipRounds
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C23

- claim: `SetWeaponClipRounds`, short form `SetClipSize`, sets the weapon's clip size. It takes clipRounds (integer) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponClipRounds
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponClipRounds` on the same base form returns a value other than the one set.

### C24

- claim: `GetWeaponNumProjectiles`, short form `GetNumProj`, returns how many projectiles one shot of the weapon fires as an integer. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponNumProjectiles
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C25

- claim: `SetWeaponNumProjectiles`, short form `SetNumProj`, sets how many projectiles one shot of the weapon fires. It takes numProjectiles (integer) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponNumProjectiles
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponNumProjectiles` on the same base form returns a value other than the one set.

### C26

- claim: `GetWeaponProjectile`, short form `GetWeapProj`, returns the projectile form the weapon fires as a base form. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender. Its syntax line shows no calling reference, unlike the rest of the family.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponProjectile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C27

- claim: `SetWeaponProjectile`, short form `SetProjectile`, sets the projectile form the weapon fires. It takes newProjectile (base form) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponProjectile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponProjectile` on the same base form returns a value other than the one set.

### C28

- claim: `GetWeaponRegenRate` returns the rate at which the weapon regenerates ammunition as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It was added by the New Vegas extender. It can be used as a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponRegenRate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C29

- claim: `SetWeaponRegenRate` sets the rate at which the weapon regenerates ammunition. It takes regenRate (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It was added by the New Vegas extender. Unlike the other setters it returns a flag that tells whether it succeeded.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponRegenRate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponRegenRate` on the same base form returns a value other than the one set.

### C30

- claim: `GetWeaponCanUseAmmo` returns 1 when a weapon can be loaded with a given ammunition form and 0 when not. The weapon is a base form argument or the base form of the calling reference. It was added by the New Vegas extender and can be a condition. The page's syntax line names only the weapon argument, although the description needs an ammunition argument as well: the argument list is incomplete on the page.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponCanUseAmmo
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with two forms, ammunition and weapon in either order, fails to compile.

**Ammunition forms**

### C31

- claim: `GetAmmoSpeed` returns the speed of the ammunition's projectile as a float. Its one argument, Ammo (a base form of ammunition), is optional: without it the function reads the base form of the reference it is called on. It was added by the New Vegas extender. It can be used as a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAmmoSpeed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some ammunition and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C32

- claim: `GetAmmoCasing` returns the casing item that the ammunition leaves behind as a form. Its one argument, ammo (a base form of ammunition), is optional: without it the function reads the base form of the reference it is called on. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAmmoCasing
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some ammunition and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C33

- claim: `GetAmmoConsumedPercent` returns the percentage chance that using the ammunition yields an empty casing as a float. Its one argument, ammo (a base form of ammunition), is optional: without it the function reads the base form of the reference it is called on. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAmmoConsumedPercent
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some ammunition and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C34

- claim: `SetAmmoConsumedPercent` sets the percentage chance that using the ammunition yields an empty casing. It takes newPercent (float) first and then ammo (a base form of ammunition), which is optional: without it the base form of the reference it is called on is changed. It was added in version 6.3.1 of the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAmmoConsumedPercent
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetAmmoConsumedPercent` on the same base form returns a value other than the one set.

## Open questions

- Whether a field changed by a setter of this family is written to the save or lasts for the session only. The pages do not say.
- Whether a weapon already drawn takes a changed field at once or only when it is drawn again.
- The full argument list of `GetWeaponCanUseAmmo`.
- What a getter returns when it is given a form of another kind.
- The opcodes of these functions. The reference pages state none.
