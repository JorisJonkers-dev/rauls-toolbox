---
topic: johnnyguitar-versions
system: script
status: draft
---

# JohnnyGuitar NVSE: the version that added each function, optional argument and alias

## Scope

What the changelog of the plugin on its Nexus page says about the version in which functions, event handlers, optional arguments and aliases were added, from version 3.60 to 5.28. Only additions are recorded. Pairs written on the page as one name with a slash are expanded where both halves are clear. The entries of versions 1.0 to 3.50 are bare lists of function names that do not say what happened to each name in that version; they are not recorded here.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Nexus Mods, JohnnyGuitar NVSE | https://www.nexusmods.com/newvegas/mods/66927?tab=logs | 2026-11-21 |
| GECK Wiki, ClearDeadActors | https://geckwiki.com/index.php?title=ClearDeadActors | 2026-11-21 |

## Claims

**Functions added by version**

### C1

- claim: Version 3.60 added `SetJohnnyOnAddPerkEventHandler`, `SetJohnnyOnRemovePerkEventHandler` and `IsHostilesNearby`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of these is present in a build of version 3.50.

### C2

- claim: Version 3.65 added `ModNthTempEffectTimeLeft`. Version 3.70 added `GetWeaponWorldModelPath`, `GetBodyPartTraitString` and `GetActorEffectType`. Version 3.75 added `GetTextureWidth`, `GetTextureHeight`, `GetTextureFormat` and `GetTextureMipMapCount`. Version 3.80 added `GetCalculatedSpread`, `ApplyWeaponPoison` and `SendStealingAlarm`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A function of this claim is present in a build of the version before the one named.

### C3

- claim: Version 3.90 added `GetTalkingActivatorActor`, `GetPlayerKarmaTitle`, `GetCompassHostiles`, `ToggleDisableSaves` and the render-update event handler `SetJohnnyOnRenderUpdateEventHandler`; it also gave aliases to all the event handlers.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An event handler setter has no alias in a build of version 3.90 or later.

### C4

- claim: Version 4.10 added `GetAvailablePerks` and `IsCrimeOrEnemy`, and the settings-file options `bNoMuzzleFlashCooldown` and `bReset3rdPersonCamera`. Version 4.20 added `GetSystemColor`, `GetEffectShaderTraitNumeric`, `SetEffectShaderTraitNumeric`, `GetEffectShaderTexturePath`, `SetEffectShaderTexturePath`, `RGBtoHSV`, `HSVtoRGB`, `GetThresholdedActorValue` and `GetLocationSpecificLoadScreensOnly`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `RGBtoHSV` is present in a build of version 4.10.

### C5

- claim: Version 4.30 added `GetArmorAltTextures`, `GetWeaponAltTextures`, `GetIdleMarkerTraitNumeric`, `SetIdleMarkerTraitNumeric`, `GetIdleMarkerAnimations`, `SetIdleMarkerAnimations`, `SetIdleMarkerAnimation`, `GetRefActivationPromptOverride`, `SetRefActivationPromptOverride`, `GetTerminalMenuItemFlags`, `SetTerminalMenuItemFlags`, `GetLocationName`, `GetRegionMapName` and `SetRegionMapName`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetArmorAltTextures` is present in a build of version 4.20.

### C6

- claim: Version 4.40 added `GetRGBColor`, `GetPlayingEffectShaders`, `GetBookFlags`, `SetBookFlags`, `GetBookSkill` and `SetBookSkill`. Version 4.45 added `SetOnActorValueChangeEventHandler`; 4.50 took that handler out again and 4.55 brought it back under the name `SetOnAVChangeEventHandler`, as the entries write it. Version 4.50 added `RefreshTerminalMenu`. Version 4.55 added `GetRefEncounterZone`, `SetRefEncounterZone`, `GetWorldspaceEncounterZone`, `SetWorldspaceEncounterZone`, `SetCellEncounterZone` and `UpdateCrosshairPrompt`. Version 4.60 added `GetLightingTemplateTraitNumeric`, `SetLightingTemplateTraitNumeric`, `GetLightingTemplateCell` and `SetLightingTemplateCell`; the entry of 5.21 withdraws the last two as having had no effect.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `RefreshTerminalMenu` is present in a build of version 4.45.

### C7

- claim: Version 4.65 added `RemoveScopeModelPath`, `GetNthRegionWeatherType`, `GetNthRegionWeatherChance`, `GetNthRegionWeatherGlobal`, `PlaySoundFile`, `StopSoundFile`, `StopSoundLooping` and `GetCompassTargets`. Version 4.70 added `GetSystemColorAlt`, `SetCustomReputationChangeIcon`, `SetArmorAltTexture`, `SetWeaponAltTexture`, `ClearWeaponAltTexture`, `ClearArmorAltTexture`, `AddNavmeshObstacle`, `RemoveNavmeshObstacle` and `RollCredits`, and handed `GetCompassTargets` over to the ShowOff plugin.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `PlaySoundFile` is present in a build of version 4.60.

### C8

- claim: Version 4.75 added `GetFactionFlags`, `SetFactionFlags` and `GetLandTextureUnderFeet`. Version 4.80 added `GetExtraMiscStat`, `ModExtraMiscStat` and `SetOnProcessLevelChangeEventHandler`. Version 4.85 added `GetFormRecipesAlt` and `GetMoonPhase`. Version 4.96 added `GetPackedPlayerFOV`, `DialogResponseAddRelatedTopic`, `DialogResponseRelatedGetAll` and `GetPlayerCamFOV`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetMoonPhase` is present in a build of version 4.80.

