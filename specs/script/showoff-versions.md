---
topic: showoff-versions
system: script
status: draft
---

# ShowOff xNVSE: the version that added each function and event

## Scope

What the changelog of the plugin on its Nexus page says about the version in which functions and event names were added, renamed or changed in how they are called. The page's list of the first release is the list of what it held then. Fixes are left out, and so is every address the changelog gives; the page shows such addresses for hook conflicts and none is recorded here. Versions 1.15 to 1.46 only point at the project's release notes elsewhere.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Nexus Mods, ShowOff xNVSE Plugin | https://www.nexusmods.com/newvegas/mods/72541?tab=logs | 2026-11-21 |

## Claims

**The first versions**

### C1

- claim: Version 1.0, the first release, is entered on the page as a bare list of names. General functions: `ModNumericGameSetting`, `ModNumericINISetting`, `SetPlayerCanPickpocketEquippedItems`, `GetPlayerCanPickpocketEquippedItems`, `GetPCHasSleepWaitOverride`, `SetPCHasSleepWaitOverride`, `GetNumActorsInRangeFromRef`, `GetNumCombatActorsFromActor`, `IsWeaponMelee`, `IsEquippedWeaponMelee`, `IsWeaponRanged`, `IsEquippedWeaponRanged`, `GetChallengeProgress`, `ConditionPrint`, `GetNumQueuedCornerMessages`, `GetCreatureTurningSpeed`, `SetCreatureTurningSpeed`, `GetCreatureFootWeight`, `SetCreatureFootWeight`, `SetCreatureReach`, `SetCreatureBaseScale`, `DumpFormList`, `ListAddArray`, `ListAddList`, `IsAnimPlayingExCond` and `GetNumCompassHostiles`. The string-map array family: `AuxStringMapArrayGetSize`, `AuxStringMapArrayGetValueType`, `AuxStringMapArrayGetFloat`, `AuxStringMapArrayGetRef`, `AuxStringMapArrayGetString`, `AuxStringMapArrayGetFirst`, `AuxStringMapArrayGetNext`, `AuxStringMapArrayGetKeys`, `AuxStringMapArrayGetAll`, `AuxStringMapArrayGetAsArray`, `AuxStringMapArraySetFromArray`, `AuxStringMapArraySetFloat`, `AuxStringMapArraySetRef`, `AuxStringMapArraySetString`, `AuxStringMapArrayEraseKey`, `AuxStringMapArrayValidateValues` and `AuxStringMapArrayDestroy`. Player, limb and equipment functions: `GetRadiationExtraData`, `SetRadiationExtraData`, `PlayerHasNightVision`, `PlayerIsDrinkingPlacedWater`, `SetPCIsAMurderer`, `IsNight`, `IsLimbCrippled`, `GetNumCrippledLimbs`, `GetCrippledLimbsAsBitMask`, `GetNumBrokenEquippedItems`, `GetEquippedItemsAsBitMask`, `GetEquippedWeaponType`, `GetBaseEquippedWeight`, `GetCalculatedEquippedWeight` and `GetCalculatedMaxCarryWeight`. Two more names, `ShowingOffDisable` and `ShowingOffEnable`, are on the list with the author's remark that they are better left undocumented.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/72541?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of these is missing from a build of version 1.0.

### C2

- claim: Version 1.05 renamed two functions: the night vision check became `PlayerHasNightVisionActive` and the murderer setter became `SetIsPCAMurderer`. It also made `GetNumBrokenEquippedItems` use the health percent of an item.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/72541?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The old names `PlayerHasNightVision` or `SetPCIsAMurderer` still compile in a build of 1.05 or later.

### C3

- claim: Version 1.10 added `SetShowOffDebugMode`, `GetShowOffDebugMode`, `UnequipItems`, `GetEquippedItems`, `IsBaseForm`, `SetRandomizerSeed`, `SetSeedUsingForm`, `GetRandomizerSeed`, `RandSeeded`, `GetRandomPercentSeeded`, `IsReferenceCloned` and `AdvanceSeed`. It also gave the equipped weight functions and `GetNumBrokenEquippedItems` two new flags, skipUnplayable and noQuestItems, changed their default so that unplayable items such as the Pip-Boy are skipped when flags are 0 or left out, made them count an item once even when it fills several slots, and corrected the type of the minimum weight argument of two of them to a float.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/72541?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: With flags left out, `GetCalculatedEquippedWeight` counts the Pip-Boy in a build of 1.10 or later.

**From version 1.50**

### C4

- claim: Version 1.50 of the plugin needs the script extender at version 6.2.9 or later. The same plugin version added `SetEnableParent`, `GetEquippedWeapon`, `GetEquippedWeaponRef`, `GetCalculatedAPCost`, `GetPosArray`, `GetCompassTargets`, `IsOutsideMainThread`, `GetLiveEffectBaseTrait`, `GetActorValueName`, `SetINIInteger_Cached` and `GetAddedItemRefShowOff`, together with aliases for the INI functions. It also repaired the perk menu function and the seeded random functions, which always fell back to a default seed even when one was given.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/72541?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The plugin loads on a build of the extender older than 6.2.9 at version 1.50 or later.

### C5

