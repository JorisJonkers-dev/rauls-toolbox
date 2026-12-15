---
topic: settings-menus-1
system: tweaks
status: draft
---

# lStewieAl's Tweaks settings: the Pip-Boy, inventory, barter, container, start and other menus, part 1 of 3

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

- claim: `bFasterSleepWait` shortens the pause between hours in the sleep and wait menu. Options in section `Sleep Wait`: `iWaitTimeMS` is the pause per hour in milliseconds; `bDontScaleWithTimescale` keeps that pause the same under a changed global time multiplier.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C2

- claim: `bNoPipBoyInCombat` forbids opening the Pip-Boy during combat. Options in section `No PipBoy In Combat`: `bShowMessage` shows a corner message on refusal; `bAllowPipboyUsingActionPoints` allows opening at a cost of `iPipboyAPCost` action points; `sNotEnoughAPMessage` and `sNotAllowedMessage` are the two message texts.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C3

- claim: `bUseWASDAsArrowKeys` makes W, A, S, D act as arrow keys and Space as accept in menus, unless a menu binds those keys itself, and makes Tab close every menu except dialogue. Options in section `Menu WASD`: `bAlwaysAllowWASD` overrides menu hotkeys on W, A, S, D and E; `bWASDKeysRepeat`; `bNoSpaceClosesContainer`; `bInventorySelectionAlwaysVisible`; `bContainerDefaultToRightSide`; `bSelectWithEKey`; `bTabReturnsToInventory` (from the weapon mod and repair screens); `bListWraparound`; `bHighlightContinueAtMainMenu`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C4

- claim: The `Menu WASD` section also holds map and scroll options: `bShiftScalesMapZoomSpeed`, `bShiftScalesContainerArrowKeys` and `bShiftScalesMousewheel` (times 4 in all menus) speed things up while Shift is held; `bMapMenuWASD` moves the map with W, A, S, D while Alt is held; `bMapMenuWASDCentersSelectionReticle` puts the map's reticle back to the screen centre when that is used.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C5

- claim: `bEquipBrokenItems` lets broken items be equipped.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C6

- claim: `bRemoveDownloadsButton` removes the downloads entry from the main menu.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C7

- claim: `bTabClosesTerminals` makes Tab close a terminal.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C8

- claim: `bTabBackInStartMenu` makes Tab go one step back in the start and pause menu.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C9

- claim: `bLevelUpScrollWheelSupport` lets the mouse wheel raise and lower skills in the level-up menu.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C10

- claim: `bNoLTRTOnPipboy` uses a Pip-Boy texture without painted trigger labels when a controller is connected.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C11

- claim: `bAllowOpenPipboyDuringCameraShake` lets the Pip-Boy open while the camera shakes, which ends the shake.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C12

- claim: `bAddInventoryDropItemHotkey` makes Q drop the selected item in the Pip-Boy.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C13

- claim: `bInstantContinueButton` skips the confirmation after choosing to continue in the main menu.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C14

- claim: `bQuickUse` lets the player equip or use the selected item with Shift, and equip a non-armour item with the right mouse button. Options in section `Quick Use`: `bRealtimeQuickUse` (on the item under the crosshair during play), `bContainerRightClick`, `bContainerHotkey` (key F in a container), `bBookSupport`, `bNoteSupport` (opens the book menu for notes; needs files of another mod), `bShowItemStats` (while Shift is held), `bShowReReadOnSeenNotes`, `bWhileAimingController`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C15

- claim: `bSkipIntroVideo` ends the main menu's video by itself as soon as loading is done.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C16

- claim: `bDisableSellingItems` removes selling from the barter menu.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C17

- claim: `bUseCustomBarterPriceMultipliers` applies a price factor per item kind before perk effects. Options in section `Barter Prices`: for selling `fSellMultArmor`, `fSellMultWeapon`, `fSellMultAid`, `fSellMultAmmo`, `fSellMultMisc`, `fSellMultWeaponMod`; for buying `fBuyMultArmor`, `fBuyMultWeapon`, `fBuyMultAid`, `fBuyMultAmmo`, `fBuyMultMisc`, `fBuyMultWeaponMod`; `bConstantPurifiedWaterPrice` leaves the price of purified water unscaled.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C18

- claim: `bTerminalInstantDisplayHotkey` makes Shift and the right mouse button show the whole terminal text at once, and the left button speed up sub-menus.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C19

- claim: `bFasterTitleMenu` does not wait for the title logo to fade in fully. Option in section `Faster Main Menu`: `bSkipLoadScreenWait` skips a wait of up to 3 seconds for the loading screen to fade.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C20

- claim: `bPopupMenusDontMoveCursor` stops message boxes from moving the pointer to the screen centre.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C21

- claim: `bNoCapitaliseContainerCategories` stops category headings of the container menu from being put in capitals.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C22

- claim: `bDisableLoadingScreenTips` removes the tips from loading screens.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C23

