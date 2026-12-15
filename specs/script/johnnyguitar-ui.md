---
topic: johnnyguitar-ui
system: script
status: draft
---

# JohnnyGuitar NVSE script functions: terminal menus, map markers, HUD, Pip-Boy, barter and message functions

## Scope

The functions of JohnnyGuitar NVSE that the register files first under the family UI, without the two HUD visibility functions, which wait for a second read in their own file, and with `SetWorldSpaceMapTexture`, which has no family. 40 names.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetTerminalMenuItemCount | https://geckwiki.com/index.php?title=GetTerminalMenuItemCount | 2026-11-21 |
| GECK Wiki, AddTerminalMenuItem | https://geckwiki.com/index.php?title=AddTerminalMenuItem | 2026-11-21 |
| GECK Wiki, RemoveTerminalMenuItem | https://geckwiki.com/index.php?title=RemoveTerminalMenuItem | 2026-11-21 |
| GECK Wiki, RefreshTerminalMenu | https://geckwiki.com/index.php?title=RefreshTerminalMenu | 2026-11-21 |
| GECK Wiki, GetTerminalMenuItemText | https://geckwiki.com/index.php?title=GetTerminalMenuItemText | 2026-11-21 |
| GECK Wiki, SetTerminalMenuItemText | https://geckwiki.com/index.php?title=SetTerminalMenuItemText | 2026-11-21 |
| GECK Wiki, GetTerminalMenuItemNote | https://geckwiki.com/index.php?title=GetTerminalMenuItemNote | 2026-11-21 |
| GECK Wiki, SetTerminalMenuItemNote | https://geckwiki.com/index.php?title=SetTerminalMenuItemNote | 2026-11-21 |
| GECK Wiki, GetTerminalMenuItemSubmenu | https://geckwiki.com/index.php?title=GetTerminalMenuItemSubmenu | 2026-11-21 |
| GECK Wiki, SetTerminalMenuItemSubmenu | https://geckwiki.com/index.php?title=SetTerminalMenuItemSubmenu | 2026-11-21 |
| GECK Wiki, SetCustomMapMarker | https://geckwiki.com/index.php?title=SetCustomMapMarker | 2026-11-21 |
| GECK Wiki, ClearCustomMapMarker | https://geckwiki.com/index.php?title=ClearCustomMapMarker | 2026-11-21 |
| GECK Wiki, GetCustomMapMarker | https://geckwiki.com/index.php?title=GetCustomMapMarker | 2026-11-21 |
| GECK Wiki, SetCustomMapMarkerIcon | https://geckwiki.com/index.php?title=SetCustomMapMarkerIcon | 2026-11-21 |
| GECK Wiki, GetWorldSpaceMapTexture | https://geckwiki.com/index.php?title=GetWorldSpaceMapTexture | 2026-11-21 |
| GECK Wiki, SetWorldSpaceMapTexture | https://geckwiki.com/index.php?title=SetWorldSpaceMapTexture | 2026-11-21 |
| GECK Wiki, GetHUDShudderPower | https://geckwiki.com/index.php?title=GetHUDShudderPower | 2026-11-21 |
| GECK Wiki, SetHUDShudderPower | https://geckwiki.com/index.php?title=SetHUDShudderPower | 2026-11-21 |
| GECK Wiki, DisableMenuArrowKeys | https://geckwiki.com/index.php?title=DisableMenuArrowKeys | 2026-11-21 |
| GECK Wiki, EnableMenuArrowKeys | https://geckwiki.com/index.php?title=EnableMenuArrowKeys | 2026-11-21 |
| GECK Wiki, TriggerScreenSplatterEx | https://geckwiki.com/index.php?title=TriggerScreenSplatterEx | 2026-11-21 |
| GECK Wiki, IsCompassHostile | https://geckwiki.com/index.php?title=IsCompassHostile | 2026-11-21 |
| GECK Wiki, GetNearestCompassHostileDirection | https://geckwiki.com/index.php?title=GetNearestCompassHostileDirection | 2026-11-21 |
| GECK Wiki, GetSystemColor | https://geckwiki.com/index.php?title=GetSystemColor | 2026-11-21 |
| GECK Wiki, GetSystemColorAlt | https://geckwiki.com/index.php?title=GetSystemColorAlt | 2026-11-21 |
| GECK Wiki, GetPipBoyMode | https://geckwiki.com/index.php?title=GetPipBoyMode | 2026-11-21 |
| GECK Wiki, TogglePipBoy | https://geckwiki.com/index.php?title=TogglePipBoy | 2026-11-21 |
| GECK Wiki, ToggleNthPipboyLight | https://geckwiki.com/index.php?title=ToggleNthPipboyLight | 2026-11-21 |
| GECK Wiki, PushUIQuestToTop | https://geckwiki.com/index.php?title=PushUIQuestToTop | 2026-11-21 |
| GECK Wiki, UpdateRepairMenu | https://geckwiki.com/index.php?title=UpdateRepairMenu | 2026-11-21 |
| GECK Wiki, ToggleLevelUpMenu | https://geckwiki.com/index.php?title=ToggleLevelUpMenu | 2026-11-21 |
| GECK Wiki, IsLevelUpMenuEnabled | https://geckwiki.com/index.php?title=IsLevelUpMenuEnabled | 2026-11-21 |
| GECK Wiki, IsMenuPaused | https://geckwiki.com/index.php?title=IsMenuPaused | 2026-11-21 |
| GECK Wiki, QueueCinematicText | https://geckwiki.com/index.php?title=QueueCinematicText | 2026-11-21 |
| GECK Wiki, QueueObjectiveText | https://geckwiki.com/index.php?title=QueueObjectiveText | 2026-11-21 |
| GECK Wiki, GetMessageIconPath | https://geckwiki.com/index.php?title=GetMessageIconPath | 2026-11-21 |
| GECK Wiki, SetMessageIconPath | https://geckwiki.com/index.php?title=SetMessageIconPath | 2026-11-21 |
| GECK Wiki, SetCustomReputationChangeIcon | https://geckwiki.com/index.php?title=SetCustomReputationChangeIcon | 2026-11-21 |
| GECK Wiki, HideItemBarterEx | https://geckwiki.com/index.php?title=HideItemBarterEx | 2026-11-21 |
| GECK Wiki, IsItemBarterHiddenEx | https://geckwiki.com/index.php?title=IsItemBarterHiddenEx | 2026-11-21 |

