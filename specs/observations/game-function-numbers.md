---
id: game-function-numbers
spec: fallout3/script-functions
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-27
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: counts-of-compiled-scripts
runs: 2
reproduced-by: none
---

# Observation: the numbers and the parameters of the functions that the scripts of the games call

## Question

Which 16-bit number stands for each function of the game in a compiled script, is it the same in both games, how is it related to the number of the same function in a condition, and which parameters do the calls have?

## Hypothesis

A function has one number in all scripts of both games, and it is the number of the function in a condition plus one offset. Each parameter of a function is laid out in one way in every call.

## Tried above

- rung 1: no page that is saved states the number of a function in a script. The page on conditions (https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) has the numbers of the functions that a condition can name. For most functions of the game the page of its own is not saved.

## Inputs

The plugins of a player who has both games, read as data with `nvdata-esm` (`visit_units`) and `nvdata-script` (`decode`): every script, quest stage, line and package that has compiled bytes and a text, 14,511 in New Vegas and 11,840 in Fallout 3. No text of a script and no name out of a plugin is written down. Take a script when its text and its bytes have the same shape (`nvdata_script::pairing`): the same statements, with the same number of calls. The n-th call of the text then has the n-th number of the bytes. Count, for each name and number, the scripts that have the pair. A pair is taken when no other number comes near it (`cargo xtask game-data` has the count for each player, test `game_data_called_functions`), and when at least two scripts have it, or one script and the page on conditions. For the parameters read the block of each call under every layout that `nvdata-script` knows (a value with its letter, the letter of an axis, a word with a number, a text with its length); the block starts with their count, so that only a layout that ends with the block at that count is kept. A function is taken when all of its calls keep one layout together.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| function | id | none | The name, where a public page has it |
| number | int | none | The number in the compiled form |
| scripts | count | scripts | In how many scripts of a game the function is called with this number |
| layout | enum | none | How each parameter is laid out |
| given | count | calls | How many calls give the n-th parameter |

## Expected

One number and one layout for each function, and one offset to the numbers of the conditions.

## Proved wrong by

A function with two numbers, a number with another function in the other game, another offset for one function, or a parameter that is laid out in two ways.

## Result

Supported. 391 numbers are called, 355 in New Vegas (67,775 calls) and 291 in Fallout 3 (39,556 calls); 255 of them in both games, and each stands for the same function there. For all 121 of them that the page on conditions has, the number is that of the page plus 0x1000.

Every parameter has one layout in all calls. Of the positions, 182 have a whole number and never one with a fraction, and 33 have one with a fraction and never a whole number, also where the text writes a whole one: the parameter decides, not the number. 178 have a form, 19 a word with a number, 11 a text and 5 an axis. In 6 positions stands only a variable, so nothing says which of the two forms of a number they have: these are the first parameters of `Sin`, `Tan`, `Sqrt`, `Abs` and of two functions without a public name.

A function whose name two pages write in two ways has one number under both names: `GetActorValue` and `GetAV`, `KillActor` and `Kill`, and 11 more pairs. They are one function with two names.

Not decided by the data: what a parameter means, what a function does, whether a parameter that every call gives can be left out, and whether a result that no script uses is there. `SetWeather` has a whole number behind the weather in 6 of its 14 calls, and no page that was read has it.

The names below have a public page. 113 more numbers are known by a name that only the scripts have, and 2 have none; they are not written here. `PickIdle` (0x1064) and `Reset3DState` (0x1146) are called in one script each, and that is too few.