- claim: `bDelayPostCombatLevelUp` waits 3 seconds after combat before the level-up menu opens.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C24

- claim: `bHideMiscQuestItems` hides quest items on the Pip-Boy's misc page. Option in section `Hide Misc Items`: `bDontHideStarCaps` keeps one kind of bottle cap visible.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C25

- claim: `bShowInventorySortButton` adds a sort and filter button to item lists, laid out by the file SortInventoryButton.xml in the folder menus/prefabs/lStewieAl; a click with Shift or Control steps through the modes. Options in section `Inventory Button`: `bBarter`, `bContainer` and `bPipBoy` pick the menus; `iMode` is 0 hide by weight, 1 sort by weight, 2 hide quest items, 3 hide by weight and quest items, 4 the same and sorted by weight, 5 sort by value per weight, 6 healing items only, 7 food only, 8 water only, 9 items that lower radiation only; `fHideWeightThreshold` is the weight limit of the hide-by-weight modes.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C26

- claim: Section `Inventory Button` also holds: `iHideModeFlags`, a hexadecimal sum that removes modes from the cycle, with 0x1 for mode 0, 0x2 for mode 1, 0x4 for mode 2, 0x8 for mode 3, 0x10 for mode 4, 0x20 for mode 5, 0x40 for mode 6, 0x80 for mode 7, 0x100 for mode 8 and 0x200 for mode 9; `bUseAlphaForEnabledIndicator`, which brightens the button while a mode is active instead of swapping its icon; `iControllerHotkey` (switch sorting) and `iControllerCycleModeKey` (next mode), controller buttons numbered 5 Start, 6 Back, 9 A, 10 B, 11 X, 12 Y, 15 left bumper, 16 right bumper, 17 left stick, 18 right stick.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C27

- claim: `bClickingActiveTabTogglesSorting` makes a click on the Pip-Boy inventory tab that is already open switch sorting and filtering.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C28

- claim: `bIndividialItemStats` shows weight and value of one item of a stack instead of the whole stack's.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C29

- claim: `bAddRGBSliders` adds red, green and blue sliders for the HUD colour to the settings menu. Option in section `RGB Sliders`: `bTerminalsUseHUDColor`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C30

- claim: `bShowCurrencyInContainers` lists faction currencies on a container's misc page and caps on the Pip-Boy's misc page.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C31

- claim: `bSortUnavailableRadiosToBottom` moves radio stations that cannot be received to the end of the list; the readme calls the game's order a fault.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C32

- claim: `bBarterCheckActorBuySellFlags` makes a vendor follow its buy and sell flags and hides items it does not take. Options in section `Barter Use Buy Sell Flags`: `bAmmoRequiresWeapons` trades ammunition only with vendors that trade weapons; `sPerkEditorID` is the editor id of a perk that lifts the restriction.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C33

- claim: `bHideCompletedQuests` leaves completed quests out of the Pip-Boy's quest page.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C34

- claim: `bOpenPipboyToInventoryByDefault` opens the Pip-Boy on a fixed page when its main key is used; F1, F2 and F3 still go to their sections. Option in section `Default Pipboy Tab`: `iTab`, with 0 status, 1 SPECIAL, 2 skills, 3 perks, 4 general, 5 last stats page used; 16 weapons, 17 apparel, 18 aid, 19 misc, 20 ammunition, 21 last items page used; 32 local map, 33 world map, 34 quests, 35 misc, 36 radio, 37 last data page used.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C35

- claim: `bShowWeaponAmmoUseInMenus` shows the rounds used per shot beside a weapon's ammunition in the inventory.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C36

- claim: `b24HourSleepWaitClock` shows the sleep and wait clock in 24-hour form.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C37

- claim: `b12HourPipboyClock` shows the Pip-Boy clock in 12-hour form.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C38

- claim: `bHideEquippedItemsInBarter` hides equipped items in the barter menu.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C39

- claim: `bHideEquippedItemsInContainers` hides equipped items in container menus.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C40

- claim: `iDateFormat` in section `Tweaks` is a number: the date order in the Pip-Boy and the sleep and wait menu, 0 month, day, year; 1 day, month, year; 2 year, month, day.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C41

- claim: `bRememberPipboyScrollPositions` keeps the Pip-Boy's scroll positions between sessions, per save.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C42

- claim: `bCompareWeaponStats` marks a weapon's damage figures with plus or minus against the equipped weapon.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C43

- claim: `bSkipSkillMenuIfNoPointsToAssign` skips the skill page of the level-up menu when there are perks but no skill points to give out.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C44

- claim: `bShowQuestAndNoDRDTItemsInRepairMenu` shows quest items and armour without protection values in a merchant's repair menu.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C45

- claim: `bNoteMenuShowSeparateMenu` opens the scroll-style menu for a note clicked in the Pip-Boy; it needs textures and XML of another mod. Option in section `Note Menu`: `bRequireShiftHeld`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C46

- claim: `bCompareArmorStats` marks an armour's protection figures with plus or minus against the equipped armour.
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
