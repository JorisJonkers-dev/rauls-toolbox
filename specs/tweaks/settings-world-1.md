---
topic: settings-world-1
system: tweaks
status: draft
---

# lStewieAl's Tweaks settings: activation, doors, locks, terminals, travel, crafting, gambling, companions and other actors, part 1 of 2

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

- claim: `bMidairFastTravel` allows fast travel while the player is in the air.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C2

- claim: `bDontShowContainerAfterLockpick` stops a container from opening by itself after it was unlocked with a pick or a key.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C3

- claim: `bDontOpenDoorsAfterLockpick` stops a door from being used by itself after it was unlocked with a pick or a key.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C4

- claim: `bKeepPipboyLightOnCellChange` keeps the Pip-Boy light on when the player enters an exterior. Option in section `Pipboy Light Cell Change`: `bCheckNight` still switches it off when it is day outside.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C5

- claim: `bNoHackingRetryDelay` removes the wait between two hacking attempts; the readme equates it with the game setting `iHackingRetryMilliseconds` at 0.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C6

- claim: `bNoMaxCasinoBet` removes the upper limit of a casino bet and makes the bet step 500 above 1500 where the game uses 100.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C7

- claim: `bFasterHackingTransition` shortens the wait after a successful hack by 2.5 seconds.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C8

- claim: `bKeepRouletteBetAmount` keeps the bet after a roulette round instead of putting it back to 1.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C9

- claim: `fCraftedItemHealthPct` in section `Tweaks` is a number, not a switch: the condition given to crafted items. The readme states the game's own value as 80 percent.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C10

- claim: `bAllowActivateWhileAnimPlays` lets the player use things while a firing, reload, jump or landing animation plays.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C11

- claim: `bNoSkillBooksAbove100` refuses a skill book when the skill is already 100.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C12

- claim: `bDisableFastTravel` switches fast travel off.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C13

- claim: `bRememberBobbyPinHealth` keeps the wear of the current bobby pin from one lock to the next, and across saves.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C14

- claim: With `bTalkWhileSneakingIfShiftIsHeld` on, activating an actor from stealth with Shift down opens dialogue and not the actor's inventory. Option in section `Talk While Sneaking`: `bInvert` swaps the two, so Shift is needed to pickpocket.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C15

- claim: `bNoExitHacking` forbids leaving the hacking screen once a guess was made. Option in section `Terminal Exit`: `bFailOnEarlyExit` allows leaving but locks the terminal.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C16

- claim: `bSlotsAutoSpinHotkey` spins the slot machine again and again while W is held.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C17

- claim: `bPickLocksEvenWithKey` lets the player pick a lock or hack a terminal while holding Shift although the key or password is owned. Option in section `Pick Locks With Key`: `bInvert` swaps it, so Shift uses the key.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C18

- claim: `bNoGrabOwnedItems` forbids picking up and carrying (the grab key) items that belong to someone else.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C19

- claim: `bAllowUnsafeFastTravel` allows fast travel from interiors. Option in section `Unsafe Fast Travel`: `bShowWarning` warns when the start is an area that normally forbids travel.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C20

- claim: `bFastTravelCostsSpecialNukaBottles` makes each fast travel use up one item. Options in section `Fast Travel Costs Items`: `sItemEditorID` names the item, or a form list of items, to take in place of the three special cola drinks used otherwise; `sItemRequiredMessage` and `sItemRemovedMessage` are the two message texts.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C21

- claim: `bFastTravelWithEnemiesNearby` allows fast travel with enemies near.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C22

- claim: `bFastTravelOverencumbered` allows fast travel while over-burdened, as one perk of the game does.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C23

- claim: `bForceLockpickNoBreakLock` makes a failed attempt to force a lock break a bobby pin and not the lock. Options in section `Lockpick`: `bLockpickForceResetPinHealth` renews the current pin's wear on such a failure; `bPreventUseLockWithNoBobbyPins` does not open the lock screen without pins; `sBobbyPinBreakMessage`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C24

- claim: `bLuckDoesntAffectGambling` starts the gambling screens with a fixed Luck. Option in section `Gambling Luck Override`: `iBaseLuck` is that value; 5 is neutral, more helps the player, less hurts.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C25

