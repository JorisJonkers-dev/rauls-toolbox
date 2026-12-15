---
topic: actorcause-save-growth
system: original-faults
status: draft
---

# Saves of the original game grow through a list of detecting actors

## Scope

One fault of the original program, the plugin that stops it (ActorCause Save Bloat Fix, Nexus mod 80666) and the tool that cleans saves already affected (ActorCause Save Debloater, Nexus mod 80833). Claims are about the original and about what the fix and the tool change. The engine's own save format need not hold this data at all; the claims matter for reading original saves and for not repeating the fault.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Nexus, ActorCause Save Bloat Fix, description | https://www.nexusmods.com/newvegas/mods/80666 | 2026-12-14 |
| Nexus, ActorCause Save Bloat Fix, comments (first page) | https://www.nexusmods.com/newvegas/mods/80666?tab=posts | 2026-12-14 |
| Nexus, ActorCause Save Debloater, description | https://www.nexusmods.com/newvegas/mods/80833 | 2026-12-14 |
| Nexus, ActorCause Save Debloater, comments (first page) | https://www.nexusmods.com/newvegas/mods/80833?tab=posts | 2026-12-14 |
| Nexus (Fallout 4), Mentats - F4SE, description | https://www.nexusmods.com/fallout4/mods/91565 | 2026-12-14 |
| Viva New Vegas, Bug Fixes | https://vivanewvegas.moddinglinked.com/bugfix.html | 2026-11-21 |
| Nexus, lStewieAl's Engine Optimizations, description | https://www.nexusmods.com/newvegas/mods/80993 | 2026-12-14 |

## Claims

**The fault**

### C1

- claim: In the original game, each projectile and explosion has a record of its cause: the actor it came from, that actor's position, and the list of all actors that were detecting that actor when the weapon was fired.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/80666
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A save of the original holds no per-projectile record of a source actor.

### C2

- claim: In the original game, that list of detecting actors is built wrongly when the source is the player: it keeps growing over a playthrough and can reach thousands of actors.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/80666
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In a save after 50 hours of play, the longest such list for the player holds fewer than 100 entries.
- engine: do not reproduce: the fixed behaviour is the target

### C3

- claim: In the original game, the list is written into every save although nothing in the game reads it afterwards.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/80666
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Removing the lists from a save changes something observable after loading it.
- engine: do not reproduce: the fixed behaviour is the target

### C4

- claim: The stated cost is save size and time: saves are 10 to 30 percent larger than they need to be, more so in long playthroughs, and saving and loading take longer.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/80666
- method: read; page saved 2026-12-14; also read https://www.nexusmods.com/newvegas/mods/80833 (saved 2026-12-14)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A save of 90 hours shrinks by less than 1 percent when the lists are removed.

### C5

- claim: One guide gives the saving as 15 to 30 percent, where the plugin's own page says 10 to 30.
- tag: documented
- source: https://vivanewvegas.moddinglinked.com/bugfix.html
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The plugin's page gives the same range as the guide.

### C6

- claim: Players report smaller gains: one save of 132 hours went from 13.6 to 13.1 megabytes and one of 699 hours from 46.2 to 41.6.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/80666?tab=posts
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Those two reports are absent from the first page of comments.

### C7

- claim: Fallout 3 saves carry the same data and the tool cleans them too.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/80833
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The tool refuses a Fallout 3 save.

### C8

- claim: A Fallout 4 fix collection carries a fix of the same name, which drops unused cause data from projectiles when a cell is unloaded; its author found the gain smaller there than in New Vegas.
- tag: documented
- source: https://www.nexusmods.com/fallout4/mods/91565
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: That page lists no fix of this name.

**The fix and the tool**

### C9

- claim: The fix plugin stops the list from growing in saves made from then on. It works with saves from an unmodified and from a modified game.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/80666
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A save made with the plugin after ten more hours of play has longer lists than the save it continued from.

### C10

- claim: The fix is a script extender plugin by lStewieAl, version 1.0, requiring only xNVSE. Its file is named ActorCauseSaveBloatFix.dll; the author suggests checking for it with JohnnyGuitar's IsDLLLoaded, which takes the name without the extension.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/80666
- method: read; page saved 2026-12-14; also read https://www.nexusmods.com/newvegas/mods/80666?tab=posts (saved 2026-12-14)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The plugin file has another name.

### C11

- claim: The tool is a separate program, FalloutDetectingActorDebloater.exe, that takes chosen save files and writes cleaned copies into a folder named Stripped. It does not need the game or the mods the save was made with.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/80833
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The tool overwrites the chosen saves in place.

### C12

- claim: The cleaned copies are meant to replace the originals by hand; the tool itself deletes nothing.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/80833?tab=posts
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A save disappears from the saves folder after the tool has run.

### C13

- claim: A playthrough started with the fix plugin installed does not need the tool.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/80833?tab=posts
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A save from such a playthrough shrinks by more than 1 percent in the tool.

### C14

- claim: lStewieAl's Engine Optimizations, a separate speed plugin by the same author, names this fix and lStewieAl's Tweaks as requirements.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/80993
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Its page lists neither as a requirement.

**For this engine**

### C15

- claim: A reader of original saves can skip the detecting-actor lists without loss, because the original never uses them after loading.
- tag: hypothesis
- source: none
- method: none: no public page read for this file states it
- tried: rung 1: the plugin's page says the list is not used in game; no page describes the save layout, and nothing was observed here.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A save loaded with the lists dropped differs in any recorded value from the same save loaded with them.

## Open questions

- Where in a save the lists sit and how they are encoded. No page says. It is a question for the save reader's own format research, on rung 2.
- What the wrong building of the list (C2) means in detail: whether entries are never removed, or added on every shot. The page says only that the list is not calculated correctly for the player.
