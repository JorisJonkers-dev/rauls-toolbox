---
topic: johnnyguitar-particles-radios-sounds-weapons
system: script
status: draft
---

# JohnnyGuitar NVSE script functions: particles, the yield timer, radios, sounds from files, custom statistics, texture files, saving, weapons and region weather

## Scope

The functions of JohnnyGuitar NVSE that the register files first under the families Particle, Player, Projectile, Radio, Recipe, Sound, Stat, Texture, Time, Weapon and Weather, with three names of no family that belong with them (`AddRegionWeather`, `StopSoundFile`, `StopSoundLooping`). 43 names.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetNiPSysModifierValue | https://geckwiki.com/index.php?title=GetNiPSysModifierValue | 2026-11-21 |
| GECK Wiki, SetNiPSysModifierValue | https://geckwiki.com/index.php?title=SetNiPSysModifierValue | 2026-11-21 |
| GECK Wiki, GetParticleEmitterSpawnRate | https://geckwiki.com/index.php?title=GetParticleEmitterSpawnRate | 2026-11-21 |
| GECK Wiki, SetParticleEmitterSpawnRate | https://geckwiki.com/index.php?title=SetParticleEmitterSpawnRate | 2026-11-21 |
| GECK Wiki, GetYieldTimer | https://geckwiki.com/index.php?title=GetYieldTimer | 2026-11-21 |
| GECK Wiki, SetYieldTimer | https://geckwiki.com/index.php?title=SetYieldTimer | 2026-11-21 |
| GECK Wiki, GetMineArmedEx | https://geckwiki.com/index.php?title=GetMineArmedEx | 2026-11-21 |
| GECK Wiki, GetAllGameRadios | https://geckwiki.com/index.php?title=GetAllGameRadios | 2026-11-21 |
| GECK Wiki, GetAvailableRadios | https://geckwiki.com/index.php?title=GetAvailableRadios | 2026-11-21 |
| GECK Wiki, TuneRadioRef | https://geckwiki.com/index.php?title=TuneRadioRef | 2026-11-21 |
| GECK Wiki, IsRadioRefPlaying | https://geckwiki.com/index.php?title=IsRadioRefPlaying | 2026-11-21 |
| GECK Wiki, GetRecipeCategoryFlags | https://geckwiki.com/index.php?title=GetRecipeCategoryFlags | 2026-11-21 |
| GECK Wiki, PlaySoundFromPath | https://geckwiki.com/index.php?title=PlaySoundFromPath | 2026-11-21 |
| GECK Wiki, PlaySound3DFromPath | https://geckwiki.com/index.php?title=PlaySound3DFromPath | 2026-11-21 |
| GECK Wiki, PlaySoundFile | https://geckwiki.com/index.php?title=PlaySoundFile | 2026-11-21 |
| GECK Wiki, StopSoundFile | https://geckwiki.com/index.php?title=StopSoundFile | 2026-11-21 |
| GECK Wiki, PlaySoundFade | https://geckwiki.com/index.php?title=PlaySoundFade | 2026-11-21 |
| GECK Wiki, StopSoundAlt | https://geckwiki.com/index.php?title=StopSoundAlt | 2026-11-21 |
| GECK Wiki, StopSoundLooping | https://geckwiki.com/index.php?title=StopSoundLooping | 2026-11-21 |
| GECK Wiki, ModExtraMiscStat | https://geckwiki.com/index.php?title=ModExtraMiscStat | 2026-11-21 |
| GECK Wiki, GetExtraMiscStat | https://geckwiki.com/index.php?title=GetExtraMiscStat | 2026-11-21 |
| GECK Wiki, GetTextureWidth | https://geckwiki.com/index.php?title=GetTextureWidth | 2026-11-21 |
| GECK Wiki, GetTextureHeight | https://geckwiki.com/index.php?title=GetTextureHeight | 2026-11-21 |
| GECK Wiki, GetTextureFormat | https://geckwiki.com/index.php?title=GetTextureFormat | 2026-11-21 |
| GECK Wiki, GetTextureMipMapCount | https://geckwiki.com/index.php?title=GetTextureMipMapCount | 2026-11-21 |
| GECK Wiki, GetLandTextureUnderFeet | https://geckwiki.com/index.php?title=GetLandTextureUnderFeet | 2026-11-21 |
| GECK Wiki, GameGetSecondsPassed | https://geckwiki.com/index.php?title=GameGetSecondsPassed | 2026-11-21 |
| GECK Wiki, ToggleDisableSaves | https://geckwiki.com/index.php?title=ToggleDisableSaves | 2026-11-21 |
| GECK Wiki, GetCalculatedWeaponDPS | https://geckwiki.com/index.php?title=GetCalculatedWeaponDPS | 2026-11-21 |
| GECK Wiki, GetCalculatedSpread | https://geckwiki.com/index.php?title=GetCalculatedSpread | 2026-11-21 |
| GECK Wiki, GetWeaponWorldModelPath | https://geckwiki.com/index.php?title=GetWeaponWorldModelPath | 2026-11-21 |
| GECK Wiki, ApplyWeaponPoison | https://geckwiki.com/index.php?title=ApplyWeaponPoison | 2026-11-21 |
| GECK Wiki, EjectCasing | https://geckwiki.com/index.php?title=EjectCasing | 2026-11-21 |
| GECK Wiki, GetWeaponAltTextures | https://geckwiki.com/index.php?title=GetWeaponAltTextures | 2026-11-21 |
| GECK Wiki, SetWeaponAltTexture | https://geckwiki.com/index.php?title=SetWeaponAltTexture | 2026-11-21 |
| GECK Wiki, ClearWeaponAltTexture | https://geckwiki.com/index.php?title=ClearWeaponAltTexture | 2026-11-21 |
| GECK Wiki, SetWeaponScopeUIModel | https://geckwiki.com/index.php?title=SetWeaponScopeUIModel | 2026-11-21 |
| GECK Wiki, ToggleWeaponScopeUIModel | https://geckwiki.com/index.php?title=ToggleWeaponScopeUIModel | 2026-11-21 |
| GECK Wiki, ClearWeaponScopeUIModel | https://geckwiki.com/index.php?title=ClearWeaponScopeUIModel | 2026-11-21 |
| GECK Wiki, AddRegionWeather | https://geckwiki.com/index.php?title=AddRegionWeather | 2026-11-21 |
| GECK Wiki, GetNthRegionWeatherType | https://geckwiki.com/index.php?title=GetNthRegionWeatherType | 2026-11-21 |
| GECK Wiki, GetNthRegionWeatherChance | https://geckwiki.com/index.php?title=GetNthRegionWeatherChance | 2026-11-21 |
| GECK Wiki, GetNthRegionWeatherGlobal | https://geckwiki.com/index.php?title=GetNthRegionWeatherGlobal | 2026-11-21 |

