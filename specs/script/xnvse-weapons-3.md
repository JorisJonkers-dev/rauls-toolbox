---
topic: xnvse-weapons-3
system: script
status: draft
---

# xNVSE script functions: weapon fields, part 3: type, requirements, flags, rumble and weapon mods

## Scope

Continues part 1, whose shared rules apply: the weapon fields for type, grip, skill and strength requirements, the two flag sets, controller rumble, and the functions on weapon mods. Functions on what an actor has equipped are in xnvse-equipment.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetWeaponType | https://geckwiki.com/index.php?title=GetWeaponType | 2026-11-21 |
| GECK Wiki, SetWeaponType | https://geckwiki.com/index.php?title=SetWeaponType | 2026-11-21 |
| GECK Wiki, GetWeaponHandGrip | https://geckwiki.com/index.php?title=GetWeaponHandGrip | 2026-11-21 |
| GECK Wiki, SetWeaponHandGrip | https://geckwiki.com/index.php?title=SetWeaponHandGrip | 2026-11-21 |
| GECK Wiki, GetWeaponSkill | https://geckwiki.com/index.php?title=GetWeaponSkill | 2026-11-21 |
| GECK Wiki, SetWeaponSkill | https://geckwiki.com/index.php?title=SetWeaponSkill | 2026-11-21 |
| GECK Wiki, GetWeaponRequiredSkill | https://geckwiki.com/index.php?title=GetWeaponRequiredSkill | 2026-11-21 |
| GECK Wiki, SetWeaponRequiredSkill | https://geckwiki.com/index.php?title=SetWeaponRequiredSkill | 2026-11-21 |
| GECK Wiki, GetWeaponRequiredStrength | https://geckwiki.com/index.php?title=GetWeaponRequiredStrength | 2026-11-21 |
| GECK Wiki, SetWeaponRequiredStrength | https://geckwiki.com/index.php?title=SetWeaponRequiredStrength | 2026-11-21 |
| GECK Wiki, GetWeaponFlags1 | https://geckwiki.com/index.php?title=GetWeaponFlags1 | 2026-11-21 |
| GECK Wiki, SetWeaponFlags1 | https://geckwiki.com/index.php?title=SetWeaponFlags1 | 2026-11-21 |
| GECK Wiki, GetWeaponFlags2 | https://geckwiki.com/index.php?title=GetWeaponFlags2 | 2026-11-21 |
| GECK Wiki, SetWeaponFlags2 | https://geckwiki.com/index.php?title=SetWeaponFlags2 | 2026-11-21 |
| GECK Wiki, GetWeaponIsAutomatic | https://geckwiki.com/index.php?title=GetWeaponIsAutomatic | 2026-11-21 |
| GECK Wiki, SetWeaponIsAutomatic | https://geckwiki.com/index.php?title=SetWeaponIsAutomatic | 2026-11-21 |
| GECK Wiki, GetWeaponHasScope | https://geckwiki.com/index.php?title=GetWeaponHasScope | 2026-11-21 |
| GECK Wiki, GetWeaponLongBursts | https://geckwiki.com/index.php?title=GetWeaponLongBursts | 2026-11-21 |
| GECK Wiki, SetWeaponLongBursts | https://geckwiki.com/index.php?title=SetWeaponLongBursts | 2026-11-21 |
| GECK Wiki, GetWeaponRumbleDuration | https://geckwiki.com/index.php?title=GetWeaponRumbleDuration | 2026-11-21 |
| GECK Wiki, GetWeaponRumbleLeftMotor | https://geckwiki.com/index.php?title=GetWeaponRumbleLeftMotor | 2026-11-21 |
| GECK Wiki, GetWeaponRumbleRightMotor | https://geckwiki.com/index.php?title=GetWeaponRumbleRightMotor | 2026-11-21 |
| GECK Wiki, GetWeaponRumbleWaveLength | https://geckwiki.com/index.php?title=GetWeaponRumbleWaveLength | 2026-11-21 |
| GECK Wiki, GetWeaponRumbleWaveLength | https://geckwiki.com/index.php?title=GetWeaponRumbleWaveLength | 2026-11-21 |
| GECK Wiki, GetWeaponItemMod | https://geckwiki.com/index.php?title=GetWeaponItemMod | 2026-11-21 |
| GECK Wiki, GetWeaponItemModEffect | https://geckwiki.com/index.php?title=GetWeaponItemModEffect | 2026-11-21 |
| GECK Wiki, GetWeaponItemModValue1 | https://geckwiki.com/index.php?title=GetWeaponItemModValue1 | 2026-11-21 |
| GECK Wiki, GetWeaponItemModValue2 | https://geckwiki.com/index.php?title=GetWeaponItemModValue2 | 2026-11-21 |
| GECK Wiki, GetEquippedWeaponModFlags | https://geckwiki.com/index.php?title=GetEquippedWeaponModFlags | 2026-11-21 |
| GECK Wiki, SetEquippedWeaponModFlags | https://geckwiki.com/index.php?title=SetEquippedWeaponModFlags | 2026-11-21 |

