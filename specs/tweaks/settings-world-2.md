---
topic: settings-world-2
system: tweaks
status: draft
---

# lStewieAl's Tweaks settings: activation, doors, locks, terminals, travel, crafting, gambling, companions and other actors, part 2 of 2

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

- claim: `bCustomHackingAnswerLength` replaces the rule for the password length in hacking. Options in section `Hacking Formula`: `fBaseWordLength`; `fDifficultyWordLengthMult` (times the terminal's difficulty, then added); `fComputerWhizLengthBonus` (letters taken off with one perk); `fOddTerminalIDBonus` (letters added when the terminal's reference id is odd); `iMaxWordLength` (at most 12) and `iMinWordLength` (at least 2); `iMinAttempts` and `iMaxAttempts` (guesses).
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C2

- claim: `bActivatingDoesntStandUp` stops the activate control from making a seated player stand; moving does that instead.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C3

- claim: `bFasterEnterLockpickMenu` speeds up the animation that opens the lock-picking screen.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C4

- claim: `bRepairRequiresWeaponSkill` refuses a repair when the Repair skill is below the weapon's skill requirement.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C5

- claim: `bMoreFrequentNPCLightUpdates` recomputes the light level on actors, used for sneaking, more often. Option in section `Detection Light Timer`: `fIntervalTimer` in seconds; the readme gives the game's interval as 3 seconds.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C6

- claim: `bAllowPickpocketIfAlreadyCaught` allows pickpocketing an actor who has caught the player before.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C7

- claim: `bNoFastTravelIfLegsCrippled` refuses fast travel while a leg is crippled. Option in section `Fast Travel Crippled Limbs`: `sLimbsCrippledMessage` is the message text.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C8

- claim: `bDisarmingMinesPicksThemUp` puts a disarmed explosive straight into the inventory.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C9

- claim: `bNoLockEncounterZoneLevels` stops an encounter zone from keeping the level it had on the first visit; the zone is levelled on a later visit as a new one would be.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C10

- claim: `bRepairScalesCraftingCondition` makes the starting condition of crafted items depend on the Repair skill.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C11

- claim: `bPreventStealingCapsAfterRepair` puts the payment for a repair service into the merchant's vendor container instead of the merchant's own inventory. Option in section `No Stealing After Repair`: `bRemoveIfNoVendorContainer` deletes the payment when there is no such container.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C12

- claim: `bPreventNPCComments` stops actors from remarking on what the player does. Option in section `Prevent NPC Topics`: `iFlags`, a hexadecimal sum of 0x1 greeting, 0x2 swinging a melee weapon, 0x4 throwing a grenade, 0x8 firing a weapon, 0x10 laying a mine, 0x20 carrying an object with the grab key, 0x40 jumping, 0x80 knocking an object over, 0x100 standing on furniture, 0x200 aiming down sights, 0x400 destroying an object, 0x800 a locked terminal or container under the crosshair, 0x1000 an actor under the crosshair while sneaking.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C13

- claim: `bShowUsePasswordOnTerminalsWithNote` changes the prompt of a terminal whose password note the player holds, and treats such a terminal as unlocked after it was opened with the note. Option in section `Hacking HUD Prompt`: `sUsePassword` is the prompt text.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C14

- claim: `bExplosionsDontPushTakeableItems` keeps explosions from moving items that can be picked up.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C15

- claim: `bDisarmRequiresSkill` makes disarming a mine a matter of chance. The chance to disarm is `fDisarmMult` times (the player's skill plus Perception minus 5) times 100, divided by the skill the weapon requires. After a failure the chance of an immediate explosion is `fExplodeMult` times (the required skill minus the player's skill plus 5 minus Luck) times 2. Both keys are in section `Disarm Requires Skill`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C16

- claim: `bNPCsDetectMineExplosions` alerts actors near an exploding mine.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C17

