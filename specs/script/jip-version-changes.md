---
topic: jip-version-changes
system: script
status: draft
---

# JIP LN NVSE: optional arguments, aliases and optional patches by the version that added them

## Scope

What the changelog of the plugin on its Nexus page says about the version in which an existing function gained an optional argument or an alias, and in which an optional patch of the settings file was added. Added functions are in the four files on versions. Only additions are recorded; the many fixes of the changelog are left out.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Nexus Mods, JIP LN NVSE Plugin | https://www.nexusmods.com/newvegas/mods/58277?tab=logs | 2026-11-21 |

## Claims

**Optional arguments added to existing functions**

### C1

- claim: `GetChildBlocks` gained a third optional argument, a flag, in version 57.21. Setting it limits the result to the direct children of the block, where otherwise every block below it is listed.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function refuses a third argument in a build of version 57.21 or later.

### C2

- claim: `SetAngleEx` and `SetNifBlockRotation` gained further optional transform methods in version 57.10; the same entry says that many functions received aliases, without naming them. `SetNifBlockRotation` had already gained a fifth argument in 53.40 that turns the current orientation by the given amounts instead of setting it, and an inverse method with a fix of its rotate option in 56.18. `SetAngleEx` had gained three optional ways of setting a rotation in 56.38, the version in which `GetAngleEx` became able to return either the global or the local rotation.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The fifth argument of `SetNifBlockRotation` is refused in a build of version 53.40 or later.

### C3

- claim: In version 56.80 `GetAllPerks` took a new optional argument that adds the hidden perks to its result, and `GetItemRefCurrentHealth` and `SetItemRefCurrentHealth` each took a new optional argument that works in percent of health.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The hidden-perks argument is refused in a build of version 56.80 or later.

### C4

- claim: `ProjectExtraCamera` gained an optional fifth argument in version 56.68 that makes the camera's images greyscale.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A fifth argument is refused in a build of version 56.68 or later.

### C5

- claim: `AddItemAlt` took a new optional argument in version 56.61 that switches its corner messages on or off, and `MessageExAlt` took one that adds a sound.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The corner-message argument is refused in a build of version 56.61 or later.

### C6

- claim: `ReloadEquippedModels` gained an optional argument naming a single slot to reload in version 56.52.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A slot argument is refused in a build of version 56.52 or later.

### C7

- claim: `SetLinearVelocity` gained an optional flag in version 56.44 for velocity relative to the local axes.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The flag is refused in a build of version 56.44 or later.

### C8

- claim: `WriteArrayToFile` and `ReadArrayFromFile` gained an optional flag for transposing the matrix in versions 56.42 and 56.22 respectively; `ShowQuantityMenu` gained an optional initial quantity in 56.42.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The transpose flag is refused by `WriteArrayToFile` in a build of version 56.42 or later.

### C9

- claim: `SetPosEx` gained an option to translate the position in version 56.38.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The option is refused in a build of version 56.38 or later.

### C10

- claim: `AddNewEffect` gained an optional argument in version 56.20 that puts the new effect last in the effect list.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The argument is refused in a build of version 56.20 or later.

### C11

- claim: `ToggleImmortalMode` received a further mode in version 55.80, after the function was added in 55.41. In that mode the player takes no health damage and no limb damage; the changelog compares it to god mode without god mode's other benefits. The changelog gives the mode no number.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The further mode is absent from a build of version 55.80 or later, or present in a build before it.

### C12

- claim: `SetGameMainLoopCallback` changed in version 55.70 in two ways. A new optional flag lets a callback end by itself when a game is loaded or the player leaves for the main menu. And a callback whose calling reference has stopped being valid is dropped without the flag. The function received the alias `SGMLC` in 57.21.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The alias is refused in a build of version 57.21 or later.

### C13

- claim: `ActorValueToStringC` gained an optional integer argument in version 53.80 that picks the kind of actor value name returned: 0 the default name, 1 the full localized name, 2 the abbreviated localized name. `GetActorValueModifier` gained an optional flag in 53.60 that narrows the result to the permanent modifier or the temporary one, or leaves it the total.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The filter flag of `GetActorValueModifier` is refused in a build of version 53.60 or later.

