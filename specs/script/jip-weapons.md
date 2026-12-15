---
topic: jip-weapons
system: script
status: draft
---

# JIP LN NVSE script functions: weapon forms, their models, sounds and mod slots

## Scope

The 31 functions of the JIP LN plugin that the register files first under the weapon family. `FireWeaponEx` is in jip-combat-destruction-explosions; the functions for the weapon an actor has equipped are in the jip-actors files.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetCalculatedWeaponDamage | https://geckwiki.com/index.php?title=GetCalculatedWeaponDamage | 2026-11-21 |
| GECK Wiki, GetWeaponOnHitSetting | https://geckwiki.com/index.php?title=GetWeaponOnHitSetting | 2026-11-21 |
| GECK Wiki, SetWeaponOnHitSetting | https://geckwiki.com/index.php?title=SetWeaponOnHitSetting | 2026-11-21 |
| GECK Wiki, GetWeaponCritFlags | https://geckwiki.com/index.php?title=GetWeaponCritFlags | 2026-11-21 |
| GECK Wiki, SetWeaponCritFlags | https://geckwiki.com/index.php?title=SetWeaponCritFlags | 2026-11-21 |
| GECK Wiki, GetWeaponDetectionSoundLevel | https://geckwiki.com/index.php?title=GetWeaponDetectionSoundLevel | 2026-11-21 |
| GECK Wiki, SetWeaponDetectionSoundLevel | https://geckwiki.com/index.php?title=SetWeaponDetectionSoundLevel | 2026-11-21 |
| GECK Wiki, GetWeaponKillImpulse | https://geckwiki.com/index.php?title=GetWeaponKillImpulse | 2026-11-21 |
| GECK Wiki, SetWeaponKillImpulse | https://geckwiki.com/index.php?title=SetWeaponKillImpulse | 2026-11-21 |
| GECK Wiki, GetWeaponImpulseDistance | https://geckwiki.com/index.php?title=GetWeaponImpulseDistance | 2026-11-21 |
| GECK Wiki, SetWeaponImpulseDistance | https://geckwiki.com/index.php?title=SetWeaponImpulseDistance | 2026-11-21 |
| GECK Wiki, GetWeaponSemiAutoFireDelay | https://geckwiki.com/index.php?title=GetWeaponSemiAutoFireDelay | 2026-11-21 |
| GECK Wiki, SetWeaponSemiAutoFireDelay | https://geckwiki.com/index.php?title=SetWeaponSemiAutoFireDelay | 2026-11-21 |
| GECK Wiki, GetWeaponVATSEffect | https://geckwiki.com/index.php?title=GetWeaponVATSEffect | 2026-11-21 |
| GECK Wiki, SetWeaponVATSEffect | https://geckwiki.com/index.php?title=SetWeaponVATSEffect | 2026-11-21 |
| GECK Wiki, GetImpactDataSet | https://geckwiki.com/index.php?title=GetImpactDataSet | 2026-11-21 |
| GECK Wiki, SetImpactDataSet | https://geckwiki.com/index.php?title=SetImpactDataSet | 2026-11-21 |
| GECK Wiki, SetEmbeddedWeaponAV | https://geckwiki.com/index.php?title=SetEmbeddedWeaponAV | 2026-11-21 |
| GECK Wiki, SetEmbeddedWeaponNode | https://geckwiki.com/index.php?title=SetEmbeddedWeaponNode | 2026-11-21 |
| GECK Wiki, GetWeaponModel | https://geckwiki.com/index.php?title=GetWeaponModel | 2026-11-21 |
| GECK Wiki, SetWeaponModel | https://geckwiki.com/index.php?title=SetWeaponModel | 2026-11-21 |
| GECK Wiki, GetWeaponShellCasingModel | https://geckwiki.com/index.php?title=GetWeaponShellCasingModel | 2026-11-21 |
| GECK Wiki, SetWeaponShellCasingModel | https://geckwiki.com/index.php?title=SetWeaponShellCasingModel | 2026-11-21 |
| GECK Wiki, GetWeaponSound | https://geckwiki.com/index.php?title=GetWeaponSound | 2026-11-21 |
| GECK Wiki, SetWeaponSound | https://geckwiki.com/index.php?title=SetWeaponSound | 2026-11-21 |
| GECK Wiki, SetWeaponItemMod | https://geckwiki.com/index.php?title=SetWeaponItemMod | 2026-11-21 |
| GECK Wiki, SetWeaponItemModEffect | https://geckwiki.com/index.php?title=SetWeaponItemModEffect | 2026-11-21 |
| GECK Wiki, SetWeaponItemModValue | https://geckwiki.com/index.php?title=SetWeaponItemModValue | 2026-11-21 |
| GECK Wiki, WeaponHasModType | https://geckwiki.com/index.php?title=WeaponHasModType | 2026-11-21 |
| GECK Wiki, GetWeaponModReloadAnim | https://geckwiki.com/index.php?title=GetWeaponModReloadAnim | 2026-11-21 |
| GECK Wiki, SetWeaponModReloadAnim | https://geckwiki.com/index.php?title=SetWeaponModReloadAnim | 2026-11-21 |