## Claims

**Terminal menus**

### C1

- claim: `GetTerminalMenuItemCount` takes terminal and returns how many menu entries it has. `AddTerminalMenuItem` takes terminal, adds one new empty entry and returns 1 or 0. `RemoveTerminalMenuItem` takes terminal and index and removes the entry at that index, returning 1 on success. `RefreshTerminalMenu`, short `rtm`, takes nothing and draws the terminal menu again when one is open.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTerminalMenuItemCount
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AddTerminalMenuItem (saved 2026-11-21), https://geckwiki.com/index.php?title=RemoveTerminalMenuItem (saved 2026-11-21), https://geckwiki.com/index.php?title=RefreshTerminalMenu (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `AddTerminalMenuItem` returns 1, `GetTerminalMenuItemCount` for that terminal is unchanged.

### C2

- claim: The entry functions name an entry by menuEntryID, which the examples start at 0. `GetTerminalMenuItemText` takes terminal, textID and menuEntryID, in that order, and returns a string; `SetTerminalMenuItemText` takes terminal, textID, menuEntryID and newText. textID 1 is the entry's own text and 2 its result text. `GetTerminalMenuItemNote` takes terminal and menuEntryID and returns the note tied to the entry; `SetTerminalMenuItemNote` takes terminal, menuEntryID and note. `GetTerminalMenuItemSubmenu` takes terminal and menuEntryID and returns the terminal set as the entry's submenu; `SetTerminalMenuItemSubmenu` takes terminal, menuEntryID and submenu.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTerminalMenuItemText
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetTerminalMenuItemText (saved 2026-11-21), https://geckwiki.com/index.php?title=GetTerminalMenuItemNote (saved 2026-11-21), https://geckwiki.com/index.php?title=SetTerminalMenuItemNote (saved 2026-11-21), https://geckwiki.com/index.php?title=GetTerminalMenuItemSubmenu (saved 2026-11-21), https://geckwiki.com/index.php?title=SetTerminalMenuItemSubmenu (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Text set with textID 2 is returned by `GetTerminalMenuItemText` with textID 1.

**Map**

### C3

