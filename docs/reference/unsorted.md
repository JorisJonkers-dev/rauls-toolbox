# Not sorted on the wiki

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### AddRegionWeather

Adds a weather to a region with a chance from 0 to 100 and perhaps a global. The example leaves the global out.

- **Name:** `addRegionWeather` in Luau, `add_region_weather` in Python, Ruby and Rust
- **Parameters:**
  - `region`: `form`, a region of a worldspace (`region`)
  - `weather`: `form`, a weather (`weather`)
  - `chance`: `int`
  - `global` (`global_` in Python): `form`, a global variable (`global`). It may be left out
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=AddRegionWeather))

### ExitGame

Plays the credits and goes back to the main menu.

- **Name:** `exitGame` in Luau, `exit_game` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ExitGame))

### GetBaseObject

Called on a reference. Returns its base form. For an actor made from a base form that takes its data from a levelled list, that is a form made at run time.

- **Name:** `getBaseObject` in Luau, `get_base_object` in Python, Ruby and Rust
- **Other old names:** `gbo`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetBaseObject))

### GetEquippedObject

Called on an actor. Returns the base form of the item worn in an equipment slot, or 0 when the slot is empty.

- **Name:** `getEquippedObject` in Luau, `get_equipped_object` in Python, Ruby and Rust
- **Other old names:** `GetEqObj`
- **Called on:** somebody in the world (`actor`)
- **Parameters:**
  - `SlotID` (`slotID` in Luau, `slot_id` in Python, Ruby and Rust): `int`
- **Returns:** `form`
- **Permission:** `actors.read` and `inventory.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetEquippedObject))

### GetEquippedWeapon

Called on an actor. Returns the base form of its equipped weapon, and the form of the bare fists when no weapon is equipped. Added in version 1.50.

- **Name:** `getEquippedWeapon` in Luau, `get_equipped_weapon` in Python, Ruby and Rust
- **Called on:** somebody in the world (`actor`)
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `actors.read` and `inventory.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** ShowOff xNVSE ([page](https://geckwiki.com/index.php?title=GetEquippedWeapon))

### GetEquippedWeaponRef

Called on an actor. Returns its equipped weapon as an inventory reference, or 0 when no weapon is equipped. Added in version 1.50.

- **Name:** `getEquippedWeaponRef` in Luau, `get_equipped_weapon_ref` in Python, Ruby and Rust
- **Called on:** somebody in the world (`actor`)
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `actors.read` and `inventory.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** ShowOff xNVSE ([page](https://geckwiki.com/index.php?title=GetEquippedWeaponRef))

### GetFirstRef

Starts a scan of the references in the cell of the player and returns the first one, or 0 when there is none. The optional arguments keep one type of form, widen the scan to the cells around, and include items that were taken.

- **Name:** `getFirstRef` in Luau, `get_first_ref` in Python, Ruby and Rust
- **Parameters:**
  - `FormTypeID` (`formTypeID` in Luau, `form_type_id` in Python, Ruby and Rust): `int`. It may be left out
  - `CellDepth` (`cellDepth` in Luau, `cell_depth` in Python, Ruby and Rust): `int`. It may be left out
  - `IncludeTakenRefs` (`includeTakenRefs` in Luau, `include_taken_refs` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetFirstRef))

### GetGameDaysPassed

Counts how many days of the game went by after a date of the calendar, or after the first day of the game when no date is given.

- **Name:** `getGameDaysPassed` in Luau, `get_game_days_passed` in Python, Ruby and Rust
- **Parameters:**
  - `year`: `int`. It may be left out
  - `month`: `int`. It may be left out
  - `day`: `int`. It may be left out
- **Returns:** `float`
- **Permission:** `time.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetGameDaysPassed))

### GetGameLoaded

Returns 1 once in each script after every load of a save, and 0 after that.

- **Name:** `getGameLoaded` in Luau, `get_game_loaded` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetGameLoaded))

### GetGameRestarted

Returns 1 once in each script in every run of the game program, and 0 after that.

- **Name:** `getGameRestarted` in Luau, `get_game_restarted` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetGameRestarted))

### GetLocalRefIndex

Returns the part of an id that is local to its plugin, without the load-order place: of the given form, or of the reference the function is called on.

- **Name:** `getLocalRefIndex` in Luau, `get_local_ref_index` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `Target` is given
- **Parameters:**
  - `Target` (`target` in every language): `form`. It may be left out
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetLocalRefIndex))

### GetMoonPhase

Returns the phase of the moon, from 0 to 7. The first is the full moon.

- **Name:** `getMoonPhase` in Luau, `get_moon_phase` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `int`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=GetMoonPhase))

### GetNextRef

Returns the next reference of the scan that GetFirstRef or GetFirstRefInCell began, or 0 when none is left.

- **Name:** `getNextRef` in Luau, `get_next_ref` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetNextRef))

### GetWeaponAmmo

Returns what a weapon is loaded with, an ammunition form or a form list of them: for the given base form, or for the reference the function is called on.

- **Name:** `getWeaponAmmo` in Luau, `get_weapon_ammo` in Python, Ruby and Rust
- **Other old names:** `GetAmmo`
- **Called on:** a weapon (`weapon`), or on nothing when `weapon` is given
- **Parameters:**
  - `weapon`: `form`, a weapon (`weapon`). It may be left out
- **Returns:** `form`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetWeaponAmmo))

### IsPlayable

Returns 1 when a form has the playable flag: the given form, or the reference the function is called on.

- **Name:** `isPlayable` in Luau, `is_playable` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `ToCheck` is given
- **Parameters:**
  - `ToCheck` (`toCheck` in Luau, `to_check` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsPlayable))

### SetGameHour

Sets the hour of the day. A number above 24 also moves the time forward by whole days.

- **Name:** `setGameHour` in Luau, `set_game_hour` in Python, Ruby and Rust
- **Parameters:**
  - `gameHour` (`game_hour` in Python, Ruby and Rust): `float`
