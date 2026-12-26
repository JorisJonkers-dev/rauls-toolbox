# Effects, quests, dialogue

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### ClearActiveQuest

Clears the active quest of the player, and with it the quest targets on the map and the compass.

- **Name:** `clearActiveQuest` in Luau, `clear_active_quest` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** `quests.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=ClearActiveQuest))

### GetCurrentObjective

Returns the id of the current objective.

- **Name:** `getCurrentObjective` in Luau, `get_current_objective` in Python, Ruby and Rust
- **Other old names:** `GetCurObjID`
- **Parameters:** none
- **Returns:** `int`
- **Permission:** `quests.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetCurrentObjective))

### GetObjectiveCompleted

Returns 1 when an objective of a quest is completed, and 0 when it is not.

- **Name:** `getObjectiveCompleted` in Luau, `get_objective_completed` in Python, Ruby and Rust
- **Parameters:**
  - `quest`: `form`, a quest (`quest`)
  - `objective`: `int`
- **Returns:** `int`
- **Permission:** `quests.read`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=DecompileScript))

### GetObjectiveDisplayed

Returns 1 when an objective of a quest is shown to the player, and 0 when it is not.

- **Name:** `getObjectiveDisplayed` in Luau, `get_objective_displayed` in Python, Ruby and Rust
- **Parameters:**
  - `quest`: `form`, a quest (`quest`)
  - `objective`: `int`
- **Returns:** `int`
- **Permission:** `quests.read`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=DecompileScript))

### GetQuestObjectiveCount

Returns how many objectives a quest has.

- **Name:** `getQuestObjectiveCount` in Luau, `get_quest_objective_count` in Python, Ruby and Rust
- **Other old names:** `GetObjectiveCount`
- **Parameters:**
  - `Quest` (`quest` in every language): `form`, a quest (`quest`)
- **Returns:** `int`
- **Permission:** `quests.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetQuestObjectiveCount))

### GetStage

Returns the highest stage of a quest that was ever set.

- **Name:** `getStage` in Luau, `get_stage` in Python, Ruby and Rust
- **Parameters:**
  - `quest`: `form`, a quest (`quest`)
- **Returns:** `int`
- **Permission:** `quests.read`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetStageAlt))

### IsQuestItem

Returns 1 when an item is marked as a quest item.

- **Name:** `isQuestItem` in Luau, `is_quest_item` in Python, Ruby and Rust
- **Parameters:**
  - `Item` (`item` in every language): `form`
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsQuestItem))

### SetCurrentQuest

Makes a quest the active quest.

- **Name:** `setCurrentQuest` in Luau, `set_current_quest` in Python, Ruby and Rust
- **Parameters:**
  - `quest`: `form`, a quest (`quest`)
- **Returns:** `nothing`
- **Permission:** `quests.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetCurrentQuest))

### SetObjectiveCompleted

Marks an objective of a quest as completed with 1, and takes that back with 0.

- **Name:** `setObjectiveCompleted` in Luau, `set_objective_completed` in Python, Ruby and Rust
- **Parameters:**
  - `quest`: `form`, a quest (`quest`)
  - `objective`: `int`
  - `completed`: `int`
- **Returns:** `nothing`
- **Permission:** `quests.write`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial))

### SetObjectiveDisplayed

Shows an objective of a quest to the player with 1, which starts the quest, and hides it with 0.

- **Name:** `setObjectiveDisplayed` in Luau, `set_objective_displayed` in Python, Ruby and Rust
- **Parameters:**
  - `quest`: `form`, a quest (`quest`)
  - `objective`: `int`
  - `displayed`: `int`
- **Returns:** `nothing`
- **Permission:** `quests.write`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial))

### SetQuestDelay

Sets how many seconds pass between two runs of the script of a quest; 0 stands for the default. The change is kept in the save.

- **Name:** `setQuestDelay` in Luau, `set_quest_delay` in Python, Ruby and Rust
- **Parameters:**
  - `quest`: `form`, a quest (`quest`)
  - `questDelay` (`quest_delay` in Python, Ruby and Rust): `float`
- **Returns:** `nothing`
- **Permission:** `quests.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetQuestDelay))

### SetQuestItem

Sets or clears the quest item mark of a base form: the given one, or that of the reference the function is called on. The change is kept in the save.

- **Name:** `setQuestItem` in Luau, `set_quest_item` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `Item` is given
- **Parameters:**
  - `QuestFlag` (`questFlag` in Luau, `quest_flag` in Python, Ruby and Rust): `int`
  - `Item` (`item` in every language): `form`. It may be left out
- **Returns:** `nothing`
- **Permission:** `forms.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetQuestItem))

### SetStage

Sets a stage of a quest, which starts the quest and does what the stage holds.