### C9

- claim: Version 4.99 added `SetViewmodelClipDistance` and version 5.00 added `GetViewmodelClipDistance`. Version 5.01 added `AudioMarkerGetController`, `AudioMarkerSetController`, `AudioMarkerGetProperty` and `AudioMarkerSetProperty`, and 5.01b added aliases for the audio marker functions. Version 5.01c added `IsRadioRefPlaying`, `TuneRadioRef`, `GetAllGameRadios`, `GetAvailableRadios` and `SetJohnnyOnRadioPostSoundAttachEventHandler`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetViewmodelClipDistance` is present in a build of version 4.99.

### C10

- claim: Version 5.04c added `AudioMarkerGetCurrent`, `HideItemBarterEx`, `IsItemBarterHiddenEx`, `GetCurrentFurnitureRef` and `GameGetSecondsPassed`. Version 5.06 added `isBSALoaded`. Version 5.07 added `GetTempIngestibleEffects`, `PlaySoundFade`, `GetPointInNavMesh`, `GetNearestNavMeshTriangle` and `GetAltTexturesEx`. Version 5.10 added `HasHealthDamageEffect`, `SetAlwaysRun` and `SetAutoMove`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GameGetSecondsPassed` is present in a build of version 5.01c.

### C11

- claim: Version 5.11 added `SetJohnnyOnSleepWaitEventHandler`, `GetExtraAccuracyPenaltyMult`, `SetExtraAccuracyPenaltyMult`, `RemoveExtraAccuracyPenaltyMult`, `SetCustomMapMarker` and `ClearCustomMapMarker`. Version 5.13 added `EjectCasing`. Version 5.14 added `GetNoteSpeaker`, `SetNoteSpeaker`, `GetNoteType`, `SetNoteType`, `GetNoteSound`, `SetNoteSound`, `GetNoteTopic`, `SetNoteTopic`, `GetNoteImage`, `SetNoteImage`, `GetNoteQuestList`, `AddNoteQuest` and `RemoveNoteQuest`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `EjectCasing` is present in a build of version 5.11.

### C12

