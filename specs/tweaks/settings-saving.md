---
topic: settings-saving
system: tweaks
status: draft
---

# lStewieAl's Tweaks settings: saving and loading

## Scope

What each documented setting of this group changes, in plain words, from the plugin's readme for version 9.87. A key in backticks at the start of a claim is a key of section `Tweaks` unless the claim says otherwise; option keys name their section. Every main switch is 0 unless the claim says otherwise. The settings model is in identity-and-settings-model; the key register is in the ini-register files.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Nexus, lStewieAl's Tweaks and Engine Fixes, documentation tab (readme for version 9.87) | https://www.nexusmods.com/newvegas/mods/66347?tab=docs | 2026-11-21 |

## Claims

### C1

- claim: `bImprovedAutosave` replaces the single autosave by numbered slots that rotate. Options in section `Save Manager`: hotkeys `iReloadCurrentSaveKey` (load the current save again), `iCreateSaveKey` (named save), `iIncrementalSaveKey` (slot save); `iMaxIncrementalSaveCount` and `iMaxAutoSaveCount` are the slot counts, and a full count wraps to slot 0; `iAutoSaveTimer` is the seconds between timed autosaves; `bPeriodicFullsave` adds a named save each time the slots wrap; `bHideAutosaveMessage`; `bHighlightActiveSave`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C2

- claim: The `Save Manager` section also holds event triggers and guards: `bSaveOnLocationDiscovered`, `bSaveOnQuestCompleted`, `bSaveOnExitGame`, `bSaveOnPickpocket`, `bSaveOnCraft`, `bSavePreLevelUp` save on those events; `iMinAutosaveInterval` is the least number of seconds between two autosaves of any kind; `iIncrementalSaveSlotChangeInterval` is how many seconds saves keep overwriting the same slot before the next slot is used; `bPreventAutosaveInCombat` delays timed saves until up to 8 seconds after combat; `bPreventAutosaveInTGM` skips timed saves in god mode; `bPreventScriptedSaves` ignores saves asked for by scripts but not the game's own autosaves; `bReplaceContinueWithQuicksave` turns the pause menu's continue button into a slot save; `bAllSavesResetAutosaveTimer` restarts the timer on any save.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C3

- claim: `bFasterSaveMenuClose` removes a fixed wait of 3 seconds before the pause menu closes after a save made from it.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C4

- claim: `bPauseOnSaveLoad` pauses the game right after a save is loaded.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C5

- claim: `bSavingDoesntClosePauseMenu` keeps the pause menu open after a save.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C6

- claim: `bSaveCharacterSelector` adds a control to the save and load menu that filters saves by character name; it uses the prefab file SaveCharacterSelector.xml in menus/prefabs/lStewieAl. Option in section `Character Selector`: `sAllText` is the label while no filter is set.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C7

- claim: `bStartMenuQuickLoad` makes the quick-load key work in the main and pause menus.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C8

- claim: `bSkipLoadSaveConfirmationPrompt` loads a save without asking first. Option in section `Skip Load Confirmation`: `bMainMenuOnly`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C9

- claim: `bKeepFallHeightOnLoad` keeps the height already fallen when a save is loaded.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

## Open questions

- The default of each option key. The readme gives almost none; the ini-register files show one player's values.