### C14

- claim: `ClickMenuButton` and `SetOnMenuClickEventHandler` gained an alternate way to name the interface component path in version 54.80.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The alternate path form is refused in a build of version 54.80 or later.

**Optional patches and features added**

### C15

- claim: The optional patches are switched in the plugin's settings file. By the changelog, these were added in these versions: `bEnableBigGunsSkill` and `bProjImpactDmgFix` in 50.50; `bGameDaysPassedFix` and `bHardcoreNeedsFix` in 51.60; `bNoFailedScriptLocks` in 52.00; `bDoublePrecision` in 52.30; `bQttSelectShortKeys` in 54.30 (shift moves a whole stack, control one item, skipping the quantity menu); `bMultiProjectileFix` in 54.60, withdrawn again in 56.10; `bLocalizedDTDR` in 54.70; `bVoiceModulationFix` in 54.80; `bSneakBoundingBoxFix` and `bEnableNVACAlerts` in 54.85; `bLoadScreenFix` in 55.41 (location-specific load screens come first); `bNPCWeaponMods` in 55.50 (an NPC's main weapon may carry weapon mods); `uNPCPerks` in 56.24 (perks for NPCs); `bCreatureSpreadFix` in 56.30, off by default because it makes some enemies deadlier. `bIgnoreDTDRFix` and `bEnableFO3Repair` appear in the changelog only where they are changed or repaired (first in 54.30 and 55.73), so the version that added them is not recorded there.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: One of these keys is read by a build older than the version given.

### C16

- claim: The changelog also records version 52.30's patch for doubles: with it, script arithmetic and comparisons are done in double precision instead of single, which the page says fixed comparisons that failed and inaccurate results at large values, and a division by zero then gives no script error or crash.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: With the patch on, a comparison of two large equal numbers in a script is false.

**Other facts**

### C17

- claim: The function that runs batch scripts, `RunBatchScript`, was added in version 52.00, and `RegisterSRScript` in 57.15. Of the script runner's file name prefixes the changelog records one: `ln_`, for scripts that run both at a game load and at a new game, added in 56.95. It also records that runner scripts may contain lambda expressions from 56.85. The other prefixes are in the runner file.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: `RunBatchScript` exists in a build of a version before 52.00, or a file with the `ln_` prefix runs in a build before 56.95.

### C18

- claim: The changelog records two compatibility points. Version 49.00 repaired a serious breakage that appeared when the game was played with a controller, which had disabled several basic game actions. Version 46.50 stopped supporting the closed beta builds 5.1b1 of the extender: the plugin checks for them and, on finding one, runs with some of its functions switched off (the entry does not say which). Later entries reverse this: 47.00 restores support for build 5.1b1h and 48.00 adds support for 5.1b1.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The functions stay enabled with that beta build in a version after 46.50.

### C19

- claim: The entry for version 36.00 lists two more names apart from its new functions, as made to order for two mod authors and not documented: `AuxVarGetFltCond`, written there with quest and varIndex (integer) and a float result, and `SetMouseSensitivity`, written with value (float) and no result; the author adds that he doubts the second makes a difference. The entry for version 56.78 says `AuxVarGetFltCond` had been broken for some versions and works again. `AuxVarGetFltCond` has a reference page of its own (see jip-auxiliary-variables); no saved reference page exists for `SetMouseSensitivity`, so its behaviour beyond its name and one argument is not documented.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The changelog entry for 36.00 does not name `SetMouseSensitivity`.

## Open questions

- What `SetMouseSensitivity` changes, in which unit, and whether it lasts: no reference page is saved for it.
- Which functions received aliases in version 57.10: the page says "many" and names none.
- Whether the optional arguments added later are positioned last in every case; the page for each function says where.
- The changelog is written by the plugin's author and promises nothing about names or opcodes staying stable.
