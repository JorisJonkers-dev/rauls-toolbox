---
id: fallout3-setting-records
spec: fallout3/actor-values
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-26
game: none
oracle-class: none
provisional: no
extender: none
language: none
mods: none
scenario: none
capture: none
runs: 0
reproduced-by: none
---

# Observation: which settings the files of Fallout 3 hold

## Question

Which of the settings and global variables that the specs of Fallout 3 rest on does a file of the game hold, with which number, and which of them does no file hold?

## Hypothesis

The main file of Fallout 3 holds the settings whose number differs from that of the program, and a setting that is only in New Vegas is in no file of Fallout 3.

## Tried above

- rung 1: the page Settings of the GECK wiki names the settings and gives no numbers; the pages of the single settings and the copy of the editor's wiki of Fallout 3 refuse automated readers.

## Inputs

The player's own `Fallout3.esm` and the five add-ons, and beside them `FalloutNV.esm` and its add-ons, read as data with the project's reader of plugins. No text of a record is written down. Look up each name below as a record GMST or GLOB, and write down the number and the file that wins. A name that no file holds is written down with `held` as false.

- Values of a person: fAVDSkillPrimaryBonusMult, fAVDSkillLuckBonusMult, fAVDTagSkillBonus, the base of each skill (fAVDSkill...Base), fAVDActionPointsBase, fAVDActionPointsMult, fAVDCarryWeightsBase, fAVDCarryWeightMult, fAVDCritLuckBase, fAVDCritLuckMult, fAVDMeleeDamageStrengthMult, fAVDMeleeDamageStrengthOffset, fAVDUnarmedDamageBase, fAVDUnarmedDamageMult, fAVDHealthEnduranceMult, fAVDHealthLevelMult, fAVDNPCHealthEnduranceMult, fAVDNPCHealthLevelMult, fAVDNPCHealthEnduranceOffset.
- Damage: fDamageSkillBase, fDamageSkillMult, fDamageGunWeapCondBase, fDamageGunWeapCondMult, fDamageMeleeWeapCondBase, fDamageMeleeWeapCondMult, fMaxArmorRating, fArmorRatingConditionBase, fArmorRatingConditionMult, fMinDamMultiplier, fWeaponConditionCriticalChanceMult, fWeaponConditionReloadJam1 to 10, fGunSpreadCondBase, fGunSpreadCondMult, fVATSPlayerDamageMult, fVATSCriticalChanceBonus, fDifficultyDamageMultiplier.
- Levels, repair, trade: iXPBase, iXPBumpBase, iMaxCharacterLevel, iLevelsPerPerk, fRepairMax, fRepairMin, fRepairScavengeMult, fBarterBuyBase, fBarterBuyMult, fBarterSellBase, fBarterSellMult.
- Healing, radiation, time: fMagicMedicineSkillBase, fMagicMedicineSkillMult, fRadiationAccumulationRate, fSwimRadiationDamageMult, fWadeRadiationDamageMult, iHoursToRespawnCell.
- Global variables: KarmaVeryEvil, KarmaEvil, KarmaGood, KarmaVeryGood, SpeechSkillLow, SpeechSkillMedium, SpeechSkillHigh, SpeechSpecialLow, SpeechSpecialMedium, SpeechSpecialHigh, GameYear, GameMonth, GameDay, GameHour, Timescale.
- By the start of the name, as counts and names only: every GMST that begins with iSkill, iXP, fSpeech, iSpeech, fDiff, fKarma or iBook. Also whether `Fallout_default.ini` has the entry SCharGenQuest.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| setting | id | none | The name of the setting or the variable |
| game | enum | none | Fallout 3 or New Vegas |
| held | bool | none | Whether a file of the game holds it |
| file | id | none | The file that wins |
| number | float | as the setting | Its number |
| count_by_prefix | count | records | How many settings begin with each of the prefixes |

## Expected

iMaxCharacterLevel is 20 in the main file and 30 in the add-on Broken Steel; fMinDamMultiplier is in no file of Fallout 3; the four limits of karma are -750, -250, 250 and 750; GameYear is 2277 in Fallout 3 and 2281 in New Vegas.

## Proved wrong by

A setting that the specs call one of New Vegas only is in a file of Fallout 3, or a limit of karma has another number.

## Result

Not run yet.