## Claims

**Particles**

### C1

- claim: The particle functions are called on a reference, name a block of its model by nifBlockName (string) and end with pcModel (0 or 1, optional), which picks one of the player's two models. `GetNiPSysModifierValue` takes nifBlockName, valueID (0 to 19) and pcModel and returns a float; `SetNiPSysModifierValue` takes nifBlockName, valueID, newValue (float) and pcModel and returns whether it succeeded. The ids are 0 order, 1 active, 2 emitter speed and 3 its variation, 4 declination and 5 its variation, 6 planar angle and 7 its variation, 8 to 11 initial colour red, green, blue and alpha, 12 initial radius and 13 its variation, 14 lifespan and 15 its variation, 16 scale, 17 to 19 the width, height and depth of a box emitter. `GetParticleEmitterSpawnRate` takes nifBlockName and pcModel and returns the spawn rate of the particle system in that block; `SetParticleEmitterSpawnRate` takes nifBlockName, newValue and pcModel and returns whether it succeeded.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNiPSysModifierValue
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNiPSysModifierValue (saved 2026-11-21), https://geckwiki.com/index.php?title=GetParticleEmitterSpawnRate (saved 2026-11-21), https://geckwiki.com/index.php?title=SetParticleEmitterSpawnRate (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetNiPSysModifierValue` with id 14 and value 10 succeeds, `GetNiPSysModifierValue` with id 14 on the same block returns another number.

**The player's yield timer**

### C2