## Claims

**Damage**

### C1

- claim: `GetCalculatedWeaponDamage` takes weaponForm, or is called on a weapon reference, and returns as a float the weapon's attack damage after the bonuses and penalties of statistics and perks. Called on an inventory reference or on a weapon lying in the world, the result also reflects the weapon's condition and its attached mods. For an inventory reference in an actor's inventory that actor's statistics and perks are used; in every other case the player's. When the weapon is equipped and uses ammunition, the effects of the ammunition equipped are applied too.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCalculatedWeaponDamage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For the same weapon form, an inventory reference at half condition gives the same number as one at full condition.

**Form data**

### C2

- claim: `GetWeaponOnHitSetting` takes weapon and returns the setting for dismemberment on hit: 0 the normal formula, 1 dismember only, 2 explode only, 3 neither; `SetWeaponOnHitSetting` takes weapon and onHitSetting (0 to 3). `GetWeaponCritFlags` takes weapon and returns its critical flags as an integer and `SetWeaponCritFlags` takes weapon and flags; the pages know one flag, 1 for on death. `GetWeaponDetectionSoundLevel` takes weapon and returns 0 loud, 1 normal, 2 silent; `SetWeaponDetectionSoundLevel` takes weapon and newValue (0 to 2).
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponOnHitSetting
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeaponOnHitSetting (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWeaponCritFlags (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWeaponCritFlags (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWeaponDetectionSoundLevel (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWeaponDetectionSoundLevel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetWeaponOnHitSetting` with 2, `GetWeaponOnHitSetting` returns another number.

### C3

- claim: `GetWeaponKillImpulse` and `GetWeaponImpulseDistance` take weapon and return floats: the kill impulse, which governs how far an actor killed by the weapon is pushed, and the impulse distance. `SetWeaponKillImpulse` and `SetWeaponImpulseDistance` take weapon and value (float). `GetWeaponSemiAutoFireDelay` takes weapon and getMax (0 or 1) and returns the minimum delay between semi-automatic shots with 0 and the maximum with 1; `SetWeaponSemiAutoFireDelay` takes weapon, setMax (0 or 1) and fireDelay (float).
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponKillImpulse
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeaponKillImpulse (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWeaponImpulseDistance (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWeaponImpulseDistance (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWeaponSemiAutoFireDelay (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWeaponSemiAutoFireDelay (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetWeaponSemiAutoFireDelay` with getMax 1 returns the weapon's minimum delay when the two differ.

### C4

- claim: `GetWeaponVATSEffect` takes weapon and returns the form of its special VATS effect; `SetWeaponVATSEffect` takes weapon and effect. `GetImpactDataSet` takes weapon and returns its impact data set; `SetImpactDataSet` takes weapon and dataset. For an embedded weapon, `SetEmbeddedWeaponAV` takes weapon and actorValue, written as the actor value's name, and `SetEmbeddedWeaponNode` takes weapon and nodeName (string); the pages give no getters for these two.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponVATSEffect
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeaponVATSEffect (saved 2026-11-21), https://geckwiki.com/index.php?title=GetImpactDataSet (saved 2026-11-21), https://geckwiki.com/index.php?title=SetImpactDataSet (saved 2026-11-21), https://geckwiki.com/index.php?title=SetEmbeddedWeaponAV (saved 2026-11-21), https://geckwiki.com/index.php?title=SetEmbeddedWeaponNode (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetImpactDataSet`, `GetImpactDataSet` on the weapon returns the earlier set.

**Models and sounds**

### C5

- claim: A weapon form has up to eight models, one per combination of its three mods. `GetWeaponModel` takes weapon and modBitmask (0 to 7) and returns the path of that model as a string; `SetWeaponModel` takes the same and modelPath (string). The mask adds 1 for mod 1, 2 for mod 2 and 4 for mod 3, so 0 is the model without mods and 7 the one with all three. `GetWeaponShellCasingModel` takes weapon and returns the path of the shell casing model; `SetWeaponShellCasingModel` takes weapon and modelPath.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponModel
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeaponModel (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWeaponShellCasingModel (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWeaponShellCasingModel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetWeaponModel` with mask 0 returns the path of the model with all mods attached, for a weapon whose two paths differ.

### C6

- claim: `GetWeaponSound` takes weapon and soundID (0 to 13) and returns a sound form; `SetWeaponSound` takes the same and newSound, and without newSound clears the sound. The ids are 0 attack sound 3D, 1 attack sound distant, 2 attack sound 2D, 3 attack loop, 4 attack fail, 5 melee block, 6 idle, 7 equip, 8 unequip, 9 to 11 the three attack sounds used with a mod attached, 12 pick up, 13 put down.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponSound
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeaponSound (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetWeaponSound` with id 7 and no sound, `GetWeaponSound` with id 7 still returns a sound.

**Mod slots**

### C7

- claim: A weapon form has three mod slots, indexed 1 to 3. `SetWeaponItemMod` takes weapon, index and newItemMod and sets the slot's mod item; without newItemMod it sets none. `SetWeaponItemModEffect` takes weapon, index and newEffectID (0 to 14) and `SetWeaponItemModValue` takes weapon, index and newEffectValue (float). The effect ids are 0 none, 1 increase damage, 2 increase clip capacity, 3 decrease spread, 4 decrease weight, 6 regenerate ammo, 7 decrease equip time, 8 increase rate of fire, 9 increase projectile speed, 10 increase maximum condition, 11 silence, 12 split beam, 13 VATS bonus, 14 increase zoom. The page adds that JohnnyGuitar NVSE 5.24 opens the remaining values, naming 5 as regenerate ammo per shot and 15 as suppressor.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponItemMod
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeaponItemModEffect (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWeaponItemModValue (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetWeaponItemModEffect` with index 2 changes the effect of slot 1.

### C8

- claim: `WeaponHasModType` takes weapon, a base form or a weapon reference placed in the world, and modType (1 to 16), and returns the index, 1 to 3, of the slot whose mod has that effect, or 0 when the weapon has none. Its type list matches the effect ids above and adds 5 regenerate ammo by shots, 6 regenerate ammo by seconds and 16 suppressor; it lists no 15. `GetWeaponModReloadAnim` takes weapon and returns as an integer the reload animation that the form sets for use with a mod attached; `SetWeaponModReloadAnim` takes weapon and newAnim.
- tag: documented
- source: https://geckwiki.com/index.php?title=WeaponHasModType
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetWeaponModReloadAnim (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWeaponModReloadAnim (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `WeaponHasModType` with type 11 returns 0 for a weapon whose second slot is a silencer.

## Compatibility notes

This project's remarks, not claims of the pages. All setters here change the base form, so every weapon of that form changes; the pages do not say whether the change is kept in the save.

## Open questions

- Is the suppressor effect 15 or 16? One page names 15, the other lists 16 and no 15.
- Which numbering does the reload animation value use?