- **Name:** `setStage` in Luau, `set_stage` in Python, Ruby and Rust
- **Parameters:**
  - `quest`: `form`, a quest (`quest`)
  - `stage`: `int`
- **Returns:** `nothing`
- **Permission:** `quests.write`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Basic_Quest))

### StartQuest

Starts a quest.

- **Name:** `startQuest` in Luau, `start_quest` in Python, Ruby and Rust
- **Parameters:**
  - `quest`: `form`, a quest (`quest`)
- **Returns:** `nothing`
- **Permission:** `quests.write`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=Quest_scripts))

### StopQuest

Stops a quest. Its script runs no more.

- **Name:** `stopQuest` in Luau, `stop_quest` in Python, Ruby and Rust
- **Parameters:**
  - `quest`: `form`, a quest (`quest`)
- **Returns:** `nothing`
- **Permission:** `quests.write`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=Quest_scripts))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`AddDialogueTopicEntry`](https://geckwiki.com/index.php?title=AddDialogueTopicEntry): itr-nvse
- [`AddNewEffect`](https://geckwiki.com/index.php?title=AddNewEffect): JIP LN NVSE
- [`AddObjectiveTarget`](https://geckwiki.com/index.php?title=AddObjectiveTarget): JIP LN NVSE
- [`AddSpellNS`](https://geckwiki.com/index.php?title=AddSpellNS): xNVSE, FOSE
- [`CastImmediate`](https://geckwiki.com/index.php?title=CastImmediate): JIP LN NVSE
- [`ClearDialogueTopicOverrides`](https://geckwiki.com/index.php?title=ClearDialogueTopicOverrides): itr-nvse
- [`DialogResponseAddRelatedTopic`](https://geckwiki.com/index.php?title=DialogResponseAddRelatedTopic): JohnnyGuitar NVSE
- [`DialogResponseRelatedGetAll`](https://geckwiki.com/index.php?title=DialogResponseRelatedGetAll): JohnnyGuitar NVSE
- [`FailQuest`](https://geckwiki.com/index.php?title=FailQuest): JIP LN NVSE, ButcherPete FOSE
- [`GetActiveEffects`](https://geckwiki.com/index.php?title=GetActiveEffects): JIP LN NVSE
- [`GetActiveEffectsInfo`](https://geckwiki.com/index.php?title=GetActiveEffectsInfo): JIP PP LN NVSE
- [`GetActiveObjectives`](https://geckwiki.com/index.php?title=GetActiveObjectives): JIP LN NVSE
- [`GetActiveQuest`](https://geckwiki.com/index.php?title=GetActiveQuest): JIP LN NVSE
- [`GetActorEffectType`](https://geckwiki.com/index.php?title=GetActorEffectType): JohnnyGuitar NVSE
- [`GetActorUnarmedEffect`](https://geckwiki.com/index.php?title=GetActorUnarmedEffect): JIP LN NVSE
- [`GetAddictionChance`](https://geckwiki.com/index.php?title=GetAddictionChance): JIP LN NVSE
- [`GetAddictionEffect`](https://geckwiki.com/index.php?title=GetAddictionEffect): JIP LN NVSE
- [`GetBaseEffectArchetype`](https://geckwiki.com/index.php?title=GetBaseEffectArchetype): JohnnyGuitar NVSE
- [`GetBaseEffectAV`](https://geckwiki.com/index.php?title=GetBaseEffectAV): JohnnyGuitar NVSE
- [`GetBaseEffectFlag`](https://geckwiki.com/index.php?title=GetBaseEffectFlag): JIP LN NVSE
- [`GetBaseEffectScript`](https://geckwiki.com/index.php?title=GetBaseEffectScript): JIP LN NVSE
- `GetDialogueEmotion`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetDialogueEmotionValue`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetDialogueInfoFlags`](https://geckwiki.com/index.php?title=GetDialogueInfoFlags): itr-nvse
- [`GetDisplayedDialogueInfos`](https://geckwiki.com/index.php?title=GetDisplayedDialogueInfos): itr-nvse
- [`GetEffectFlag`](https://geckwiki.com/index.php?title=GetEffectFlag): JIP LN NVSE
- [`GetEffectShaderTexturePath`](https://geckwiki.com/index.php?title=GetEffectShaderTexturePath): JohnnyGuitar NVSE
- [`GetEffectShaderTraitNumeric`](https://geckwiki.com/index.php?title=GetEffectShaderTraitNumeric): JohnnyGuitar NVSE
- [`GetIngestibleFlag`](https://geckwiki.com/index.php?title=GetIngestibleFlag): JIP LN NVSE
- [`GetIsPoison`](https://geckwiki.com/index.php?title=GetIsPoison): JIP LN NVSE
- `GetNoRumors`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetNthActorEffect`](https://geckwiki.com/index.php?title=GetNthActorEffect): JIP LN NVSE
- [`GetNthEffectBase`](https://geckwiki.com/index.php?title=GetNthEffectBase): JIP LN NVSE
- [`GetNthEffectTraitNumeric`](https://geckwiki.com/index.php?title=GetNthEffectTraitNumeric): JIP LN NVSE
- [`GetNthQuestObjective`](https://geckwiki.com/index.php?title=GetNthQuestObjective): xNVSE, FOSE
- [`GetNumActorEffects`](https://geckwiki.com/index.php?title=GetNumActorEffects): JIP LN NVSE
- [`GetNumEffects`](https://geckwiki.com/index.php?title=GetNumEffects): JIP LN NVSE
- [`GetObjectEffect`](https://geckwiki.com/index.php?title=GetObjectEffect): xNVSE, FOSE
- [`GetObjectiveHasTarget`](https://geckwiki.com/index.php?title=GetObjectiveHasTarget): JIP LN NVSE
- [`GetObjectiveTargets`](https://geckwiki.com/index.php?title=GetObjectiveTargets): JIP LN NVSE
- [`GetObjectiveText`](https://geckwiki.com/index.php?title=GetObjectiveText): JIP LN NVSE
- [`GetParentTopic`](https://geckwiki.com/index.php?title=GetParentTopic): JohnnyGuitar NVSE
- `GetPersuasionNumber`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetQuestCompleted`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetQuestCompletedAlt`](https://geckwiki.com/index.php?title=GetQuestCompletedAlt): AnhNVSE
- [`GetQuestDelay`](https://geckwiki.com/index.php?title=GetQuestDelay): JohnnyGuitar NVSE
- [`GetQuestFailed`](https://geckwiki.com/index.php?title=GetQuestFailed): JohnnyGuitar NVSE, Command Extender
- [`GetQuestFlag`](https://geckwiki.com/index.php?title=GetQuestFlag): JIP LN NVSE
- [`GetQuestObjectives`](https://geckwiki.com/index.php?title=GetQuestObjectives): JIP LN NVSE
- `GetQuestRunning`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetQuests`](https://geckwiki.com/index.php?title=GetQuests): JIP LN NVSE
- [`GetSaidOnce`](https://geckwiki.com/index.php?title=GetSaidOnce): JohnnyGuitar NVSE
- `GetSpellUsageNum`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetSpellUsageNumEx`](https://geckwiki.com/index.php?title=GetSpellUsageNumEx): ShowOff xNVSE
- `GetStageDone`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetTalkedToPC`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetTalkedToPCParam`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetTempEffects`](https://geckwiki.com/index.php?title=GetTempEffects): JIP LN NVSE
- [`GetTopicInfo`](https://geckwiki.com/index.php?title=GetTopicInfo): JohnnyGuitar NVSE
- [`GetTopicPrompt`](https://geckwiki.com/index.php?title=GetTopicPrompt): ppNVSE
- `GetTotalPersuasionNumber`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `HasMagicEffect`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `IsActorTalkingThroughActivator`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`IsInDialogueWithPlayer`](https://geckwiki.com/index.php?title=IsInDialogueWithPlayer): JohnnyGuitar NVSE
- [`IsSkillMagazine`](https://geckwiki.com/index.php?title=IsSkillMagazine): JIP LN NVSE
- `IsSpellTarget`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `IsTalkingActivatorActor`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`ModNthTempEffectTimeLeft`](https://geckwiki.com/index.php?title=ModNthTempEffectTimeLeft): JohnnyGuitar NVSE
- [`RemoveNthEffect`](https://geckwiki.com/index.php?title=RemoveNthEffect): JIP LN NVSE
- [`RemoveNthTempEffect`](https://geckwiki.com/index.php?title=RemoveNthTempEffect): JIP LN NVSE
- [`RemoveObjectiveTarget`](https://geckwiki.com/index.php?title=RemoveObjectiveTarget): JIP LN NVSE
- [`SayTo_GetTopic`](https://geckwiki.com/index.php?title=SayTo_GetTopic): ShowOff xNVSE
- [`SayTo_GetTopicInfo`](https://geckwiki.com/index.php?title=SayTo_GetTopicInfo): ShowOff xNVSE
- [`SetActiveEffectsInfo`](https://geckwiki.com/index.php?title=SetActiveEffectsInfo): JIP PP LN NVSE
- [`SetActorUnarmedEffect`](https://geckwiki.com/index.php?title=SetActorUnarmedEffect): JIP LN NVSE
- [`SetAddictionChance`](https://geckwiki.com/index.php?title=SetAddictionChance): JIP LN NVSE
- [`SetAddictionEffect`](https://geckwiki.com/index.php?title=SetAddictionEffect): JIP LN NVSE
- [`SetBaseEffectFlag`](https://geckwiki.com/index.php?title=SetBaseEffectFlag): JIP LN NVSE
- [`SetBaseEffectScript`](https://geckwiki.com/index.php?title=SetBaseEffectScript): JIP LN NVSE
- [`SetDialogueInfoFlags`](https://geckwiki.com/index.php?title=SetDialogueInfoFlags): itr-nvse
- [`SetDialogueTopicEntryAlpha`](https://geckwiki.com/index.php?title=SetDialogueTopicEntryAlpha): itr-nvse
- [`SetDialogueTopicHidden`](https://geckwiki.com/index.php?title=SetDialogueTopicHidden): itr-nvse
- [`SetDialogueTopicOrder`](https://geckwiki.com/index.php?title=SetDialogueTopicOrder): itr-nvse
- [`SetEffectFlag`](https://geckwiki.com/index.php?title=SetEffectFlag): JIP LN NVSE
- [`SetEffectShaderTexturePath`](https://geckwiki.com/index.php?title=SetEffectShaderTexturePath): JohnnyGuitar NVSE
- [`SetEffectShaderTraitNumeric`](https://geckwiki.com/index.php?title=SetEffectShaderTraitNumeric): JohnnyGuitar NVSE
- [`SetIngestibleFlag`](https://geckwiki.com/index.php?title=SetIngestibleFlag): JIP LN NVSE
- [`SetNthEffectBase`](https://geckwiki.com/index.php?title=SetNthEffectBase): JIP LN NVSE
- [`SetNthEffectTraitNumeric`](https://geckwiki.com/index.php?title=SetNthEffectTraitNumeric): JIP LN NVSE
- [`SetObjectEffect`](https://geckwiki.com/index.php?title=SetObjectEffect): JIP LN NVSE, Command Extender
- [`SetObjectiveNthTarget`](https://geckwiki.com/index.php?title=SetObjectiveNthTarget): JIP LN NVSE
- [`SetObjectiveText`](https://geckwiki.com/index.php?title=SetObjectiveText): JIP LN NVSE
- [`SetQuestFlag`](https://geckwiki.com/index.php?title=SetQuestFlag): JIP LN NVSE
- [`SetSaidOnce`](https://geckwiki.com/index.php?title=SetSaidOnce): JohnnyGuitar NVSE
- [`SetStageAlt`](https://geckwiki.com/index.php?title=SetStageAlt): JIP LN NVSE
- [`ToggleQuestMessages`](https://geckwiki.com/index.php?title=ToggleQuestMessages): ShowOff xNVSE
- [`TopicGetAllTopicInfos`](https://geckwiki.com/index.php?title=TopicGetAllTopicInfos): SUP NVSE
- [`TopicGetType`](https://geckwiki.com/index.php?title=TopicGetType): SUP NVSE
- [`TopicInfoAddChoice`](https://geckwiki.com/index.php?title=TopicInfoAddChoice): SUP NVSE
- [`TopicInfoGetAllChoices`](https://geckwiki.com/index.php?title=TopicInfoGetAllChoices): SUP NVSE
- [`TopicInfoGetChoiceCount`](https://geckwiki.com/index.php?title=TopicInfoGetChoiceCount): SUP NVSE
- [`TopicInfoGetResponseStrings`](https://geckwiki.com/index.php?title=TopicInfoGetResponseStrings): ShowOff xNVSE
- [`TopicInfoHasChoice`](https://geckwiki.com/index.php?title=TopicInfoHasChoice): SUP NVSE
- [`TopicInfoReplaceChoice`](https://geckwiki.com/index.php?title=TopicInfoReplaceChoice): SUP NVSE
- [`TopicInfoSetFlagsHigh`](https://geckwiki.com/index.php?title=TopicInfoSetFlagsHigh): SUP NVSE
- [`TopicInfoSetFlagsLow`](https://geckwiki.com/index.php?title=TopicInfoSetFlagsLow): SUP NVSE
- [`TopicInfoSetNthResponseString`](https://geckwiki.com/index.php?title=TopicInfoSetNthResponseString): ShowOff xNVSE
- [`TopicInfoSetPrompt`](https://geckwiki.com/index.php?title=TopicInfoSetPrompt): SUP NVSE
- [`TopicInfoSetResponseStrings`](https://geckwiki.com/index.php?title=TopicInfoSetResponseStrings): ShowOff xNVSE
- [`TopicInfoSetSaidOnce`](https://geckwiki.com/index.php?title=TopicInfoSetSaidOnce): SUP NVSE
- [`TopicSetFlags`](https://geckwiki.com/index.php?title=TopicSetFlags): SUP NVSE
- [`TopicSetPriority`](https://geckwiki.com/index.php?title=TopicSetPriority): SUP NVSE