- claim: `bImprovedHacking` changes the hacking game. Options in section `Hacking`: `bNoSingleCharacterAttempts` (a click on a lone symbol is not a guess); `bRemoveDudIfAllowanceFull`; `bNoAllowRepeatWords`; `bNoSpecialInputPrinting`; `bNoRemoveGuessedWords`; `bCompactGuesses` (one line per guess); `bOverscroll` (the selection wraps at the screen edge); `bMarkGuessesAsDuds` and `bMarkGuessesAsDudsKeepMatchingCharacters` (wrong guesses are dotted out, optionally keeping matching letters); `iAllowanceReplenishedBonus` (attempts added by a replenish instead of a refill to the maximum; the readme gives 4 as the game's maximum).
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C26

- claim: `bLockNeedsKeyShowName` appends the name of the needed key to the message for a lock that cannot be picked.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C27

- claim: `bJumpingDoesntDropGrabbedItem` keeps a carried object in hand through a jump.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C28

- claim: `bPickpocketOverhaul` replaces the pickpocket chance by `fBaseChance` plus Agility times `fPlayerAgilityMult` plus Luck times `fPlayerLuckMult` plus Sneak times `fPlayerSneakMult`, minus the target's Perception times `fTargetPerceptionMult`, minus the detection value times `fDetectionValueMult`, minus the item's value times `fItemValueMult`, minus its weight times `fItemWeightMult`; for a worn item the total is multiplied by `fWornItemChanceMult`. The game settings for the least and greatest chance still bound it. All keys are in section `Pickpocket Overhaul`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C29

- claim: Section `Pickpocket Overhaul` also holds: `bRewardXP`, which grants experience equal to weight times `fItemWeightMult` plus value times `fItemValueMult` plus the target's Perception; `bShowPickpocketSuccessRate` with its text `sSuccessMessage`; `bReversePickpocketPenaltyLiveGrenadesOnly`; `bPickpocketKarmaFriendlyNPCsOnly`; `bIgnoreFreeItems`, which lets items of no value be taken without risk as in the game.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C30

- claim: `bOnlyAllowWaitWhileSitting` allows waiting only while seated or in god mode. Its options are in section `Sleep Wait`: `bSitWaitShowMessage`, its text `sSitToWaitMessage`, and `bSitWaitShowTime`, which shows the current time on refusal.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C31

- claim: `bRemoveFollowerTopics` silences companions' remarks about being hurt or lacking ammunition, weapons and the like.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C32

- claim: `bNoFastTravelTimeChange` makes fast travel pass no game time and raise no hardcore needs.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C33

- claim: `bSleepInOwnedBeds` allows sleeping in beds owned by others.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C34

- claim: `bPickLocksWithoutSkill` lets a lock of any level be picked. Option in section `Remove Lock Skill Requirement`: `bModifyDifficulty` multiplies the lock's sweet spot by skill level divided by required skill.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C35

- claim: `bHackTerminalsWithoutSkill` lets a terminal of any level be hacked.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C36

- claim: `bLootUnconsciousVictims` lets unconscious actors be searched.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C37

- claim: `bHoldToActivate` asks for a held activate key instead of a press. Options in section `Activate Key`: `bContainers` (containers and bodies), `bFurniture` (beds included), `bWater`, `bCrafting` (campfires and benches); `bTakeItemsWhileKeyHeld` picks up items for as long as the key is held, after `iActivateKeyTakeItemsHoldTimeMS`; `bAutoPickupEncumbranceThreshold` skips items that would over-burden a player who is not yet over-burdened; `bStealing` delays the first theft, and further thefts within `iStealTimerMS` milliseconds need no delay.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C38

- claim: `bSleepWaitAnywhere` lifts restrictions on sleeping and waiting. Options in section `Sleep Wait Anywhere`, one per lifted condition: `bCombat`, `bInRadiation`, `bMidair`, `bTakingDamage`, `bUnderwater`, `bTrespassing`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C39

- claim: `bNoCasinoBans` stops casinos from banning the player.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C40

- claim: `bRobotCompanionsHealWithScrapMetal` heals robot companions with another item than the usual healing item. Options in section `Robot Companion Healing`: `fBase` health per item; `fRepairMult` more per point of the player's Repair skill; `fRoboticsExpertBonus` more with one perk; `sHealingItemName` the editor id of the item.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C41

- claim: `bAllowSleepWaitWithReducedMaxHealth` allows sleeping and waiting while an effect lowers maximum health; taking damage still forbids it.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C42

- claim: `bStealingSendsNoAlarm` makes theft of items alert nobody; pickpocketing is not covered.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C43

- claim: `bPickpocketWornItems` lets equipped items be pickpocketed. Option in section `Pickpocket Worn Items`: `bHolsteredWeaponsOnly`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C44

- claim: `bDisableRegionBordersKeepMessage` lets the player cross the world's borders while the leaving warning keeps showing; apart from the warning it equals `bBorderRegionsEnabled` at 0 in section General of the game's custom INI.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C45

- claim: `bNoLockFailedTerminals` leaves a terminal usable after a failed hack.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C46

- claim: `bGrabbingItemsIsCrime` treats carrying off an owned item like theft for faction standing. Option in section `Grabbing Items Is Crime`: `fMinValue`, the least stack value that counts.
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
