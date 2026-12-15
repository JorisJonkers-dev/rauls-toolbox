---
topic: xnvse-weapons-2
system: script
status: draft
---

# xNVSE script functions: weapon fields, part 2: range, accuracy, animation and timing

## Scope

Continues part 1, whose shared rules apply: the weapon fields for range, reach, spread, sights, action points and VATS, and those for animations, fire rate and delays.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetWeaponMinRange | https://geckwiki.com/index.php?title=GetWeaponMinRange | 2026-11-21 |
| GECK Wiki, SetWeaponMinRange | https://geckwiki.com/index.php?title=SetWeaponMinRange | 2026-11-21 |
| GECK Wiki, GetWeaponMaxRange | https://geckwiki.com/index.php?title=GetWeaponMaxRange | 2026-11-21 |
| GECK Wiki, SetWeaponMaxRange | https://geckwiki.com/index.php?title=SetWeaponMaxRange | 2026-11-21 |
| GECK Wiki, GetWeaponReach | https://geckwiki.com/index.php?title=GetWeaponReach | 2026-11-21 |
| GECK Wiki, SetWeaponReach | https://geckwiki.com/index.php?title=SetWeaponReach | 2026-11-21 |
| GECK Wiki, GetWeaponSpread | https://geckwiki.com/index.php?title=GetWeaponSpread | 2026-11-21 |
| GECK Wiki, SetWeaponSpread | https://geckwiki.com/index.php?title=SetWeaponSpread | 2026-11-21 |
| GECK Wiki, GetWeaponMinSpread | https://geckwiki.com/index.php?title=GetWeaponMinSpread | 2026-11-21 |
| GECK Wiki, SetWeaponMinSpread | https://geckwiki.com/index.php?title=SetWeaponMinSpread | 2026-11-21 |
| GECK Wiki, GetWeaponAimArc | https://geckwiki.com/index.php?title=GetWeaponAimArc | 2026-11-21 |
| GECK Wiki, SetWeaponAimArc | https://geckwiki.com/index.php?title=SetWeaponAimArc | 2026-11-21 |
| GECK Wiki, GetWeaponSightFOV | https://geckwiki.com/index.php?title=GetWeaponSightFOV | 2026-11-21 |
| GECK Wiki, SetWeaponSightFOV | https://geckwiki.com/index.php?title=SetWeaponSightFOV | 2026-11-21 |
| GECK Wiki, GetWeaponSightUsage | https://geckwiki.com/index.php?title=GetWeaponSightUsage | 2026-11-21 |
| GECK Wiki, SetWeaponSightUsage | https://geckwiki.com/index.php?title=SetWeaponSightUsage | 2026-11-21 |
| GECK Wiki, GetWeaponActionPoints | https://geckwiki.com/index.php?title=GetWeaponActionPoints | 2026-11-21 |
| GECK Wiki, SetWeaponActionPoints | https://geckwiki.com/index.php?title=SetWeaponActionPoints | 2026-11-21 |
| GECK Wiki, GetWeaponBaseVATSChance | https://geckwiki.com/index.php?title=GetWeaponBaseVATSChance | 2026-11-21 |
| GECK Wiki, SetWeaponBaseVATSChance | https://geckwiki.com/index.php?title=SetWeaponBaseVATSChance | 2026-11-21 |
| GECK Wiki, GetWeaponAttackAnimation | https://geckwiki.com/index.php?title=GetWeaponAttackAnimation | 2026-11-21 |
| GECK Wiki, SetWeaponAttackAnimation | https://geckwiki.com/index.php?title=SetWeaponAttackAnimation | 2026-11-21 |
| GECK Wiki, GetWeaponReloadAnim | https://geckwiki.com/index.php?title=GetWeaponReloadAnim | 2026-11-21 |
| GECK Wiki, SetWeaponReloadAnim | https://geckwiki.com/index.php?title=SetWeaponReloadAnim | 2026-11-21 |
| GECK Wiki, GetWeaponAnimMult | https://geckwiki.com/index.php?title=GetWeaponAnimMult | 2026-11-21 |
| GECK Wiki, SetWeaponAnimMult | https://geckwiki.com/index.php?title=SetWeaponAnimMult | 2026-11-21 |
| GECK Wiki, GetWeaponAnimAttackMult | https://geckwiki.com/index.php?title=GetWeaponAnimAttackMult | 2026-11-21 |
| GECK Wiki, SetWeaponAnimAttackMult | https://geckwiki.com/index.php?title=SetWeaponAnimAttackMult | 2026-11-21 |
| GECK Wiki, GetWeaponAnimShotsPerSec | https://geckwiki.com/index.php?title=GetWeaponAnimShotsPerSec | 2026-11-21 |
| GECK Wiki, GetWeaponAnimReloadTime | https://geckwiki.com/index.php?title=GetWeaponAnimReloadTime | 2026-11-21 |
| GECK Wiki, GetWeaponAnimJamTime | https://geckwiki.com/index.php?title=GetWeaponAnimJamTime | 2026-11-21 |
| GECK Wiki, GetWeaponFireRate | https://geckwiki.com/index.php?title=GetWeaponFireRate | 2026-11-21 |
| GECK Wiki, SetWeaponFireRate | https://geckwiki.com/index.php?title=SetWeaponFireRate | 2026-11-21 |
| GECK Wiki, GetWeaponFireDelayMin | https://geckwiki.com/index.php?title=GetWeaponFireDelayMin | 2026-11-21 |
| GECK Wiki, GetWeaponFireDelayMax | https://geckwiki.com/index.php?title=GetWeaponFireDelayMax | 2026-11-21 |

