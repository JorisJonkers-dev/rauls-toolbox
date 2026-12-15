---
topic: file-handle-limit
system: original-faults
status: draft
---

# The original game runs out of file handles well before 255 plugins

## Scope

One fault of the original program and the plugin that removes it (FNV Mod Limit Fix, Nexus mod 68714). Claims are about the original. This engine has no plugin limit at all (ADR 0049); the claims say what the original does so that Raul can warn about it for the original and for engines that share it.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Nexus, FNV Mod Limit Fix, description | https://www.nexusmods.com/newvegas/mods/68714 | 2026-11-21 |
| Nexus, FNV Mod Limit Fix, changelog | https://www.nexusmods.com/newvegas/mods/68714?tab=logs | 2026-11-21 |
| GECK Wiki, Engine Bugs (Fallout New Vegas) | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas) | 2026-12-14 |
| The Best of Times, Essentials | https://thebestoftimes.moddinglinked.com/essentials.html | 2026-11-21 |
| Nexus, ActorCause Save Debloater, comments (first page) | https://www.nexusmods.com/newvegas/mods/80833?tab=posts | 2026-12-14 |

## Claims

### C1

- claim: The original game's format allows 255 plugins in a load order, but the unmodified game cannot reach that number.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/68714
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The unmodified original runs correctly with 255 plugins.
- engine: do not reproduce: the fixed behaviour is the target

### C2

- claim: The cause is the number of files the program can have open at once, not the plugin count as such.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/68714
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas) (saved 2026-12-14)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With few other files open, the original still fails at the same plugin count.
- engine: do not reproduce: the fixed behaviour is the target

### C3

- claim: The original holds 3 to 4 open handles on each loaded plugin file at the same time.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/68714
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The count of open handles on plugin files equals the number of plugins.
- engine: do not reproduce: the fixed behaviour is the target

### C4

- claim: In the original, no more than 512 files can be open at the same time; the page gives the default limit of the standard library for files as the reason.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/68714
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The original has more than 512 files open at once without the fix.
- engine: do not reproduce: the fixed behaviour is the target

### C5

- claim: With around 140 plugins the plugin files alone need around 420 handles. Archives, sound files and loose files of mods take more, so the total passes 512.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/68714
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: With 140 plugins the original holds fewer than 300 open files.
- engine: do not reproduce: the fixed behaviour is the target

### C6

- claim: Once the limit is hit, files fail to open: assets stop loading and the game misbehaves from there on.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/68714
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the limit exceeded every asset still loads.
- engine: do not reproduce: the fixed behaviour is the target

### C7

- claim: The author of another plugin points players to this limit as the cause when scripted features of mods (a sprint, a HUD element) stop working in a large load order.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/80833?tab=posts
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Those comments do not mention the limit.

### C8

- claim: Since version 4.0 the fix removes the limit of 512 open files, so that all 255 plugins and their files load.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/68714
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/68714?tab=logs (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the fix at version 4.0 or later, a load order of 255 plugins fails to load assets.

### C9

- claim: Earlier versions of the fix worked in another way. Version 4.0 replaced that design and also ended rare random crashes of the old one.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/68714?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The changelog describes the same design for versions 1.0 and 4.0.

### C10

- claim: Version 5 fixed files opened for writing being emptied on open. Version 6 fixed the editor's hot reload not being able to save files. Version 7 added support for the editor.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/68714?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The changelog lists none of these under versions 5 to 7.

### C11

- claim: The fix also shortens loading and can raise the frame rate and reduce stutter, to a degree that differs between machines, and it helps even far below the limit.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/68714
- method: read; page saved 2026-11-21; also read https://thebestoftimes.moddinglinked.com/essentials.html (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Load time with and without the fix is the same within measuring error on every machine tried.

### C12

- claim: The fix is a script extender plugin; it needs NVSE and goes into the folder Data/NVSE.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/68714
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The fix works without a script extender.


## Open questions

- The exact plugin count at which the original starts to fail. The page gives roughly 140 and says it depends on what else is open.
- Whether the count of handles per plugin file is 3 or 4 on a given machine, and what decides it.