| Function | Number | Scripts of New Vegas | Scripts of Fallout 3 |
| --- | --- | ---: | ---: |
| GetDistance | 0x1001 | 173 | 152 |
| AddItem | 0x1002 | 786 | 552 |
| GetLocked | 0x1005 | 42 | 15 |
| GetPos | 0x1006 | 22 | 10 |
| SetPos | 0x1007 | 21 | 5 |
| GetAngle | 0x1008 | 6 | 4 |
| SetAngle | 0x1009 | 14 | 13 |
| GetSecondsPassed | 0x100C | 401 | 518 |
| Activate | 0x100D | 580 | 449 |
| GetActorValue | 0x100E | 167 | 177 |
| SetActorValue | 0x100F | 237 | 336 |
| ModActorValue | 0x1010 | 34 | 49 |
| GetCurrentTime | 0x1012 | 49 | 8 |
| PlayGroup | 0x1013 | 211 | 317 |
| StopCombat | 0x1017 | 68 | 65 |
| GetScale | 0x1018 | 1 | 3 |
| GetLineOfSight | 0x101B | 11 | 9 |
| AddSpell | 0x101C | 21 | 21 |
| RemoveSpell | 0x101D | 29 | 15 |
| GetButtonPressed | 0x101F | 202 | 101 |
| GetInSameCell | 0x1020 | 46 | 41 |
| Enable | 0x1021 | 779 | 561 |
| Disable | 0x1022 | 1007 | 601 |
| GetDisabled | 0x1023 | 207 | 127 |
| MenuMode | 0x1024 | 11 | 1 |
| PlaceAtMe | 0x1025 | 153 | 186 |
| PlaySound | 0x1026 | 210 | 103 |
| GetDetected | 0x102D | 35 | 11 |
| GetDead | 0x102E | 471 | 281 |
| GetItemCount | 0x102F | 221 | 163 |
| GetSleeping | 0x1031 | 7 | 1 |
| GetTalkedToPC | 0x1032 | 17 | 8 |
| Say | 0x1033 | 248 | 169 |
| SayTo | 0x1034 | 254 | 187 |
| StartQuest | 0x1036 | 254 | 65 |
| StopQuest | 0x1037 | 283 | 117 |
| GetQuestRunning | 0x1038 | 154 | 42 |
| SetStage | 0x1039 | 1300 | 1147 |
| GetStage | 0x103A | 346 | 348 |
| GetStageDone | 0x103B | 197 | 155 |
| GetAlarmed | 0x103D | 1 | 0 |
| IsRaining | 0x103E | 1 | 1 |
| GetIsCreature | 0x1040 | 1 | 0 |
| GetLockLevel | 0x1041 | 3 | 3 |
| GetShouldAttack | 0x1042 | 5 | 0 |
| GetInCell | 0x1043 | 119 | 102 |
| GetIsSex | 0x1046 | 4 | 1 |
| GetInFaction | 0x1047 | 83 | 40 |
| GetIsID | 0x1048 | 42 | 34 |
| GetGlobalValue | 0x104A | 7 | 0 |
| GetRandomPercent | 0x104D | 116 | 105 |
| GetLevel | 0x1050 | 11 | 6 |
| GetArmorRating | 0x1051 | 1 | 0 |
| RemoveItem | 0x1052 | 633 | 462 |
| GetDeadCount | 0x1054 | 24 | 49 |
| ShowMap | 0x1055 | 106 | 66 |
| StartConversation | 0x1056 | 91 | 15 |
| Drop | 0x1057 | 4 | 0 |
| AddTopic | 0x1058 | 10 | 4 |
| ShowMessage | 0x1059 | 641 | 328 |
| GetIsAlerted | 0x105B | 1 | 0 |
| EvaluatePackage | 0x105E | 661 | 683 |
| SendAssaultAlarm | 0x105F | 44 | 9 |
| EnablePlayerControls | 0x1060 | 121 | 84 |
| DisablePlayerControls | 0x1061 | 160 | 77 |
| GetPlayerControlsDisabled | 0x1062 | 4 | 0 |
| GetHeadingAngle | 0x1063 | 6 | 1 |
| IsWeaponOut | 0x1065 | 17 | 4 |
| CreateDetectionEvent | 0x1068 | 1 | 3 |
| IsActionRef | 0x1069 | 454 | 429 |
| GetKnockedState | 0x106B | 3 | 0 |
| GetWeaponAnimType | 0x106C | 12 | 0 |
| GetCurrentAIPackage | 0x106E | 12 | 5 |
| IsIdlePlaying | 0x1070 | 5 | 8 |
| CompleteQuest | 0x1071 | 96 | 3 |
| Unlock | 0x1073 | 200 | 167 |
| SetEnemy | 0x1078 | 253 | 107 |
| SetAlly | 0x1079 | 84 | 52 |
| HasBeenEaten | 0x107F | 2 | 0 |
| GetPCIsRace | 0x1082 | 0 | 2 |
| GetPCIsSex | 0x1083 | 2 | 4 |
| GetIsReference | 0x1088 | 77 | 25 |
| KillActor | 0x108B | 191 | 212 |
| ResurrectActor | 0x108C | 48 | 6 |
| IsTalking | 0x108D | 13 | 5 |
| GetCurrentAIProcedure | 0x108F | 6 | 8 |
| GetIsCurrentWeather | 0x1095 | 2 | 0 |
| AddScriptPackage | 0x1097 | 368 | 128 |
| RemoveScriptPackage | 0x1098 | 85 | 58 |
| GetOpenState | 0x109D | 34 | 35 |
| MoveTo | 0x109E | 390 | 286 |
| GetSitting | 0x109F | 21 | 29 |
| GetFurnitureMarkerID | 0x10A0 | 3 | 0 |
| GetIsCurrentPackage | 0x10A1 | 16 | 45 |
| IsCurrentFurnitureRef | 0x10A2 | 5 | 0 |
| IsCurrentFurnitureObj | 0x10A3 | 1 | 0 |
| RemoveMe | 0x10A5 | 39 | 4 |
| DropMe | 0x10A6 | 6 | 0 |
| GetDayOfWeek | 0x10AA | 9 | 2 |
| RemoveAllItems | 0x10AD | 31 | 29 |
| IsPCSleeping | 0x10AF | 2 | 2 |
| SetCombatStyle | 0x10B1 | 43 | 42 |
| PlaySound3D | 0x10B2 | 49 | 78 |
| GetEquipped | 0x10B6 | 45 | 18 |
| GetIgnoreCrime | 0x10C0 | 3 | 2 |
| GetPCEnemyofFaction | 0x10C5 | 4 | 0 |
| GetDestroyed | 0x10CB | 15 | 32 |
| SetDestroyed | 0x10CC | 190 | 20 |
| GetActionRef | 0x10CD | 225 | 143 |
| GetSelf | 0x10CE | 212 | 122 |
| GetContainer | 0x10CF | 7 | 0 |
| HasMagicEffect | 0x10D6 | 19 | 6 |
| ShowRaceMenu | 0x10DA | 3 | 2 |
| GetAnimAction | 0x10DB | 15 | 1 |
| SetOpenState | 0x10DD | 114 | 136 |
| IsSpellTarget | 0x10DF | 27 | 6 |
| GetVATSMode | 0x10E0 | 1 | 0 |
| GetInCellParam | 0x10E6 | 0 | 5 |
| GetCombatTarget | 0x10E8 | 21 | 38 |
| GetIsGhost | 0x10ED | 3 | 0 |
| EquipItem | 0x10EE | 85 | 59 |
| UnequipItem | 0x10EF | 30 | 13 |
| GetUnconscious | 0x10F2 | 18 | 10 |
| SetRestrained | 0x10F3 | 103 | 21 |
| GetRestrained | 0x10F4 | 5 | 1 |
| ForceFlee | 0x10F5 | 8 | 0 |
| GetGameSetting | 0x1100 | 28 | 16 |
| StopCombatAlarmOnActor | 0x1101 | 28 | 23 |
| SetWeather | 0x1104 | 7 | 0 |
| SetQuestObject | 0x110D | 3 | 36 |
| ForceActorValue | 0x110E | 3 | 0 |
| EnableFastTravel | 0x1111 | 72 | 10 |
| GetParentRef | 0x1113 | 2 | 2 |
| GetBaseActorValue | 0x1115 | 5 | 0 |
| IsOwner | 0x1116 | 0 | 2 |
| SetOwnership | 0x1117 | 36 | 22 |
| SetCellOwnership | 0x1119 | 8 | 1 |
| SetCellFullName | 0x111B | 0 | 4 |
| SetActorFullName | 0x111C | 15 | 5 |
| IsSneaking | 0x111E | 29 | 22 |
| GetFriendHit | 0x1120 | 1 | 0 |
| IsInCombat | 0x1121 | 126 | 88 |
| PlayMagicShaderVisuals | 0x1123 | 49 | 99 |
| StopMagicShaderVisuals | 0x1125 | 24 | 82 |
| ResetInterior | 0x1127 | 0 | 4 |
| IsAnimPlaying | 0x1128 | 43 | 178 |
| SetActorAlpha | 0x1129 | 26 | 22 |
| IsInInterior | 0x112C | 23 | 10 |
| SetLevel | 0x1133 | 3 | 0 |
| IsXBox | 0x1135 | 2 | 1 |
| GetInWorldspace | 0x1136 | 56 | 26 |
| ModPCMiscStat | 0x1137 | 5 | 27 |
| GetPCMiscStat | 0x1138 | 2 | 4 |
| SetScale | 0x113C | 9 | 11 |
| Dispel | 0x1142 | 7 | 14 |
| TriggerHitShader | 0x1144 | 0 | 5 |
| AddAchievement | 0x114A | 107 | 92 |
| ResetHealth | 0x1150 | 48 | 33 |
| SetItemValue | 0x1155 | 2 | 4 |
| SendTrespassAlarm | 0x115C | 6 | 0 |
| Autosave | 0x115E | 62 | 7 |
| IsActor | 0x1161 | 1 | 4 |
| IsEssential | 0x1162 | 1 | 2 |
| IsPlayerMovingIntoNewSpace | 0x1166 | 5 | 0 |
| GetLinkedRef | 0x116B | 230 | 227 |
| IsChild | 0x116D | 0 | 1 |
| GetLastPlayerAction | 0x116F | 0 | 1 |
| IsPlayerActionActive | 0x1170 | 2 | 1 |
| SetTalkingActivatorActor | 0x1171 | 25 | 9 |
| IsInList | 0x1174 | 5 | 6 |
| AddPerk | 0x1176 | 89 | 23 |
| RewardXP | 0x1177 | 784 | 139 |
| AddNote | 0x117C | 93 | 111 |
| RemoveNote | 0x117D | 50 | 8 |
| GetHasNote | 0x117E | 66 | 21 |
| AddToFaction | 0x117F | 164 | 90 |
| DamageActorValue | 0x1181 | 55 | 48 |
| RestoreActorValue | 0x1182 | 50 | 53 |
| SetGlobalTimeMultiplier | 0x1186 | 3 | 0 |
| GetHitLocation | 0x1187 | 1 | 0 |
| IsPC1stPerson | 0x1188 | 2 | 3 |
| PushActorAway | 0x118A | 30 | 27 |
| GetCauseofDeath | 0x118D | 1 | 0 |
| IsLimbGone | 0x118E | 7 | 1 |
| IsWeaponInList | 0x118F | 8 | 2 |
| PlayIdle | 0x1190 | 124 | 57 |
| SetCellImageSpace | 0x1196 | 2 | 2 |
| IsKiller | 0x1199 | 42 | 22 |
| UseWeapon | 0x119C | 10 | 27 |
| SetObjectiveCompleted | 0x11A2 | 1290 | 486 |
| SetObjectiveDisplayed | 0x11A3 | 1305 | 517 |
| GetObjectiveCompleted | 0x11A4 | 462 | 30 |
| GetObjectiveDisplayed | 0x11A5 | 498 | 63 |
| RemovePerk | 0x11A8 | 87 | 2 |
| GetHealthPercentage | 0x11AF | 25 | 13 |
| ExitGame | 0x11B5 | 1 | 2 |
| GetIsCreatureType | 0x11B6 | 8 | 2 |
| SetMerchantContainer | 0x11B7 | 0 | 4 |
| EnterTrigger | 0x11BA | 38 | 2 |
| MarkForDelete | 0x11BB | 311 | 39 |
| AddItemHealthPercent | 0x11BC | 47 | 49 |
| GetInZone | 0x11BE | 0 | 26 |
| DisableNavmesh | 0x11BF | 1 | 3 |
| EnableNavmesh | 0x11C0 | 2 | 4 |
| HasPerk | 0x11C1 | 83 | 14 |
| GetFactionRelation | 0x11C2 | 11 | 1 |
| SetNPCRadio | 0x11C4 | 5 | 2 |
| SetPlayerTeammate | 0x11C5 | 93 | 54 |
| GetPlayerTeammate | 0x11C6 | 21 | 12 |
| OpenTeammateContainer | 0x11C8 | 8 | 3 |
| GetActorFactionPlayerEnemy | 0x11CC | 3 | 1 |
| IsPlayerTagSkill | 0x11CE | 3 | 0 |
| IsPlayerGrabbedRef | 0x11D0 | 2 | 0 |
| GetDestructionStage | 0x11D7 | 13 | 19 |
| ClearDestruction | 0x11D8 | 1 | 1 |
| CastImmediateOnSelf | 0x11D9 | 108 | 20 |
| ResetQuest | 0x11DB | 6 | 2 |
| SetQuestDelay | 0x11DC | 76 | 39 |
| ForceActiveQuest | 0x11DD | 42 | 0 |
| FireWeapon | 0x11E2 | 15 | 48 |
| SetZoneRespawns | 0x11EA | 0 | 3 |
| SetVatsTarget | 0x11EB | 10 | 6 |
| GetMapMarkerVisible | 0x11EC | 7 | 2 |
| GetPermanentActorValue | 0x11EF | 7 | 10 |
| GetKillingBlowLimb | 0x11F0 | 0 | 4 |
| ShowBarberMenu | 0x11F1 | 3 | 1 |
| ShowPlasticSurgeonMenu | 0x11F2 | 2 | 1 |
| GetWeaponHealthPerc | 0x11F4 | 2 | 3 |
| ShowAllMapMarkers | 0x11F8 | 1 | 1 |
| ResetAI | 0x11FA | 293 | 25 |
| PlayMusic | 0x11FF | 35 | 5 |
| SetLocationSpecificLoadScreensOnly | 0x1200 | 0 | 11 |
| IsCombatTarget | 0x1203 | 1 | 9 |
| RewardKarma | 0x1204 | 125 | 154 |
| GetIsLockBroken | 0x120A | 4 | 1 |
| IsPS3 | 0x120B | 11 | 1 |
| IsWin32 | 0x120C | 1 | 1 |
| AttachAshPile | 0x1211 | 4 | 5 |
| SetCriticalStage | 0x1212 | 4 | 6 |
| IsInCriticalStage | 0x1213 | 11 | 0 |
| GetXPForNextLevel | 0x1215 | 2 | 1 |
| ForceSave | 0x1217 | 2 | 5 |
| SetSPECIALPoints | 0x1218 | 2 | 1 |
| GetQuestCompleted | 0x1222 | 155 | 1 |
| ForceTerminalBack | 0x1223 | 54 | 26 |
| IsGoreDisabled | 0x1226 | 6 | 8 |
| SetPCCanUsePowerArmor | 0x1229 | 1 | 2 |
| HasLoaded3D | 0x122E | 4 | 46 |
| SetLastExtDoorActivated | 0x1230 | 0 | 4 |
| IsImageSpaceActive | 0x1232 | 24 | 6 |
| AddFormToFormList | 0x1233 | 12 | 4 |
| AddItemToLeveledList | 0x1236 | 3 | 1 |
| GetReputation | 0x123D | 8 | 0 |
| GetReputationThreshold | 0x123F | 46 | 0 |
| TriggerScreenSplatter | 0x1240 | 5 | 0 |
| RemoveAllTypedItems | 0x1249 | 30 | 0 |
| IsHardcore | 0x124A | 9 | 0 |
| GetOwnerLastTarget | 0x124E | 5 | 0 |
| MoveToMarkerWithFade | 0x124F | 53 | 0 |
| GetCasinoWinningsLevel | 0x125C | 6 | 0 |
| IsPlayerInRegion | 0x1260 | 14 | 0 |
| PlaceAtReticle | 0x1263 | 2 | 0 |
| GetChallengeCompleted | 0x1266 | 5 | 0 |
| SwapTexture | 0x1269 | 203 | 0 |
| ResetXP | 0x126D | 2 | 0 |
| SetActorRefEssential | 0x1273 | 2 | 0 |
| IncrementScriptedChallenge | 0x1275 | 70 | 0 |
| ShowSleepWaitMenu | 0x1279 | 2 | 0 |
| GetContainerInventoryCount | 0x127A | 2 | 0 |
| SystemSave | 0x127B | 5 | 0 |