- claim: Version 1.50 also added these event names, for the extender's event handler setters: `ShowOff:OnPreActivate`, `ShowOff:OnPreActivateInventoryItem`, `ShowOff:OnPreDropInventoryItem`, `ShowOff:OnLockpickMenuClose`, `ShowOff:OnPCMiscStatChange`, `ShowOff:OnProjectileCreate`, `ShowOff:OnProjectileDestroy`, `ShowOff:OnProjectileImpact`, `ShowOff:OnQuestAdded`, `ShowOff:OnQueueCornerMessage`, `ShowOff:OnShowCornerMessage`, `ShowOff:OnDisplayObjective`, `ShowOff:OnCompleteObjective` and `ShowOff:OnFireWeapon`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/72541?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of these names is refused by the event handler setter in a build of 1.50 or later.

### C6

- claim: Version 1.51 lets `GetEquippedItemRefForItem` take a form list of items.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/72541?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A form list is refused by it in a build of 1.51 or later.

### C7

- claim: Version 1.55 added `GetIsPlayerOverencumbered`, `RefillPlayerAmmo`, `AuxTimerStart`, `AuxTimerStop`, `AuxTimerPaused`, `AuxTimerTimeElapsed`, `AuxTimerTimeToCountdown`, `AuxTimerTimeLeft`, `SetOnAuxTimerStartHandler`, `SetOnAuxTimerStopHandler` and `ClearShowoffSavedData`. Version 1.60 added `GetAmmoName`, `SetAmmoName` and `KillAllHostiles` and the events `ShowOff:OnReadBook`, `ShowOff:OnDispositionChange` and `ShowOff:OnAdd`; from that version `RefillPlayerAmmo` returns 1 or 0 for success.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/72541?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `ClearShowoffSavedData` is present in a build of 1.51, or `KillAllHostiles` in a build of 1.55.

### C8

- claim: Version 1.65 added `IsAiming`, `IsBlockingOrAiming`, `SetOnAuxTimerUpdateHandler`, `SetItemHotkeyIconPath`, `GetItemHotkeyIconPath`, `GetExplosionHitDamage`, `SetExplosionHitDamage`, `IsJumping` and `FreezeAmmoRegen`, the events `ShowOff:OnExplosionHit` and `ShowOff:OnFireWeapon` (the second is also listed under 1.50, so the page lists it twice), and a flag for auxiliary timers to run the update event.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/72541?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: `IsJumping` is present in a build of 1.55.

### C9

- claim: Version 1.70 added the events `ShowOff:OnPreProjectileExplode` and `ShowOff:OnPreRemoveItemFromMenu`. Version 1.71 made `ShowOff:OnPreActivate` run before the extender's own activate event, so that preventing the activation there stops the other from running for that activation. Version 1.74 added `GetCalculatedActorSpread`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/72541?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With an activation prevented in the pre-activate event, the extender's activate event still runs, in a build of 1.71 or later.

**Version 1.80 and later**

### C10

- claim: Version 1.80 added the functions `GetIsActivationPromptShown`, `GetHitLocationLingering`, `HighlightAdditionalReferenceAlt`, `GetVATSMaxEngageDistance`, `SetForceDrawHitscanProjectiles`, `SetProjectileTracerChanceOverride`, `SpawnTracingProjectile`, `GetVATSTargetable`, `GetProjectileRefIsStuck`, `ForceRecoilAnim`, `ForceHitStaggerReaction`, `IsPlayerLookingAround`, `GetActorFadeState`, `IsActorInvisibleToPlayer`, `IsFormLoading`, `ApplyEasingAlt`, `PatchFreezeTime` and `PlaceAtReticleAlt`, and the events `ShowOff:OnPlayerJump`, `ShowOff:OnPOVChange`, `ShowOff:OnChallengeProgress`, `ShowOff:OnPreProjectileCreate`, `ShowOff:OnMenuCreate`, `ShowOff:OnExplosionHitAnyRef`, `ShowOff:OnWeaponUnholster` and `ShowOff:OnWeaponHolster`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/72541?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `PatchFreezeTime` is present in a build of 1.75.

### C11

- claim: Version 1.80 also gave auxiliary timers two new flags, one to ignore the turbo mode and one to ignore the time multiplier in game mode. And it changed what a handler of `ShowOff:OnPreProjectileExplode` leaves behind when it prevents an explosion. Before, the event came again for the same projectile. From 1.80 the projectile is made harmless instead: a mine is disarmed and stays where it lies, and a grenade in flight is removed and an item, the inert form of the weapon, is put in its place.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/72541?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In a build of 1.80 or later the event fires a second time for a mine or grenade whose explosion a handler prevented.

### C12

- claim: Version 1.81 gave `WriteToJson` an optional argument for compact or pretty output. Version 1.82 added `ToANSIChar`, `GetWorldOffsetPosArray`, `BaseCopyFaceGenFrom` and `GetSpellUsageNumEx`; version 1.83 made `GetSpellUsageNumEx` usable as a condition and made the optional argument of `ToANSIChar` false by default. Version 1.84 only fixes a crash.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/72541?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `ToANSIChar` is present in a build of 1.81.

**Compatibility notes**

### C13

- claim: The event names carry a prefix of the plugin's own name and a colon, and are strings handed to the extender's event handler setters; a rebuild registers them under the same strings.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/72541?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page gives an event name without the prefix.

## Open questions

- The release notes of the versions 1.15 to 1.46 on the plugin's own project page, which the changelog points to and which are not saved here (wanted).
- Dates of versions: the page gives none per version.
- The opcodes of the functions. The page states none.
