# Script, user functions, events

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### GetActionRef

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getActionRef` in Luau, `get_action_ref` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=OnTrigger))

### GetEquipType

Returns the equip type of an item as a number: of the given base form, or of the reference the function is called on.

- **Name:** `getEquipType` in Luau, `get_equip_type` in Python, Ruby and Rust
- **Called on:** a thing that can be held (`item`), or on nothing when `item` is given
- **Parameters:**
  - `item`: `form`, a thing that can be held (`item`). It may be left out
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetEquipType))

### GetSelf

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getSelf` in Luau, `get_self` in Python, Ruby and Rust
- **Other old names:** `This`
- **Parameters:** none
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=Calling_reference))

### IsActionRef

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isActionRef` in Luau, `is_action_ref` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=OnTrigger))

### IsNight

Returns whether it is night by the times of a climate, or without one by those of the climate that counts now.

- **Name:** `isNight` in Luau, `is_night` in Python, Ruby and Rust
- **Other old names:** `BloodyTears`
- **Parameters:**
  - `climate`: `form`, a climate (`climate`). It may be left out
- **Returns:** `int`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** ShowOff xNVSE ([page](https://geckwiki.com/index.php?title=IsNight))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`AddNoteNS`](https://geckwiki.com/index.php?title=AddNoteNS): JIP LN NVSE, Command Extender
- [`AddScriptVariable`](https://geckwiki.com/index.php?title=AddScriptVariable): JIP LN NVSE
- [`AttachAshPileEx`](https://geckwiki.com/index.php?title=AttachAshPileEx): JIP LN NVSE
- [`Call`](https://geckwiki.com/index.php?title=Call): xNVSE
- [`CallFunctionCond`](https://geckwiki.com/index.php?title=CallFunctionCond): xNVSE
- [`CallLoop`](https://geckwiki.com/index.php?title=CallLoop): ppNVSE
- [`ClearShowoffSavedData`](https://geckwiki.com/index.php?title=ClearShowoffSavedData): ShowOff xNVSE
- [`CompareScripts`](https://geckwiki.com/index.php?title=CompareScripts): xNVSE
- [`CompileScript`](https://geckwiki.com/index.php?title=CompileScript): xNVSE
- [`ConditionPrint`](https://geckwiki.com/index.php?title=ConditionPrint): ShowOff xNVSE
- [`CrosshairRefInList`](https://geckwiki.com/index.php?title=CrosshairRefInList): JIP LN NVSE
- [`DecompileScript`](https://geckwiki.com/index.php?title=DecompileScript): xNVSE, ButcherPete FOSE
- [`DispatchEvent`](https://geckwiki.com/index.php?title=DispatchEvent): xNVSE
- [`DispatchEventAlt`](https://geckwiki.com/index.php?title=DispatchEventAlt): xNVSE
- [`DumpEventHandlers`](https://geckwiki.com/index.php?title=DumpEventHandlers): xNVSE
- [`Eval`](https://geckwiki.com/index.php?title=Eval): xNVSE
- [`EvaluateString`](https://geckwiki.com/index.php?title=EvaluateString): ppNVSE
- [`FakeScriptEvent`](https://geckwiki.com/index.php?title=FakeScriptEvent): JIP LN NVSE
- [`ForEach`](https://geckwiki.com/index.php?title=ForEach): xNVSE
- [`GetAgeClass`](https://geckwiki.com/index.php?title=GetAgeClass): xNVSE
- [`GetAmmoSpeed`](https://geckwiki.com/index.php?title=GetAmmoSpeed): xNVSE
- [`GetArrayVariable`](https://geckwiki.com/index.php?title=GetArrayVariable): xNVSE
- [`GetBaseHealth`](https://geckwiki.com/index.php?title=GetBaseHealth): xNVSE, FOSE
- [`GetCrippledLimbsAsBitMask`](https://geckwiki.com/index.php?title=GetCrippledLimbsAsBitMask): ShowOff xNVSE
- [`GetCurrentEventName`](https://geckwiki.com/index.php?title=GetCurrentEventName): xNVSE
- [`GetCurrentScript`](https://geckwiki.com/index.php?title=GetCurrentScript): xNVSE
- [`GetDelayElapsed`](https://geckwiki.com/index.php?title=GetDelayElapsed): JIP LN NVSE
- [`GetDialogueSpeaker`](https://geckwiki.com/index.php?title=GetDialogueSpeaker): xNVSE
- [`GetDialogueSubject`](https://geckwiki.com/index.php?title=GetDialogueSubject): xNVSE
- [`GetEquippedItemsAsBitMask`](https://geckwiki.com/index.php?title=GetEquippedItemsAsBitMask): ShowOff xNVSE
- [`GetEquippedWeaponCanUseAmmo`](https://geckwiki.com/index.php?title=GetEquippedWeaponCanUseAmmo): xNVSE
- [`GetEquippedWeaponUsesAmmoList`](https://geckwiki.com/index.php?title=GetEquippedWeaponUsesAmmoList): xNVSE
- [`GetHeadingAngleAlt`](https://geckwiki.com/index.php?title=GetHeadingAngleAlt): SUP NVSE
- [`GetHeadingAngleBetweenPoints`](https://geckwiki.com/index.php?title=GetHeadingAngleBetweenPoints): SUP NVSE
- [`GetItemValue`](https://geckwiki.com/index.php?title=GetItemValue): xNVSE, FOSE
- [`GetModLocalData`](https://geckwiki.com/index.php?title=GetModLocalData): xNVSE
- [`GetNthExplicitRef`](https://geckwiki.com/index.php?title=GetNthExplicitRef): xNVSE
- [`GetNumBrokenEquippedItems`](https://geckwiki.com/index.php?title=GetNumBrokenEquippedItems): ShowOff xNVSE
- [`GetNumCrippledLimbs`](https://geckwiki.com/index.php?title=GetNumCrippledLimbs): ShowOff xNVSE
- [`GetNumExplicitRefs`](https://geckwiki.com/index.php?title=GetNumExplicitRefs): xNVSE
- [`GetPCHasSleepWaitOverride`](https://geckwiki.com/index.php?title=GetPCHasSleepWaitOverride): ShowOff xNVSE
- `GetQuestVariable`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetRefVariable`](https://geckwiki.com/index.php?title=GetRefVariable): xNVSE
- [`GetScript`](https://geckwiki.com/index.php?title=GetScript): xNVSE, FOSE
- [`GetScriptDisabled`](https://geckwiki.com/index.php?title=GetScriptDisabled): JIP LN NVSE
- [`GetScriptEventDisabled`](https://geckwiki.com/index.php?title=GetScriptEventDisabled): JIP LN NVSE
- `GetScriptVariable`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetTFC`](https://geckwiki.com/index.php?title=GetTFC): xNVSE
- [`GetVariable`](https://geckwiki.com/index.php?title=GetVariable): xNVSE
- [`GetWeaponCanUseAmmo`](https://geckwiki.com/index.php?title=GetWeaponCanUseAmmo): xNVSE
- [`GetWeaponRegenRate`](https://geckwiki.com/index.php?title=GetWeaponRegenRate): xNVSE
- [`HasAmmoEquipped`](https://geckwiki.com/index.php?title=HasAmmoEquipped): xNVSE
- [`HasScriptBlock`](https://geckwiki.com/index.php?title=HasScriptBlock): JIP LN NVSE
- [`HasScriptCommand`](https://geckwiki.com/index.php?title=HasScriptCommand): xNVSE
- [`HasVariable`](https://geckwiki.com/index.php?title=HasVariable): xNVSE
- [`HasVariableAdded`](https://geckwiki.com/index.php?title=HasVariableAdded): JIP LN NVSE
- [`IsEquippedAmmoInList`](https://geckwiki.com/index.php?title=IsEquippedAmmoInList): xNVSE
- [`IsEventHandlerFirst`](https://geckwiki.com/index.php?title=IsEventHandlerFirst): xNVSE
- [`IsEventHandlerLast`](https://geckwiki.com/index.php?title=IsEventHandlerLast): xNVSE
- [`IsLimbCrippled`](https://geckwiki.com/index.php?title=IsLimbCrippled): ShowOff xNVSE
- [`IsReferenceCloned`](https://geckwiki.com/index.php?title=IsReferenceCloned): ShowOff xNVSE
- [`IsScripted`](https://geckwiki.com/index.php?title=IsScripted): xNVSE, FOSE
- [`IsScriptWaiting`](https://geckwiki.com/index.php?title=IsScriptWaiting): JIP LN NVSE
- [`Let`](https://geckwiki.com/index.php?title=Let): xNVSE
- [`ModLocalDataExists`](https://geckwiki.com/index.php?title=ModLocalDataExists): xNVSE
- [`OnButtonDown`](https://geckwiki.com/index.php?title=OnButtonDown): JIP LN NVSE
- [`OnButtonUp`](https://geckwiki.com/index.php?title=OnButtonUp): JIP LN NVSE
- [`OnControlDown`](https://geckwiki.com/index.php?title=OnControlDown): JIP LN NVSE
- [`OnControlUp`](https://geckwiki.com/index.php?title=OnControlUp): JIP LN NVSE
- [`OnCrosshairOff`](https://geckwiki.com/index.php?title=OnCrosshairOff): JIP LN NVSE
- [`OnCrosshairOn`](https://geckwiki.com/index.php?title=OnCrosshairOn): JIP LN NVSE
- [`OnKeyDown`](https://geckwiki.com/index.php?title=OnKeyDown): JIP LN NVSE
- [`OnKeyUp`](https://geckwiki.com/index.php?title=OnKeyUp): JIP LN NVSE
- [`OnPlayerGrab`](https://geckwiki.com/index.php?title=OnPlayerGrab): JIP LN NVSE
- [`OnPlayerRelease`](https://geckwiki.com/index.php?title=OnPlayerRelease): JIP LN NVSE
- [`PlayerHasNightVisionActive`](https://geckwiki.com/index.php?title=PlayerHasNightVisionActive): ShowOff xNVSE
- [`PlayerIsDrinkingPlacedWater`](https://geckwiki.com/index.php?title=PlayerIsDrinkingPlacedWater): ShowOff xNVSE
- [`RegisterSRScript`](https://geckwiki.com/index.php?title=RegisterSRScript): JIP LN NVSE
- [`RemoveAllAddedVariables`](https://geckwiki.com/index.php?title=RemoveAllAddedVariables): JIP LN NVSE
- [`RemoveEventHandler`](https://geckwiki.com/index.php?title=RemoveEventHandler): xNVSE
- [`RemoveModLocalData`](https://geckwiki.com/index.php?title=RemoveModLocalData): xNVSE
- [`RemoveScript`](https://geckwiki.com/index.php?title=RemoveScript): xNVSE, FOSE
- [`RemoveScriptVariable`](https://geckwiki.com/index.php?title=RemoveScriptVariable): JIP LN NVSE
- [`ResetAllVariables`](https://geckwiki.com/index.php?title=ResetAllVariables): xNVSE
- [`RunBatchScript`](https://geckwiki.com/index.php?title=RunBatchScript): JIP LN NVSE
- [`RunScript`](https://geckwiki.com/index.php?title=RunScript): xNVSE
- [`RunScriptSnippet`](https://geckwiki.com/index.php?title=RunScriptSnippet): JIP LN NVSE
- [`ScriptWait`](https://geckwiki.com/index.php?title=ScriptWait): JIP LN NVSE
- [`SetDelayElapsed`](https://geckwiki.com/index.php?title=SetDelayElapsed): JIP LN NVSE
- [`SetEventHandler`](https://geckwiki.com/index.php?title=SetEventHandler): xNVSE
- [`SetEventHandlerAlt`](https://geckwiki.com/index.php?title=SetEventHandlerAlt): xNVSE
- [`SetFrameControllerLoop`](https://geckwiki.com/index.php?title=SetFrameControllerLoop): CacheUI
- [`SetFunctionValue`](https://geckwiki.com/index.php?title=SetFunctionValue): xNVSE
- [`SetJohnnyOnAddPerkEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnAddPerkEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnChallengeCompleteEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnChallengeCompleteEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnCompleteQuestEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnCompleteQuestEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnCrosshairEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnCrosshairEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnDyingEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnDyingEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnFailQuestEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnFailQuestEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnKeyboardControllerSelectionChangeEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnKeyboardControllerSelectionChangeEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnLimbGoneEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnLimbGoneEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnRadioPostSoundAttachEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnRadioPostSoundAttachEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnRemovePerkEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnRemovePerkEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnRenderUpdateEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnRenderUpdateEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnSettingsUpdateEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnSettingsUpdateEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnSleepWaitEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnSleepWaitEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnStartQuestEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnStartQuestEventHandler): JohnnyGuitar NVSE
- [`SetJohnnyOnStopQuestEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnStopQuestEventHandler): JohnnyGuitar NVSE
- [`SetJohnnySeenDataEventHandler`](https://geckwiki.com/index.php?title=SetJohnnySeenDataEventHandler): JohnnyGuitar NVSE
- [`SetModLocalData`](https://geckwiki.com/index.php?title=SetModLocalData): xNVSE
- [`SetOnActorValueChangeEventHandler`](https://geckwiki.com/index.php?title=SetOnActorValueChangeEventHandler): JohnnyGuitar NVSE
- [`SetOnNPCActorValueChangeEventHandler`](https://geckwiki.com/index.php?title=SetOnNPCActorValueChangeEventHandler): JohnnyGuitar NVSE
- [`SetOnNPCResponseEventHandler`](https://geckwiki.com/index.php?title=SetOnNPCResponseEventHandler): JohnnyGuitar NVSE
- [`SetOnProcessLevelChangeEventHandler`](https://geckwiki.com/index.php?title=SetOnProcessLevelChangeEventHandler): JohnnyGuitar NVSE
- [`SetOnQuestStageEventHandler`](https://geckwiki.com/index.php?title=SetOnQuestStageEventHandler): JIP LN NVSE
- [`SetOnReputationChangeEventHandler`](https://geckwiki.com/index.php?title=SetOnReputationChangeEventHandler): JohnnyGuitar NVSE
- [`SetOnTriggerDownEventHandler`](https://geckwiki.com/index.php?title=SetOnTriggerDownEventHandler): JIP LN NVSE
- [`SetOnTriggerUpEventHandler`](https://geckwiki.com/index.php?title=SetOnTriggerUpEventHandler): JIP LN NVSE
- [`SetPermanent`](https://geckwiki.com/index.php?title=SetPermanent): xNVSE
- [`SetRefVariable`](https://geckwiki.com/index.php?title=SetRefVariable): xNVSE
- [`SetScript`](https://geckwiki.com/index.php?title=SetScript): xNVSE, FOSE
- [`SetScriptDisabled`](https://geckwiki.com/index.php?title=SetScriptDisabled): JIP LN NVSE
- [`SetScriptEventDisabled`](https://geckwiki.com/index.php?title=SetScriptEventDisabled): JIP LN NVSE
- [`SetShowOffOnCornerMessageEventHandler`](https://geckwiki.com/index.php?title=SetShowOffOnCornerMessageEventHandler): ShowOff xNVSE
- [`SetVariable`](https://geckwiki.com/index.php?title=SetVariable): xNVSE
- [`StopScriptWaiting`](https://geckwiki.com/index.php?title=StopScriptWaiting): JIP LN NVSE
- [`ValidateRegex`](https://geckwiki.com/index.php?title=ValidateRegex): xNVSE
- [`While`](https://geckwiki.com/index.php?title=While): xNVSE
