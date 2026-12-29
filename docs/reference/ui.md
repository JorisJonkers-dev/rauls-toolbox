# UI, menus, HUD, messages

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### ForceTerminalBack

Not described yet: known from the calls in the scripts of the games.

- **Name:** `forceTerminalBack` in Luau, `force_terminal_back` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://www.nexusmods.com/newvegas/mods/66347))

### GetActiveMenuMode

Returns the menu code of the topmost open menu, the one that receives the input.

- **Name:** `getActiveMenuMode` in Luau, `get_active_menu_mode` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `int`
- **Permission:** `ui.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetActiveMenuMode))

### GetCrosshairRef

Returns the reference under the crosshair, the one the activate control would act on, or 0 when nothing is in reach.

- **Name:** `getCrosshairRef` in Luau, `get_crosshair_ref` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetCrosshairRef))

### GetRefCount

Called on a reference. Returns how many items it stands for, for an inventory reference or for a stack that lies in the world.

- **Name:** `getRefCount` in Luau, `get_ref_count` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:** none
- **Returns:** `int`
- **Permission:** `inventory.read` and `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetRefCount))

### GetUIFloat

Returns the numeric value of a trait of a menu, or -999 when the path names no trait.

- **Name:** `getUIFloat` in Luau, `get_ui_float` in Python, Ruby and Rust
- **Parameters:**
  - `traitName` (`trait_name` in Python, Ruby and Rust): `text`
- **Returns:** `float`
- **Permission:** `ui.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetUIFloat))

### GetUIFloatAlt

Returns the numeric value of a trait of a menu, or -999 when the path names no trait. It replaces GetUIFloat since version 6.0.8.

- **Name:** `getUIFloatAlt` in Luau, `get_ui_float_alt` in Python, Ruby and Rust
- **Parameters:**
  - `traitName` (`trait_name` in Python, Ruby and Rust): `text`
- **Returns:** `float`
- **Permission:** `ui.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetUIFloatAlt))

### GetUIString

Returns the text of a trait of a menu, named by a path of menu, elements and trait.

- **Name:** `getUIString` in Luau, `get_ui_string` in Python, Ruby and Rust
- **Parameters:**
  - `componentPath` (`component_path` in Python, Ruby and Rust): `text`
- **Returns:** `text`
- **Permission:** `ui.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetUIString))

### MenuMode

Returns 1 while a menu is open, or with a menu code while that menu is open.

- **Name:** `menuMode` in Luau, `menu_mode` in Python, Ruby and Rust
- **Parameters:**
  - `MenuType` (`menuType` in Luau, `menu_type` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** `ui.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=MenuMode_(Function)))

### SetLocationSpecificLoadScreensOnly

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setLocationSpecificLoadScreensOnly` in Luau, `set_location_specific_load_screens_only` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetLocationSpecificLoadScreensOnly))

### SetRefCount

Called on a reference. Sets how many items the stack holds.

- **Name:** `setRefCount` in Luau, `set_ref_count` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:**
  - `NewCount` (`newCount` in Luau, `new_count` in Python, Ruby and Rust): `int`
- **Returns:** `nothing`
- **Permission:** `inventory.write` and `world.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetRefCount))

### SetUIFloat

Sets the numeric value of a trait of a menu.

- **Name:** `setUIFloat` in Luau, `set_ui_float` in Python, Ruby and Rust
- **Parameters:**
  - `traitName` (`trait_name` in Python, Ruby and Rust): `text`
  - `newValue` (`new_value` in Python, Ruby and Rust): `float`
- **Returns:** `nothing`
- **Permission:** `ui.show`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetUIFloat))

### SetUIFloatAlt

Sets the numeric value of a trait of a menu. Since version 6.2.5 it returns 1 when the change was made and 0 when not.

- **Name:** `setUIFloatAlt` in Luau, `set_ui_float_alt` in Python, Ruby and Rust
- **Parameters:**
  - `traitName` (`trait_name` in Python, Ruby and Rust): `text`
  - `newValue` (`new_value` in Python, Ruby and Rust): `float`
- **Returns:** `int`
- **Permission:** `ui.show`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetUIFloatAlt))

### SetUIString

Sets the text of a trait of a menu.

- **Name:** `setUIString` in Luau, `set_ui_string` in Python, Ruby and Rust
- **Parameters:**
  - `traitName` (`trait_name` in Python, Ruby and Rust): `text`
  - `newValue` (`new_value` in Python, Ruby and Rust): `text`
- **Returns:** `nothing`
- **Permission:** `ui.show`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetUIString))

### ShowAllMapMarkers

