---
topic: ini-register-1
system: tweaks
status: draft
---

# Sections and keys of the Tweaks INI as one shared file shows them, part 1

## Scope

A register of section names, key names and values read from one player's copy of nvse_stewie_tweaks.ini that is saved in the archive. It fixes where each key lives. The values are that player's and are not confirmed defaults; text values are left out. What the keys do is in the settings files of this folder.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| A Tweaks INI shared as a gist (one player's file) | https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini | 2026-11-21 |

## Claims

### C1

- claim: Section `INI` holds: `bMultiINISupport` = 1, `bShowSubsettingPaths` = 0, `bTweaksMenuAllowXMLHotReload` = 0, `bTweaksMenuButton` = 1, `bSortAlphabetically` = 0, `bPrependNewSettings` = 1.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C2

- claim: The file has a section named `GameSettings` that holds no keys of its own.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C3

- claim: Section `Hotkeys` holds (keys 1 to 25 of 31): `iConsoleKey` = 0, `iDisableCollisionKey` = 0, `iDropEquippedWeaponKey` = 0, `iEquipLastWeaponKey` = 0, `iExitGameKey` = 0, `iExitToMainMenuKey` = 0, `iHideHUDKey` = 0, `iHolsterWeaponKey` = 0, `iNextRadioStationKey` = 0, `iOpenLocalMapKey` = 0, `iOpenMapKey` = 0, `iOpenQuestsKey` = 0, `iOpenRadioKey` = 0, `iPipboyDataKey` = 0, `iPipboyItemsKey` = 0, `iPipboyStatsKey` = 0, `iPlaceMapMarkerAtPlayerPosKey` = 0, `iPrevRadioStationKey` = 0, `iRadioVolumeDownKey` = 0, `iRadioVolumeUpKey` = 0, `iRepeatActivateKey` = 0, `iScreenshotKey` = 0, `iSkipRadioSongKey` = 0, `iToggleCrosshairKey` = 0, `iToggleMenusKey` = 0.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C4

- claim: Section `Hotkeys` holds (keys 26 to 31 of 31): `iTogglePipboyLightKey` = 0, `iToggleSightingNodeHotkey` = 0, `iToggleSmoothCameraKey` = 0, `iToggleSneakIndicatorKey` = 0, `iToggleTrueIronSightsKey` = 0, `iVATSAcceptKey` = 0.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C5

- claim: Section `Tweaks` holds these 30 keys (keys 1 to 30 of 598 in file order; values are the player's choices and are not listed): `b12HourPipboyClock`, `b24HourSleepWaitClock`, `bActivatingDoesntStandUp`, `bAddInventoryDropItemHotkey`, `bAddItemUsesItemIcon`, `bAddNightVisionToggle`, `bAddRGBSliders`, `bAdjustableScopeZoom`, `bAgilityScalesJumpHeight`, `bAgilityScalesMovementSpeed`, `bAimingSpeed`, `bAimingUnholstersWeapons`, `bAllowActivateWhileAnimPlays`, `bAllowAidAtMaxHealth`, `bAllowDuplicateControlBinds`, `bAllowFiringWhileLanding`, `bAllowKeyboardAndMouseWithControllerConnected`, `bAllowOpenPipboyDuringCameraShake`, `bAllowPickpocketIfAlreadyCaught`, `bAllowRebindNumkeys`, `bAllowSleepWaitWithReducedMaxHealth`, `bAllowTeammatesUseMeltdown`, `bAllowUnsafeFastTravel`, `bAllowVATSWhileAnimsPlay`, `bAllowWeaponHotkeysAndPipBoyWhileReloading`, `bAllowWeaponHotkeysWhileEquipping`, `bAllowWeaponHotkeysWhileFiring`, `bAlternateLevelupSounds`, `bAmmoBurstCaseCountFix`, `bAmmoLabelUseLongName`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C6

- claim: Section `Tweaks` holds these 30 keys (keys 31 to 60 of 598 in file order; values are the player's choices and are not listed): `bAnimDebugging`, `bArmorCausesSinking`, `bArmorConditionLabel`, `bArmorPreventsBloodDecals`, `bArmorSoundsPlayIn3D`, `bAutoContinueGame`, `bAutoUnlockTerminals`, `bAutoWeaponJamWhileFiring`, `bAutoWeaponNoFiringDelay`, `bBarterAffectsRepairCosts`, `bBarterCheckActorBuySellFlags`, `bBarterQuantityMenuShowsPrice`, `bBarterShowCapsChange`, `bBetterAutoWalk`, `bBetterFlycam`, `bBetterMapZoom`, `bBetterPickupPrompt`, `bBillyGoatMode`, `bBlackJackTotalDisplay`, `bBloodyMessGibTargetedLimbOnly`, `bCacheQuestAndNoteMenu`, `bCapitalizeRecipeCategories`, `bCapSkillsBySPECIAL`, `bChallengeMenuIcons`, `bChanceBasedKillcams`, `bChangingContainerCategoryScrollsToTop`, `bCharacterMeleeDamageIgnoresScale`, `bCharacterNonMeleeDamageIgnoresScale`, `bChargedAttacksCostAP`, `bClearNearbyPlayerMarker`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C7

- claim: Section `Tweaks` holds these 30 keys (keys 61 to 90 of 598 in file order; values are the player's choices and are not listed): `bClickingActiveTabTogglesSorting`, `bClickingShowsTerminalText`, `bClickToExitLoadScreens`, `bClipSizeMatters`, `bColoredHUDBars`, `bColorRecentlyAddedMapMarkers`, `bColorWeaponCndLabel`, `bCompanionPipColorChange`, `bCompanionsDontUseAmmo`, `bCompanionsUseLocationFontOnMap`, `bCompareArmorStats`, `bCompareWeaponStats`, `bCompassFadeLeftSide`, `bCompassLocationDistanceBasedAlpha`, `bCompassNPCDistanceBasedAlpha`, `bCompassNPCHeightIndicator`, `bCompassQuestHeightIndicator`, `bCompressDuplicateConsoleMessages`, `bConsoleBackground`, `bConsoleHistoryNoStoreDuplicates`, `bConsoleNumpadSupport`, `bConsolePrintsIncludeTimestamp`, `bConsoleTextShadow`, `bContactMines`, `bContainerEncumbranceIndicator`, `bContainerMenuStoreAllHotkey`, `bContainerQuantityMenuShowsWeight`, `bContainerRespawnsMessage`, `bContainersShowEquippedAmmo`, `bContainerTakeAllDoesntCloseMenu`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C8

- claim: Section `Tweaks` holds these 30 keys (keys 91 to 120 of 598 in file order; values are the player's choices and are not listed): `bContinueGameHotkey`, `bControllerBackButtonDoesntClosePipBoy`, `bControllerTriggerDeadzones`, `bCookableGrenades`, `bCrippledLegsScaleJumpHeight`, `bCrippledLimbsPlayPainSoundWhenFalling`, `bCripplingDoesntDisarm`, `bCritChanceIgnoresFireRate`, `bCriticalHitMessagesIncludeLimbName`, `bCrouchWhileEquippingWeapons`, `bCustomAddToInventoryMessageTimer`, `bCustomArmorConditionPenalty`, `bCustomHackingAnswerLength`, `bCustomLocationDiscoveredSound`, `bCustomPopupIcons`, `bCustomScreenshotFormat`, `bCustomSpecialPoints`, `bCustomSubtitleDistance`, `bDebugLockpickMenu`, `bDecreasedDialogueClickDelay`, `bDelayPostCombatLevelUp`, `bDelayPostCombatReputationPopup`, `bDescriptiveMarkerAddedMessage`, `bDeselectHotkeys`, `bDetachedBeams`, `bDetectedByWhom`, `bDialogueKeepVoiceActingNotes`, `bDifficultyDoesntAffectNPCToNPCDamage`, `bDisableAchievements`, `bDisableCharacterRespec`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C9

- claim: Section `Tweaks` holds these 30 keys (keys 121 to 150 of 598 in file order; values are the player's choices and are not listed): `bDisableCombatMusic`, `bDisableCompanionKillcam`, `bDisableCompassEdgeAlpha`, `bDisableControllerDeadzones`, `bDisableExplosionInFaceIMOD`, `bDisableFastTravel`, `bDisableGodmodeOnLoad`, `bDisableGrenadeIndicator`, `bDisableHitShader`, `bDisableHolsteredWeaponFOVZoom`, `bDisableHUDCrippledLimbIndicator`, `bDisableInteriorFog`, `bDisableInventoryRightClickDrop`, `bDisableLoadingScreenTips`, `bDisableNeedsMessages`, `bDisableRegionBordersKeepMessage`, `bDisableReloadingNonEmptyClip`, `bDisableSellingItems`, `bDisableShowQuestLocation`, `bDisableStealthEffectInPipboy`, `bDisableTutorialMessages`, `bDisableWeaponFOV`, `bDisableWeaponHotkeys`, `bDisarmingMinesPicksThemUp`, `bDisarmRequiresSkill`, `bDisplayItemEffectTotals`, `bDistanceBasedQuestMarkerVisibilty`, `bDontAllowConsoleTillLoadingIsDone`, `bDontSetQuestWhenCompletingObjectives`, `bDontSetQuestWhenObjectivesAdded`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C10

- claim: Section `Tweaks` holds these 30 keys (keys 151 to 180 of 598 in file order; values are the player's choices and are not listed): `bDontShowContainerAfterLockpick`, `bDoubleJump`, `bDoubleTapReloadToChangeAmmoType`, `bDrowningDrainsAP`, `bEmboldenTagSkills`, `bEncumbranceIncludesGrabbedItems`, `bEnduranceScalesMinFallHeight`, `bEnemyHealthbarShowBuffedHP`, `bEnteringVATSCostsAP`, `bEnteringVATSDoesntUnholsterWeapon`, `bEquipBrokenItems`, `bExplodingDestructibleIndicator`, `bExplosionKnockbackDirectionFix`, `bExplosionKnockdownAvoidanceUsesStrength`, `bExplosionRadiusBuff`, `bExplosionsDontPushTakeableItems`, `bExtendLockpickSpotRange`, `bFallDeathsCauseDismemberment`, `bFasterControllerPOVRotate`, `bFasterEnterLockpickMenu`, `bFasterHackingTransition`, `bFasterSaveMenuClose`, `bFasterSleepWait`, `bFasterTitleMenu`, `bFastTravelCostsSpecialNukaBottles`, `bFastTravelOverencumbered`, `bFastTravelWithEnemiesNearby`, `bFatalNonSneakCritsAlwaysGib`, `bFireWhileAiming`, `bFirstPersonVATS`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C11

- claim: Section `Tweaks` holds these 30 keys (keys 181 to 210 of 598 in file order; values are the player's choices and are not listed): `bFixEnhancedCameraGroundSinkBug`, `bFixKillChallengeSourceWeapon`, `bForceHiResWeaponModels`, `bForceLockpickNoBreakLock`, `bFreeWildWasteland`, `bGodModePreventsJamAnims`, `bGodmodePreventsLegCrippleSound`, `bGrabbingItemsIsCrime`, `bHackTerminalsWithoutSkill`, `bHapticPipboy`, `bHardcoreTweaks`, `bHeatbeatSoundsFade`, `bHiddenFragsFix`, `bHideAmmoLabel`, `bHideCapsAddedMessages`, `bHideCompletedQuests`, `bHideCrosshairInFirstPerson`, `bHideCrosshairInKillcams`, `bHideCrosshairInThirdPerson`, `bHideCursorInDialog`, `bHideCursorInMessageMenu`, `bHideEnemyMarkers`, `bHideEquippedItemsInBarter`, `bHideEquippedItemsInContainers`, `bHideGrenadeIndicatorForNoDamageExplosions`, `bHideHealthbarInKillcams`, `bHideHotkeyedItemsInBarter`, `bHideHotkeyedItemsInContainers`, `bHideHotkeyedItemsInRepairLists`, `bHideInvisibleUndiscoveredLocations`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C12

- claim: Section `Tweaks` holds these 30 keys (keys 211 to 240 of 598 in file order; values are the player's choices and are not listed): `bHideMapMarkerFactionReputation`, `bHideMiscQuestItems`, `bHideQuestItemWeightAndValue`, `bHideRanksInTraitMenu`, `bHideReadNotes`, `bHideRedCrosshairOnDistantInvisibleTargets`, `bHideReputationTabIfEmpty`, `bHideUnavailableRadios`, `bHideUnknownNPCNames`, `bHipFireAnimsWhileScoped`, `bHittingWeaponsDoesntDamageThem`, `bHoldAndReleaseThrowables`, `bHoldCrouchToSneak`, `bHoldToActivate`, `bHoldWaitKeyToShowMenu`, `bHostilesUseNeutralColorOnCompass`, `bHotkeyHolstersWeaponIfEquipped`, `bHUDFatigueIndicator`, `bHUDMarkerNameIndicator`, `bHUDRotatesWithVanityCam`, `bHUDShowRegionNames`, `bHUDWeaponNameLabel`, `bIgnoreCompanionsVATS`, `bImprovedAutoSave`, `bImprovedHacking`, `bImprovedRaceMenu`, `bImprovedWeather`, `bIndividialItemStats`, `bInstantContinueButton`, `bInteriorExteriorMapDoorIcon`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C13

- claim: Section `Tweaks` holds these 30 keys (keys 241 to 270 of 598 in file order; values are the player's choices and are not listed): `bInvertCameraX`, `bInvertContainerTitleScrollwheelDirection`, `bInvertPipboyRepairMenuSorting`, `bJumpingCostsAP`, `bJumpingDoesntDropGrabbedItem`, `bJumpSwimsUpwards`, `bJumpWhileAiming`, `bJumpWhileOverencumbered`, `bKeepBrokenItemsEquipped`, `bKeepCrosshairWhenAiming`, `bKeepFallHeightOnLoad`, `bKeepHolotapePlayingWhenSelectingOtherNotes`, `bKeepPipboyLightOnCellChange`, `bKeepRouletteBetAmount`, `bKeepSelectedConsoleRef`, `bKeepXPBarWhenClosingMenus`, `bKeyRepeatAcceleration`, `bKillsRewardAP`, `bLeftAndRightCancelEachOther`, `bLessFrequentPlayerPainSounds`, `bLessRestrictiveVATSMenu`, `bLethalHitsIncreaseLimbChallenges`, `bLevelDifferenceAffectsCombatXP`, `bLevelUpScrollWheelSupport`, `bLightStepAffectsCompanions`, `bLivingAnatomyShowDR`, `bLocalMapRespawnedCellIndicator`, `bLocationalMeleeDamage`, `bLocationDiscoveredCornerMessage`, `bLockNeedsKeyShowName`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C14

- claim: Section `Tweaks` holds these 30 keys (keys 271 to 300 of 598 in file order; values are the player's choices and are not listed): `bLockpickAllowMouse`, `bLockpickHackingMessageShowsCurrentSkill`, `bLockPickMenuKeyboardMovement`, `bLockpickRememberBobbyPinAngle`, `bLootUnconsciousVictims`, `bLuckDoesntAffectGambling`, `bMainMenuContinueIcon`, `bManualReload`, `bMapLocationDisplayDistance`, `bMapMarkersShowFactionName`, `bMapRecenterHotkey`, `bMapRemembersPosition`, `bMapSelectableCompanions`, `bMapShowUnconsciousCompanions`, `bMarkNearbyLocationsOnMap`, `bMarkNotesUnread`, `bMaxVATSDistanceUsesWeaponRange`, `bMeleeImpactEffectsFollowTarget`, `bMenuFadesIgnoreTimescale`, `bMenuSearch`, `bMidairFastTravel`, `bMinBloodSplatterHealthDamage`, `bMinigamesPlayXPSoundAtMaxLevel`, `bModConsolePrintsIncludeName`, `bModifySkillPointsEarned`, `bMoreDetailedStatsMenu`, `bMoreFrequentNPCLightUpdates`, `bMorePreciseRadMeter`, `bMoreResponsiveControllerAiming`, `bMousewheelScrollsWeaponHotkeys`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C15

- claim: Section `Tweaks` holds these 30 keys (keys 301 to 330 of 598 in file order; values are the player's choices and are not listed): `bMoveAmmoTypeLabel`, `bMoveDuringOpenPipboyAnim`, `bMoveDuringVATSPlayback`, `bMovementPenalties`, `bMultithreadedHackingMenu`, `bNoAltTabPause`, `bNoAmmoCasings`, `bNoAmmoFromTakingNPCWeapon`, `bNoAPRegenWhileOverencumbered`, `bNoAudioDistortion`, `bNoAutoContinueDialog`, `bNoCapitaliseContainerCategories`, `bNoCasinoBans`, `bNoCompanionItemDamage`, `bNoCompanionKillXP`, `bNoCompassPipsIfNotInDanger`, `bNoCrippleCriticalMessages`, `bNoDamageMeleeWeaponIfTargetDead`, `bNoDespawnVisibleStuckProjectiles`, `bNoDialogueZoom`, `bNoDisarmCompanions`, `bNoDropWeaponSoundOnPlayerDeath`, `bNoEnvironmentRadiationInFullPowerArmor`, `bNoEquippedWeaponMovementPenalty`, `bNoExitConfirm`, `bNoExitHacking`, `bNoExteriorLoadScreens`, `bNoFastTravelIfLegsCrippled`, `bNoFastTravelTimeChange`, `bNoFoodWornOffMessage`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C16

- claim: Section `Tweaks` holds these 30 keys (keys 331 to 360 of 598 in file order; values are the player's choices and are not listed): `bNoFreeBarterItems`, `bNoGibSoundWhenEnteringCells`, `bNoGrabOwnedItems`, `bNoHackingRetryDelay`, `bNoHealingInCombat`, `bNoHotkeyEquipSounds`, `bNoHUDHotkeyPopup`, `bNoInteriorBlackLoadingScreen`, `bNoKarmaMessages`, `bNoKillcamKillSound`, `bNoKnockdownInGodmode`, `bNoLocationPopup`, `bNoLockEncounterZoneLevels`, `bNoLockFailedTerminals`, `bNoLTRTOnPipboy`, `bNoMapMarkerAddedPopup`, `bNoMaxCasinoBet`, `bNoMinCompanionMapDistance`, `bNonSelectablePlayerInConsole`, `bNoPipboyIdleAnims`, `bNoPipBoyInCombat`, `bNoPipboyOnAltTab`, `bNoPlaceMarkerPopup`, `bNoPlayerNameLimit`, `bNoPlayerStaggerAnims`, `bNoPoisonConfirm`, `bNoQuestAddedPopup`, `bNoQuestCompletedPopup`, `bNoQuestFailedPopup`, `bNoRecurringChallenges`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C17

- claim: Section `Tweaks` holds these 30 keys (keys 361 to 390 of 598 in file order; values are the player's choices and are not listed): `bNoRedCrosshairOnEnemies`, `bNoReputationMessages`, `bNoScaleNpcDamageByCondition`, `bNoScaleNpcDamageResistanceByCondition`, `bNoScaleNpcDamageThresholdByCondition`, `bNoScreenshotPopup`, `bNoScrollwheelPOVChange`, `bNoSelfExplosionDamage`, `bNoSelfMeltdownDamage`, `bNoSkillBooksAbove100`, `bNoSkillMessageIfIncreaseIsZero`, `bNoSkillTags`, `bNoSneakAttacksCriticals`, `bNoteMenuShowSeparateMenu`, `bNoTurningAnim`, `bNoUnconciousMessage`, `bNoVATSTargetInvisible`, `bNoWeaponConditionDamagePenalty`, `bNoXPBarInCombat`, `bNoXPMessages`, `bNPCsCanDisarmPlayer`, `bNPCsCanSneakCritPlayer`, `bNPCsDetectMineExplosions`, `bNPCsDropLiveGrenades`, `bNPCsDropWeaponHolsteredWeapon`, `bNPCsEarnAmmoCasings`, `bNPCsTakeLimbFallDamage`, `bNumberedComputerHotkeys`, `bNumberedDialogHotkeys`, `bOnlyAllowWaitWhileSitting`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C18

- claim: Section `Tweaks` holds these 30 keys (keys 391 to 420 of 598 in file order; values are the player's choices and are not listed): `bOnlyChangeCameraHeightIfPOVKeyHeld`, `bOpenPipboyToInventoryByDefault`, `bOverencumberedTweak`, `bPartialReloads`, `bPatchUnseenCellName`, `bPauseHolotapes`, `bPauseOnSaveLoad`, `bPerBulletLoopingReloads`, `bPerksAffectFistWeaponSpeed`, `bPickLocksEvenWithKey`, `bPickLocksWithoutSkill`, `bPickpocketOverhaul`, `bPickpocketWornItems`, `bPipboyLightAndHolsteringIgnoreTimescale`, `bPipBoyTabHotkeysDontCloseMenu`, `bPlacedMarkerHeightIndicator`, `bPlaceMarkersAtLocations`, `bPlantingLiveGrenadesRequiresWeaponSkill`, `bPlayerMeleeDamageIgnoresScale`, `bPlayerNonMeleeDamageIgnoresScale`, `bPopupMenusDontMoveCursor`, `bPowerArmorNeedsNoTraining`, `bPowerArmorPreventsScreenBlood`, `bPowerArmorScalesFallDamage`, `bPowerArmorScalesLimbDamage`, `bPowerAttackIfBlocking`, `bPowerAttackWhileOverencumbered`, `bPreventBushPassthroughSounds`, `bPreventHittingHolsteredWeapons`, `bPreventInactiveWindowScrolling`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C19

- claim: Section `Tweaks` holds these 30 keys (keys 421 to 450 of 598 in file order; values are the player's choices and are not listed): `bPreventNoFastTravelMessage`, `bPreventNPCAddiction`, `bPreventNPCComments`, `bPreventRepairIfNotAtWorkbench`, `bPreventStealingCapsAfterRepair`, `bPreventTeammateFootstepSounds`, `bPreviewPerksOnLevelUp`, `bPrintErrorsToConsole`, `bPrintNewModsOnLoad`, `bQuantityMenuRespectsCompanionCarryCap`, `bQuestTextVisibleInMenus`, `bQuestTextVisibleWhileAiming`, `bQueueWeaponHolsteringWhileAnimsPlay`, `bQuickUse`, `bRaceMenuAllowFemaleFacialHair`, `bRadioKeepPositionWhenLoading`, `bRadioStaticDecreasesSongVolume`, `bRandomizeKillcamMode`, `bReallocateSkillPointsOnLevelup`, `bRecentlyDeadNPCIndicator`, `bRecurringChallengeIndicator`, `bReduceXP`, `bReloadingPreventsWeaponHotkeys`, `bReloadingWithFullClipSwitchesAmmoType`, `bReloadingWithNoAmmoSwapsAmmoTypes`, `bReloadJamsAffectedByAgility`, `bReloadSoundsAffectedByTimescale`, `bReloadWhileFiring`, `bRememberBobbyPinHealth`, `bRememberConsoleHistory`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C20

- claim: Section `Tweaks` holds these 30 keys (keys 451 to 480 of 598 in file order; values are the player's choices and are not listed): `bRememberPipboyScrollPositions`, `bRememberWeaponAmmos`, `bRemoveChemWarnOffIMOD`, `bRemoveDeadNPCCrippleCriticalMessages`, `bRemoveDownloadsButton`, `bRemoveFollowerTopics`, `bRemoveLandingAnim`, `bRemoveQuestObjectiveAddedText`, `bRemoveSneakLabel`, `bRemoveWeaponDamageBuffer`, `bRepairAllConfirmation`, `bRepairItemsPreview`, `bRepairRequiresWeaponSkill`, `bRepairScalesCraftingCondition`, `bRepairsRewardXP`, `bRepeatJumping`, `bReputationShowsFameInfamy`, `bRestore2Hotkey`, `bReviveUnconsciousCompanions`, `bRightClickChangesToPreviousContainerCategory`, `bRobotCompanionsHealWithScrapMetal`, `bRunAndGunAPInCombatOnly`, `bRunningCostsAP`, `bRunSlowerInWater`, `bSaveCharacterSelector`, `bSavingDoesntClosePauseMenu`, `bScaleAshpileSize`, `bScaleCriticalDamage`, `bScaleExplosionShake`, `bScaleMusicVolumeDuringDialogue`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C21

- claim: Section `Tweaks` holds these 30 keys (keys 481 to 510 of 598 in file order; values are the player's choices and are not listed): `bScalePlayerMeleeReach`, `bScaleRadioSongVolumeDuringDialogue`, `bScaleWeaponVolume`, `bScopeHoldBreath`, `bScopeVisibilityDelay`, `bScopeVisibleAPHP`, `bSelectUnavailableRadios`, `bSemiAutoQueue`, `bSeparateAlcoholEffects`, `bSeparateHorizontalSensitivity`, `bShiftIgnoresFriendlyVATS`, `bShiftScreenshotHidesMenus`, `bShowActiveQuestNotesShowsAllStartedQuests`, `bShowAlternateAmmoTypesAvailableInMenus`, `bShowBarterTotalWhenOverSellLimit`, `bShowBookEffects`, `bShowCaravanCardsInMiscTabs`, `bShowCurrencyInContainers`, `bShowDoorsOnCompass`, `bShowInventorySortButton`, `bShowModNameInPerkDescriptions`, `bShowNearestUndiscoveredLocation`, `bShowQuestAndNoDRDTItemsInRepairMenu`, `bShowQuestObjectivesOnCellChange`, `bShowSneakLabelWhileStanding`, `bShowUsePasswordOnTerminalsWithNote`, `bShowWeaponAmmoUseInMenus`, `bShowWeaponPoisonEffects`, `bSilentSneakPowerAttacks`, `bSkipDeathcamHotkey`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C22

- claim: Section `Tweaks` holds these 30 keys (keys 511 to 540 of 598 in file order; values are the player's choices and are not listed): `bSkipIntroVideo`, `bSkipLoadSaveConfirmationPrompt`, `bSkipSkillMenuIfNoPointsToAssign`, `bSkipVeryEasyLocksAtMaxSkill`, `bSkipVigorTesterSpecialPages`, `bSleepInOwnedBeds`, `bSleepOnChairs`, `bSleepWaitAnywhere`, `bSleepWaitSliderShowsWakeTime`, `bSlotsAutoSpinHotkey`, `bSlowBreathRegen`, `bSmoothIronsightsCameraTransition`, `bSneakAttackWithoutCrouching`, `bSneakCriticalsHeadshotsOnly`, `bSneakCriticalsOnlyMeleeWeapons`, `bSneakingDoesntForcePowerAttacks`, `bSortEquipableAmmo`, `bSortMiscStats`, `bSortPerkMenu`, `bSortPipboyNotes`, `bSortPipboyQuests`, `bSortPipboyRepairMenu`, `bSortRecipeMenu`, `bSortUnavailableRadiosToBottom`, `bSpeedMultScalesJumpHeight`, `bSpinWeaponsSoundFix`, `bSplashDamageTorsoGibbing`, `bStartMenuQuickLoad`, `bStatsMenuPercentageXP`, `bStatsMenuShowEffectTimeRemaining`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C23

- claim: Section `Tweaks` holds these 30 keys (keys 541 to 570 of 598 in file order; values are the player's choices and are not listed): `bStealingSendsNoAlarm`, `bStrengthAffectsAllThrowables`, `bSubtitlesShowActorNames`, `bSwapAmmoWithWeaponHolstered`, `bSwapKeyboardYZKeys`, `bSynchronizeContainerCategories`, `bTabBackInStartMenu`, `bTabClosesPipboyFromKeyAndLimbMenus`, `bTabClosesTerminals`, `bTakeAllConfirmation`, `bTakeAllInCompanionContainers`, `bTalkWhileSneakingIfShiftIsHeld`, `bTargetProjectilesInVATS`, `bTerminalFadeTime`, `bTerminalGreyReadNotes`, `bTerminalInstantDisplayHotkey`, `bTimescaleAffectsMinigames`, `bToggleControllerIfAttackPressed`, `bTogglePOVWhenHolsteringWeapon`, `bTurnFurtherWhileSeated`, `bTurnSlowerWhileAiming`, `bUKKeyboard`, `bUltrawideSupport`, `bUnequipBrokenArmor`, `bUnequipWeaponMods`, `bUnspokenNPCIndicator`, `bUseAnimVariants`, `bUseConsoleOutputFile`, `bUseCustomBarterPriceMultipliers`, `bUseCustomSniperZoomRate`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C24

- claim: Section `Tweaks` holds these 28 keys (keys 571 to 598 of 598 in file order; values are the player's choices and are not listed): `bUseFallout3AudioDistortion`, `bUseFirstPersonEmptyClipSound`, `bUseWASDAsArrowKeys`, `bUseWeaponRepairKitsInRepairMenu`, `bUsingKeysRewardsXP`, `bUsingNotesRewardsXP`, `bVATSAPDisplayIncludesReloadCost`, `bVATSAutoTargetHead`, `bVATSDequeueWeaponShotsOnDisarm`, `bVatsExitKey`, `bVATSHipFire`, `bVATSStopBurstIfTargetDead`, `bVATSTargetPlayerProjectiles`, `bWaterSourcesShowH2O`, `bWeaponCycleUpDownHotkeys`, `bWeaponImpactEffects`, `bWeaponModdingSkillRequirement`, `bWeaponRequirementsMatter`, `bWeaponVisibleDuringDialogue`, `bWeightlessAidItems`, `bWeightlessItems`, `bWeightlessWornArmor`, `bWeightlessWornPowerArmor`, `fCraftedItemHealthPct`, `iDateFormat`, `iHUDMaxCompassNPCTicks`, `iMaxCharacterLevel`, `iPerksPerLevel`.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C25

- claim: Section `Container Respawn Warning` holds: `bHideOnNPCs` = 0, `sWarningText` (text).
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C26

- claim: Section `Take All Confirmation` holds: `iMinItemCount` = 10, `sMessageText` (text).
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C27

- claim: Section `Repeated Activate Key` holds: `bOnlyTakeItems` = 0.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C28

- claim: Section `Screenshot Popup` holds: `bPrintToConsole` = 1.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C29

- claim: Section `Quest Marker` holds: `fMaxExteriorQuestMarkerDistance` = 5000.000000, `fMaxInteriorQuestMarkerDistance` = 1400.000000.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C30

- claim: Section `Karma Messages` holds: `bRemoveEvilMessage` = 1, `bRemoveEvilSound` = 1, `bRemoveGoodMessage` = 1, `bRemoveGoodSound` = 1, `iKarmaDecreaseThreshold` = 0, `iKarmaIncreaseThreshold` = 0, `iRepeatKarmaSoundIgnoreTime` = 0.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C31

- claim: Section `Cripple-Critical Messages` holds: `bPatchCripple` = 1, `bPatchCritical` = 1.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C32

- claim: Section `Aiming Speed` holds: `bPatchMelee` = 1, `bPatchNonMelee` = 1.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C33

- claim: Section `Audio Distortion` holds: `bDeepFried` = 0.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C34

- claim: Section `Scrollwheel POV` holds: `bDisableFirstToThird` = 1, `bDisableThirdToFirst` = 1.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C35

- claim: Section `Sleep Wait` holds: `bDontScaleWithTimescale` = 1, `bSitWaitShowMessage` = 1, `bSitWaitShowTime` = 0, `iWaitTimeMS` = 300.000000, `sSitToWaitMessage` (text).
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C36

- claim: Section `No Pipboy In Combat` holds: `bAllowPipboyUsingActionPoints` = 0, `bShowMessage` = 1, `iPipboyAPCost` = 50, `sNotAllowedMessage` (text), `sNotEnoughAPMessage` (text).
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C37

- claim: Section `Jumping Costs AP` holds: `bCombatOnly` = 0, `bJumpWithoutEnoughAP` = 1, `iJumpAPCost` = 20.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C38

- claim: Section `Combat XP` holds: `iCombatXPDelayMS` = 3000.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C39

- claim: Section `NPC Names` holds: `bShowNameOnDeadNPCs` = 1.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C40

- claim: Section `No Skill Tags` holds: `bAddPercentSymbol` = 0, `bHideMiscStats` = 0, `bNoXPPopupInDialogue` = 0, `bRemoveFailedSuccessText` = 1, `bRemoveRedOutline` = 1, `iRemoveTags` = 1.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C41

- claim: Section `Slower Backpedaling` holds: `iAimSpeedPercentage` = 70.000000, `iBackLeftSpeedPercentage` = 75.000000, `iBackRightSpeedPercentage` = 75.000000, `iBackSpeedPercentage` = 60.000000, `iFrontLeftSpeedPercentage` = 100.000000, `iFrontRightSpeedPercentage` = 100.000000, `iLeftStrafeSpeedPercentage` = 100.000000, `iMeleeAimSpeedPercentage` = 70.000000, `iReloadOrJamSpeedMultiplier` = 100.000000, `iRightStrafeSpeedPercentage` = 100.000000.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C42

- claim: Section `Hardcore Tweaks` holds: `bAmmoWeight` = 1, `bEssentialCompanions` = 0, `bSleepingHeals` = 0.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C43

- claim: Section `Over Encumbered` holds: `bAllowRunWithoutEnoughAP` = 0, `bJumpWithoutEnoughAP` = 1, `bRemoveEncumbranceMessage` = 0, `bWeightBasedAPPenalty` = 0, `fRunSpeedMult` = 1.000000, `iAPDrainCost` = 1, `iAPDrainIntervalMS` = 100.000000, `iJumpAPCost` = 5.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C44

- claim: Section `No Quest Failed` holds: `bQuestFailedOnlyIfStarted` = 0.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C45

- claim: Section `Menu WASD` holds: `bAlwaysAllowWASD` = 0, `bContainerDefaultToRightSide` = 0, `bHighlightContinueAtMainMenu` = 0, `bInventorySelectionAlwaysVisible` = 1, `bListWraparound` = 0, `bMapMenuWASD` = 1, `bMapMenuWASDCentersSelectionReticle` = 1, `bNoSpaceClosesContainer` = 1, `bSelectWithEKey` = 0, `bShiftScalesContainerArrowKeys` = 1, `bShiftScalesMapZoomSpeed` = 1, `bShiftScalesMousewheel` = 0, `bTabReturnsToInventory` = 0, `bWASDKeysRepeat` = 1.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

### C46

- claim: Section `Compass Height Indicator` holds: `iHeightThreshold` = 200.
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An INI filled out by the original plugin of the same version lacks one of these keys in this section, or holds it under another section name.

## Open questions

- Which of the listed values are the plugin's defaults. A file filled out by a fresh install of the same version settles it (rung 3: the plugin's own configuration file).