## Claims

**Type, grip and requirements**

### C1

- claim: `GetWeaponType`, short form `GetWeapType`, returns the weapon's type, the one the editor shows on its art and sound page as an integer. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C2

- claim: Weapon types are: 0 hand to hand, 1 one-handed melee, 2 two-handed melee, 3 pistol, 4 energy pistol, 5 rifle, 6 automatic two-handed, 7 energy rifle, 8 two-handed with a handle, 9 launcher, 10 grenade, 11 mine, 12 lunchbox mine, 13 one-handed thrown (spears; New Vegas only). The editor labels this field as an animation type, but the animation type proper is derived from it and is a different number.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A spear's base form returns a type other than 13.

### C3

- claim: `SetWeaponType` sets the weapon's type, by the numbers of the getter. It takes weaponType (integer) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponType` on the same base form returns a value other than the one set.

### C4

- claim: `GetWeaponHandGrip`, short form `GetHandGrip`, returns the weapon's hand grip as an integer from 0 to 6. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender. 0 is the default grip and 1 to 6 are the six numbered grips.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponHandGrip
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C5

- claim: `SetWeaponHandGrip`, short form `SetHandGrip`, sets the weapon's hand grip. It takes handGrip (integer from 0 to 6) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponHandGrip
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponHandGrip` on the same base form returns a value other than the one set.

### C6

- claim: `GetWeaponSkill` returns the skill the weapon uses, as an actor value code as an integer. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponSkill
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C7

- claim: `SetWeaponSkill` sets the skill the weapon uses, as an actor value code. It takes SkillAVCode (integer) first and then Weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponSkill
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponSkill` on the same base form returns a value other than the one set.

### C8

- claim: `GetWeaponRequiredSkill`, short form `GetReqSkill`, returns the skill level the weapon asks for as an integer. Its one argument, Weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponRequiredSkill
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C9

- claim: `SetWeaponRequiredSkill`, short form `SetReqSkill`, sets the skill level the weapon asks for. It takes NewSkillLevel (integer) first and then Weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponRequiredSkill
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponRequiredSkill` on the same base form returns a value other than the one set.

### C10

- claim: `GetWeaponRequiredStrength`, short form `GetReqStr`, returns the strength the weapon asks for as an integer. Its one argument, Weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponRequiredStrength
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C11

- claim: `SetWeaponRequiredStrength`, short form `SetReqStr`, sets the strength the weapon asks for. It takes NewStrength (integer) first and then Weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponRequiredStrength
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponRequiredStrength` on the same base form returns a value other than the one set.

**Flags**

### C12

- claim: `GetWeaponFlags1` returns the first set of the weapon's flags as an integer mask. Its one argument, Weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponFlags1
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C13

- claim: First flag set of a weapon: bit 0 ignores normal weapon resistance, bit 1 automatic, bit 2 has a scope, bit 3 cannot be dropped, bit 4 hides the backpack, bit 5 embedded weapon, bit 6 no first-person iron-sight animations, bit 7 not playable.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponFlags1
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An automatic weapon's mask has bit 1 clear.

### C14

- claim: `SetWeaponFlags1` sets the whole first set of the weapon's flags, replacing it by the mask. It takes FlagsMask (integer) first and then Weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It was added by the New Vegas extender. Its page writes an integer result where the page of the second set's setter writes none.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponFlags1
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponFlags1` on the same base form returns a value other than the one set.

### C15

- claim: `GetWeaponFlags2` returns the second set of the weapon's flags as an integer mask. Its one argument, Weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponFlags2
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C16

- claim: Second flag set of a weapon: bit 0 player only, bit 1 non-player characters use ammunition, bit 2 no jam after reload, bit 3 override action points, bit 4 minor crime, bit 5 fixed range, bit 6 not used in normal combat, bit 7 override the damage-to-weapon multiplier, bit 8 no third-person iron-sight animations, bit 9 short burst, bit 10 alternate rumble, bit 11 long burst, bit 12 scope has night vision, bit 13 scope comes from a mod.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponFlags2
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon marked player only has an even mask.

### C17

- claim: `SetWeaponFlags2` sets the whole second set of the weapon's flags, replacing it by the mask. It takes FlagsMask (integer) first and then Weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponFlags2
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponFlags2` on the same base form returns a value other than the one set.