## Claims

**Range, spread and action points**

### C1

- claim: `GetWeaponMinRange`, short form `GetMinRange`, returns the weapon's minimum range as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponMinRange
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C2

- claim: `SetWeaponMinRange`, short form `SetMinRange`, sets the weapon's minimum range. It takes minRange (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponMinRange
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponMinRange` on the same base form returns a value other than the one set.

### C3

- claim: `GetWeaponMaxRange`, short form `GetMaxRange`, returns the weapon's maximum range as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponMaxRange
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C4

- claim: `SetWeaponMaxRange`, short form `SetMaxRange`, sets the weapon's maximum range. It takes maxRange (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponMaxRange
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponMaxRange` on the same base form returns a value other than the one set.

### C5

- claim: `GetWeaponReach`, short form `GetReach`, returns the weapon's reach as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponReach
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C6

- claim: `SetWeaponReach`, short form `SetReach`, sets the weapon's reach. It takes reach (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponReach
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponReach` on the same base form returns a value other than the one set.

### C7

- claim: `GetWeaponSpread`, short form `GetSpread`, returns the weapon's spread as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponSpread
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C8

- claim: `SetWeaponSpread`, short form `SetSpread`, sets the weapon's spread. It takes spread (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponSpread
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponSpread` on the same base form returns a value other than the one set.

### C9

- claim: `GetWeaponMinSpread`, short form `GetMinSpread`, returns the weapon's minimum spread as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponMinSpread
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C10

- claim: `SetWeaponMinSpread`, short form `SetMinSpread`, sets the weapon's minimum spread. It takes minSpread (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponMinSpread
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponMinSpread` on the same base form returns a value other than the one set.

### C11

- claim: `GetWeaponAimArc`, short form `GetAimArc`, returns the weapon's aim arc as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAimArc
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C12

- claim: `SetWeaponAimArc`, short form `SetAimArc`, sets the weapon's aim arc. It takes aimArc (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponAimArc
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponAimArc` on the same base form returns a value other than the one set.

### C13

- claim: `GetWeaponSightFOV`, short form `GetSightFOV`, returns the field of view the weapon zooms to when aimed as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponSightFOV
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C14

