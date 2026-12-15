---
topic: unofficial-patch-nvse
system: original-faults
status: draft
---

# Program-level faults of the original game described by Unofficial Patch NVSE Plus

## Scope

Claims about the original program only, taken from the page of Unofficial Patch NVSE Plus (Nexus mod 71239): the entries that describe how the game's program behaves, not the many entries that correct single records, quests or scripts of the game's data. Data corrections are out of scope: the engine reads the player's data, patched or not.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Nexus, Unofficial Patch NVSE Plus, description and changelog | https://www.nexusmods.com/newvegas/mods/71239 | 2026-12-14 |
| Nexus, Yukichigai Unofficial Patch, description | https://www.nexusmods.com/newvegas/mods/51664 | 2026-12-14 |

## Claims

### C1

- claim: In the original game, actors that are not persistent, which is most of them, appear only every other time their cell is loaded: present on the first load, absent on the second, present on the third.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71239
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Over six loads of one cell a non-persistent actor is present every time.
- engine: unknown: needs observation

### C2

- claim: The patch's fix for this can be switched off with the INI key bNonPersActorSpawnFix. The common older workaround was to make all actors persistent, which costs memory.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71239
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The patch's page names another key for this fix.

### C3

- claim: In the original game, the speed of holstering and of movement is sometimes not updated when a perk is gained or agility changes; it updates only on a later event such as loading a save.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71239
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Movement speed changes in the same frame in which agility is raised.
- engine: unknown: needs observation

### C4

- claim: In the original game, an object script on an inventory item that can stack costs enough time to be a performance problem; the patch moves one such script's work to an event for that reason.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71239
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stack of 500 scripted items costs no more script time per frame than one item.
- engine: unknown: needs observation

### C5

- claim: In the original game, a script block that fires on hits by a given weapon, placed on gas cloud objects, causes script lag in areas with many of them; the patch replaces it by extender events.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71239
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Frame time in an area with fifty such objects is the same with the block and with an event.
- engine: unknown: needs observation

### C6

- claim: In the original game, a vendor who sells an item flagged as a quest item does not lose the caps and items the player traded in when the vendor's stock is refreshed.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71239
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a restock the vendor's container no longer holds what the player sold.
- engine: unknown: needs observation

### C7

- claim: In the original game, a vendor's stock from one add-on is refilled every time the vendor's cell is entered again, instead of on the restock timer.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71239
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Leaving and re-entering the cell within a minute leaves the stock unchanged.
- engine: unknown: needs observation

### C8

- claim: In the original game, knock-down effects of some attacks can trigger although the attack did not connect.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71239
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A missed power attack never knocks the target down.
- engine: unknown: needs observation

### C9

- claim: In the original game, reloading some lever, pump and single-action weapons while moving can leave the reload animation stuck. The patch switches its own fix off when kNVSE is installed, because version 8 of that plugin fixes it at program level.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71239
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Reloading such a weapon while strafing always ends in the idle pose.
- engine: unknown: needs observation

### C10

- claim: In the original game, damage from one scripted orbital weapon has no source actor, so kills by it give the player no experience.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71239
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A kill by that weapon raises the player's experience.
- engine: unknown: needs observation

### C11

- claim: In the original game, fortifying and restoring effects on the same value of a food item are shown merged in the item's effect text, with wrong numbers.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71239
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The two effects are listed apart with their own magnitudes.
- engine: unknown: needs observation

### C12

- claim: The patch's changelog reports that an extender function for casting an effect at once can hurt far-away actors with effects the player puts on himself, and that an extender's hit event handler could crash; both are faults of extender plugins of that time, not of the game.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/71239
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The changelog does not mention either.

### C13

- claim: In the original game, changing an existing non-player character in a master-type plugin can leave that character with a face much paler than the body.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/51664
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor edited in a master-type plugin shows face and body in the same tone.
- engine: unknown: needs observation

### C14

- claim: The older workaround was to keep all such edits in a non-master plugin; the patch's page marks that advice as no longer needed.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/51664
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The page still requires a second plugin file for character edits.

## Open questions

- The patch has an INI file with more keys than the three its page names (bNonPersActorSpawnFix, bRetroactiveCreatureSpawnFix, bY3RadRemovalEnhanced). They switch data fixes and are not needed here.
- The large documentation tab of the other unofficial patch (about 425 KB) was not read. It is a list of data corrections; a sample search found 9 lines that mention the engine.
- Whether the every-other-load fault depends on the cell's reset state. The page states the pattern only.
