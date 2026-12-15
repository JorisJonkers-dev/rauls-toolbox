---
topic: timing-and-stutter
system: original-faults
status: draft
---

# Timing faults of the original game that New Vegas Tick Fix addresses

## Scope

Faults of the original program in frame timing, in behaviour above 60 frames a second, and in loading stutter, as the page and changelog of New Vegas Tick Fix (NVTF, Nexus mod 66537) and the GECK Wiki list give them, with the facts of the fix plugin that its page states. Claims are about the original. The engine has its own clock and must simply not share the faults.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Nexus, NVTF - New Vegas Tick Fix, description | https://www.nexusmods.com/newvegas/mods/66537 | 2026-11-21 |
| Nexus, NVTF - New Vegas Tick Fix, changelog | https://www.nexusmods.com/newvegas/mods/66537?tab=logs | 2026-11-21 |
| GECK Wiki, Engine Bugs (Fallout New Vegas) | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas) | 2026-12-14 |
| The Best of Times, Essentials | https://thebestoftimes.moddinglinked.com/essentials.html | 2026-11-21 |
| Viva New Vegas, Bug Fixes | https://vivanewvegas.moddinglinked.com/bugfix.html | 2026-11-21 |

## Claims

**The faults**

### C1

- claim: In the original game there is a noticeable micro stutter that is more likely on faster hardware; the page gives the way the program measures elapsed time as the reason.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66537
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Frame times of the original at a steady load show no periodic spikes on a fast machine.
- engine: do not reproduce: the fixed behaviour is the target

### C2

- claim: In the original game, lip movement runs with the frame rate: above 60 frames a second lips move too fast.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14; also read https://www.nexusmods.com/newvegas/mods/66537 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: At 120 frames a second a line's lip movement takes as long as its audio.
- engine: do not reproduce: the fixed behaviour is the target

### C3

- claim: In the original game, physics also misbehaves above 60 frames a second.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66537
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A dropped object behaves the same at 60 and at 120 frames a second.
- engine: do not reproduce: the fixed behaviour is the target

### C4

- claim: One guide gives about 120 frames a second as the highest safe rate with the fix installed.
- tag: documented
- source: https://thebestoftimes.moddinglinked.com/essentials.html
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: That guide names no upper rate.

### C5

- claim: One part of the fix improves frame rate and shortens the time menus take to open, compared with the original game.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66537
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Menu opening time is the same with and without that part of the fix.

### C6

- claim: In the original game, loading geometry while playing causes stutter; a setting of the fix at version 10.6 reduces that stutter a great deal and removes it for some players.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66537?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Stutter while new cells load is the same with and without that setting.
- engine: do not reproduce: the fixed behaviour is the target

### C7

- claim: Stutter when non-player characters load is a different fault, related to animation, that the fix does not address.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66537?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the fix, stutter is gone when a crowd of characters loads.
- engine: do not reproduce: the fixed behaviour is the target

### C8

- claim: A guide lists a further timing fault with its own fix plugin: the frame rate drops while the player attacks an enemy whose health bar is shown.
- tag: documented
- source: https://vivanewvegas.moddinglinked.com/bugfix.html
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Frame rate while attacking is the same with the health bar shown and hidden.
- engine: do not reproduce: the fixed behaviour is the target

**The fix plugin**

### C9

- claim: The fix has three parts by its own description: one against the stutter from time measurement, one for speed, and one for play at high frame rates. Its INI file switches features on and off.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66537
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The plugin's page names a different set of parts.

### C10

- claim: The plugin's files are a DLL and an INI file in the folder nvse/plugins. It must not be installed together with its predecessor, the stutter remover, because the two clash.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66537
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page allows both to be installed together.

### C11

- claim: Since version 10.5 the INI is shipped as a separate file so that an update does not overwrite it, and the least xNVSE version is 6.3.7. Version 10.5a added an error message for a missing INI file.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66537?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The changelog gives another least version.

### C12

- claim: These setting names appear in the changelog: iReplaceGeometryPrecacheLocks, iReplaceTextureCreationLocks, bTweakMiscCriticalSections, bAddPauseToSpinLocks and bUseDefaultPoolForTextures.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66537?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of these names is absent from the changelog.

### C13

- claim: iReplaceTextureCreationLocks has the default 2 since version 10.5. The value 2 of iReplaceGeometryPrecacheLocks was removed in the same version because it always led to a crash; version 10.6 gave that setting its present meaning, the reduction of loading stutter of C6.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66537?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The changelog gives another default or keeps the removed value.

### C14

- claim: bUseDefaultPoolForTextures is off by default; version 10.4a corrected a release in which it was on by mistake.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66537?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The changelog says it is on by default.

### C15

- claim: Version 10.5 added an option that uses the flip presentation model of Direct3D 9 in windowed mode, for speed and for variable refresh rate. Version 10.61 made the loading change of version 10.6 more stable.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66537?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The changelog lists neither.

## Open questions

- The sections and keys of the plugin's INI beyond the five names above, and their defaults. The INI itself is not in the archive; it is listed as wanted in the small-fixes index.
- What exactly goes wrong in physics above 60 frames a second. The page names physics and lip movement as what the fix covers above 60, without detail.