- claim: `GetYieldTimer` takes nothing and returns the player's yield timer as a float; `SetYieldTimer` takes a time (float). The player yields by holstering the weapon when a fight starts. While the timer is positive the player cannot yield, and holstering has no effect, until the time has passed or the timer is set to 0. Both are for scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetYieldTimer
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetYieldTimer (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the timer set to 30, holstering five seconds later makes the opponents accept the yield.

**Mines**

### C3

- claim: `GetMineArmedEx` is called on a projectile reference and returns 1 when it is a mine that is armed, so that an actor coming near sets it off, else 0. A mine is a projectile that can explode, has the alternate trigger flag and a detonation radius above 0. Unlike JIP LN's `GetMineArmed` it gives the right answer for mines the player placed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMineArmedEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 0 for an armed mine that the player placed.

**Radios**

### C4

- claim: `GetAllGameRadios` takes nothing and returns an array of every radio reference, a talking activator, of the game and the installed mods. `GetAvailableRadios` is called on a radio or jukebox reference and returns an array of the radio references available to it. `TuneRadioRef` is called on a radio reference and takes activator, a base form, and tunes the radio to it; it works only while the player is in the same cell, is kept in a save, and is undone as soon as the player leaves the cell. `IsRadioRefPlaying` is called on a radio or jukebox reference and is meant to tell whether it is playing; the page warns that it is broken and ends the game abnormally.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAllGameRadios
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetAvailableRadios (saved 2026-11-21), https://geckwiki.com/index.php?title=TuneRadioRef (saved 2026-11-21), https://geckwiki.com/index.php?title=IsRadioRefPlaying (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A radio tuned with `TuneRadioRef` still plays the new station after the player left the cell and came back.

### C5

- claim: `GetRecipeCategoryFlags` takes recipeCategory and returns its flags as a mask. One flag is known: value 1, bit 0, is a subcategory. Other bits may be set in the result; the page calls them unused.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRecipeCategoryFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result for a category that is a subcategory has bit 0 clear.

**Sounds**

### C6

- claim: Three functions play a sound file named by a path relative to the game folder, so a path into the data folder starts with that folder's name; each returns 1 on success, else 0. `PlaySoundFromPath` takes path, fadeTime (float), isVoice (0 or 1), systemSound (0 or 1) and shouldLoop (0 or 1). `PlaySound3DFromPath` is called on a reference and takes path, fadeTime, isVoice and shouldLoop; the sound plays at the reference's place. `PlaySoundFile` takes path, forcePlay, shouldLoop and playInMainMenu (each 0 or 1); the page of `PlaySoundFromPath` calls that function the better choice because `PlaySoundFile` has several limits, which it does not list. `StopSoundFile` takes nothing and stops sounds started with `PlaySoundFile`. The examples leave trailing arguments out; the pages do not mark which are optional.
- tag: documented
- source: https://geckwiki.com/index.php?title=PlaySoundFromPath
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=PlaySound3DFromPath (saved 2026-11-21), https://geckwiki.com/index.php?title=PlaySoundFile (saved 2026-11-21), https://geckwiki.com/index.php?title=StopSoundFile (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `PlaySoundFromPath` with a path that does not exist returns 1.

### C7

- claim: `PlaySoundFade` is called on a reference, the player when none is given, and takes sound and fadeTime (float); the sound plays from that reference and fades in over that many seconds; it returns 1 on success. `StopSoundAlt` takes soundForm, source and fadeTime (float, optional, from version 5.07) and stops the instance of that sound playing from that source, fading it out when a time is given; it returns 1 on success. `StopSoundLooping` takes sound and ends a looping sound that is playing by letting it reach its loop end point, so it stops gradually; it returns 1 on success. The first two came from an older plugin for Fallout 3.
- tag: documented
- source: https://geckwiki.com/index.php?title=PlaySoundFade
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=StopSoundAlt (saved 2026-11-21), https://geckwiki.com/index.php?title=StopSoundLooping (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `StopSoundAlt` for a sound playing from two sources silences both.

**Custom statistics**

### C8

- claim: `ModExtraMiscStat` takes statName (string) and modValue (integer) and changes a custom miscellaneous statistic by that amount; when no statistic of that name exists it is created and shown in the Pip-Boy's list. The statistics and their values are stored in the save. `GetExtraMiscStat` takes statName and returns the value as an integer. Both pages add that from version 4.98 a statistic first has to be set up with `InitExtraMiscStat`.
- tag: documented
- source: https://geckwiki.com/index.php?title=ModExtraMiscStat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetExtraMiscStat (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `ModExtraMiscStat` with 1 on a statistic at 4, `GetExtraMiscStat` returns 4.

**Texture files**

### C9

- claim: Four functions take path (string), the path of a DDS file relative to the textures folder, and read the file's header: `GetTextureWidth` and `GetTextureHeight` return the size, `GetTextureMipMapCount` the number of mip levels, and `GetTextureFormat` a number from 1 to 5 for the compression formats DXT1 to DXT5. From version 5.06 files inside archives are read as well as loose files. `GetLandTextureUnderFeet` is called on a reference and returns the land texture form directly under it; in an interior cell it returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTextureWidth
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetTextureHeight (saved 2026-11-21), https://geckwiki.com/index.php?title=GetTextureFormat (saved 2026-11-21), https://geckwiki.com/index.php?title=GetTextureMipMapCount (saved 2026-11-21), https://geckwiki.com/index.php?title=GetLandTextureUnderFeet (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetTextureFormat` returns 5 for a file compressed as DXT1.

**Time and saving**

### C10

- claim: `GameGetSecondsPassed`, short `GGetSecPass`, takes nothing and returns as a float the time since the game's last frame; it may be a condition. `ToggleDisableSaves` takes onOrOff (1 or 0) and with 1 stops the game from saving until the save is loaded again. The switch is kept per mod: when two mods have switched saving off it stays off until both have called it with 0, or until a save is loaded. It also blocks the saves that `ForceSave` and `SystemSave` would make. Called from the console or from the script runner it does not work, because those share one mod identity.
- tag: documented
- source: https://geckwiki.com/index.php?title=GameGetSecondsPassed
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ToggleDisableSaves (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After two mods called `ToggleDisableSaves 1` and one called it with 0, the game saves.

**Weapons**

### C11

- claim: `GetCalculatedWeaponDPS` takes weaponForm, or is called on an inventory reference, and from version 5.19 on a weapon in the world, and returns as a float the weapon's damage per second after skill, perks and special ammunition effects; for a reference the weapon's condition and its attached mods count too. The result is always worked out for the player, and the effects of the ammunition the player has loaded are applied even when the weapon asked about does not take that ammunition, as the Pip-Boy's own figure does. `GetCalculatedSpread` is called on an actor and returns the spread of the actor with its equipped weapon, taking in the kind of movement, perk modifiers, ammunition and weapon mod effects. `GetWeaponWorldModelPath` takes weapon and returns the path of its world model as a string.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCalculatedWeaponDPS
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetCalculatedSpread (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWeaponWorldModelPath (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetCalculatedWeaponDPS` for the same form is unchanged when the player loads ammunition with a damage effect.

### C12

- claim: `ApplyWeaponPoison` is called on a weapon's inventory reference, or on an actor, whose equipped weapon is then used, and takes poison (a base form, optional from version 4.93); it applies that poison to the weapon, and without the argument, or with a null form, removes any poison the weapon has. `EjectCasing` takes nodeName (string, optional) and casingPath (string, optional) and makes the reference's current weapon throw out a casing model: from the named node or, without it, from the weapon's usual casing node, and with the model at casingPath when given. It is for scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=ApplyWeaponPoison
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=EjectCasing (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `ApplyWeaponPoison` without an argument on a poisoned weapon, the weapon is still poisoned.

### C13

- claim: `GetWeaponAltTextures` takes weapon and returns an array of the alternate textures of its model. `SetWeaponAltTexture` takes weapon, index3D (integer) and textureSet and returns 1 on success; before version 5.07 it could only change an entry that existed and not add one. `ClearWeaponAltTexture` takes a weapon base form, which its syntax line labels armor, and index3D, removes that alternate texture, or all of them when the index is -1, and returns 1 on success.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAltTextures
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeaponAltTexture (saved 2026-11-21), https://geckwiki.com/index.php?title=ClearWeaponAltTexture (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `ClearWeaponAltTexture` with -1 leaves an entry in the array from `GetWeaponAltTextures`.

### C14

- claim: `SetWeaponScopeUIModel` takes path (string) and weaponForm (optional) and sets the scope overlay now in use to that model; when weaponForm is given the path is ignored and the scope is taken from that weapon. `ToggleWeaponScopeUIModel` takes visible (0 or 1) and hides or shows the scope overlay. `ClearWeaponScopeUIModel` takes nothing, hides the overlay and removes its model. All three are for scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponScopeUIModel
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ToggleWeaponScopeUIModel (saved 2026-11-21), https://geckwiki.com/index.php?title=ClearWeaponScopeUIModel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `ToggleWeaponScopeUIModel 0` while aiming a scoped weapon, the scope overlay is still drawn.

**Region weather**

### C15

- claim: `AddRegionWeather` takes region, weather, chance (0 to 100) and global, and adds the weather to the region's weather data; its example leaves the global out. The three readers take region and index: `GetNthRegionWeatherType` returns the weather form at that index, `GetNthRegionWeatherChance` its chance as an integer and `GetNthRegionWeatherGlobal` the global variable tied to it. The examples start at index 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddRegionWeather
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNthRegionWeatherType (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthRegionWeatherChance (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthRegionWeatherGlobal (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `AddRegionWeather`, no index of the region returns the added weather from `GetNthRegionWeatherType`.

## Compatibility notes

This project's remarks, not claims of the pages. Sound and texture paths are Windows-style and case-insensitive in the documented interface; a rebuild resolves them through its virtual file system. `IsRadioRefPlaying` is documented as broken in the original plugin; a rebuild should return a plain answer, which no mod can be relying on.

## Open questions

- Which arguments of the three play functions are optional, and what does systemSound change?
- What is the index3D of an alternate texture: the index of a shape in the model?
- In which unit is the yield timer: seconds of real time or game time?