Not described yet: known from the calls in the scripts of the games.

- **Name:** `showAllMapMarkers` in Luau, `show_all_map_markers` in Python, Ruby and Rust
- **Parameters:**
  - `number_1` (`number1` in Luau): `int`
  - `number_2` (`number2` in Luau): `int`
  - `number_3` (`number3` in Luau): `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetMapMarkerTravel))

### ShowBarberMenu

Not described yet: known from the calls in the scripts of the games.

- **Name:** `showBarberMenu` in Luau, `show_barber_menu` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ShowBarberMenuEx))

### ShowMap

Not described yet: known from the calls in the scripts of the games.

- **Name:** `showMap` in Luau, `show_map` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number`: `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetMapMarkerTravel))

### ShowMessage

Shows a message of a plugin to the player. A value can stand in its text.

- **Name:** `showMessage` in Luau, `show_message` in Python, Ruby and Rust
- **Parameters:**
  - `message`: `form`, a message of a plugin (`message`)
  - `value`: `float`. It may be left out
- **Returns:** `nothing`
- **Permission:** `ui.show`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=Adding_an_Options_Menu))

### ShowPlasticSurgeonMenu

Not described yet: known from the calls in the scripts of the games.

- **Name:** `showPlasticSurgeonMenu` in Luau, `show_plastic_surgeon_menu` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ShowBarberMenuEx))

### ShowRaceMenu

Not described yet: known from the calls in the scripts of the games.

- **Name:** `showRaceMenu` in Luau, `show_race_menu` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=MenuMode_(Function)))

### ShowSleepWaitMenu

Not described yet: known from the calls in the scripts of the games.

- **Name:** `showSleepWaitMenu` in Luau, `show_sleep_wait_menu` in Python, Ruby and Rust
- **Parameters:**
  - `number_1` (`number1` in Luau): `int`
  - `number_2` (`number2` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://www.nexusmods.com/newvegas/mods/72541))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`AddTerminalMenuItem`](https://geckwiki.com/index.php?title=AddTerminalMenuItem): JohnnyGuitar NVSE
- [`AddTileFromTemplate`](https://geckwiki.com/index.php?title=AddTileFromTemplate): JIP LN NVSE, ButcherPete FOSE
- [`AddTraitToTile`](https://geckwiki.com/index.php?title=AddTraitToTile): CacheUI
- [`CacheUI`](https://geckwiki.com/index.php?title=CacheUI): CacheUI
- [`CacheUIAlt`](https://geckwiki.com/index.php?title=CacheUIAlt): CacheUI
- [`CacheUIDump`](https://geckwiki.com/index.php?title=CacheUIDump): CacheUI
- [`CacheUIDumpAlt`](https://geckwiki.com/index.php?title=CacheUIDumpAlt): CacheUI
- [`CacheUIErase`](https://geckwiki.com/index.php?title=CacheUIErase): CacheUI
- [`CacheUIEraseAlt`](https://geckwiki.com/index.php?title=CacheUIEraseAlt): CacheUI
- [`CacheUIFloat`](https://geckwiki.com/index.php?title=CacheUIFloat): CacheUI
- [`CacheUIFloatAlt`](https://geckwiki.com/index.php?title=CacheUIFloatAlt): CacheUI
- [`CacheUIGetFloat`](https://geckwiki.com/index.php?title=CacheUIGetFloat): CacheUI
- [`CacheUIGetFloatAlt`](https://geckwiki.com/index.php?title=CacheUIGetFloatAlt): CacheUI
- [`CacheUIGetString`](https://geckwiki.com/index.php?title=CacheUIGetString): CacheUI
- [`CacheUIGetStringAlt`](https://geckwiki.com/index.php?title=CacheUIGetStringAlt): CacheUI
- [`CacheUIGradual`](https://geckwiki.com/index.php?title=CacheUIGradual): CacheUI
- [`CacheUIGradualAlt`](https://geckwiki.com/index.php?title=CacheUIGradualAlt): CacheUI
- [`CacheUIGradualDelay`](https://geckwiki.com/index.php?title=CacheUIGradualDelay): CacheUI
- [`CacheUIGradualDelayAlt`](https://geckwiki.com/index.php?title=CacheUIGradualDelayAlt): CacheUI
- [`CacheUIMod`](https://geckwiki.com/index.php?title=CacheUIMod): CacheUI
- [`CacheUIModAlt`](https://geckwiki.com/index.php?title=CacheUIModAlt): CacheUI
- [`CacheUIRange`](https://geckwiki.com/index.php?title=CacheUIRange): CacheUI
- [`CacheUIRangeAlt`](https://geckwiki.com/index.php?title=CacheUIRangeAlt): CacheUI
- [`CacheUIRangeGradual`](https://geckwiki.com/index.php?title=CacheUIRangeGradual): CacheUI
- [`CacheUIRangeGradualAlt`](https://geckwiki.com/index.php?title=CacheUIRangeGradualAlt): CacheUI
- [`CacheUIRangeGradualDelay`](https://geckwiki.com/index.php?title=CacheUIRangeGradualDelay): CacheUI
- [`CacheUIRangeGradualDelayAlt`](https://geckwiki.com/index.php?title=CacheUIRangeGradualDelayAlt): CacheUI
- [`CacheUIRangeMod`](https://geckwiki.com/index.php?title=CacheUIRangeMod): CacheUI
- [`CacheUIRangeModAlt`](https://geckwiki.com/index.php?title=CacheUIRangeModAlt): CacheUI
- [`CacheUIString`](https://geckwiki.com/index.php?title=CacheUIString): CacheUI
- [`CacheUIStringAlt`](https://geckwiki.com/index.php?title=CacheUIStringAlt): CacheUI
- [`CacheUIStringReveal`](https://geckwiki.com/index.php?title=CacheUIStringReveal): CacheUI
- [`CacheUIStringRevealAlt`](https://geckwiki.com/index.php?title=CacheUIStringRevealAlt): CacheUI
- [`CaptureScreenshot`](https://geckwiki.com/index.php?title=CaptureScreenshot): SUP NVSE
- [`CaptureScreenshotAlt`](https://geckwiki.com/index.php?title=CaptureScreenshotAlt): SUP NVSE
- [`ClearCinematicTextQueue`](https://geckwiki.com/index.php?title=ClearCinematicTextQueue): ShowOff xNVSE
- [`ClearCustomMapMarker`](https://geckwiki.com/index.php?title=ClearCustomMapMarker): JohnnyGuitar NVSE
- [`ClearMessageQueue`](https://geckwiki.com/index.php?title=ClearMessageQueue): JIP LN NVSE, ButcherPete FOSE
- [`ClickMenuButton`](https://geckwiki.com/index.php?title=ClickMenuButton): JIP LN NVSE, Command Extender
- [`ClickMenuTile`](https://geckwiki.com/index.php?title=ClickMenuTile): JIP LN NVSE, Command Extender
- [`CloseActiveMenu`](https://geckwiki.com/index.php?title=CloseActiveMenu): JIP LN NVSE, Command Extender
- [`Con_CloseAllMenus`](https://geckwiki.com/index.php?title=Con_CloseAllMenus): xNVSE, FOSE
- [`Con_ToggleMenus`](https://geckwiki.com/index.php?title=Con_ToggleMenus): xNVSE
- [`DebugTextCreate`](https://geckwiki.com/index.php?title=DebugTextCreate): SUP NVSE
- [`DebugTextDestroy`](https://geckwiki.com/index.php?title=DebugTextDestroy): SUP NVSE
- [`DebugTextExists`](https://geckwiki.com/index.php?title=DebugTextExists): SUP NVSE
- [`DebugTextSetPos`](https://geckwiki.com/index.php?title=DebugTextSetPos): SUP NVSE
- [`DebugTextSetString`](https://geckwiki.com/index.php?title=DebugTextSetString): SUP NVSE
- [`DebugTextSetZoom`](https://geckwiki.com/index.php?title=DebugTextSetZoom): SUP NVSE
- [`DeleteScreenshot`](https://geckwiki.com/index.php?title=DeleteScreenshot): SUP NVSE
- [`DisableMenuArrowKeys`](https://geckwiki.com/index.php?title=DisableMenuArrowKeys): JohnnyGuitar NVSE
- [`DumpLoadOrder`](https://geckwiki.com/index.php?title=DumpLoadOrder): SUP NVSE
- [`DumpTileInfo`](https://geckwiki.com/index.php?title=DumpTileInfo): SUP NVSE
- [`DumpTileInfoAll`](https://geckwiki.com/index.php?title=DumpTileInfoAll): SUP NVSE
- [`DumpTileInfoToArray`](https://geckwiki.com/index.php?title=DumpTileInfoToArray): SUP NVSE
- [`EnableMenuArrowKeys`](https://geckwiki.com/index.php?title=EnableMenuArrowKeys): JohnnyGuitar NVSE
- [`GetActiveUIComponentFullName`](https://geckwiki.com/index.php?title=GetActiveUIComponentFullName): JIP LN NVSE
- [`GetActiveUIComponentID`](https://geckwiki.com/index.php?title=GetActiveUIComponentID): JIP LN NVSE
- [`GetActiveUIComponentName`](https://geckwiki.com/index.php?title=GetActiveUIComponentName): JIP LN NVSE
- [`GetBarterGoldAlt`](https://geckwiki.com/index.php?title=GetBarterGoldAlt): JIP LN NVSE
- [`GetBarterItems`](https://geckwiki.com/index.php?title=GetBarterItems): JIP LN NVSE
- [`GetBarterPriceMult`](https://geckwiki.com/index.php?title=GetBarterPriceMult): JIP LN NVSE
- [`GetCompassTargets`](https://geckwiki.com/index.php?title=GetCompassTargets): ShowOff xNVSE
- [`GetCursorPos`](https://geckwiki.com/index.php?title=GetCursorPos): JIP LN NVSE, Command Extender
- [`GetCursorTrait`](https://geckwiki.com/index.php?title=GetCursorTrait): SUP NVSE
- [`GetCustomMapMarker`](https://geckwiki.com/index.php?title=GetCustomMapMarker): JohnnyGuitar NVSE
- [`GetDefaultMessageTime`](https://geckwiki.com/index.php?title=GetDefaultMessageTime): JIP LN NVSE
- [`GetFontFile`](https://geckwiki.com/index.php?title=GetFontFile): JIP LN NVSE
- [`GetFontTrait`](https://geckwiki.com/index.php?title=GetFontTrait): SUP NVSE
- [`GetHUDShudderPower`](https://geckwiki.com/index.php?title=GetHUDShudderPower): JohnnyGuitar NVSE
- [`GetHUDVisibilityFlags`](https://geckwiki.com/index.php?title=GetHUDVisibilityFlags): SUP NVSE
- [`GetHUDVisibilityOverride`](https://geckwiki.com/index.php?title=GetHUDVisibilityOverride): JohnnyGuitar NVSE
- [`GetLoadScreenTexture`](https://geckwiki.com/index.php?title=GetLoadScreenTexture): JIP LN NVSE
- [`GetLoadScreenType`](https://geckwiki.com/index.php?title=GetLoadScreenType): JIP LN NVSE
- [`GetLoadScreenTypeTextRGB`](https://geckwiki.com/index.php?title=GetLoadScreenTypeTextRGB): JIP LN NVSE
- [`GetMCMFloat`](https://geckwiki.com/index.php?title=GetMCMFloat): The Mod Configuration Menu
- [`GetMCMListWidth`](https://geckwiki.com/index.php?title=GetMCMListWidth): The Mod Configuration Menu
- [`GetMenuItemFilter`](https://geckwiki.com/index.php?title=GetMenuItemFilter): JIP LN NVSE, ButcherPete FOSE
- [`GetMenuItemListRefs`](https://geckwiki.com/index.php?title=GetMenuItemListRefs): JIP LN NVSE
- [`GetMenuTargetRef`](https://geckwiki.com/index.php?title=GetMenuTargetRef): JIP LN NVSE
- [`GetMessageDisabled`](https://geckwiki.com/index.php?title=GetMessageDisabled): JIP LN NVSE
- [`GetMessageFlags`](https://geckwiki.com/index.php?title=GetMessageFlags): JIP LN NVSE, ButcherPete FOSE
- [`GetMessageIconPath`](https://geckwiki.com/index.php?title=GetMessageIconPath): JohnnyGuitar NVSE
- [`GetModINISetting`](https://geckwiki.com/index.php?title=GetModINISetting): The Mod Configuration Menu
- [`GetMouseMovement`](https://geckwiki.com/index.php?title=GetMouseMovement): SUP NVSE
- [`GetMousePosition`](https://geckwiki.com/index.php?title=GetMousePosition): SUP NVSE
- [`GetMouseWheelMovement`](https://geckwiki.com/index.php?title=GetMouseWheelMovement): SUP NVSE
- [`GetNearestCompassHostileDirection`](https://geckwiki.com/index.php?title=GetNearestCompassHostileDirection): JohnnyGuitar NVSE
- [`GetNumQueuedCornerMessages`](https://geckwiki.com/index.php?title=GetNumQueuedCornerMessages): ShowOff xNVSE
- [`GetPipBoyMode`](https://geckwiki.com/index.php?title=GetPipBoyMode): JohnnyGuitar NVSE, ButcherPete FOSE
- [`GetRecipeMenuCategory`](https://geckwiki.com/index.php?title=GetRecipeMenuCategory): JIP LN NVSE
- [`GetRecipeMenuSelection`](https://geckwiki.com/index.php?title=GetRecipeMenuSelection): JIP LN NVSE
- [`GetScreenTrait`](https://geckwiki.com/index.php?title=GetScreenTrait): SUP NVSE
- [`GetSelectedItemRef`](https://geckwiki.com/index.php?title=GetSelectedItemRef): JIP LN NVSE
- [`GetStringUIDimensions`](https://geckwiki.com/index.php?title=GetStringUIDimensions): JIP LN NVSE
- [`GetSystemColor`](https://geckwiki.com/index.php?title=GetSystemColor): JohnnyGuitar NVSE, ButcherPete FOSE
- [`GetSystemColorAlt`](https://geckwiki.com/index.php?title=GetSystemColorAlt): JohnnyGuitar NVSE
- [`GetTerminalMenuItemCount`](https://geckwiki.com/index.php?title=GetTerminalMenuItemCount): JohnnyGuitar NVSE
- [`GetTerminalMenuItemNote`](https://geckwiki.com/index.php?title=GetTerminalMenuItemNote): JohnnyGuitar NVSE
- [`GetTerminalMenuItemSubmenu`](https://geckwiki.com/index.php?title=GetTerminalMenuItemSubmenu): JohnnyGuitar NVSE
- [`GetTerminalMenuItemText`](https://geckwiki.com/index.php?title=GetTerminalMenuItemText): JohnnyGuitar NVSE
- [`GetUIElementType`](https://geckwiki.com/index.php?title=GetUIElementType): SUP NVSE
- [`GetUIFloatGradualActiveForTile`](https://geckwiki.com/index.php?title=GetUIFloatGradualActiveForTile): SUP NVSE
- [`GetUIFloatGradualActiveForTileTrait`](https://geckwiki.com/index.php?title=GetUIFloatGradualActiveForTileTrait): SUP NVSE
- [`GetUIFloatGradualMode`](https://geckwiki.com/index.php?title=GetUIFloatGradualMode): SUP NVSE
- [`GetUIFloatGradualTimer`](https://geckwiki.com/index.php?title=GetUIFloatGradualTimer): SUP NVSE
- [`GetUIFloatInherited`](https://geckwiki.com/index.php?title=GetUIFloatInherited): xNVSE
- [`GetUIValueType`](https://geckwiki.com/index.php?title=GetUIValueType): SUP NVSE
- [`GetWorldSpaceMapTexture`](https://geckwiki.com/index.php?title=GetWorldSpaceMapTexture): JohnnyGuitar NVSE
- [`HideItemBarterEx`](https://geckwiki.com/index.php?title=HideItemBarterEx): JohnnyGuitar NVSE
- [`HudBarCreate`](https://geckwiki.com/index.php?title=HudBarCreate): SUP NVSE
- [`HudBarDestroy`](https://geckwiki.com/index.php?title=HudBarDestroy): SUP NVSE
- [`HudBarDestroyAllBars`](https://geckwiki.com/index.php?title=HudBarDestroyAllBars): SUP NVSE
- [`HudBarGetAllBars`](https://geckwiki.com/index.php?title=HudBarGetAllBars): SUP NVSE
- [`HudBarGetBarTrait`](https://geckwiki.com/index.php?title=HudBarGetBarTrait): SUP NVSE
- [`HudBarGetDebugInfo`](https://geckwiki.com/index.php?title=HudBarGetDebugInfo): SUP NVSE
- [`HudBarGetDebugInfoAll`](https://geckwiki.com/index.php?title=HudBarGetDebugInfoAll): SUP NVSE
- [`HudBarGetElementUIPath`](https://geckwiki.com/index.php?title=HudBarGetElementUIPath): SUP NVSE
- [`HudBarGetVisible`](https://geckwiki.com/index.php?title=HudBarGetVisible): SUP NVSE
- [`HudBarSetAlpha`](https://geckwiki.com/index.php?title=HudBarSetAlpha): SUP NVSE
- [`HudBarSetAutoPos`](https://geckwiki.com/index.php?title=HudBarSetAutoPos): SUP NVSE
- [`HudBarSetBarTrait`](https://geckwiki.com/index.php?title=HudBarSetBarTrait): SUP NVSE
- [`HudBarSetColor`](https://geckwiki.com/index.php?title=HudBarSetColor): SUP NVSE
- [`HudBarSetDepth`](https://geckwiki.com/index.php?title=HudBarSetDepth): SUP NVSE
- [`HudBarSetFormList`](https://geckwiki.com/index.php?title=HudBarSetFormList): SUP NVSE
- [`HudBarSetIndent`](https://geckwiki.com/index.php?title=HudBarSetIndent): SUP NVSE
- [`HudBarSetItem`](https://geckwiki.com/index.php?title=HudBarSetItem): SUP NVSE
- [`HudBarSetMeterTrait`](https://geckwiki.com/index.php?title=HudBarSetMeterTrait): SUP NVSE
- [`HudBarSetPos`](https://geckwiki.com/index.php?title=HudBarSetPos): SUP NVSE
- [`HudBarSetRotation`](https://geckwiki.com/index.php?title=HudBarSetRotation): SUP NVSE
- [`HudBarSetSize`](https://geckwiki.com/index.php?title=HudBarSetSize): SUP NVSE
- [`HudBarSetSizeAlt`](https://geckwiki.com/index.php?title=HudBarSetSizeAlt): SUP NVSE
- [`HudBarSetSystemColor`](https://geckwiki.com/index.php?title=HudBarSetSystemColor): SUP NVSE
- [`HudBarSetTextString`](https://geckwiki.com/index.php?title=HudBarSetTextString): SUP NVSE
- [`HudBarSetTextTrait`](https://geckwiki.com/index.php?title=HudBarSetTextTrait): SUP NVSE
- [`HudBarSetTexture`](https://geckwiki.com/index.php?title=HudBarSetTexture): SUP NVSE
- [`HudBarSetValueFloat`](https://geckwiki.com/index.php?title=HudBarSetValueFloat): SUP NVSE
- [`HudBarSetValueMax`](https://geckwiki.com/index.php?title=HudBarSetValueMax): SUP NVSE
- [`HudBarSetValuePercentage`](https://geckwiki.com/index.php?title=HudBarSetValuePercentage): SUP NVSE
- [`HudBarSetValueScriptVar`](https://geckwiki.com/index.php?title=HudBarSetValueScriptVar): SUP NVSE
- [`HudBarSetValueUDF`](https://geckwiki.com/index.php?title=HudBarSetValueUDF): SUP NVSE
- [`HudBarSetVisible`](https://geckwiki.com/index.php?title=HudBarSetVisible): SUP NVSE
- [`HudBarSetZoom`](https://geckwiki.com/index.php?title=HudBarSetZoom): SUP NVSE
- [`HudBarShowBar`](https://geckwiki.com/index.php?title=HudBarShowBar): SUP NVSE
- [`InjectUIComponent`](https://geckwiki.com/index.php?title=InjectUIComponent): JIP LN NVSE, Command Extender
- [`InjectUIXML`](https://geckwiki.com/index.php?title=InjectUIXML): JIP LN NVSE, Command Extender
- [`IsCompassHostile`](https://geckwiki.com/index.php?title=IsCompassHostile): JohnnyGuitar NVSE
- [`IsComponentLoaded`](https://geckwiki.com/index.php?title=IsComponentLoaded): JIP LN NVSE, Command Extender
- [`IsInCharGen`](https://geckwiki.com/index.php?title=IsInCharGen): JIP LN NVSE
- [`IsItemBarterHiddenEx`](https://geckwiki.com/index.php?title=IsItemBarterHiddenEx): JohnnyGuitar NVSE
- [`IsLevelUpMenuEnabled`](https://geckwiki.com/index.php?title=IsLevelUpMenuEnabled): JohnnyGuitar NVSE, Command Extender
- [`IsMenuPaused`](https://geckwiki.com/index.php?title=IsMenuPaused): JohnnyGuitar NVSE
- [`MessageBoxExAlt`](https://geckwiki.com/index.php?title=MessageBoxExAlt): JIP LN NVSE
- [`MessageExAlt`](https://geckwiki.com/index.php?title=MessageExAlt): JIP LN NVSE, ButcherPete FOSE
- [`ModUIFloat`](https://geckwiki.com/index.php?title=ModUIFloat): xNVSE
- [`PlaceAtReticleAlt`](https://geckwiki.com/index.php?title=PlaceAtReticleAlt): ShowOff xNVSE
- [`PushUIQuestToTop`](https://geckwiki.com/index.php?title=PushUIQuestToTop): JohnnyGuitar NVSE
- [`QueueCinematicText`](https://geckwiki.com/index.php?title=QueueCinematicText): JohnnyGuitar NVSE
- [`QueueObjectiveText`](https://geckwiki.com/index.php?title=QueueObjectiveText): JohnnyGuitar NVSE
- [`RefreshItemsList`](https://geckwiki.com/index.php?title=RefreshItemsList): JIP LN NVSE, Command Extender
- [`RefreshTerminalMenu`](https://geckwiki.com/index.php?title=RefreshTerminalMenu): JohnnyGuitar NVSE
- [`RemoveTerminalMenuItem`](https://geckwiki.com/index.php?title=RemoveTerminalMenuItem): JohnnyGuitar NVSE
- [`RemoveTileScript`](https://geckwiki.com/index.php?title=RemoveTileScript): CacheUI
- [`SetBarterPriceMult`](https://geckwiki.com/index.php?title=SetBarterPriceMult): JIP LN NVSE
- [`SetCursorPos`](https://geckwiki.com/index.php?title=SetCursorPos): JIP LN NVSE, Command Extender
- [`SetCursorTrait`](https://geckwiki.com/index.php?title=SetCursorTrait): SUP NVSE
- [`SetCursorTraitGradual`](https://geckwiki.com/index.php?title=SetCursorTraitGradual): SUP NVSE
- [`SetCustomMapMarker`](https://geckwiki.com/index.php?title=SetCustomMapMarker): JohnnyGuitar NVSE
- [`SetCustomMapMarkerIcon`](https://geckwiki.com/index.php?title=SetCustomMapMarkerIcon): JohnnyGuitar NVSE, ButcherPete FOSE
- [`SetCustomReputationChangeIcon`](https://geckwiki.com/index.php?title=SetCustomReputationChangeIcon): JohnnyGuitar NVSE
- [`SetDefaultMessageTime`](https://geckwiki.com/index.php?title=SetDefaultMessageTime): JIP LN NVSE
- [`SetFontFile`](https://geckwiki.com/index.php?title=SetFontFile): JIP LN NVSE
- [`SetFOVRatio`](https://geckwiki.com/index.php?title=SetFOVRatio): CacheUI
- [`SetHUDShudderPower`](https://geckwiki.com/index.php?title=SetHUDShudderPower): JohnnyGuitar NVSE
- [`SetHUDVisibilityFlags`](https://geckwiki.com/index.php?title=SetHUDVisibilityFlags): SUP NVSE
- [`SetHUDVisibilityOverride`](https://geckwiki.com/index.php?title=SetHUDVisibilityOverride): JohnnyGuitar NVSE
- [`SetLevelUpMenuCanExitEarly`](https://geckwiki.com/index.php?title=SetLevelUpMenuCanExitEarly): ShowOff xNVSE
- [`SetLoadScreenTexture`](https://geckwiki.com/index.php?title=SetLoadScreenTexture): JIP LN NVSE
- [`SetLoadScreenType`](https://geckwiki.com/index.php?title=SetLoadScreenType): JIP LN NVSE
- [`SetLoadScreenTypeTextRGB`](https://geckwiki.com/index.php?title=SetLoadScreenTypeTextRGB): JIP LN NVSE
- [`SetMCMFloat`](https://geckwiki.com/index.php?title=SetMCMFloat): The Mod Configuration Menu
- [`SetMCMFloatMass`](https://geckwiki.com/index.php?title=SetMCMFloatMass): The Mod Configuration Menu
- [`SetMCMModList`](https://geckwiki.com/index.php?title=SetMCMModList): The Mod Configuration Menu
- [`SetMCMString`](https://geckwiki.com/index.php?title=SetMCMString): The Mod Configuration Menu
- [`SetMCMStringMass`](https://geckwiki.com/index.php?title=SetMCMStringMass): The Mod Configuration Menu
- [`SetMessageDisabled`](https://geckwiki.com/index.php?title=SetMessageDisabled): JIP LN NVSE
- [`SetMessageDisplayTime`](https://geckwiki.com/index.php?title=SetMessageDisplayTime): JIP LN NVSE, ButcherPete FOSE
- [`SetMessageFlags`](https://geckwiki.com/index.php?title=SetMessageFlags): JIP LN NVSE, ButcherPete FOSE
- [`SetMessageIconPath`](https://geckwiki.com/index.php?title=SetMessageIconPath): JohnnyGuitar NVSE
- [`SetModINISetting`](https://geckwiki.com/index.php?title=SetModINISetting): The Mod Configuration Menu
- [`SetOnMenuClickEventHandler`](https://geckwiki.com/index.php?title=SetOnMenuClickEventHandler): JIP LN NVSE
- [`SetOnMenuCloseEventHandler`](https://geckwiki.com/index.php?title=SetOnMenuCloseEventHandler): JIP LN NVSE
- [`SetOnMenuOpenEventHandler`](https://geckwiki.com/index.php?title=SetOnMenuOpenEventHandler): JIP LN NVSE
- [`SetOnMouseoverChangeEventHandler`](https://geckwiki.com/index.php?title=SetOnMouseoverChangeEventHandler): JIP LN NVSE
- [`SetSystemColor`](https://geckwiki.com/index.php?title=SetSystemColor): JIP LN NVSE, ButcherPete FOSE
- [`SetTerminalMenuItemNote`](https://geckwiki.com/index.php?title=SetTerminalMenuItemNote): JohnnyGuitar NVSE
- [`SetTerminalMenuItemSubmenu`](https://geckwiki.com/index.php?title=SetTerminalMenuItemSubmenu): JohnnyGuitar NVSE
- [`SetTerminalMenuItemText`](https://geckwiki.com/index.php?title=SetTerminalMenuItemText): JohnnyGuitar NVSE
- [`SetTerminalUIModel`](https://geckwiki.com/index.php?title=SetTerminalUIModel): JIP LN NVSE, ButcherPete FOSE
- [`SetTextInputExtendedProps`](https://geckwiki.com/index.php?title=SetTextInputExtendedProps): JIP LN NVSE
- [`SetTextInputString`](https://geckwiki.com/index.php?title=SetTextInputString): JIP LN NVSE
- [`SetTileScript`](https://geckwiki.com/index.php?title=SetTileScript): CacheUI
- [`SetUIAlphaMap`](https://geckwiki.com/index.php?title=SetUIAlphaMap): itr-nvse
- [`SetUIFloatGradual`](https://geckwiki.com/index.php?title=SetUIFloatGradual): JIP LN NVSE, ButcherPete FOSE
- [`SetUIFloatMultiple`](https://geckwiki.com/index.php?title=SetUIFloatMultiple): SUP NVSE
- [`SetUIStringAlt`](https://geckwiki.com/index.php?title=SetUIStringAlt): xNVSE
- [`SetUIStringEx`](https://geckwiki.com/index.php?title=SetUIStringEx): xNVSE, FOSE
- [`SetUIStringReveal`](https://geckwiki.com/index.php?title=SetUIStringReveal): CacheUI
- [`SetUITexOffset`](https://geckwiki.com/index.php?title=SetUITexOffset): itr-nvse
- [`SetUITypewriter`](https://geckwiki.com/index.php?title=SetUITypewriter): CacheUI
- [`ShowLevelUpMenu`](https://geckwiki.com/index.php?title=ShowLevelUpMenu): xNVSE, Command Extender
- [`ShowPauseMenu`](https://geckwiki.com/index.php?title=ShowPauseMenu): ShowOff xNVSE
- [`ShowQuantityMenu`](https://geckwiki.com/index.php?title=ShowQuantityMenu): JIP LN NVSE
- [`ShowTextInputMenu`](https://geckwiki.com/index.php?title=ShowTextInputMenu): JIP LN NVSE
- [`ToggleCraftingMessages`](https://geckwiki.com/index.php?title=ToggleCraftingMessages): JIP LN NVSE
- [`ToggleHUDCursor`](https://geckwiki.com/index.php?title=ToggleHUDCursor): JIP LN NVSE
- [`ToggleLevelUpMenu`](https://geckwiki.com/index.php?title=ToggleLevelUpMenu): JohnnyGuitar NVSE, Command Extender
- [`ToggleNthPipboyLight`](https://geckwiki.com/index.php?title=ToggleNthPipboyLight): JohnnyGuitar NVSE
- [`TogglePipBoy`](https://geckwiki.com/index.php?title=TogglePipBoy): JohnnyGuitar NVSE, Command Extender
- [`TogglePipBoyLight`](https://geckwiki.com/index.php?title=TogglePipBoyLight): JIP LN NVSE
- [`TriggerScreenSplatterEx`](https://geckwiki.com/index.php?title=TriggerScreenSplatterEx): JohnnyGuitar NVSE
- [`UnloadUIComponent`](https://geckwiki.com/index.php?title=UnloadUIComponent): JIP LN NVSE, Command Extender
- [`UnwatchTileValue`](https://geckwiki.com/index.php?title=UnwatchTileValue): itr-nvse
- [`UpdateCrosshairPrompt`](https://geckwiki.com/index.php?title=UpdateCrosshairPrompt): JohnnyGuitar NVSE
- [`UpdateRepairMenu`](https://geckwiki.com/index.php?title=UpdateRepairMenu): JohnnyGuitar NVSE
- [`WatchTileValue`](https://geckwiki.com/index.php?title=WatchTileValue): itr-nvse
- `WhichServiceMenu`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