- claim: `bLightStepAffectsCompanions` gives companions the effect of the perk that keeps traps from triggering when the player has it.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C18

- claim: `bSkipVeryEasyLocksAtMaxSkill` opens the easiest locks without the lock screen at the highest Lockpick skill. Options in section `Auto Unlock Locks`: `iThreshold` is the gap between skill and lock level from which a lock opens by itself; `fRewardXPScale` scales the experience given.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C19

- claim: `bMultithreadedHackingMenu` builds the word list of the hacking screen on another thread to shorten the stall when it opens.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C20

- claim: `bImprovedWeather` keeps the weather through a short fast travel. Option in section `Improved Weather`: `fFastTravelWeatherChangeDistanceThreshold` is the least travel distance that may change it.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C21

- claim: `bContactMines` sets a mine off the moment it is stepped on. Options in section `Contact Mines`: `bPlayer`, `bNPCs`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C22

- claim: `bSleepOnChairs` makes waiting while seated count as sleep.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C23

- claim: `bReviveUnconsciousCompanions` lets a healing item wake an unconscious companion. Options in section `Revive Unconscious Companions`: `fUnconsciousTime` is how long a companion stays down, 0 for the game setting `fEssentialDeathTime`; `sPrompt`; `bReviveWhenChangingCells`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C24

- claim: `bCompanionsDontUseAmmo` lets companions fire without using up ammunition.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C25

- claim: `bBarterAffectsRepairCosts` scales the price of repair services by the Barter skill and perk effects. Options in section `Barter Affects Repair Costs`: `fCostBase`, `fCostMult` (reduction per skill point), `fCostMin` (lowest factor).
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C26

- claim: `bBetterCaravanMenu` improves the card game's screen and needs a separate download. Options in section `Better Caravan`: `bDebug`; `iModCardCount` random cards of the player's deck are changed after deck building; `iModCardMode` is 0 to add, 1 to remove, 2 to replace them.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C27

- claim: `bBlackJackTotalDisplay` shows the value of the player's hand in blackjack.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C28

- claim: `bLockpickRememberBobbyPinAngle` keeps the pin's angle when a bobby pin breaks.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C29

- claim: `bExtendLockpickSpotRange` widens the range of pin positions that count in lock-picking to the screen edges.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C30

- claim: `bNoEnvironmentRadiationInFullPowerArmor` shields a wearer of a full set of power armour from radiation of the surroundings.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C31

- claim: `bPlantingLiveGrenadesRequiresWeaponSkill` refuses to plant an armed explosive on someone when the player lacks the weapon's required skill.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C32

- claim: `bNoCompanionItemDamage` keeps the items of companions from wearing.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C33

- claim: `bAutoUnlockTerminals` skips the hacking game when Science is above what the terminal asks. Options in section `Auto Unlock Terminals`: `iThreshold` (the gap from which it applies), `fRewardXPScale`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C34

- claim: `bTimescaleAffectsMinigames` runs the mini-games at the speed of the global time multiplier.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C35

- claim: `bMapSelectableCompanions` lets a click on a hired companion on the map call that companion. Options in section `Map Selectable Companions`: `sSummonAll` labels a button for all of them; `bAllowSummonUnconsious` includes unconscious ones.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C36

- claim: `bPreventNPCAddiction` keeps other actors from becoming addicted.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C37

- claim: `bSleepHealingMinDuration` heals in a bed the player does not own only after enough sleep. Options in section `Sleep Healing`: `iMinDuration` in hours; `bMiscStatRequiresSleepDuration` counts the sleep in the statistics only then.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C38

- claim: `bCharacterRadiation` lets human-type actors take radiation, which the game gives only to creatures and the player. Option in section `Character Radiation`: `bAllowRadiationStages` lets the stages of radiation sickness apply to them too.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C39

- claim: `bGodModeAllowsCraftingWithoutRequirements` lets a player in god mode craft without the ingredients and skills.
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