- claim: `SetCustomMapMarker` takes X, Y and Z (floats) and puts the player's own map marker at that point of the interior cell or world space the player is in, as placing it on the Pip-Boy map does; it returns 1 on success. `ClearCustomMapMarker` takes nothing, removes that marker however it was placed and returns 1 on success. `GetCustomMapMarker` takes nothing and returns the marker's reference. `SetCustomMapMarkerIcon` takes markerReforList, a map marker reference or a form list of them, and iconPath (string), a path relative to the textures folder, and gives those markers that icon; the change lasts for the game session and is not stored in the save. It came from an older plugin for Fallout 3.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetCustomMapMarker
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ClearCustomMapMarker (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCustomMapMarker (saved 2026-11-21), https://geckwiki.com/index.php?title=SetCustomMapMarkerIcon (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A marker icon set with `SetCustomMapMarkerIcon` is still shown after the game was closed, started again and the save loaded.

### C4

- claim: `GetWorldSpaceMapTexture` takes a world space and returns the file path of its map texture as a string. `SetWorldSpaceMapTexture` takes a world space and filepath (string), a path relative to the textures folder.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWorldSpaceMapTexture
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWorldSpaceMapTexture (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetWorldSpaceMapTexture`, `GetWorldSpaceMapTexture` for that world space returns the old path.

**HUD and compass**

### C5

- claim: `SetHUDShudderPower` takes a power (float) and makes the HUD shake that strongly; `GetHUDShudderPower` returns the value as a float. Both are for scripts only and do not work from the script runner. `DisableMenuArrowKeys` takes nothing and stops the arrow keys from working in menus, while script functions that read keys still see the presses; `EnableMenuArrowKeys` undoes it. `TriggerScreenSplatterEx` takes splatterCount (integer), splatterDuration, sizeMultiplier and opacityMultiplier (floats), alphaTexture, colorTexture and flareTexture (strings) and fade (integer), draws textures over the player's view and returns 1 or 0. The alpha texture is an atlas holding every splatter shape, the colour texture an atlas of their colours, and the flare texture one image for the lens flare shown where a splatter blocks or blurs the view.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHUDShudderPower
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetHUDShudderPower (saved 2026-11-21), https://geckwiki.com/index.php?title=DisableMenuArrowKeys (saved 2026-11-21), https://geckwiki.com/index.php?title=EnableMenuArrowKeys (saved 2026-11-21), https://geckwiki.com/index.php?title=TriggerScreenSplatterEx (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: While arrow keys are disabled, a script's key check for an arrow key held in a menu reports it as not pressed.

### C6

- claim: `IsCompassHostile` is called on an actor and returns 1 when the actor is a hostile target of the compass, else 0. It can return 1 for an invisible actor even when the player lacks the perk effect that improves detection. `GetNearestCompassHostileDirection` takes skipInvisibleHostiles (0 or 1) and returns where the nearest hostile compass target is, in eight steps clockwise: 0 front, 1 front right, 2 right, 3 back right, 4 back, 5 back left, 6 left, 7 front left. The syntax line gives the result range as 0 to 8.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsCompassHostile
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNearestCompassHostileDirection (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With one hostile directly behind the player it returns 0.

### C7

- claim: `GetSystemColor` takes interfaceID (1 to 5) and returns that interface's colour as one number with red in bits 16 to 23, green in bits 8 to 15 and blue in bits 0 to 7. `GetSystemColorAlt` takes type (1 to 5) and three script variables rOut, gOut and bOut and writes the three channels into them. The ids are 1 main HUD, 2 alternate HUD, 3 terminal, 4 Pip-Boy, 5 main and pause menu. The first came from an older plugin for Fallout 3.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSystemColor
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetSystemColorAlt (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The blue channel that `GetSystemColorAlt` writes differs from the low eight bits of `GetSystemColor` for the same id.

**Pip-Boy and menus**

### C8

- claim: `GetPipBoyMode` takes nothing and returns 0 closed, 1 or 2 opening, 3 open, 4 or 5 closing. `TogglePipBoy` takes TabID (integer, optional) and opens the Pip-Boy, or closes it when open; with 1002 it opens on the inventory, 1003 on the statistics, 1023 on the data tab, and without an argument on the tab it was closed on. `ToggleNthPipboyLight` takes buttonID and onOrOff and switches the light of one Pip-Boy button: 0 statistics, 1 items, 2 data. `PushUIQuestToTop`, which also has a very long alias, takes a quest and moves it to the top of the Pip-Boy's quest list; it is for scripts only. `UpdateRepairMenu` takes nothing and refreshes the Pip-Boy's repair menu so that a changed repair skill shows.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPipBoyMode
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=TogglePipBoy (saved 2026-11-21), https://geckwiki.com/index.php?title=ToggleNthPipboyLight (saved 2026-11-21), https://geckwiki.com/index.php?title=PushUIQuestToTop (saved 2026-11-21), https://geckwiki.com/index.php?title=UpdateRepairMenu (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetPipBoyMode` returns 0 while the Pip-Boy is fully open.

### C9

- claim: `ToggleLevelUpMenu` takes disableOrEnable (0 or 1); with 0 the level-up menu no longer appears. Loading a save turns it on again, so a mod has to repeat the call after each load. It does not stop the menu when `AdvLevel`, `ShowLevelUpMenu`, `ShowPerkMenu` or `ShowSkillMenu` open it. `IsLevelUpMenuEnabled` returns 0 while the menu is turned off that way, else 1. `IsMenuPaused` takes a menu type (integer, optional) and is meant for a mod that keeps the game running in menus: it returns 0 unpaused, 1 paused, 2 unpaused with only menu-mode scripts running, for the given menu or the current one. Without that mod it returns 1 for every named menu, and with no menu named 1 only while the game is in menu mode. It may be a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleLevelUpMenu
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsLevelUpMenuEnabled (saved 2026-11-21), https://geckwiki.com/index.php?title=IsMenuPaused (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `ToggleLevelUpMenu 0` and a save load, `IsLevelUpMenuEnabled` returns 0.

**Messages and text**

### C10

- claim: `QueueCinematicText` takes title, subtitle and soundID (strings), then queuePriority, justification, titleFont and subtitleFont (integers), and shows large text that fades out, in the manner of the game's notice that a quest started. The page calls the later arguments optional without saying from which one. queuePriority is 0 add at the end of the queue, 1 add at the front, 2 clear the queue and show at once. justification is 0 left, 1 centre, 2 right. The font numbers are the font slots of the game's settings file. `QueueObjectiveText` takes text (string), isCompleted (0 or 1) and displayMultiple (0 or 1) and queues the text as a quest objective update; with isCompleted 1 it is shown as completed.
- tag: documented
- source: https://geckwiki.com/index.php?title=QueueCinematicText
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=QueueObjectiveText (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With queuePriority 1 the new text is shown after the ones already waiting.

### C11

- claim: `GetMessageIconPath` takes form and isFemale (0 or 1) and returns the path of the form's message icon, the small icon, as a string; for an armour the second argument has to say which of the two icons is meant. `SetMessageIconPath` takes newPath first, then form and isFemale. `SetCustomReputationChangeIcon` takes reputation, tier (1 to 4) and iconPath and replaces, for that reputation only, the icon of the message shown when the player's standing changes; it returns 1 on success. The tiers, named after the default pictures, are 1 in pain, 2 sad, 3 neutral, 4 very happy. The corner messages for reputation use the same icons: tier 2 for a loss and 4 for a gain.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMessageIconPath
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetMessageIconPath (saved 2026-11-21), https://geckwiki.com/index.php?title=SetCustomReputationChangeIcon (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A tier 2 icon set for one reputation also shows for another reputation.

**Barter**

### C12

- claim: `HideItemBarterEx` takes item (a base form), a hide switch (0 or 1), a side to keep visible (1 or 2, optional) and vendor (a reference, optional), and hides the item in the barter menu. Without the optional arguments the item is hidden from the whole menu. The side value 1 keeps it visible on the left, the player's side, and 2 on the right, the vendor's side. The page advises against naming a vendor unless needed. `IsItemBarterHiddenEx` takes the item and a reference and returns 0 not hidden on either side, 1 not hidden for the player, 2 not hidden for the vendor, 3 hidden on both sides. Both are for scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=HideItemBarterEx
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsItemBarterHiddenEx (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After hiding an item with side value 2, the item no longer appears in the vendor's column.

## Compatibility notes

This project's remarks, not claims of the pages. The compass direction result has eight documented values although the syntax line allows nine; a rebuild returns 0 to 7 until an observation shows a ninth.

## Open questions

- What does `GetNearestCompassHostileDirection` return when no hostile is on the compass?
- Does side value 2 of `HideItemBarterEx` hide the item in the player's column only? The page's example says it stops the player from selling, the note says the right side stays visible.
- Which arguments of `QueueCinematicText` may be left out, and what are the defaults?
