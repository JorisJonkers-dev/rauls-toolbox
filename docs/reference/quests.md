# Effects, quests, dialogue

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### AddAchievement

Not described yet: known from the calls in the scripts of the games.

- **Name:** `addAchievement` in Luau, `add_achievement` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=Toggling_Objects_Tutorial))

### AddTopic

Not described yet: known from the calls in the scripts of the games.

- **Name:** `addTopic` in Luau, `add_topic` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial))

### CastImmediateOnSelf

Not described yet: known from the calls in the scripts of the games.

- **Name:** `castImmediateOnSelf` in Luau, `cast_immediate_on_self` in Python, Ruby and Rust
- **Other old names:** `CIOS`
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=CastImmediate))

### ClearActiveQuest

Clears the active quest of the player, and with it the quest targets on the map and the compass.

- **Name:** `clearActiveQuest` in Luau, `clear_active_quest` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** `quests.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=ClearActiveQuest))

### CompleteQuest

Not described yet: known from the calls in the scripts of the games.

- **Name:** `completeQuest` in Luau, `complete_quest` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=FailQuest))

### Dispel

Not described yet: known from the calls in the scripts of the games.

- **Name:** `dispel` in every language
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=CastImmediate))

### ForceActiveQuest

Not described yet: known from the calls in the scripts of the games.

- **Name:** `forceActiveQuest` in Luau, `force_active_quest` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetCurrentQuest))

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

### GetQuestCompleted

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getQuestCompleted` in Luau, `get_quest_completed` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=FailQuest))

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

### GetQuestRunning

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getQuestRunning` in Luau, `get_quest_running` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetQuestFailed))

### GetStage

Returns the highest stage of a quest that was ever set.

- **Name:** `getStage` in Luau, `get_stage` in Python, Ruby and Rust
- **Parameters:**
  - `quest`: `form`, a quest (`quest`)
- **Returns:** `int`
- **Permission:** `quests.read`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetStageAlt))

### GetStageDone

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getStageDone` in Luau, `get_stage_done` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number`: `int`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetTalkedToPC

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getTalkedToPC` in Luau, `get_talked_to_pc` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### HasMagicEffect

Not described yet: known from the calls in the scripts of the games.

- **Name:** `hasMagicEffect` in Luau, `has_magic_effect` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ActorHasEffect))

### IncrementScriptedChallenge

Not described yet: known from the calls in the scripts of the games.

- **Name:** `incrementScriptedChallenge` in Luau, `increment_scripted_challenge` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=CrippleLimb))

### IsImageSpaceActive

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isImageSpaceActive` in Luau, `is_image_space_active` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetActiveIMODs))

### IsQuestItem

Returns 1 when an item is marked as a quest item.

- **Name:** `isQuestItem` in Luau, `is_quest_item` in Python, Ruby and Rust
- **Parameters:**
  - `Item` (`item` in every language): `form`
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsQuestItem))

### IsSpellTarget

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isSpellTarget` in Luau, `is_spell_target` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=IsSpellTargetAlt))

### PlayMagicShaderVisuals

Not described yet: known from the calls in the scripts of the games.

- **Name:** `playMagicShaderVisuals` in Luau, `play_magic_shader_visuals` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number`: `float`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ToggleObjectCollision))

### ResetQuest

Not described yet: known from the calls in the scripts of the games.

- **Name:** `resetQuest` in Luau, `reset_quest` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ResetAllVariables))

### Say

Not described yet: known from the calls in the scripts of the games.

- **Name:** `say` in every language
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`
  - `number_1` (`number1` in Luau): `int`. It may be left out
  - `form_2` (`form2` in Luau): `form`. It may be left out
  - `number_2` (`number2` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SayToDone))

### SayTo

Not described yet: known from the calls in the scripts of the games.

- **Name:** `sayTo` in Luau, `say_to` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`
  - `form_2` (`form2` in Luau): `form`
  - `number_1` (`number1` in Luau): `int`. It may be left out
  - `number_2` (`number2` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=OnDeath))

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

### SetQuestObject

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setQuestObject` in Luau, `set_quest_object` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetQuestItem))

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