- claim: Version 5.15 added `GetCasinoWinnings`, `SetCasinoWinnings`, `GetHUDShudderPower` and `SetHUDShudderPower`. Version 5.16 added `GetAcousticSpace`, `SetAcousticSpace`, `SetCameraTranslate` and `SetCameraRotate`. Version 5.17 added `PlayHolotape`, `StopHolotape`, `SetOnTakeBackItemEventHandler`, `GetCasinoDeckTexture`, `SetCasinoDeckTexture`, `GetCasinoChip`, `SetCasinoChip`, `GetCustomMapMarkerIcon`, `GetSleepWaitMenuState`, `SetOnNPCResponseEventHandler`, `PlaySoundFromPath`, `PlaySound3DFromPath`, `StopSoundFromPath`, `StopSound3DFromPath`, `IsSoundPlayingFromPath`, `SetOnGeneralSubtitleEventHandler` and `PathToRef`. Version 5.18 added `SetOnReputationChangeEventHandler`. Version 5.19 added `IsNiSequenceActive`, and `GetCalculatedWeaponDPS` can be called on weapon references placed in the world. The entry of version 5.20 gives these names with no verb beside them, read here as additions: `GetHotkeySlot`, `GetSaidOnce`, `SetSaidOnce`, `GetTopicInfo`, `SetOnNPCActorValueChangeEventHandler`, `GetGrenadeHoldTime`, `RemoveHighlightedRef`, `SetHUDVisibilityOverride`, `GetHUDVisibilityOverride`, `IsMenuPaused`, `IsInDialogueWithPlayer`, `GetWeaponsForMod` and `UpdateRepairMenu`, and a game setting named `sNewline`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetCameraRotate` is present in a build of version 5.15, or `PlayHolotape` in a build of version 5.16.

### C13

- claim: Version 5.21 added `GetMineArmedEx`, `SetMusicTypePath`, `GetParentTopic`, the camera shot functions `GetCameraShotTraitNumeric`, `SetCameraShotTraitNumeric`, `GetCameraShotFlags`, `SetCameraShotFlags`, `GetCameraShotPath`, `SetCameraShotPath`, `GetCameraShotImageSpaceModifier` and `SetCameraShotImageSpaceModifier`, the property functions `SetAlphaPropertyValue`, `GetAlphaPropertyValue`, `SetStencilPropertyValue` and `GetStencilPropertyValue`, and `PathToPoint`; `PathToRef` got an optional argument that makes the actor face the target.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `PathToPoint` is present in a build of version 5.20.

### C14

- claim: Version 5.24 added `GetYieldTimer`, `SetYieldTimer`, `SetSwitchNodeIndex`, `GetSwitchNodeIndex`, `SetNiLODLevel`, `GetNiLODLevel`, `SetWeaponScopeUIModel`, `ToggleWeaponScopeUIModel`, `ClearWeaponScopeUIModel`, `UpdateScenegraph`, `GetNiBound`, `CallPerRef`, `CallPerMobileObject` and `Update3DAlt`. It lets `AddItemAlt` skip its health argument with a negative value and adds a condition form of `GetPCCanUsePowerArmor`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `Update3DAlt` is present in a build of version 5.23.

### C15

- claim: Version 5.26 added `SetNiPSysModifierValue`, `GetNiPSysModifierValue`, `ar_Shuffle`, `GetRecipeCategoryFlags`, `RemapLand`, `SetParticleEmitterSpawnRate`, `GetParticleEmitterSpawnRate` and a camera overlay system. Version 5.28 added `GetItemEffectString`, and gave `GetCursorPos` and `SetCursorPos` an optional argument for interface coordinates.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `RemapLand` is present in a build of version 5.24.

**Other additions**

### C16

- claim: Version 5.18 added fixes for the JIP LN plugin at its version 57.30, switched on by default and controlled by the setting `bJIPFixes` of the settings file. Version 5.24 added an option to turn off the positive chem duration patch of that plugin. Version 5.21 added a parameter to `ClearDeadActors` that skips actors that can respawn; the GECK Wiki page of that JIP LN function mentions the same argument.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ClearDeadActors (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The setting for the fixes is read by a build older than 5.18.

### C17

- claim: Version 5.17 gave `SetNoteRead` an optional parameter that makes the change persist in the save. Version 5.11 gave `PlaySoundFile` an optional argument that permits playback while the main menu is showing, and 5.07 gave `StopSoundAlt` one that makes the sound fade out. Version 5.20 gave `PlaySoundFromPath` and `PlaySound3DFromPath` an optional dontCache argument. Earlier entries of the same kind: 3.80 gave `GetTextureWidth`, `GetTextureHeight`, `GetTextureFormat` and `GetTextureMipMapCount` an optional argument for paths counted from the textures folder; 4.30 made the model argument of `SetWeapon1stPersonModel` optional, with the model cleared when it is left out; from 4.93 `ApplyWeaponPoison` called without arguments takes the poison off the weapon.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `StopSoundAlt` refuses a fade argument in a build of 5.07 or later.

### C18

- claim: Versions 4.85, 4.65 and 4.70 added aliases: `GetEDID` for `GetEditorID`, together with the calling-reference form of the editor id function, in 4.85; aliases for the base-scale and quest-failed functions in 4.65; aliases for the encounter zone functions in 4.70. Version 4.70 also gave `GetCompassHostiles` an optional argument that makes it respect the perk entry point for improved detection, and version 4.40 gave `SendStealingAlarm` one that makes it look through the actor's inventory for stolen goods.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66927?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: `GetEDID` is refused in a build of version 4.85 or later.

## Open questions

- Whether each name in the bare lists of versions 1.0 to 3.50, and of version 5.20, was added in that version. The entries give the names without a verb.
- Dates of versions: the page gives none per version.
- The opcodes of the functions. The page states none.
