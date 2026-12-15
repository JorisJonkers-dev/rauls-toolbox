---
topic: crash-guard
system: original-faults
status: draft
---

# What New Vegas Anti Crash says about failures of the original game

## Scope

The few outward facts about the original program that the page of New Vegas Anti Crash (NVAC, Nexus mod 53635) states in plain words. Most of that page's changelog is a list of places inside the program; none of that is recorded here and it was not read to the end. The engine needs no such plugin; the claims list failure cases it must survive by itself.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Nexus, NVAC - New Vegas Anti Crash, description (read in part) | https://www.nexusmods.com/newvegas/mods/53635 | 2026-11-21 |

## Claims

### C1

- claim: The plugin's stated effect is that the game ends abnormally less often: after some failures that would end the original program, play carries on. It needs a script extender.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/53635
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page states no such effect.

### C2

- claim: In the original game, an INI setting's value is limited to 255 characters; the plugin raises this to 8191, aimed at the list of archives in sArchiveList.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/53635
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The original reads an sArchiveList value of 300 characters completely.
- engine: do not reproduce: the fixed behaviour is the target

### C3

- claim: In the original game, a disabled object that has a distant stand-in causes an error on load; the plugin recovers from it and logs it.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/53635
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cell with such an object loads in the original without any error.
- engine: do not reproduce: the fixed behaviour is the target

### C4

- claim: The page names four kinds of failure of the original program after which the plugin lets play carry on: an arithmetic error, running out of stack space, running out of memory and an invalid call.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/53635
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page names none of these failure kinds.

### C5

- claim: The page says the original program can also hang without ending, and that the plugin notes an averted hang in its log with a mark of its own.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/53635
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page mentions no hangs.

### C6

- claim: When the plugin cannot prevent a crash it can, under some conditions, write a save first. Such a save carries a label of the plugin's own in the load menu, where the same save without the plugin would carry the game's usual label, and it may hold bad data such as invalid face data of the player.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/53635
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page says such a save is labelled like an ordinary save.

### C7

- claim: If a file named shaderpackage with a three-digit number and the extension sdp exists in Data/Shaders, the plugin can force the game to load that shader package in place of the one it would choose.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/53635
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page does not describe such an override.

### C8

- claim: The plugin widens the distance at which grass is drawn by one cell; the game setting fGrassStartFadeDistance affects it.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/53635
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page does not mention grass.

### C9

- claim: Typing nvac in the console switches the plugin's log output to the console on and off. Version 7.5.0.0 added a fix for one Windows 10 update and 7.5.1.0 changed only the installer.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/53635
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page gives another console word.

## Open questions

- Everything else on the page. Its changelog names places inside the original program; that is not documentation of behaviour and is not used.