### C18

- claim: `GetWeaponIsAutomatic`, short form `GetIsAutomatic`, returns whether the weapon is automatic as 0 or 1. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponIsAutomatic
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C19

- claim: `SetWeaponIsAutomatic`, short form `SetIsAutomatic`, sets whether the weapon is automatic. It takes isAutomatic (0 or 1) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponIsAutomatic
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponIsAutomatic` on the same base form returns a value other than the one set.

### C20

- claim: `GetWeaponHasScope` returns whether the weapon's scope flag is set as 0 or 1. Its one argument, item (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponHasScope
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C21

- claim: `GetWeaponLongBursts` returns the weapon's long-bursts value as an integer. Its one argument, Weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponLongBursts
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C22

- claim: `SetWeaponLongBursts` sets the weapon's long-bursts value. It takes bLongBursts (integer) first and then Weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponLongBursts
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponLongBursts` on the same base form returns a value other than the one set.

**Controller rumble**

### C23

- claim: `GetWeaponRumbleDuration`, short form `GetRumbleDuration`, returns how long the controller rumbles for the weapon as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponRumbleDuration
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C24

- claim: `GetWeaponRumbleLeftMotor`, short form `GetRumbleLeft`, returns the weapon's rumble strength for the left motor as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponRumbleLeftMotor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C25

- claim: `GetWeaponRumbleRightMotor`, short form `GetRumbleRight`, returns the weapon's rumble strength for the right motor as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponRumbleRightMotor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C26

- claim: `GetWeaponRumbleWaveLength`, short form `GetRumbleWaveLen`, returns the wave length of the weapon's rumble as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponRumbleWaveLength
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C27

- claim: The reference holds two pages for the rumble wave length whose titles differ only in the case of one letter. Both give the same function, `GetWeaponRumbleWaveLength`, with the same short form. Function names are matched without regard to case, so there is one function.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponRumbleWaveLength
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetWeaponRumbleWaveLength (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that uses the spelling with the small letter fails to compile.

**Weapon mods**

### C28

- claim: `GetWeaponItemMod` takes ItemMod (integer: the mod slot, 1, 2 or 3) and an optional weapon form, and returns the base form of the weapon mod that fits that slot of the weapon. Without the form it uses the calling reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponItemMod
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Slot 0 returns the first mod, which would show that slots count from 0.

### C29

- claim: `GetWeaponItemModEffect` takes modSlot (integer, 1 to 3) and an optional weapon form and returns a number for the kind of effect that slot's mod has: 0 none, 1 more damage, 2 larger clip, 3 less spread, 4 less weight, 5 regenerate ammunition per shots, 6 regenerate ammunition per seconds, 7 shorter equip time, 8 higher rate of fire, 9 faster projectile, 10 higher maximum condition, 11 silence, 12 split beam, 13 VATS bonus, 14 more zoom, 16 suppressor. 15 is unknown.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponItemModEffect
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mod that enlarges the clip gives a number other than 2.

### C30

- claim: `GetWeaponItemModValue1` takes whichItemMod (integer, 1 to 3) and an optional weapon base form and returns a float: the first amount of that slot's mod, the one that sets the size of the mod's effect.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponItemModValue1
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a clip mod the value is not the number of added rounds.

### C31

- claim: `GetWeaponItemModValue2` takes ModSlot (integer, 1 to 3) and an optional weapon form and returns the second amount of that slot's mod, which hardly any mod uses. Its page names the result as if it were an effect code and types it as integer; by the description it is an amount like the first.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponItemModValue2
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns the same number as `GetWeaponItemModEffect` for every mod.

### C32

- claim: `GetEquippedWeaponModFlags` is called on an actor, takes nothing, and returns an integer mask of the mods attached to the weapon the actor has equipped: bit 0 the first mod, bit 1 the second, bit 2 the third. It can be a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedWeaponModFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With only the second mod attached the result is not 2.

### C33

- claim: `SetEquippedWeaponModFlags` takes NewMask (integer) and sets which of the three mods are attached to the weapon the calling actor has equipped, by the same bits. It returns nothing. Both pages point to functions of other plugins as the general way, since those also cover an extended mod system.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEquippedWeaponModFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call with 5, `GetEquippedWeaponModFlags` returns a value other than 5.

## Open questions

- Whether `SetEquippedWeaponModFlags` updates the model and the stats of the drawn weapon at once.
- What the mod functions return for a slot with no mod, and for a slot number outside 1 to 3.
- Whether changing the weapon type of a drawn weapon changes its animations at once.
- The opcodes of these functions. The reference pages state none.