- claim: `SetWeaponSightFOV`, short form `SetSightFOV`, sets the field of view the weapon zooms to when aimed. It takes sightFOV (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponSightFOV
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponSightFOV` on the same base form returns a value other than the one set.

### C15

- claim: `GetWeaponSightUsage`, short form `GetSightUsage`, returns the weapon's sight usage as a float. Its one argument, item (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponSightUsage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C16

- claim: `SetWeaponSightUsage`, short form `SetSightUsage`, sets the weapon's sight usage. It takes sightUsage (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponSightUsage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponSightUsage` on the same base form returns a value other than the one set.

### C17

- claim: `GetWeaponActionPoints`, short form `GetAP`, returns the action points one shot of the weapon costs as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponActionPoints
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C18

- claim: `SetWeaponActionPoints`, short form `SetAP`, sets the action points one shot of the weapon costs. It takes value (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender. The page gives the first argument no name of its own, only its type.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponActionPoints
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponActionPoints` on the same base form returns a value other than the one set.

### C19

- claim: `GetWeaponBaseVATSChance`, short form `GetVATSChance`, returns the weapon's base chance to hit in VATS as an integer. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponBaseVATSChance
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C20

- claim: `SetWeaponBaseVATSChance`, short form `SetVATSChance`, sets the weapon's base chance to hit in VATS. It takes newVATSChance (integer) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponBaseVATSChance
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponBaseVATSChance` on the same base form returns a value other than the one set.

**Animation and timing**

### C21

- claim: `GetWeaponAttackAnimation`, short form `GetAttackAnim`, returns the weapon's attack animation as an integer. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAttackAnimation
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C22

- claim: The attack animation is a number from 0 to 22. 0 is the default. 1 to 6 are the numbered attacks 3 to 8, 7 is the left attack, 8 the looping attack, 9 the right attack, 10 and 11 the two spin attacks, 12 to 16 the throws 1 to 5 (the first without a number), 17 and 18 the two mine placements, 19 is attack 9, and 20 to 22 are the throws 6 to 8.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAttackAnimation
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon whose record names the looping attack returns a number other than 8.

### C23

- claim: `SetWeaponAttackAnimation`, short form `SetAttackAnim`, sets the weapon's attack animation, by the numbers of the getter. It takes attackAnimation (integer) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponAttackAnimation
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponAttackAnimation` on the same base form returns a value other than the one set.

### C24

- claim: `GetWeaponReloadAnim`, short form `GetReloadAnim`, returns the weapon's reload animation as an integer from 0 to 22. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponReloadAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C25

- claim: Reload animations are lettered. 0 to 18 are the letters A to S in order, and 19 to 22 are W, X, Y and Z; the letters T, U and V have no number.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponReloadAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon whose record names reload W returns a number other than 19.

### C26

- claim: `SetWeaponReloadAnim`, short form `SetReloadAnim`, sets the weapon's reload animation. It takes reloadAnim (integer from 0 to 22) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponReloadAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponReloadAnim` on the same base form returns a value other than the one set.

### C27

- claim: `GetWeaponAnimMult`, short form `GetAnimMult`, returns the weapon's animation multiplier as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAnimMult
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C28

- claim: `SetWeaponAnimMult`, short form `SetAnimMult`, sets the weapon's animation multiplier. It takes animMult (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponAnimMult
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponAnimMult` on the same base form returns a value other than the one set.

### C29

- claim: `GetWeaponAnimAttackMult`, short form `GetAnimAttackMult`, returns the weapon's multiplier for the attack animation as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAnimAttackMult
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C30

- claim: `SetWeaponAnimAttackMult`, short form `SetAnimAttackMult`, sets the weapon's multiplier for the attack animation. It takes animAttackMult (float) first and then weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponAnimAttackMult
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponAnimAttackMult` on the same base form returns a value other than the one set.

### C31

- claim: `GetWeaponAnimShotsPerSec`, short form `GetAnimShotsPerSec`, returns the shots per second of the weapon's animation as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender. The saved pages hold no setter for this field under the extender's category.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAnimShotsPerSec
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C32

- claim: `GetWeaponAnimReloadTime`, short form `GetAnimReloadTime`, returns the reload time of the weapon's animation as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAnimReloadTime
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C33

- claim: `GetWeaponAnimJamTime`, short form `GetAnimJamTime`, returns the jam time of the weapon's animation as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAnimJamTime
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C34

- claim: `GetWeaponFireRate`, short form `GetFireRate`, returns the weapon's fire rate as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponFireRate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C35

- claim: `SetWeaponFireRate`, short form `SetFireRate`, sets the weapon's fire rate. It takes FireRate (integer) first and then Weapon (a base form of a weapon), which is optional: without it the base form of the reference it is called on is changed. It was added by the New Vegas extender. The setter's page gives an integer where the getter's page gives a float.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponFireRate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetWeaponFireRate` on the same base form returns a value other than the one set.

### C36

- claim: `GetWeaponFireDelayMin`, short form `GetFireDelayMin`, returns the shortest delay between shots of a semi-automatic weapon as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponFireDelayMin
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

### C37

- claim: `GetWeaponFireDelayMax`, short form `GetFireDelayMax`, returns the longest delay between shots of a semi-automatic weapon as a float. Its one argument, weapon (a base form of a weapon), is optional: without it the function reads the base form of the reference it is called on. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponFireDelayMax
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a placed reference of some a weapon and called with that base form as argument, the function returns two different values, or neither equals the value the editor shows.

## Open questions

- Units of range, reach, spread, aim arc and sight usage. The pages give none; the editor's fields are the reference.
- Whether the animation multipliers take effect on a weapon that is already drawn.
- The opcodes of these functions. The reference pages state none.