- **Returns:** `nothing`
- **Permission:** `time.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetGameHour))

### TempCloneForm

Makes a new base form that copies a base form, the given one or that of the reference the function is called on, and returns it.

- **Name:** `tempCloneForm` in Luau, `temp_clone_form` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `ToClone` is given
- **Parameters:**
  - `ToClone` (`toClone` in Luau, `to_clone` in Python, Ruby and Rust): `form`. It may be left out
  - `indexToCallingScript` (`index_to_calling_script` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=TempCloneForm))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`AddAnimation`](https://geckwiki.com/index.php?title=AddAnimation): xNVSE
- [`AddConditionFormOne`](https://geckwiki.com/index.php?title=AddConditionFormOne): 1111 NVSE
- [`AddConditionFormThree`](https://geckwiki.com/index.php?title=AddConditionFormThree): 1111 NVSE
- [`AddConditionFormTwo`](https://geckwiki.com/index.php?title=AddConditionFormTwo): 1111 NVSE
- [`AddRaceEye`](https://geckwiki.com/index.php?title=AddRaceEye): itr-nvse
- [`AllocatePlayer`](https://geckwiki.com/index.php?title=AllocatePlayer): SUP NVSE
- [`Ar_Cat`](https://geckwiki.com/index.php?title=Ar_Cat): JIP LN NVSE
- [`ArmQueuedConsoleCommand`](https://geckwiki.com/index.php?title=ArmQueuedConsoleCommand): Vheyes-nvse
- [`Break`](https://geckwiki.com/index.php?title=Break): xNVSE
- [`CallAfterFrames`](https://geckwiki.com/index.php?title=CallAfterFrames): xNVSE
- [`CallAfterSeconds`](https://geckwiki.com/index.php?title=CallAfterSeconds): xNVSE
- [`CallForSeconds`](https://geckwiki.com/index.php?title=CallForSeconds): xNVSE
- [`CallFunctionNextFrame`](https://geckwiki.com/index.php?title=CallFunctionNextFrame): SUP NVSE
- [`CallPerMobileObject`](https://geckwiki.com/index.php?title=CallPerMobileObject): JohnnyGuitar NVSE
- [`CallPerMobileObjectEx`](https://geckwiki.com/index.php?title=CallPerMobileObjectEx): JohnnyGuitar NVSE
- [`CallPerRef`](https://geckwiki.com/index.php?title=CallPerRef): JohnnyGuitar NVSE
- [`CallPerRefEx`](https://geckwiki.com/index.php?title=CallPerRefEx): JohnnyGuitar NVSE
- [`CallWhen`](https://geckwiki.com/index.php?title=CallWhen): xNVSE
- [`CallWhile`](https://geckwiki.com/index.php?title=CallWhile): xNVSE
- [`CallWhilePerSeconds`](https://geckwiki.com/index.php?title=CallWhilePerSeconds): xNVSE
- [`CanPathToRef`](https://geckwiki.com/index.php?title=CanPathToRef): itr-nvse
- [`ClearDeadActors`](https://geckwiki.com/index.php?title=ClearDeadActors): JIP LN NVSE
- [`ClearEyeMesh`](https://geckwiki.com/index.php?title=ClearEyeMesh): itr-nvse
- [`ClearJIPSavedData`](https://geckwiki.com/index.php?title=ClearJIPSavedData): JIP LN NVSE
- [`ClearRaceEyes`](https://geckwiki.com/index.php?title=ClearRaceEyes): itr-nvse
- [`Con_LoadGame`](https://geckwiki.com/index.php?title=Con_LoadGame): xNVSE, FOSE
- [`Con_QuitGame`](https://geckwiki.com/index.php?title=Con_QuitGame): xNVSE, FOSE
- [`Con_Save`](https://geckwiki.com/index.php?title=Con_Save): xNVSE, FOSE
- [`Con_SetUFOCamSpeedMult`](https://geckwiki.com/index.php?title=Con_SetUFOCamSpeedMult): xNVSE
- [`Con_TCL`](https://geckwiki.com/index.php?title=Con_TCL): xNVSE
- [`Con_TFC`](https://geckwiki.com/index.php?title=Con_TFC): xNVSE
- [`Con_TFIK`](https://geckwiki.com/index.php?title=Con_TFIK): xNVSE
- [`Console`](https://geckwiki.com/index.php?title=Console): JIP LN NVSE
- [`Continue`](https://geckwiki.com/index.php?title=Continue): xNVSE
- [`CreateAnonymousDetectionSoundAt`](https://geckwiki.com/index.php?title=CreateAnonymousDetectionSoundAt): itr-nvse
- [`CreateDetectionSoundAt`](https://geckwiki.com/index.php?title=CreateDetectionSoundAt): itr-nvse
- [`CreateFormInstance`](https://geckwiki.com/index.php?title=CreateFormInstance): ppNVSE
- [`CUICreateQueue`](https://geckwiki.com/index.php?title=CUICreateQueue): CacheUI
- [`CUIGetQueue`](https://geckwiki.com/index.php?title=CUIGetQueue): CacheUI
- [`CUIGetQueueSize`](https://geckwiki.com/index.php?title=CUIGetQueueSize): CacheUI
- [`CUIQueueCycle`](https://geckwiki.com/index.php?title=CUIQueueCycle): CacheUI
- [`CUIQueueFloat`](https://geckwiki.com/index.php?title=CUIQueueFloat): CacheUI
- [`DeactivateAllHighlightsAlt`](https://geckwiki.com/index.php?title=DeactivateAllHighlightsAlt): JohnnyGuitar NVSE
- [`DelAnimation`](https://geckwiki.com/index.php?title=DelAnimation): xNVSE
- [`DelAnimations`](https://geckwiki.com/index.php?title=DelAnimations): xNVSE
- [`DeleteConditionFormOne`](https://geckwiki.com/index.php?title=DeleteConditionFormOne): 1111 NVSE
- [`DeleteConditionFormThree`](https://geckwiki.com/index.php?title=DeleteConditionFormThree): 1111 NVSE
- [`DeleteConditionFormTwo`](https://geckwiki.com/index.php?title=DeleteConditionFormTwo): 1111 NVSE
- [`DisableAlt`](https://geckwiki.com/index.php?title=DisableAlt): ShowOff xNVSE, ButcherPete FOSE
- [`DisableMuzzleFlashLights`](https://geckwiki.com/index.php?title=DisableMuzzleFlashLights): JohnnyGuitar NVSE
- [`DisableNavMeshAlt`](https://geckwiki.com/index.php?title=DisableNavMeshAlt): JIP LN NVSE, Command Extender
- [`DumpCommandWikiDoc`](https://geckwiki.com/index.php?title=DumpCommandWikiDoc): xNVSE
- [`EnableAlt`](https://geckwiki.com/index.php?title=EnableAlt): ShowOff xNVSE, ButcherPete FOSE
- [`EnableNavMeshAlt`](https://geckwiki.com/index.php?title=EnableNavMeshAlt): JIP LN NVSE, Command Extender
- [`EvalConditionListFormOne`](https://geckwiki.com/index.php?title=EvalConditionListFormOne): 1111 NVSE
- [`EvalConditionListFormThree`](https://geckwiki.com/index.php?title=EvalConditionListFormThree): 1111 NVSE
- [`EvalConditionListFormTwo`](https://geckwiki.com/index.php?title=EvalConditionListFormTwo): 1111 NVSE
- [`ExitGameAlt`](https://geckwiki.com/index.php?title=ExitGameAlt): JohnnyGuitar NVSE
- [`FaceGenGetNthProperty`](https://geckwiki.com/index.php?title=FaceGenGetNthProperty): JohnnyGuitar NVSE
- [`FaceGenSetNthProperty`](https://geckwiki.com/index.php?title=FaceGenSetNthProperty): JohnnyGuitar NVSE
- [`FakeImpact`](https://geckwiki.com/index.php?title=FakeImpact): itr-nvse
- [`FastTravel`](https://geckwiki.com/index.php?title=FastTravel): ewmb NVSE
- [`FastTravelEx`](https://geckwiki.com/index.php?title=FastTravelEx): ewmb NVSE
- [`FreezeTime`](https://geckwiki.com/index.php?title=FreezeTime): JIP LN NVSE, Command Extender
- [`GenericAddForm`](https://geckwiki.com/index.php?title=GenericAddForm): xNVSE
- [`GenericDeleteForm`](https://geckwiki.com/index.php?title=GenericDeleteForm): xNVSE
- [`GenericGetForm`](https://geckwiki.com/index.php?title=GenericGetForm): xNVSE
- [`GenericReplaceForm`](https://geckwiki.com/index.php?title=GenericReplaceForm): xNVSE
- [`GetActorFadeState`](https://geckwiki.com/index.php?title=GetActorFadeState): ShowOff xNVSE
- [`GetActorValueModifierAlt`](https://geckwiki.com/index.php?title=GetActorValueModifierAlt): JohnnyGuitar NVSE
- [`GetAddedItemRefShowOff`](https://geckwiki.com/index.php?title=GetAddedItemRefShowOff): ShowOff xNVSE
- [`GetAlphaPropertyValue`](https://geckwiki.com/index.php?title=GetAlphaPropertyValue): JohnnyGuitar NVSE
- [`GetAlwaysRun`](https://geckwiki.com/index.php?title=GetAlwaysRun): JIP LN NVSE, Command Extender
- [`GetAnglesBetweenPoints`](https://geckwiki.com/index.php?title=GetAnglesBetweenPoints): JIP LN NVSE
- [`GetAnimObjectIdle`](https://geckwiki.com/index.php?title=GetAnimObjectIdle): JIP LN NVSE
- [`GetAutoMove`](https://geckwiki.com/index.php?title=GetAutoMove): JIP LN NVSE, Command Extender
- [`GetBodyPartTraitString`](https://geckwiki.com/index.php?title=GetBodyPartTraitString): JohnnyGuitar NVSE
- [`GetCalculatedActorSpread`](https://geckwiki.com/index.php?title=GetCalculatedActorSpread): ShowOff xNVSE
- [`GetCalculatedPos`](https://geckwiki.com/index.php?title=GetCalculatedPos): SUP NVSE
- [`GetCalculatedPosAlt`](https://geckwiki.com/index.php?title=GetCalculatedPosAlt): SUP NVSE
- [`GetCameraFOV`](https://geckwiki.com/index.php?title=GetCameraFOV): AnhNVSE
- [`GetCameraShotFlags`](https://geckwiki.com/index.php?title=GetCameraShotFlags): JohnnyGuitar NVSE
- [`GetCameraShotImageSpaceModifier`](https://geckwiki.com/index.php?title=GetCameraShotImageSpaceModifier): JohnnyGuitar NVSE
- [`GetCameraShotTraitNumeric`](https://geckwiki.com/index.php?title=GetCameraShotTraitNumeric): JohnnyGuitar NVSE
- [`GetCameraTranslation`](https://geckwiki.com/index.php?title=GetCameraTranslation): JohnnyGuitar NVSE
- [`GetCellRefs`](https://geckwiki.com/index.php?title=GetCellRefs): JIP LN NVSE
- [`GetClass`](https://geckwiki.com/index.php?title=GetClass): xNVSE
- [`GetCommandOpcode`](https://geckwiki.com/index.php?title=GetCommandOpcode): xNVSE
- [`GetCompassMarkers`](https://geckwiki.com/index.php?title=GetCompassMarkers): CacheUI
- [`GetConditionFormOneCount`](https://geckwiki.com/index.php?title=GetConditionFormOneCount): 1111 NVSE
- [`GetConditionFormOneFloat`](https://geckwiki.com/index.php?title=GetConditionFormOneFloat): 1111 NVSE
- [`GetConditionFormOneForm`](https://geckwiki.com/index.php?title=GetConditionFormOneForm): 1111 NVSE
- [`GetConditionFormOneInt`](https://geckwiki.com/index.php?title=GetConditionFormOneInt): 1111 NVSE
- [`GetConditionFormThreeCount`](https://geckwiki.com/index.php?title=GetConditionFormThreeCount): 1111 NVSE
- [`GetConditionFormThreeFloat`](https://geckwiki.com/index.php?title=GetConditionFormThreeFloat): 1111 NVSE
- [`GetConditionFormThreeForm`](https://geckwiki.com/index.php?title=GetConditionFormThreeForm): 1111 NVSE
- [`GetConditionFormThreeInt`](https://geckwiki.com/index.php?title=GetConditionFormThreeInt): 1111 NVSE
- [`GetConditionFormTwoCount`](https://geckwiki.com/index.php?title=GetConditionFormTwoCount): 1111 NVSE
- [`GetConditionFormTwoFloat`](https://geckwiki.com/index.php?title=GetConditionFormTwoFloat): 1111 NVSE
- [`GetConditionFormTwoForm`](https://geckwiki.com/index.php?title=GetConditionFormTwoForm): 1111 NVSE
- [`GetConditionFormTwoInt`](https://geckwiki.com/index.php?title=GetConditionFormTwoInt): 1111 NVSE
- [`GetConsoleEcho`](https://geckwiki.com/index.php?title=GetConsoleEcho): xNVSE
- [`GetContainerRespawns`](https://geckwiki.com/index.php?title=GetContainerRespawns): JIP LN NVSE
- [`GetExteriorCellState`](https://geckwiki.com/index.php?title=GetExteriorCellState): ewmb NVSE
- [`GetFormCountType`](https://geckwiki.com/index.php?title=GetFormCountType): JIP LN NVSE
- [`GetFormDescription`](https://geckwiki.com/index.php?title=GetFormDescription): JIP LN NVSE
- [`GetFPS`](https://geckwiki.com/index.php?title=GetFPS): CacheUI
- [`GetGameDifficulty`](https://geckwiki.com/index.php?title=GetGameDifficulty): JIP LN NVSE, Command Extender
- [`GetGitHubLatestReleaseTag`](https://geckwiki.com/index.php?title=GetGitHubLatestReleaseTag): SUP NVSE
- [`GetGlobalTimeMultiplier`](https://geckwiki.com/index.php?title=GetGlobalTimeMultiplier): JIP LN NVSE
- [`GetGrenadeHoldTime`](https://geckwiki.com/index.php?title=GetGrenadeHoldTime): JohnnyGuitar NVSE
- [`GetGrenadeTimeHeld`](https://geckwiki.com/index.php?title=GetGrenadeTimeHeld): SUP NVSE
- [`GetGridsToLoad`](https://geckwiki.com/index.php?title=GetGridsToLoad): xNVSE
- [`GetHardcoreStageEffect`](https://geckwiki.com/index.php?title=GetHardcoreStageEffect): JIP LN NVSE
- [`GetHardcoreStageThreshold`](https://geckwiki.com/index.php?title=GetHardcoreStageThreshold): JIP LN NVSE
- [`GetHardcoreTracking`](https://geckwiki.com/index.php?title=GetHardcoreTracking): JIP LN NVSE
- [`GetIdleAnimPath`](https://geckwiki.com/index.php?title=GetIdleAnimPath): JIP LN NVSE
- [`GetIdleLoopTimes`](https://geckwiki.com/index.php?title=GetIdleLoopTimes): JIP LN NVSE
- [`GetIdleMarkerAnimations`](https://geckwiki.com/index.php?title=GetIdleMarkerAnimations): JohnnyGuitar NVSE
- [`GetIdleMarkerTraitNumeric`](https://geckwiki.com/index.php?title=GetIdleMarkerTraitNumeric): JohnnyGuitar NVSE
- [`GetInGrid`](https://geckwiki.com/index.php?title=GetInGrid): xNVSE
- [`GetItemModFlags`](https://geckwiki.com/index.php?title=GetItemModFlags): itr-nvse
- [`GetJohnnyPatch`](https://geckwiki.com/index.php?title=GetJohnnyPatch): JohnnyGuitar NVSE
- [`GetLightAmountAtPoint`](https://geckwiki.com/index.php?title=GetLightAmountAtPoint): JIP LN NVSE
- [`GetLNVersion`](https://geckwiki.com/index.php?title=GetLNVersion): JIP LN NVSE
- [`GetLoadedType`](https://geckwiki.com/index.php?title=GetLoadedType): JIP LN NVSE, Command Extender
- [`GetLoadedTypeArray`](https://geckwiki.com/index.php?title=GetLoadedTypeArray): JIP LN NVSE
- [`GetLocalGravity`](https://geckwiki.com/index.php?title=GetLocalGravity): JIP LN NVSE, Command Extender
- [`GetLocationSpecificLoadScreensOnly`](https://geckwiki.com/index.php?title=GetLocationSpecificLoadScreensOnly): JohnnyGuitar NVSE
- [`GetLockPickMenuValue`](https://geckwiki.com/index.php?title=GetLockPickMenuValue): SUP NVSE
- [`GetMessageDisplayTime`](https://geckwiki.com/index.php?title=GetMessageDisplayTime): JIP LN NVSE
- [`GetModTraitSTR`](https://geckwiki.com/index.php?title=GetModTraitSTR): SUP NVSE
- [`GetMoonTexture`](https://geckwiki.com/index.php?title=GetMoonTexture): JIP LN NVSE
- [`GetNexusModVersion`](https://geckwiki.com/index.php?title=GetNexusModVersion): SUP NVSE
- [`GetNexusModVersionAPI`](https://geckwiki.com/index.php?title=GetNexusModVersionAPI): SUP NVSE
- [`GetNexusModVersionMulti`](https://geckwiki.com/index.php?title=GetNexusModVersionMulti): SUP NVSE
- [`GetNoteRead`](https://geckwiki.com/index.php?title=GetNoteRead): JIP LN NVSE, Command Extender
- [`GetNPCHeight`](https://geckwiki.com/index.php?title=GetNPCHeight): xNVSE
- [`GetNPCWeight`](https://geckwiki.com/index.php?title=GetNPCWeight): xNVSE
- [`GetNthAnimation`](https://geckwiki.com/index.php?title=GetNthAnimation): xNVSE
- [`GetNVSEOnlineVersion`](https://geckwiki.com/index.php?title=GetNVSEOnlineVersion): SUP NVSE
- [`GetNVSEVersionFull`](https://geckwiki.com/index.php?title=GetNVSEVersionFull): JIP LN NVSE
- [`GetOnDamageCalcAdditionalNumb`](https://geckwiki.com/index.php?title=GetOnDamageCalcAdditionalNumb): 1111 NVSE
- [`GetOnDamageCalcFlag`](https://geckwiki.com/index.php?title=GetOnDamageCalcFlag): 1111 NVSE
- [`GetOnDamageCalcNumb`](https://geckwiki.com/index.php?title=GetOnDamageCalcNumb): 1111 NVSE
- [`GetOnDamageCalcRef`](https://geckwiki.com/index.php?title=GetOnDamageCalcRef): 1111 NVSE
- [`GetPastebinRawTextArray`](https://geckwiki.com/index.php?title=GetPastebinRawTextArray): SUP NVSE
- [`GetPastebinRawTextString`](https://geckwiki.com/index.php?title=GetPastebinRawTextString): SUP NVSE
- [`GetPathDistanceToRef`](https://geckwiki.com/index.php?title=GetPathDistanceToRef): itr-nvse
- [`GetPathNodeCount`](https://geckwiki.com/index.php?title=GetPathNodeCount): itr-nvse
- [`GetPCCanFastTravelWithMessage`](https://geckwiki.com/index.php?title=GetPCCanFastTravelWithMessage): ewmb NVSE
- [`GetPCDetectionState`](https://geckwiki.com/index.php?title=GetPCDetectionState): JIP LN NVSE
- [`GetPCFastTravelled`](https://geckwiki.com/index.php?title=GetPCFastTravelled): JIP LN NVSE
- [`GetPCLastExteriorDoor`](https://geckwiki.com/index.php?title=GetPCLastExteriorDoor): JIP LN NVSE
- [`GetPCTrait`](https://geckwiki.com/index.php?title=GetPCTrait): SUP NVSE
- [`GetPCUsingIronSights`](https://geckwiki.com/index.php?title=GetPCUsingIronSights): JIP LN NVSE
- [`GetPCUsingScope`](https://geckwiki.com/index.php?title=GetPCUsingScope): JIP LN NVSE
- [`GetPipboyRadio`](https://geckwiki.com/index.php?title=GetPipboyRadio): JIP LN NVSE, ButcherPete FOSE
- [`GetPixelFromBMP`](https://geckwiki.com/index.php?title=GetPixelFromBMP): JohnnyGuitar NVSE
- [`GetPlayerCameraRotation`](https://geckwiki.com/index.php?title=GetPlayerCameraRotation): ppNVSE
- [`GetPlayerCamFOV`](https://geckwiki.com/index.php?title=GetPlayerCamFOV): JohnnyGuitar NVSE
- [`GetPlayerLocation`](https://geckwiki.com/index.php?title=GetPlayerLocation): CacheUI
- [`GetPlayingEffectShaders`](https://geckwiki.com/index.php?title=GetPlayingEffectShaders): JohnnyGuitar NVSE
- [`GetPrimitiveType`](https://geckwiki.com/index.php?title=GetPrimitiveType): JohnnyGuitar NVSE
- [`GetQuestObjectiveLinks`](https://geckwiki.com/index.php?title=GetQuestObjectiveLinks): CacheUI
- [`GetQuestObjectiveLinksAlt`](https://geckwiki.com/index.php?title=GetQuestObjectiveLinksAlt): CacheUI
- [`GetRefNextTeleportDoor`](https://geckwiki.com/index.php?title=GetRefNextTeleportDoor): itr-nvse
- [`GetRepairList`](https://geckwiki.com/index.php?title=GetRepairList): xNVSE, FOSE
- [`GetReticleNode`](https://geckwiki.com/index.php?title=GetReticleNode): JIP LN NVSE
- [`GetReticlePos`](https://geckwiki.com/index.php?title=GetReticlePos): JIP LN NVSE
- [`GetReticlePosAlt`](https://geckwiki.com/index.php?title=GetReticlePosAlt): JIP LN NVSE
- [`GetReticleRange`](https://geckwiki.com/index.php?title=GetReticleRange): JIP LN NVSE
- [`GetReticleTargetLimb`](https://geckwiki.com/index.php?title=GetReticleTargetLimb): JIP LN NVSE
- [`GetRGBColor`](https://geckwiki.com/index.php?title=GetRGBColor): JohnnyGuitar NVSE
- [`GetSaveName`](https://geckwiki.com/index.php?title=GetSaveName): SUP NVSE
- [`GetShowQuestItems`](https://geckwiki.com/index.php?title=GetShowQuestItems): JIP LN NVSE
- [`GetSleepWaitMenuState`](https://geckwiki.com/index.php?title=GetSleepWaitMenuState): JohnnyGuitar NVSE
- [`GetStencilPropertyValue`](https://geckwiki.com/index.php?title=GetStencilPropertyValue): JohnnyGuitar NVSE
- [`GetStringHash`](https://geckwiki.com/index.php?title=GetStringHash): JIP LN NVSE
- [`GetStringSetting`](https://geckwiki.com/index.php?title=GetStringSetting): JIP LN NVSE
- [`GetSUPVersion`](https://geckwiki.com/index.php?title=GetSUPVersion): SUP NVSE
- [`GetTalkingActivatorActor`](https://geckwiki.com/index.php?title=GetTalkingActivatorActor): JohnnyGuitar NVSE
- [`GetTempIngestibleEffects`](https://geckwiki.com/index.php?title=GetTempIngestibleEffects): JohnnyGuitar NVSE
- [`GetTerrainHeight`](https://geckwiki.com/index.php?title=GetTerrainHeight): JIP LN NVSE
- [`GetTimeStamp`](https://geckwiki.com/index.php?title=GetTimeStamp): JIP LN NVSE
- [`GetUserWindowsLanguage`](https://geckwiki.com/index.php?title=GetUserWindowsLanguage): SUP NVSE
- [`GetViewmodelClipDistance`](https://geckwiki.com/index.php?title=GetViewmodelClipDistance): JohnnyGuitar NVSE
- [`GetVisibleContainerInventoryCount`](https://geckwiki.com/index.php?title=GetVisibleContainerInventoryCount): itr-nvse
- [`GetWaypointPath`](https://geckwiki.com/index.php?title=GetWaypointPath): ewmb NVSE
- [`GetWorldspaceFlag`](https://geckwiki.com/index.php?title=GetWorldspaceFlag): JIP LN NVSE, Command Extender, ButcherPete FOSE
- [`Goto`](https://geckwiki.com/index.php?title=Goto): xNVSE, FOSE
- [`HasEffectShader`](https://geckwiki.com/index.php?title=HasEffectShader): JIP LN NVSE, xNVSE
- [`HasHealthDamageEffect`](https://geckwiki.com/index.php?title=HasHealthDamageEffect): JohnnyGuitar NVSE
- [`HasKeywordCond`](https://geckwiki.com/index.php?title=HasKeywordCond): JIP LN NVSE
- [`HighlightAdditionalReferenceAlt`](https://geckwiki.com/index.php?title=HighlightAdditionalReferenceAlt): ShowOff xNVSE
- [`HighlightBodyPartAlt`](https://geckwiki.com/index.php?title=HighlightBodyPartAlt): JohnnyGuitar NVSE
- [`HSVtoRGB`](https://geckwiki.com/index.php?title=HSVtoRGB): JohnnyGuitar NVSE
- [`IsAiming`](https://geckwiki.com/index.php?title=IsAiming): ShowOff xNVSE
- [`IsBlockingOrAiming`](https://geckwiki.com/index.php?title=IsBlockingOrAiming): ShowOff xNVSE
- [`IsCellExpiredEx`](https://geckwiki.com/index.php?title=IsCellExpiredEx): ewmb NVSE
- [`IsCellVisitedEx`](https://geckwiki.com/index.php?title=IsCellVisitedEx): ewmb NVSE
- [`IsClonedForm`](https://geckwiki.com/index.php?title=IsClonedForm): xNVSE, FOSE
- [`IsCrimeOrEnemy`](https://geckwiki.com/index.php?title=IsCrimeOrEnemy): JohnnyGuitar NVSE
- [`IsFakeVATSActive`](https://geckwiki.com/index.php?title=IsFakeVATSActive): CacheUI
- [`IsFormLoading`](https://geckwiki.com/index.php?title=IsFormLoading): ShowOff xNVSE
- [`IsHostilesNearby`](https://geckwiki.com/index.php?title=IsHostilesNearby): JohnnyGuitar NVSE
- [`IsInKillCam`](https://geckwiki.com/index.php?title=IsInKillCam): JIP LN NVSE
- [`IsNexusAPIKeyValid`](https://geckwiki.com/index.php?title=IsNexusAPIKeyValid): SUP NVSE
- [`IsNiSequenceActive`](https://geckwiki.com/index.php?title=IsNiSequenceActive): JohnnyGuitar NVSE
- [`IsPCInCombat`](https://geckwiki.com/index.php?title=IsPCInCombat): JIP LN NVSE, Command Extender
- [`IsPlayerIdlePlaying`](https://geckwiki.com/index.php?title=IsPlayerIdlePlaying): PostalOut NVSE
- [`IsScriptMarkedOnLoad`](https://geckwiki.com/index.php?title=IsScriptMarkedOnLoad): SUP NVSE
- [`IsThirdPerson`](https://geckwiki.com/index.php?title=IsThirdPerson): ppNVSE
- [`Label`](https://geckwiki.com/index.php?title=Label): xNVSE, FOSE
- [`LNIsPlayable`](https://geckwiki.com/index.php?title=LNIsPlayable): JIP LN NVSE
- [`LNSetIsPlayable`](https://geckwiki.com/index.php?title=LNSetIsPlayable): JIP LN NVSE
- [`Loop`](https://geckwiki.com/index.php?title=Loop): xNVSE
- [`MarkScriptOnLoad`](https://geckwiki.com/index.php?title=MarkScriptOnLoad): SUP NVSE
- [`ModLogPrint`](https://geckwiki.com/index.php?title=ModLogPrint): JIP LN NVSE
- [`NumberToWords`](https://geckwiki.com/index.php?title=NumberToWords): SUP NVSE
- [`OpenNexusModPage`](https://geckwiki.com/index.php?title=OpenNexusModPage): SUP NVSE
- [`OpenNexusUserPage`](https://geckwiki.com/index.php?title=OpenNexusUserPage): SUP NVSE
- [`OutputLocalMapPicturesOverride`](https://geckwiki.com/index.php?title=OutputLocalMapPicturesOverride): xNVSE
- [`PatchFreezeTime`](https://geckwiki.com/index.php?title=PatchFreezeTime): ShowOff xNVSE, ButcherPete FOSE
- [`PickFromList`](https://geckwiki.com/index.php?title=PickFromList): JIP LN NVSE
- [`PickOneOf`](https://geckwiki.com/index.php?title=PickOneOf): xNVSE
- [`Ragdoll`](https://geckwiki.com/index.php?title=Ragdoll_(Function)): itr-nvse
- [`RagdollLimb`](https://geckwiki.com/index.php?title=RagdollLimb): itr-nvse
- [`RemapLand`](https://geckwiki.com/index.php?title=RemapLand): JohnnyGuitar NVSE
- [`RemoveHighlightedRef`](https://geckwiki.com/index.php?title=RemoveHighlightedRef): JohnnyGuitar NVSE
- [`RemovePrimitive`](https://geckwiki.com/index.php?title=RemovePrimitive): JohnnyGuitar NVSE
- [`RemoveRaceEye`](https://geckwiki.com/index.php?title=RemoveRaceEye): itr-nvse
- [`RemoveScopeModelPath`](https://geckwiki.com/index.php?title=RemoveScopeModelPath): JohnnyGuitar NVSE
- [`ReplaceItemInInventory`](https://geckwiki.com/index.php?title=ReplaceItemInInventory): ppNVSE
- [`ResetInteriorAlt`](https://geckwiki.com/index.php?title=ResetInteriorAlt): ShowOff xNVSE
- [`RewardXPExact`](https://geckwiki.com/index.php?title=RewardXPExact): JIP LN NVSE
- [`RGBtoHSV`](https://geckwiki.com/index.php?title=RGBtoHSV): JohnnyGuitar NVSE
- [`RollCredits`](https://geckwiki.com/index.php?title=RollCredits): JohnnyGuitar NVSE
- [`SetAlphaPropertyValue`](https://geckwiki.com/index.php?title=SetAlphaPropertyValue): JohnnyGuitar NVSE
- [`SetAlwaysRun`](https://geckwiki.com/index.php?title=SetAlwaysRun): JohnnyGuitar NVSE
- [`SetAnimObjectIdle`](https://geckwiki.com/index.php?title=SetAnimObjectIdle): JIP LN NVSE
- [`SetArmorConditionPenalty`](https://geckwiki.com/index.php?title=SetArmorConditionPenalty): JIP LN NVSE
- [`SetAutoMove`](https://geckwiki.com/index.php?title=SetAutoMove): JohnnyGuitar NVSE
- [`SetBobbyPinHealth`](https://geckwiki.com/index.php?title=SetBobbyPinHealth): SUP NVSE
- [`SetCameraRotate`](https://geckwiki.com/index.php?title=SetCameraRotate): JohnnyGuitar NVSE
- [`SetCameraShake`](https://geckwiki.com/index.php?title=SetCameraShake): JohnnyGuitar NVSE, Command Extender
- [`SetCameraShakeNoHUDShudder`](https://geckwiki.com/index.php?title=SetCameraShakeNoHUDShudder): JohnnyGuitar NVSE, Command Extender
- [`SetCameraShotFlags`](https://geckwiki.com/index.php?title=SetCameraShotFlags): JohnnyGuitar NVSE
- [`SetCameraShotImageSpaceModifier`](https://geckwiki.com/index.php?title=SetCameraShotImageSpaceModifier): JohnnyGuitar NVSE
- [`SetCameraShotTraitNumeric`](https://geckwiki.com/index.php?title=SetCameraShotTraitNumeric): JohnnyGuitar NVSE
- [`SetCameraTranslate`](https://geckwiki.com/index.php?title=SetCameraTranslate): JohnnyGuitar NVSE
- [`SetCaughtPCPickpocketting`](https://geckwiki.com/index.php?title=SetCaughtPCPickpocketting): SUP NVSE
- [`SetConditionDamagePenalty`](https://geckwiki.com/index.php?title=SetConditionDamagePenalty): JIP LN NVSE
- [`SetConditionFormOneFloat`](https://geckwiki.com/index.php?title=SetConditionFormOneFloat): 1111 NVSE
- [`SetConditionFormOneForm`](https://geckwiki.com/index.php?title=SetConditionFormOneForm): 1111 NVSE
- [`SetConditionFormOneInt`](https://geckwiki.com/index.php?title=SetConditionFormOneInt): 1111 NVSE
- [`SetConditionFormThreeFloat`](https://geckwiki.com/index.php?title=SetConditionFormThreeFloat): 1111 NVSE
- [`SetConditionFormThreeForm`](https://geckwiki.com/index.php?title=SetConditionFormThreeForm): 1111 NVSE
- [`SetConditionFormThreeInt`](https://geckwiki.com/index.php?title=SetConditionFormThreeInt): 1111 NVSE
- [`SetConditionFormTwoFloat`](https://geckwiki.com/index.php?title=SetConditionFormTwoFloat): 1111 NVSE
- [`SetConditionFormTwoForm`](https://geckwiki.com/index.php?title=SetConditionFormTwoForm): 1111 NVSE
- [`SetConditionFormTwoInt`](https://geckwiki.com/index.php?title=SetConditionFormTwoInt): 1111 NVSE
- [`SetConsoleEcho`](https://geckwiki.com/index.php?title=SetConsoleEcho): xNVSE
- [`SetContainerRespawns`](https://geckwiki.com/index.php?title=SetContainerRespawns): JIP LN NVSE
- [`SetDamageToArmorMaxPercent`](https://geckwiki.com/index.php?title=SetDamageToArmorMaxPercent): JIP LN NVSE
- [`SetDialogueCameraAngleEnabled`](https://geckwiki.com/index.php?title=SetDialogueCameraAngleEnabled): itr-nvse
- [`SetEnableParent`](https://geckwiki.com/index.php?title=SetEnableParent): ShowOff xNVSE
- [`SetEnemyHealthTarget`](https://geckwiki.com/index.php?title=SetEnemyHealthTarget): ewmb NVSE
- [`SetEquippedCurrentHealth`](https://geckwiki.com/index.php?title=SetEquippedCurrentHealth): xNVSE, FOSE
- [`SetEquipType`](https://geckwiki.com/index.php?title=SetEquipType): JohnnyGuitar NVSE
- [`SetFormDescription`](https://geckwiki.com/index.php?title=SetFormDescription): JIP LN NVSE
- [`SetGameDifficulty`](https://geckwiki.com/index.php?title=SetGameDifficulty): JIP LN NVSE, Command Extender
- [`SetGameMainLoopCallback`](https://geckwiki.com/index.php?title=SetGameMainLoopCallback): JIP LN NVSE
- [`SetHardcoreStageEffect`](https://geckwiki.com/index.php?title=SetHardcoreStageEffect): JIP LN NVSE
- [`SetHardcoreStageThreshold`](https://geckwiki.com/index.php?title=SetHardcoreStageThreshold): JIP LN NVSE
- [`SetIdleAnimPath`](https://geckwiki.com/index.php?title=SetIdleAnimPath): JIP LN NVSE
- [`SetIdleLoopTimes`](https://geckwiki.com/index.php?title=SetIdleLoopTimes): JIP LN NVSE
- [`SetIdleMarkerAnimation`](https://geckwiki.com/index.php?title=SetIdleMarkerAnimation): JohnnyGuitar NVSE
- [`SetIdleMarkerAnimations`](https://geckwiki.com/index.php?title=SetIdleMarkerAnimations): JohnnyGuitar NVSE
- [`SetIdleMarkerTraitNumeric`](https://geckwiki.com/index.php?title=SetIdleMarkerTraitNumeric): JohnnyGuitar NVSE
- [`SetInternalMarker`](https://geckwiki.com/index.php?title=SetInternalMarker): JIP LN NVSE
- [`SetIsPlayable`](https://geckwiki.com/index.php?title=SetIsPlayable): xNVSE, ButcherPete FOSE
- [`SetItemModFlags`](https://geckwiki.com/index.php?title=SetItemModFlags): itr-nvse
- [`SetLocalGravityVector`](https://geckwiki.com/index.php?title=SetLocalGravityVector): JIP LN NVSE, Command Extender
- [`SetMoonTexture`](https://geckwiki.com/index.php?title=SetMoonTexture): JIP LN NVSE
- [`SetNPCHeight`](https://geckwiki.com/index.php?title=SetNPCHeight): xNVSE
- [`SetNPCWeight`](https://geckwiki.com/index.php?title=SetNPCWeight): xNVSE
- [`SetNthDefaultForm`](https://geckwiki.com/index.php?title=SetNthDefaultForm): xNVSE
- [`SetOnControlDownEventHandler`](https://geckwiki.com/index.php?title=SetOnControlDownEventHandler): JIP LN NVSE
- [`SetOnControlUpEventHandler`](https://geckwiki.com/index.php?title=SetOnControlUpEventHandler): JIP LN NVSE
- [`SetOnCraftingEventHandler`](https://geckwiki.com/index.php?title=SetOnCraftingEventHandler): JIP LN NVSE
- [`SetOnDamageCalcNumb`](https://geckwiki.com/index.php?title=SetOnDamageCalcNumb): 1111 NVSE
- [`SetOnDialogTopicEventHandler`](https://geckwiki.com/index.php?title=SetOnDialogTopicEventHandler): JIP LN NVSE
- [`SetOnFastTravelEventHandler`](https://geckwiki.com/index.php?title=SetOnFastTravelEventHandler): JIP LN NVSE
- [`SetOnGeneralSubtitleEventHandler`](https://geckwiki.com/index.php?title=SetOnGeneralSubtitleEventHandler): JohnnyGuitar NVSE
- [`SetOnKeyDownEventHandler`](https://geckwiki.com/index.php?title=SetOnKeyDownEventHandler): JIP LN NVSE
- [`SetOnKeyUpEventHandler`](https://geckwiki.com/index.php?title=SetOnKeyUpEventHandler): JIP LN NVSE
- [`SetOnLocationDiscoverEventHandler`](https://geckwiki.com/index.php?title=SetOnLocationDiscoverEventHandler): JIP LN NVSE
- [`SetOnNoteAddedEventHandler`](https://geckwiki.com/index.php?title=SetOnNoteAddedEventHandler): JIP LN NVSE
- [`SetOnPCTargetChangeEventHandler`](https://geckwiki.com/index.php?title=SetOnPCTargetChangeEventHandler): JIP LN NVSE
- [`SetOnTakeBackItemEventHandler`](https://geckwiki.com/index.php?title=SetOnTakeBackItemEventHandler): JohnnyGuitar NVSE
- [`SetOutputLocalMapPicturesGrids`](https://geckwiki.com/index.php?title=SetOutputLocalMapPicturesGrids): xNVSE
- [`SetPendingFastTravelMarker`](https://geckwiki.com/index.php?title=SetPendingFastTravelMarker): ewmb NVSE
- [`SetRefActivationPromptOverride`](https://geckwiki.com/index.php?title=SetRefActivationPromptOverride): JohnnyGuitar NVSE
- [`SetRepairList`](https://geckwiki.com/index.php?title=SetRepairList): xNVSE, FOSE
- [`SetStencilPropertyValue`](https://geckwiki.com/index.php?title=SetStencilPropertyValue): JohnnyGuitar NVSE
- [`SetStringSetting`](https://geckwiki.com/index.php?title=SetStringSetting): JIP LN NVSE
- [`SetVariableFloat`](https://geckwiki.com/index.php?title=SetVariableFloat): JIP LN NVSE
- [`SetViewmodelClipDistance`](https://geckwiki.com/index.php?title=SetViewmodelClipDistance): JohnnyGuitar NVSE, Command Extender
- [`SetWorldspaceFlag`](https://geckwiki.com/index.php?title=SetWorldspaceFlag): JIP LN NVSE, Command Extender, ButcherPete FOSE
- [`SetWorldSpaceMapTexture`](https://geckwiki.com/index.php?title=SetWorldSpaceMapTexture): JohnnyGuitar NVSE
- [`ShowBarterMenuBlacklist`](https://geckwiki.com/index.php?title=ShowBarterMenuBlacklist): itr-nvse
- [`ShowBarterMenuWhitelist`](https://geckwiki.com/index.php?title=ShowBarterMenuWhitelist): itr-nvse
- [`SortFormsByType`](https://geckwiki.com/index.php?title=SortFormsByType): JIP LN NVSE
- [`StartNewGame`](https://geckwiki.com/index.php?title=StartNewGame): itr-nvse
- [`StopSoundFile`](https://geckwiki.com/index.php?title=StopSoundFile): JohnnyGuitar NVSE
- [`StopSoundLooping`](https://geckwiki.com/index.php?title=StopSoundLooping): JohnnyGuitar NVSE
- [`StringToActorValue`](https://geckwiki.com/index.php?title=StringToActorValue): JIP LN NVSE
- [`SwapConditionFormOne`](https://geckwiki.com/index.php?title=SwapConditionFormOne): 1111 NVSE
- [`SwapConditionFormThree`](https://geckwiki.com/index.php?title=SwapConditionFormThree): 1111 NVSE
- [`SwapConditionFormTwo`](https://geckwiki.com/index.php?title=SwapConditionFormTwo): 1111 NVSE
- [`SwapTextureEx`](https://geckwiki.com/index.php?title=SwapTextureEx): JIP LN NVSE
- [`ToggleAllPrimitives`](https://geckwiki.com/index.php?title=ToggleAllPrimitives): itr-nvse
- [`ToggleCameraCollision`](https://geckwiki.com/index.php?title=ToggleCameraCollision): JIP LN NVSE
- [`ToggleFirstPerson`](https://geckwiki.com/index.php?title=ToggleFirstPerson): JIP LN NVSE, Command Extender
- [`ToggleHardcoreTracking`](https://geckwiki.com/index.php?title=ToggleHardcoreTracking): JIP LN NVSE
- [`ToggleImmortalMode`](https://geckwiki.com/index.php?title=ToggleImmortalMode): JIP LN NVSE, Command Extender
- [`TogglePlayerSneaking`](https://geckwiki.com/index.php?title=TogglePlayerSneaking): JIP LN NVSE
- [`UpdateScenegraph`](https://geckwiki.com/index.php?title=UpdateScenegraph): JohnnyGuitar NVSE
- [`WorldToScreen`](https://geckwiki.com/index.php?title=WorldToScreen): JohnnyGuitar NVSE