### SetTalkingActivatorActor

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setTalkingActivatorActor` in Luau, `set_talking_activator_actor` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)))

### StartConversation

Not described yet: known from the calls in the scripts of the games.

- **Name:** `startConversation` in Luau, `start_conversation` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`
  - `form_2` (`form2` in Luau): `form`. It may be left out
  - `form_3` (`form3` in Luau): `form`. It may be left out
  - `form_4` (`form4` in Luau): `form`. It may be left out
  - `number_1` (`number1` in Luau): `int`. It may be left out
  - `number_2` (`number2` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=How_to_script_conversation_between_two_or_more_NPCs))

### StartQuest

Starts a quest.

- **Name:** `startQuest` in Luau, `start_quest` in Python, Ruby and Rust
- **Parameters:**
  - `quest`: `form`, a quest (`quest`)
- **Returns:** `nothing`
- **Permission:** `quests.write`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=Quest_scripts))

### StopMagicShaderVisuals

Not described yet: known from the calls in the scripts of the games.

- **Name:** `stopMagicShaderVisuals` in Luau, `stop_magic_shader_visuals` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetPlayingEffectShaders))

### StopQuest

Stops a quest. Its script runs no more.

- **Name:** `stopQuest` in Luau, `stop_quest` in Python, Ruby and Rust
- **Parameters:**
  - `quest`: `form`, a quest (`quest`)
- **Returns:** `nothing`
- **Permission:** `quests.write`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=Quest_scripts))

### TriggerScreenSplatter

Not described yet: known from the calls in the scripts of the games.

- **Name:** `triggerScreenSplatter` in Luau, `trigger_screen_splatter` in Python, Ruby and Rust
- **Parameters:**
  - `number_1` (`number1` in Luau): `int`
  - `number_2` (`number2` in Luau): `float`
  - `number_3` (`number3` in Luau): `float`
  - `number_4` (`number4` in Luau): `float`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=TriggerScreenSplatterEx))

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
- [`GetQuestCompletedAlt`](https://geckwiki.com/index.php?title=GetQuestCompletedAlt): AnhNVSE
- [`GetQuestDelay`](https://geckwiki.com/index.php?title=GetQuestDelay): JohnnyGuitar NVSE
- [`GetQuestFailed`](https://geckwiki.com/index.php?title=GetQuestFailed): JohnnyGuitar NVSE, Command Extender
- [`GetQuestFlag`](https://geckwiki.com/index.php?title=GetQuestFlag): JIP LN NVSE
- [`GetQuestObjectives`](https://geckwiki.com/index.php?title=GetQuestObjectives): JIP LN NVSE
- [`GetQuests`](https://geckwiki.com/index.php?title=GetQuests): JIP LN NVSE
- [`GetSaidOnce`](https://geckwiki.com/index.php?title=GetSaidOnce): JohnnyGuitar NVSE
- `GetSpellUsageNum`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetSpellUsageNumEx`](https://geckwiki.com/index.php?title=GetSpellUsageNumEx): ShowOff xNVSE
- `GetTalkedToPCParam`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetTempEffects`](https://geckwiki.com/index.php?title=GetTempEffects): JIP LN NVSE
- [`GetTopicInfo`](https://geckwiki.com/index.php?title=GetTopicInfo): JohnnyGuitar NVSE
- [`GetTopicPrompt`](https://geckwiki.com/index.php?title=GetTopicPrompt): ppNVSE
- `GetTotalPersuasionNumber`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `IsActorTalkingThroughActivator`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`IsInDialogueWithPlayer`](https://geckwiki.com/index.php?title=IsInDialogueWithPlayer): JohnnyGuitar NVSE
- [`IsSkillMagazine`](https://geckwiki.com/index.php?title=IsSkillMagazine): JIP LN NVSE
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
