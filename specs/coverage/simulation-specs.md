---
topic: simulation-specs
system: coverage
status: draft
---

# Specs: First systems of the simulation (actors, combat, quests, dialogue, inventory, world)

## Scope

The spec files of this group, counted by the rule of [the map](README.md#how-the-counts-are-made): 11 spec files, 333 claims (272 documented, 0 observed, 0 analysed, 61 hypothesis, 0 refuted). Counts, names, ids and the files' own question sentences only; what a claim says is in its spec file. Open questions are quoted from the spec files and the observation files; none is answered here.

Function and event pages of script extenders that these files cite for a fact about the original game stay on the to-do lists of their own groups: what the function itself does has no claim yet.

## Spec files

| Spec file | Claims | documented | observed | analysed | hypothesis | refuted | Open questions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [actors/actor-values.md](../actors/actor-values.md) | 44 | 40 | 0 | 0 | 4 | 0 | 9 |
| [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md) | 30 | 23 | 0 | 0 | 7 | 0 | 10 |
| [actors/factions.md](../actors/factions.md) | 30 | 25 | 0 | 0 | 5 | 0 | 9 |
| [actors/noticing.md](../actors/noticing.md) | 25 | 21 | 0 | 0 | 4 | 0 | 9 |
| [combat/hit-damage.md](../combat/hit-damage.md) | 46 | 37 | 0 | 0 | 9 | 0 | 11 |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | 28 | 26 | 0 | 0 | 2 | 0 | 11 |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 35 | 28 | 0 | 0 | 7 | 0 | 13 |
| [inventory/leveled-lists.md](../inventory/leveled-lists.md) | 23 | 15 | 0 | 0 | 8 | 0 | 6 |
| [inventory/stacks.md](../inventory/stacks.md) | 9 | 6 | 0 | 0 | 3 | 0 | 1 |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 33 | 27 | 0 | 0 | 6 | 0 | 10 |
| [world/ground-for-paths.md](../world/ground-for-paths.md) | 30 | 24 | 0 | 0 | 6 | 0 | 9 |
| **Total** | 333 | 272 | 0 | 0 | 61 | 0 | 98 |

## Pages cited

Pages the spec files of this group name in their Sources tables; the saved date is the one the spec file states. A page counts as covered in [the map](README.md) when its address is the source of a claim.

| Page | Address | Saved | Cited by |
| --- | --- | --- | --- |
| GECK Wiki, Stats List | https://geckwiki.com/index.php?title=Stats_List&oldid=35783 | 2026-11-21 | actor-values, hit-damage, tasks-of-a-person, factions |
| fopdoc, NPC_ | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html | read 2026-12-24 | actor-values, leveled-lists, tasks-of-a-person, factions |
| GECK Wiki, GetChallengeForm1 | https://geckwiki.com/index.php?title=GetChallengeForm1&oldid=24614 | 2026-11-21 | actor-values |
| GECK Wiki, GetActorValueName | https://geckwiki.com/index.php?title=GetActorValueName&oldid=32352 | 2026-11-21 | actor-values |
| GECK Wiki, ModActorValueAlt | https://geckwiki.com/index.php?title=ModActorValueAlt&oldid=30611 | 2026-11-21 | actor-values |
| GECK Wiki, How to use the Add Actor Value Mult entry point | https://geckwiki.com/index.php?title=How_to_use_the_Add_Actor_Value_Mult_entry_point&oldid=34730 | 2026-11-21 | actor-values |
| GECK Wiki, SetOnActorValueChangeEventHandler | https://geckwiki.com/index.php?title=SetOnActorValueChangeEventHandler&oldid=39784 | 2026-11-21 | actor-values |
| GECK Wiki, GetPerkEligibility | https://geckwiki.com/index.php?title=GetPerkEligibility&oldid=40266 | 2026-11-21 | actor-values |
| GECK Wiki, CrippleLimb | https://geckwiki.com/index.php?title=CrippleLimb&oldid=36098 | 2026-11-21 | actor-values |
| GECK Wiki, IsLimbCrippled | https://geckwiki.com/index.php?title=IsLimbCrippled&oldid=34982 | 2026-11-21 | actor-values |
| GECK Wiki, GetCrippledLimbsAsBitMask | https://geckwiki.com/index.php?title=GetCrippledLimbsAsBitMask&oldid=27381 | 2026-11-21 | actor-values |
| fopdoc, DEHY | https://tes5edit.github.io/fopdoc/FalloutNV/Records/DEHY.html | read 2026-12-24 | actor-values |
| GECK Wiki, GetHardcoreStageThreshold | https://geckwiki.com/index.php?title=GetHardcoreStageThreshold&oldid=41232 | 2026-11-21 | actor-values |
| GECK Wiki, GetHardcoreStageEffect | https://geckwiki.com/index.php?title=GetHardcoreStageEffect&oldid=41231 | 2026-11-21 | actor-values |
| GECK Wiki, GetHardcoreTracking | https://geckwiki.com/index.php?title=GetHardcoreTracking&oldid=41235 | 2026-11-21 | actor-values |
| GECK Wiki, GetActorValueModifier | https://geckwiki.com/index.php?title=GetActorValueModifier&oldid=29341 | 2026-11-21 | actor-values |
| GECK Wiki, DamageActorValueAlt | https://geckwiki.com/index.php?title=DamageActorValueAlt&oldid=30612 | 2026-11-21 | actor-values |
| GECK Wiki, RestoreActorValueAlt | https://geckwiki.com/index.php?title=RestoreActorValueAlt&oldid=30610 | 2026-11-21 | actor-values |
| GECK Wiki, GetActorValueDamage | https://geckwiki.com/index.php?title=GetActorValueDamage&oldid=29487 | 2026-11-21 | actor-values |
| GECK Wiki, ForceActorValueAlt | https://geckwiki.com/index.php?title=ForceActorValueAlt&oldid=30613 | 2026-11-21 | actor-values |
| GECK Wiki, SetActorValueAlt | https://geckwiki.com/index.php?title=SetActorValueAlt&oldid=30609 | 2026-11-21 | actor-values |
| GECK Wiki, ModBaseActorValue | https://geckwiki.com/index.php?title=ModBaseActorValue&oldid=31161 | 2026-11-21 | actor-values |
| GECK Wiki, GetThresholdedActorValue | https://geckwiki.com/index.php?title=GetThresholdedActorValue&oldid=30352 | 2026-11-21 | actor-values, noticing |
| GECK Wiki, SetSpeedMult | https://geckwiki.com/index.php?title=SetSpeedMult&oldid=22297 | 2026-11-21 | actor-values |
| GECK Wiki, GetEncumbranceRate | https://geckwiki.com/index.php?title=GetEncumbranceRate&oldid=29434 | 2026-11-21 | actor-values |
| GECK Wiki, Settings | https://geckwiki.com/index.php?title=Settings&oldid=34339 | 2026-11-21 | actor-values, hit-damage, time-and-cell-reset, tasks-of-a-person, factions, noticing |
| GECK Wiki, GetNthEffectTraitNumeric | https://geckwiki.com/index.php?title=GetNthEffectTraitNumeric&oldid=20057 | 2026-11-21 | actor-values |
| GECK Wiki, GetTempEffects | https://geckwiki.com/index.php?title=GetTempEffects&oldid=20872 | 2026-11-21 | actor-values |
| GECK Wiki, GetActiveEffectsInfo | https://geckwiki.com/index.php?title=GetActiveEffectsInfo&oldid=38201 | 2026-11-21 | actor-values |
| GECK Wiki, GetBaseEffectArchetype | https://geckwiki.com/index.php?title=GetBaseEffectArchetype&oldid=20049 | 2026-11-21 | actor-values |
| GECK Wiki, GetBaseEffectAV | https://geckwiki.com/index.php?title=GetBaseEffectAV&oldid=20972 | 2026-11-21 | actor-values |
| fopdoc, MGEF | https://tes5edit.github.io/fopdoc/FalloutNV/Records/MGEF.html | read 2026-12-24 | actor-values |
| GECK Wiki, GetBaseEffectFlag | https://geckwiki.com/index.php?title=GetBaseEffectFlag&oldid=31582 | 2026-11-21 | actor-values |
| GECK Wiki, GetActorEffectType | https://geckwiki.com/index.php?title=GetActorEffectType&oldid=22569 | 2026-11-21 | actor-values |
| GECK Wiki, ITR:OnEffectApplied | https://geckwiki.com/index.php?title=ITR:OnEffectApplied&oldid=40979 | 2026-11-21 | actor-values |
| fopdoc, PERK | https://tes5edit.github.io/fopdoc/FalloutNV/Records/PERK.html | read 2026-12-24 | actor-values |
| GECK Wiki, GetNthPerkEntryFunction | https://geckwiki.com/index.php?title=GetNthPerkEntryFunction&oldid=29914 | 2026-11-21 | actor-values, factions, noticing |
| GECK Wiki, GetPerkModifier | https://geckwiki.com/index.php?title=GetPerkModifier&oldid=29952 | 2026-11-21 | actor-values, conditions-and-topics |
| GECK Wiki, HasPerkRank | https://geckwiki.com/index.php?title=HasPerkRank&oldid=34315 | 2026-11-21 | actor-values |
| GECK Wiki, GetAltPerkRank | https://geckwiki.com/index.php?title=GetAltPerkRank&oldid=34033 | 2026-11-21 | actor-values |
| GECK Wiki, GetPerkConditions | https://geckwiki.com/index.php?title=GetPerkConditions&oldid=40270 | 2026-11-21 | actor-values |
| GECK Wiki, One:OnDamageCalc | https://geckwiki.com/index.php?title=One:OnDamageCalc&oldid=41176 | 2026-11-21 | hit-damage |
| GECK Wiki, One:OnPreDamageCalc | https://geckwiki.com/index.php?title=One:OnPreDamageCalc&oldid=41168 | 2026-11-21 | hit-damage |
| GECK Wiki, GetOnDamageCalcFlag | https://geckwiki.com/index.php?title=GetOnDamageCalcFlag&oldid=41074 | 2026-11-21 | hit-damage |
| GECK Wiki, One:OnCritChanceCalc | https://geckwiki.com/index.php?title=One:OnCritChanceCalc&oldid=41166 | 2026-11-21 | hit-damage |
| GECK Wiki, SetConditionDamagePenalty | https://geckwiki.com/index.php?title=SetConditionDamagePenalty&oldid=38906 | 2026-11-21 | hit-damage |
| GECK Wiki, Weapons | https://geckwiki.com/index.php?title=Weapons&oldid=41177 | 2026-11-21 | hit-damage, noticing |
| GECK Wiki, GetOnDamageCalcNumb | https://geckwiki.com/index.php?title=GetOnDamageCalcNumb&oldid=41104 | 2026-11-21 | hit-damage |
| GECK Wiki, SetOnHitEventHandler | https://geckwiki.com/index.php?title=SetOnHitEventHandler&oldid=29766 | 2026-11-21 | hit-damage |
| GECK Wiki, GetHitProjectile | https://geckwiki.com/index.php?title=GetHitProjectile&oldid=34585 | 2026-11-21 | hit-damage |
| GECK Wiki, Critical Tricks | https://geckwiki.com/index.php?title=Critical_Tricks&oldid=1202 | 2026-11-21 | hit-damage |
| GECK Wiki, One:OnCritDamageCalc | https://geckwiki.com/index.php?title=One:OnCritDamageCalc&oldid=41167 | 2026-11-21 | hit-damage |
| GECK Wiki, GetWeaponCritFlags | https://geckwiki.com/index.php?title=GetWeaponCritFlags&oldid=31614 | 2026-11-21 | hit-damage |
| GECK Wiki, One:OnDamageCalcDTCalc | https://geckwiki.com/index.php?title=One:OnDamageCalcDTCalc&oldid=41170 | 2026-11-21 | hit-damage |
| GECK Wiki, One:OnAfterArmorHitDamageCalc | https://geckwiki.com/index.php?title=One:OnAfterArmorHitDamageCalc&oldid=41174 | 2026-11-21 | hit-damage |
| GECK Wiki, SetArmorConditionPenalty | https://geckwiki.com/index.php?title=SetArmorConditionPenalty&oldid=33920 | 2026-11-21 | hit-damage |
| GECK Wiki, GetArmorDT | https://geckwiki.com/index.php?title=GetArmorDT&oldid=34303 | 2026-11-21 | hit-damage |
| GECK Wiki, GetArmorEffectiveDT | https://geckwiki.com/index.php?title=GetArmorEffectiveDT&oldid=38507 | 2026-11-21 | hit-damage |
| GECK Wiki, GetArmorEffectiveDR | https://geckwiki.com/index.php?title=GetArmorEffectiveDR&oldid=38508 | 2026-11-21 | hit-damage |
| GECK Wiki, GetAmmoEffectTraitNumeric | https://geckwiki.com/index.php?title=GetAmmoEffectTraitNumeric&oldid=31821 | 2026-11-21 | hit-damage |
| fopdoc, AMEF | https://tes5edit.github.io/fopdoc/FalloutNV/Records/AMEF.html | read 2026-12-24 | hit-damage |
| GECK Wiki, One:OnDamageLimbCalc | https://geckwiki.com/index.php?title=One:OnDamageLimbCalc&oldid=41175 | 2026-11-21 | hit-damage |
| GECK Wiki, DismemberLimb | https://geckwiki.com/index.php?title=DismemberLimb&oldid=21153 | 2026-11-21 | hit-damage |
| GECK Wiki, FakeHit | https://geckwiki.com/index.php?title=FakeHit&oldid=40339 | 2026-11-21 | hit-damage |
| GECK Wiki, GetWeaponLimbDamageMult | https://geckwiki.com/index.php?title=GetWeaponLimbDamageMult&oldid=30044 | 2026-11-21 | hit-damage |
| GECK Wiki, SetDamageToArmorMaxPercent | https://geckwiki.com/index.php?title=SetDamageToArmorMaxPercent&oldid=38701 | 2026-11-21 | hit-damage |
| GECK Wiki, GetWeaponOnHitSetting | https://geckwiki.com/index.php?title=GetWeaponOnHitSetting&oldid=20897 | 2026-11-21 | hit-damage |
| GECK Wiki, ITR:OnPreHitDamage | https://geckwiki.com/index.php?title=ITR:OnPreHitDamage&oldid=40986 | 2026-11-21 | hit-damage |
| GECK Wiki, OnHit | https://geckwiki.com/index.php?title=OnHit&oldid=32832 | 2026-11-21 | hit-damage, noticing |
| GECK Wiki, OnHitWith | https://geckwiki.com/index.php?title=OnHitWith&oldid=32847 | 2026-11-21 | hit-damage |
| GECK Wiki, GetHitExtendedFlag | https://geckwiki.com/index.php?title=GetHitExtendedFlag&oldid=36572 | 2026-11-21 | hit-damage, noticing |
| GECK Wiki, OnDeath | https://geckwiki.com/index.php?title=OnDeath&oldid=32842 | 2026-11-21 | hit-damage |
| GECK Wiki, SetJohnnyOnDyingEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnDyingEventHandler&oldid=30819 | 2026-11-21 | hit-damage |
| GECK Wiki, GetQuestFlag | https://geckwiki.com/index.php?title=GetQuestFlag&oldid=38689 | 2026-11-21 | stages-and-objectives, conditions-and-topics |
| GECK Wiki, Quest and Dialogue Tutorial | https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 | 2026-11-21 | stages-and-objectives, conditions-and-topics, tasks-of-a-person |
| fopdoc, QUST | https://tes5edit.github.io/fopdoc/FalloutNV/Records/QUST.html | read 2026-12-24 | stages-and-objectives, conditions-and-topics |
| GECK Wiki, SetQuestFlag | https://geckwiki.com/index.php?title=SetQuestFlag&oldid=38688 | 2026-11-21 | stages-and-objectives |
| GECK Wiki, Quest scripts | https://geckwiki.com/index.php?title=Quest_scripts&oldid=31536 | 2026-11-21 | stages-and-objectives |
| GECK Wiki, GetQuestCompletedAlt | https://geckwiki.com/index.php?title=GetQuestCompletedAlt&oldid=33270 | 2026-11-21 | stages-and-objectives |
| GECK Wiki, GetQuests | https://geckwiki.com/index.php?title=GetQuests&oldid=33253 | 2026-11-21 | stages-and-objectives |
| GECK Wiki, SetQuestDelay | https://geckwiki.com/index.php?title=SetQuestDelay&oldid=39437 | 2026-11-21 | stages-and-objectives |
| GECK Wiki, Bethsoft Tutorial Basic Quest | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Basic_Quest&oldid=35638 | 2026-11-21 | stages-and-objectives |
| GECK Wiki, SetOnQuestStageEventHandler | https://geckwiki.com/index.php?title=SetOnQuestStageEventHandler&oldid=23746 | 2026-11-21 | stages-and-objectives |
| GECK Wiki, SetStageAlt | https://geckwiki.com/index.php?title=SetStageAlt&oldid=32203 | 2026-11-21 | stages-and-objectives |
| GECK Wiki, GetQuestObjectives | https://geckwiki.com/index.php?title=GetQuestObjectives&oldid=31228 | 2026-11-21 | stages-and-objectives |
| GECK Wiki, ClearActiveQuest | https://geckwiki.com/index.php?title=ClearActiveQuest&oldid=34078 | 2026-11-21 | stages-and-objectives |
| GECK Wiki, GetActiveQuest | https://geckwiki.com/index.php?title=GetActiveQuest&oldid=40600 | 2026-11-21 | stages-and-objectives |
| GECK Wiki, AddObjectiveTarget | https://geckwiki.com/index.php?title=AddObjectiveTarget&oldid=40734 | 2026-11-21 | stages-and-objectives |
| GECK Wiki, RemoveObjectiveTarget | https://geckwiki.com/index.php?title=RemoveObjectiveTarget&oldid=40733 | 2026-11-21 | stages-and-objectives |
| fopdoc, CTDA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html | read 2026-12-24 | conditions-and-topics, tasks-of-a-person, factions |
| GECK Wiki, GetConditionFormOneInt | https://geckwiki.com/index.php?title=GetConditionFormOneInt&oldid=39699 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, GetConditionFormThreeCount | https://geckwiki.com/index.php?title=GetConditionFormThreeCount&oldid=39723 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, EvalConditionListFormOne | https://geckwiki.com/index.php?title=EvalConditionListFormOne&oldid=39708 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, ConditionPrint | https://geckwiki.com/index.php?title=ConditionPrint&oldid=27217 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, CallFunctionCond | https://geckwiki.com/index.php?title=CallFunctionCond&oldid=29587 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, How to conditionalize dialogue based on multiple variables | https://geckwiki.com/index.php?title=How_to_conditionalize_dialogue_based_on_multiple_variables&oldid=4186 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, Using Complex Conditions | https://geckwiki.com/index.php?title=Using_Complex_Conditions&oldid=34449 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, GetConditionFormOneCount | https://geckwiki.com/index.php?title=GetConditionFormOneCount&oldid=39698 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, GetConditionFormTwoCount | https://geckwiki.com/index.php?title=GetConditionFormTwoCount&oldid=39709 | 2026-11-21 | conditions-and-topics |
| fopdoc, DIAL | https://tes5edit.github.io/fopdoc/FalloutNV/Records/DIAL.html | read 2026-12-24 | conditions-and-topics |
| GECK Wiki, TopicGetType | https://geckwiki.com/index.php?title=TopicGetType&oldid=31673 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, TopicSetPriority | https://geckwiki.com/index.php?title=TopicSetPriority&oldid=34526 | 2026-11-21 | conditions-and-topics |
| fopdoc, INFO | https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html | read 2026-12-24 | conditions-and-topics |
| GECK Wiki, How to script conversation between two or more NPCs | https://geckwiki.com/index.php?title=How_to_script_conversation_between_two_or_more_NPCs&oldid=34378 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, TopicInfoSetSaidOnce | https://geckwiki.com/index.php?title=TopicInfoSetSaidOnce&oldid=40349 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, GetDialogueInfoFlags | https://geckwiki.com/index.php?title=GetDialogueInfoFlags&oldid=40065 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, GetTopicPrompt | https://geckwiki.com/index.php?title=GetTopicPrompt&oldid=37559 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, SetDialogueTopicOrder | https://geckwiki.com/index.php?title=SetDialogueTopicOrder&oldid=40968 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, SayToDone | https://geckwiki.com/index.php?title=SayToDone&oldid=32860 | 2026-11-21 | conditions-and-topics |
| GECK Wiki, Three Way Conversation Tutorial | https://geckwiki.com/index.php?title=Three_Way_Conversation_Tutorial&oldid=35641 | 2026-11-21 | conditions-and-topics |
| fopdoc, LVLI | https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLI.html | read 2026-12-24 | leveled-lists |
| fopdoc, LVLN | https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLN.html | read 2026-12-24 | leveled-lists |
| fopdoc, LVLC | https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLC.html | read 2026-12-24 | leveled-lists |
| fopdoc, COED | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/COED.html | read 2026-12-24 | leveled-lists, time-and-cell-reset |
| GECK Wiki, GetNthLevItemLevel | https://geckwiki.com/index.php?title=GetNthLevItemLevel&oldid=29912 | 2026-11-21 | leveled-lists |
| GECK Wiki, GetNthLevItemCount | https://geckwiki.com/index.php?title=GetNthLevItemCount&oldid=29911 | 2026-11-21 | leveled-lists |
| GECK Wiki, GetChanceNone | https://geckwiki.com/index.php?title=GetChanceNone&oldid=29049 | 2026-11-21 | leveled-lists |
| GECK Wiki, GetChanceNoneGlobal | https://geckwiki.com/index.php?title=GetChanceNoneGlobal&oldid=29050 | 2026-11-21 | leveled-lists |
| GECK Wiki, GetLeveledListFlags | https://geckwiki.com/index.php?title=GetLeveledListFlags&oldid=31601 | 2026-11-21 | leveled-lists |
| GECK Wiki, LeveledListAddForm | https://geckwiki.com/index.php?title=LeveledListAddForm&oldid=31805 | 2026-11-21 | leveled-lists |
| GECK Wiki, LeveledListRemoveForm | https://geckwiki.com/index.php?title=LeveledListRemoveForm&oldid=30163 | 2026-11-21 | leveled-lists |
| GECK Wiki, BaseAddItemHealth | https://geckwiki.com/index.php?title=BaseAddItemHealth&oldid=40538 | 2026-11-21 | leveled-lists |
| GECK Wiki, AddItemAlt | https://geckwiki.com/index.php?title=AddItemAlt&oldid=39730 | 2026-11-21 | leveled-lists |
| GECK Wiki, Bethsoft Tutorial NPC population | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424 | 2026-11-21 | leveled-lists, tasks-of-a-person |
| fopdoc, ECZN | https://tes5edit.github.io/fopdoc/FalloutNV/Records/ECZN.html | read 2026-12-24 | leveled-lists, time-and-cell-reset |
| GECK Wiki, GetZoneFlag | https://geckwiki.com/index.php?title=GetZoneFlag&oldid=31619 | 2026-11-21 | leveled-lists |
| GECK Wiki, GetCellEncounterZone | https://geckwiki.com/index.php?title=GetCellEncounterZone&oldid=40233 | 2026-11-21 | leveled-lists |
| GECK Wiki, GetWorldspaceEncounterZone | https://geckwiki.com/index.php?title=GetWorldspaceEncounterZone&oldid=31777 | 2026-11-21 | leveled-lists |
| GECK Wiki, GetRefEncounterZone | https://geckwiki.com/index.php?title=GetRefEncounterZone&oldid=31774 | 2026-11-21 | leveled-lists |
| GECK Wiki, GetZoneLevel | https://geckwiki.com/index.php?title=GetZoneLevel&oldid=30802 | 2026-11-21 | leveled-lists |
| fopdoc, REFR | https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html | read 2026-12-24 | leveled-lists, tasks-of-a-person, ground-for-paths, stacks |
| GECK Wiki, Bethsoft Tutorial Non-NPC population | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Non-NPC_population&oldid=34426 | 2026-11-21 | leveled-lists |
| fopdoc, ACBS | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html | read 2026-12-24 | leveled-lists, tasks-of-a-person, factions, ground-for-paths |
| GECK Wiki, GetActorLevelingData | https://geckwiki.com/index.php?title=GetActorLevelingData&oldid=13914 | 2026-11-21 | leveled-lists |
| GECK Wiki, Engine Bugs (Fallout New Vegas) | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)&oldid=37312 | 2026-11-21 | leveled-lists, time-and-cell-reset |
| GECK Wiki, List of Fallout 3 Global Variables | https://geckwiki.com/index.php?title=List_of_Fallout_3_Global_Variables&oldid=34415 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, SetGameHour | https://geckwiki.com/index.php?title=SetGameHour&oldid=26598 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, GetGameDaysPassed | https://geckwiki.com/index.php?title=GetGameDaysPassed&oldid=40378 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, FreezeTime | https://geckwiki.com/index.php?title=FreezeTime&oldid=34599 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, GetGlobalTimeMultiplier | https://geckwiki.com/index.php?title=GetGlobalTimeMultiplier&oldid=32547 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, IsCellExpiredEx | https://geckwiki.com/index.php?title=IsCellExpiredEx&oldid=41281 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, GetExteriorCellState | https://geckwiki.com/index.php?title=GetExteriorCellState&oldid=41302 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, OnReset | https://geckwiki.com/index.php?title=OnReset&oldid=32855 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, IsCellExpired | https://geckwiki.com/index.php?title=IsCellExpired&oldid=30080 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, SetZoneFlag | https://geckwiki.com/index.php?title=SetZoneFlag&oldid=31659 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, ResetInteriorAlt | https://geckwiki.com/index.php?title=ResetInteriorAlt&oldid=31922 | 2026-11-21 | time-and-cell-reset |
| fopdoc, CONT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CONT.html | read 2026-12-24 | time-and-cell-reset |
| GECK Wiki, GetContainerRespawns | https://geckwiki.com/index.php?title=GetContainerRespawns&oldid=2412 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, SetContainerRespawns | https://geckwiki.com/index.php?title=SetContainerRespawns&oldid=6580 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, Adding items to vendors | https://geckwiki.com/index.php?title=Adding_items_to_vendors&oldid=34938 | 2026-11-21 | time-and-cell-reset |
| fopdoc, FACT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html | read 2026-12-24 | time-and-cell-reset, factions |
| GECK Wiki, GetMerchantContainer | https://geckwiki.com/index.php?title=GetMerchantContainer&oldid=23140 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, GetOwner | https://geckwiki.com/index.php?title=GetOwner&oldid=29934 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, HasOwnership | https://geckwiki.com/index.php?title=HasOwnership&oldid=29310 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, IsOwned | https://geckwiki.com/index.php?title=IsOwned&oldid=40389 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, GetOwningFactionRequiredRank | https://geckwiki.com/index.php?title=GetOwningFactionRequiredRank&oldid=29935 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, GetParentCellOwningFactionRequiredRank | https://geckwiki.com/index.php?title=GetParentCellOwningFactionRequiredRank&oldid=29947 | 2026-11-21 | time-and-cell-reset |
| fopdoc, CELL | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html | read 2026-12-24 | time-and-cell-reset |
| GECK Wiki, AddItemOwnership | https://geckwiki.com/index.php?title=AddItemOwnership&oldid=39133 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, SetOwnershipTemp | https://geckwiki.com/index.php?title=SetOwnershipTemp&oldid=32455 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, PostalOut:OnSteal | https://geckwiki.com/index.php?title=PostalOut:OnSteal&oldid=40150 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, SendStealingAlarm | https://geckwiki.com/index.php?title=SendStealingAlarm&oldid=32950 | 2026-11-21 | time-and-cell-reset |
| fopdoc, CLMT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CLMT.html | read 2026-12-24 | time-and-cell-reset |
| GECK Wiki, GetClimateTraitNumeric | https://geckwiki.com/index.php?title=GetClimateTraitNumeric&oldid=36623 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, GetClimateNthWeatherChance | https://geckwiki.com/index.php?title=GetClimateNthWeatherChance&oldid=2348 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, GetClimateNthWeatherGlobal | https://geckwiki.com/index.php?title=GetClimateNthWeatherGlobal&oldid=2351 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, GetCellClimate | https://geckwiki.com/index.php?title=GetCellClimate&oldid=23495 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, GetWorldspaceClimate | https://geckwiki.com/index.php?title=GetWorldspaceClimate&oldid=24957 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, GetRegionWeatherPriority | https://geckwiki.com/index.php?title=GetRegionWeatherPriority&oldid=40579 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, GetRegionWeatherOverride | https://geckwiki.com/index.php?title=GetRegionWeatherOverride&oldid=40580 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, SetWeatherTransitionTimeOverride | https://geckwiki.com/index.php?title=SetWeatherTransitionTimeOverride&oldid=25577 | 2026-11-21 | time-and-cell-reset |
| GECK Wiki, GetWeatherTraitNumeric | https://geckwiki.com/index.php?title=GetWeatherTraitNumeric&oldid=39298 | 2026-11-21 | time-and-cell-reset |
| fopdoc, CREA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CREA.html | read 2026-12-25 | tasks-of-a-person, noticing |
| GECK Wiki, AddPackageAt | https://geckwiki.com/index.php?title=AddPackageAt&oldid=40440 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, RemovePackageAt | https://geckwiki.com/index.php?title=RemovePackageAt&oldid=31195 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, GetBasePackages | https://geckwiki.com/index.php?title=GetBasePackages&oldid=31205 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, GetActorTemplateFlag | https://geckwiki.com/index.php?title=GetActorTemplateFlag&oldid=38182 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, GetCurrentStablePackage | https://geckwiki.com/index.php?title=GetCurrentStablePackage&oldid=31202 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, GetInterruptPackage | https://geckwiki.com/index.php?title=GetInterruptPackage&oldid=31347 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, GetCurrentPackage | https://geckwiki.com/index.php?title=GetCurrentPackage&oldid=31201 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, OnPackageChange | https://geckwiki.com/index.php?title=OnPackageChange&oldid=32851 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, OnPackageStart | https://geckwiki.com/index.php?title=OnPackageStart&oldid=32853 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, OnPackageDone | https://geckwiki.com/index.php?title=OnPackageDone&oldid=32852 | 2026-11-21 | tasks-of-a-person |
| fopdoc, PACK | https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html | read 2026-12-25 | tasks-of-a-person, factions |
| GECK Wiki, GetPackageLocation | https://geckwiki.com/index.php?title=GetPackageLocation&oldid=21265 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, GetPackageLocationRadius | https://geckwiki.com/index.php?title=GetPackageLocationRadius&oldid=21267 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, GetPackageTargetDistance | https://geckwiki.com/index.php?title=GetPackageTargetDistance&oldid=21268 | 2026-11-21 | tasks-of-a-person |
| fopdoc, ACHR | https://tes5edit.github.io/fopdoc/FalloutNV/Records/ACHR.html | read 2026-12-25 | tasks-of-a-person |
| GECK Wiki, GetPackageFlag | https://geckwiki.com/index.php?title=GetPackageFlag&oldid=31605 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, TravelToRef | https://geckwiki.com/index.php?title=TravelToRef&oldid=16380 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, GetTargetUnreachable | https://geckwiki.com/index.php?title=GetTargetUnreachable&oldid=33005 | 2026-11-21 | tasks-of-a-person |
| fopdoc, IDLM | https://tes5edit.github.io/fopdoc/FalloutNV/Records/IDLM.html | read 2026-12-25 | tasks-of-a-person |
| GECK Wiki, GetIdleMarkerTraitNumeric | https://geckwiki.com/index.php?title=GetIdleMarkerTraitNumeric&oldid=30546 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, GetRunSpeed | https://geckwiki.com/index.php?title=GetRunSpeed&oldid=21309 | 2026-11-21 | tasks-of-a-person |
| GECK Wiki, GetActorsByProcessingLevel | https://geckwiki.com/index.php?title=GetActorsByProcessingLevel&oldid=35517 | 2026-11-21 | tasks-of-a-person |
| fopdoc, SNAM (CREA, NPC_) | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/SNAM%20(CREA,%20NPC_).html | read 2026-12-25 | factions |
| GECK Wiki, GetBaseFactionRank | https://geckwiki.com/index.php?title=GetBaseFactionRank&oldid=21895 | 2026-11-21 | factions |
| GECK Wiki, GetBaseRanks | https://geckwiki.com/index.php?title=GetBaseRanks&oldid=34305 | 2026-11-21 | factions |
| GECK Wiki, GetFactionRankNames | https://geckwiki.com/index.php?title=GetFactionRankNames&oldid=34309 | 2026-11-21 | factions |
| GECK Wiki, GetFactions | https://geckwiki.com/index.php?title=GetFactions&oldid=21878 | 2026-11-21 | factions |
| GECK Wiki, GetBaseFactions | https://geckwiki.com/index.php?title=GetBaseFactions&oldid=28434 | 2026-11-21 | factions |
| GECK Wiki, GetFactionFlags | https://geckwiki.com/index.php?title=GetFactionFlags&oldid=31850 | 2026-11-21 | factions |
| fopdoc, XNAM (FACT, RACE) | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/XNAM%20(FACT,%20RACE).html | read 2026-12-25 | factions |
| fopdoc, RACE | https://tes5edit.github.io/fopdoc/FalloutNV/Records/RACE.html | read 2026-12-25 | factions |
| GECK Wiki, SetEnemyTemp | https://geckwiki.com/index.php?title=SetEnemyTemp&oldid=35316 | 2026-11-21 | factions |
| GECK Wiki, SetAllyTemp | https://geckwiki.com/index.php?title=SetAllyTemp&oldid=31408 | 2026-11-21 | factions |
| GECK Wiki, ShowOff:OnDispositionChange | https://geckwiki.com/index.php?title=ShowOff:OnDispositionChange&oldid=33104 | 2026-11-21 | factions |
| fopdoc, AIDT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/AIDT.html | read 2026-12-25 | factions |
| Fallout: New Vegas, manual of the publisher (PDF) | https://store.steampowered.com/manual/22380 | read 2026-12-25 | factions, noticing |
| GECK Wiki, ITR:OnWitnessed | https://geckwiki.com/index.php?title=ITR:OnWitnessed&oldid=40977 | 2026-11-21 | factions, noticing |
| GECK Wiki, SendTrespassAlarmAlt | https://geckwiki.com/index.php?title=SendTrespassAlarmAlt&oldid=40608 | 2026-11-21 | factions |
| GECK Wiki, ITR:OnSteal | https://geckwiki.com/index.php?title=ITR:OnSteal&oldid=40103 | 2026-11-21 | factions |
| GECK Wiki, OnStartCombat | https://geckwiki.com/index.php?title=OnStartCombat&oldid=32841 | 2026-11-21 | factions |
| GECK Wiki, OnCombatEnd | https://geckwiki.com/index.php?title=OnCombatEnd&oldid=32840 | 2026-11-21 | factions |
| GECK Wiki, GetCombatTargets | https://geckwiki.com/index.php?title=GetCombatTargets&oldid=21038 | 2026-11-21 | factions |
| GECK Wiki, GetCombatAllies | https://geckwiki.com/index.php?title=GetCombatAllies&oldid=20855 | 2026-11-21 | factions |
| GECK Wiki, SetCombatDisabled | https://geckwiki.com/index.php?title=SetCombatDisabled&oldid=35487 | 2026-11-21 | factions |
| fopdoc, REPU | https://tes5edit.github.io/fopdoc/FalloutNV/Records/REPU.html | read 2026-12-25 | factions |
| GECK Wiki, GetFactionReputationType | https://geckwiki.com/index.php?title=GetFactionReputationType&oldid=31383 | 2026-11-21 | factions |
| GECK Wiki, GetMapMarkerRep | https://geckwiki.com/index.php?title=GetMapMarkerRep&oldid=32184 | 2026-11-21 | factions |
| Nexus Mods, lStewieAl's Tweaks, documentation tab | https://www.nexusmods.com/newvegas/mods/66347?tab=docs | 2026-11-21 | factions, noticing |
| GECK Wiki, SetCustomReputationChangeIcon | https://geckwiki.com/index.php?title=SetCustomReputationChangeIcon&oldid=32337 | 2026-11-21 | factions |
| GECK Wiki, GetDetectionValue | https://geckwiki.com/index.php?title=GetDetectionValue&oldid=29213 | 2026-11-21 | noticing |
| GECK Wiki, GetDetectedActors | https://geckwiki.com/index.php?title=GetDetectedActors&oldid=20860 | 2026-11-21 | noticing |
| GECK Wiki, GetDetectingActors | https://geckwiki.com/index.php?title=GetDetectingActors&oldid=21618 | 2026-11-21 | noticing |
| Nexus Mods, JIP LN NVSE Plugin, change log | https://www.nexusmods.com/newvegas/mods/58277?tab=logs | 2026-11-21 | noticing |
| GECK Wiki, GetPCDetectionState | https://geckwiki.com/index.php?title=GetPCDetectionState&oldid=35001 | 2026-11-21 | noticing |
| GECK Wiki, ForceActorDetectionValue | https://geckwiki.com/index.php?title=ForceActorDetectionValue&oldid=19476 | 2026-11-21 | noticing |
| GECK Wiki, GetTargetDetectedLocation | https://geckwiki.com/index.php?title=GetTargetDetectedLocation&oldid=40077 | 2026-11-21 | noticing |
| GECK Wiki, GetActorLightAmount | https://geckwiki.com/index.php?title=GetActorLightAmount&oldid=31772 | 2026-11-21 | noticing |
| GECK Wiki, GetLightAmountAtPoint | https://geckwiki.com/index.php?title=GetLightAmountAtPoint&oldid=31879 | 2026-11-21 | noticing |
| GECK Wiki, GetCreatureFootWeight | https://geckwiki.com/index.php?title=GetCreatureFootWeight&oldid=29583 | 2026-11-21 | noticing |
| GECK Wiki, GetWeaponDetectionSoundLevel | https://geckwiki.com/index.php?title=GetWeaponDetectionSoundLevel&oldid=20791 | 2026-11-21 | noticing |
| GECK Wiki, GetProjectileTraitNumeric | https://geckwiki.com/index.php?title=GetProjectileTraitNumeric&oldid=33513 | 2026-11-21 | noticing |
| fopdoc, WEAP | https://tes5edit.github.io/fopdoc/FalloutNV/Records/WEAP.html | read 2026-12-25 | noticing |
| GECK Wiki, IsActorInvisibleToPlayer | https://geckwiki.com/index.php?title=IsActorInvisibleToPlayer&oldid=34629 | 2026-11-21 | noticing |
| GECK Wiki, CreateDetectionSoundAt | https://geckwiki.com/index.php?title=CreateDetectionSoundAt&oldid=40909 | 2026-11-21 | noticing |
| GECK Wiki, CreateAnonymousDetectionSoundAt | https://geckwiki.com/index.php?title=CreateAnonymousDetectionSoundAt&oldid=40908 | 2026-11-21 | noticing |
| GECK Wiki, GetTargetInitialLocation | https://geckwiki.com/index.php?title=GetTargetInitialLocation&oldid=40078 | 2026-11-21 | noticing |
| GECK Wiki, GetTargetLastSeenLocation | https://geckwiki.com/index.php?title=GetTargetLastSeenLocation&oldid=40080 | 2026-11-21 | noticing |
| GECK Wiki, GetTargetLastFullyVisibleLocation | https://geckwiki.com/index.php?title=GetTargetLastFullyVisibleLocation&oldid=40079 | 2026-11-21 | noticing |
| GECK Wiki, ITR:OnCombatProcedure | https://geckwiki.com/index.php?title=ITR:OnCombatProcedure&oldid=40084 | 2026-11-21 | noticing |
| fopdoc, NAVM | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVM.html | read 2026-12-25 | ground-for-paths |
| GECK Wiki, NavMesh Generation | https://geckwiki.com/index.php?title=NavMesh_Generation&oldid=34458 | 2026-11-21 | ground-for-paths |
| GECK Wiki, Navmesh Disabling | https://geckwiki.com/index.php?title=Navmesh_Disabling&oldid=40190 | 2026-11-21 | ground-for-paths |
| fopdoc, NAVI | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVI.html | read 2026-12-25 | ground-for-paths |
| GECK Wiki, DisableNavMeshAlt | https://geckwiki.com/index.php?title=DisableNavMeshAlt&oldid=29555 | 2026-11-21 | ground-for-paths |
| GECK Wiki, EnableNavMeshAlt | https://geckwiki.com/index.php?title=EnableNavMeshAlt&oldid=29557 | 2026-11-21 | ground-for-paths |
| GECK Wiki, Bethsoft Tutorial Navmesh | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Navmesh&oldid=38399 | 2026-11-21 | ground-for-paths |
| GECK Wiki, Bethsoft Tutorial Finalize and Connect | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Finalize_and_Connect&oldid=32819 | 2026-11-21 | ground-for-paths |
| GECK Wiki, AddNavmeshObstacle | https://geckwiki.com/index.php?title=AddNavmeshObstacle&oldid=39134 | 2026-11-21 | ground-for-paths |
| GECK Wiki, RemoveNavmeshobstacle | https://geckwiki.com/index.php?title=RemoveNavmeshobstacle&oldid=35314 | 2026-11-21 | ground-for-paths |
| GECK Wiki, Navmesh Creation Workflow | https://geckwiki.com/index.php?title=Navmesh_Creation_Workflow&oldid=37175 | 2026-11-21 | ground-for-paths |
| GECK Wiki, GetTeleportDoor | https://geckwiki.com/index.php?title=GetTeleportDoor&oldid=33441 | 2026-11-21 | ground-for-paths |
| GECK Wiki, GetWaypointPath | https://geckwiki.com/index.php?title=GetWaypointPath&oldid=41280 | 2026-11-21 | ground-for-paths |
| GECK Wiki, GetCoverPointsInRadius | https://geckwiki.com/index.php?title=GetCoverPointsInRadius&oldid=40963 | 2026-11-21 | ground-for-paths |
| GECK Wiki, CanPathToRef | https://geckwiki.com/index.php?title=CanPathToRef&oldid=40904 | 2026-11-21 | ground-for-paths |
| GECK Wiki, GetPathToRef | https://geckwiki.com/index.php?title=GetPathToRef&oldid=40934 | 2026-11-21 | ground-for-paths |
| GECK Wiki, GetPathDistanceToRef | https://geckwiki.com/index.php?title=GetPathDistanceToRef&oldid=40914 | 2026-11-21 | ground-for-paths |
| GECK Wiki, GetNearestNavMeshTriangle | https://geckwiki.com/index.php?title=GetNearestNavMeshTriangle&oldid=35313 | 2026-11-21 | ground-for-paths |
| GECK Wiki, Pathing Tests | https://geckwiki.com/index.php?title=Pathing_Tests&oldid=16260 | 2026-11-21 | ground-for-paths |
| GECK Wiki, Inventory Reference | https://geckwiki.com/index.php?title=Inventory_Reference&oldid=32549 | 2026-11-21 | stacks |
| GECK Wiki, GetAllItemRefs | https://geckwiki.com/index.php?title=GetAllItemRefs&oldid=32553 | 2026-11-21 | stacks |
| GECK Wiki, GetRefCount | https://geckwiki.com/index.php?title=GetRefCount&oldid=29971 | 2026-11-21 | stacks |
| GECK Wiki, DropAlt | https://geckwiki.com/index.php?title=DropAlt&oldid=21615 | 2026-11-21 | stacks |
| GECK Wiki, RemoveItemTarget | https://geckwiki.com/index.php?title=RemoveItemTarget&oldid=31989 | 2026-11-21 | stacks |
| GECK Wiki, GetItemRefCurrentHealth | https://geckwiki.com/index.php?title=GetItemRefCurrentHealth&oldid=32591 | 2026-11-21 | stacks |
| GECK Wiki, AddItemHealthPercentOwner | https://geckwiki.com/index.php?title=AddItemHealthPercentOwner&oldid=39132 | 2026-11-21 | stacks |
| fopdoc, Item | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/Item.html | read 2026-12-25 | stacks |
| fopdoc, LIGH | https://tes5edit.github.io/fopdoc/FalloutNV/Records/LIGH.html | read 2026-12-25 | stacks |

## Observation files

| Observation | Status | Date | Question | First sentence of the result |
| --- | --- | --- | --- | --- |
| [actor-faction-hostility](../observations/actor-faction-hostility.md) | open | 2026-12-25 | For each aggression and each relation: does a person who has noticed another attack him? For each number for helping: does a third person join? | Not run yet. |
| [actor-faction-reputation](../observations/actor-faction-reputation.md) | open | 2026-12-25 | At which values of fame and infamy does the title change, what is the number in the record, and at which point do members attack the player? | Not run yet. |
| [actor-faction-several](../observations/actor-faction-several.md) | open | 2026-12-25 | What are two people to each other who share a faction, who have no faction, or between whom several relations hold? Do the relations of races count? | Not run yet. |
| [actor-ground-link-kinds](../observations/actor-ground-link-kinds.md) | open | 2026-12-25 | Which numbers stand in the first field of a connection, what do the marks of a triangle beyond the six named ones go with, what is the list NVCA, and what do the lists of the record NAVI join? | Not run yet. |
| [actor-ground-triangle-links](../observations/actor-ground-triangle-links.md) | open | 2026-12-25 | Is the edge number of a side the number of the neighbouring triangle, -1 where there is none, and a place in the list of connections when the side has the mark for another mesh? Are the corners places in the worldspace? | Not run yet. |
| [actor-notice-parts](../observations/actor-notice-parts.md) | open | 2026-12-25 | How does the detection value depend on distance, line of sight, angle of view, light, movement, the Sneak skill, crouching, Perception, clothes, sleep and the sound of a weapon? | Not run yet. |
| [actor-notice-timing](../observations/actor-notice-timing.md) | open | 2026-12-25 | How much time lies between two values of one pair, how long after the value is above 0 does a person act, and how long does he search before he gives up? | Not run yet. |
| [actor-path-cost](../observations/actor-path-cost.md) | open | 2026-12-25 | Which way does a person take between a short one and a longer one over preferred ground, how much longer may the preferred one be, what does water cost, and how close to a corner does he turn? | Not run yet. |
| [actor-path-door](../observations/actor-path-door.md) | open | 2026-12-25 | At which place does a person use a door to another cell, how long is he gone, where does he appear, does he do it without the player near, and what does he do at a locked door? | Not run yet. |
| [actor-task-arrival](../observations/actor-task-arrival.md) | open | 2026-12-25 | At which distance from its place is a Travel done, what does the person do when the choice gives the same task again, and how fast does he walk and run? | Not run yet. |
| [actor-task-choice](../observations/actor-task-choice.md) | open | 2026-12-25 | In which order is the list of tasks searched, does the first task that holds win, how much time passes until a change of the conditions is noticed, and what does a person do for whom no task holds? | Not run yet. |
| [actor-task-patrol](../observations/actor-task-patrol.md) | open | 2026-12-25 | What does a person do at the end of a patrol without the mark for repeating, how long does he wait at a marker, and at which marker does he go on after a fight or a conversation? | Not run yet. |
| [actor-task-schedule](../observations/actor-task-schedule.md) | open | 2026-12-25 | In which unit are the time and the duration of a task, does -1 mean any time, does a schedule go on past midnight, and what does the day of the week refer to then? | Not run yet. |
| [actor-task-unloaded](../observations/actor-task-unloaded.md) | open | 2026-12-25 | What becomes of a person and his task while his cell is not loaded: is he walked, put at the place of his task, or left where he was? | Not run yet. |
| [actor-task-wander](../observations/actor-task-wander.md) | open | 2026-12-25 | How far does a person in a Wander walk at a time, how long does he stand, does he leave the radius, and how does a person in a Sandbox choose between a chair, an idle marker and walking? | Not run yet. |
| [actor-value-carry-limit](../observations/actor-value-carry-limit.md) | open | 2026-12-24 | At which ratio of load to carry weight does the player become over-encumbered? | Not run yet. |
| [actor-value-derived-formulas](../observations/actor-value-derived-formulas.md) | open | 2026-12-24 | How do health, carry weight, action points, critical chance, melee damage, the resistances to poison and radiation and the skills depend on the statistics, the level and Luck? | Not run yet. |
| [actor-value-effect-end](../observations/actor-value-effect-end.md) | open | 2026-12-24 | What do the flags Detrimental and Recover of a base effect do to the actor value, while the effect runs and after it? | Not run yet. |
| [actor-value-limits](../observations/actor-value-limits.md) | open | 2026-12-24 | What are the limits of the primary statistics, of the skills and of the percentages, and does the current value itself stop there? | Not run yet. |
| [actor-value-sum-and-functions](../observations/actor-value-sum-and-functions.md) | open | 2026-12-24 | Which of the base value, the permanent modifier, the temporary modifier and the damage does each of the five script functions change, and is the current value their sum? | Not run yet. |
| [cell-expiry-start](../observations/cell-expiry-start.md) | open | 2026-12-24 | Do the 72 hours run from the moment at which the player enters a cell or from the moment at which he leaves it, and are exactly 72 hours enough? | Not run yet. |
| [cell-ownership-order](../observations/cell-ownership-order.md) | open | 2026-12-24 | When a reference, the container around it and the cell name different owners, which one decides whether taking is a theft? | Not run yet. |
| [cell-reset-contents](../observations/cell-reset-contents.md) | open | 2026-12-24 | Which changes to an interior cell are undone when it is reset, and what happens to the things that the player left in it? | Not run yet. |
| [combat-critical-chance](../observations/combat-critical-chance.md) | open | 2026-12-24 | What is the critical chance of a hit, given Luck, the critical chance of the attacker, the factor of the weapon, its fire rate and a sneak attack? | Not run yet. |
| [combat-hit-location-numbers](../observations/combat-hit-location-numbers.md) | open | 2026-12-24 | Which number does a hit on each part of the body report? | Not run yet. |
| [combat-limb-damage](../observations/combat-limb-damage.md) | open | 2026-12-24 | How large is the damage to a limb next to the damage to health, and what does a limb factor of 0 or below do? | Not run yet. |
| [combat-skill-and-condition](../observations/combat-skill-and-condition.md) | open | 2026-12-24 | How do the skill of the attacker and the condition of the weapon change the damage, and do the settings with Cond in their name take part? | Not run yet. |
| [combat-threshold-and-resistance](../observations/combat-threshold-and-resistance.md) | open | 2026-12-24 | How much health does a hit take from a target with a known Damage Threshold and Damage Resistance? | Not run yet. |
| [dialogue-condition-byte](../observations/dialogue-condition-byte.md) | open | 2026-12-24 | Which bits of the first byte of a condition hold the kind of the comparison? | Not run yet. |
| [dialogue-condition-groups](../observations/dialogue-condition-groups.md) | open | 2026-12-24 | How does the game read a list of conditions in which AND and OR are mixed, an empty list, and a condition on a reference that does not exist? | Not run yet. |
| [dialogue-line-choice](../observations/dialogue-line-choice.md) | open | 2026-12-24 | When several lines of the greeting pass their conditions, which one is said? | Not run yet. |
| [leveled-draw](../observations/leveled-draw.md) | open | 2026-12-24 | How does a list choose among its entries, when does it give nothing, and what do its three marks do? | Not run yet. |
| [leveled-zone-level](../observations/leveled-zone-level.md) | open | 2026-12-24 | Which level counts for actors, for items in containers and for items that a script adds, with and without an encounter zone, and by how much does a difficulty move it? | Not run yet. |
| [quest-complete-stage](../observations/quest-complete-stage.md) | open | 2026-12-24 | When a stage with the mark Complete Quest is set, does its result script run, and does the quest go on running? | Not run yet. |
| [quest-objective-states](../observations/quest-objective-states.md) | open | 2026-12-24 | What do the functions that show and complete an objective do to an objective in each of its four states, and what does each do to the quest? | Not run yet. |
| [quest-stage-items](../observations/quest-stage-items.md) | open | 2026-12-24 | When a stage with several items is set, which items run, in which order, and what does a second setting do? | Not run yet. |
| [theft-alarm-and-karma](../observations/theft-alarm-and-karma.md) | open | 2026-12-24 | When the player takes an item of somebody else, when is the owner alarmed, when does the player lose karma, and how much? | Not run yet. |

## Open contradictions

Statements of two pages that a spec file keeps side by side (the file says both are kept or that the matter is not settled). Named by claim; the file holds the full text.

| Spec file | Claim | Observation file |
| --- | --- | --- |
| [actors/actor-values.md](../actors/actor-values.md) | C25 | [actor-value-limits](../observations/actor-value-limits.md) |
| [actors/actor-values.md](../actors/actor-values.md) | C30 | [actor-value-carry-limit](../observations/actor-value-carry-limit.md) |
| [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md) | C15 | none |
| [combat/hit-damage.md](../combat/hit-damage.md) | C7 | [combat-skill-and-condition](../observations/combat-skill-and-condition.md) |
| [combat/hit-damage.md](../combat/hit-damage.md) | C31 | [combat-hit-location-numbers](../observations/combat-hit-location-numbers.md) |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | C8 | [quest-complete-stage](../observations/quest-complete-stage.md) |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | C16 | [quest-complete-stage](../observations/quest-complete-stage.md) |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | C9 | [cell-expiry-start](../observations/cell-expiry-start.md) |

## Questions left for the running game and for the next pages

Every bullet under "Open questions" in the spec files, by file and number, as the file asks it (a bullet that opens with a statement is shown by its question sentence, or by its opening words when it has none).

| Spec file | Q | Question |
| --- | ---: | --- |
| [actors/actor-values.md](../actors/actor-values.md) | 1 | The formulas of the derived values and of the skills. |
| [actors/actor-values.md](../actors/actor-values.md) | 2 | The lower limit of a primary statistic: 0 by C1, 1 by C25. |
| [actors/actor-values.md](../actors/actor-values.md) | 3 | The load at which the player carries too much (C29 and C30). |
| [actors/actor-values.md](../actors/actor-values.md) | 4 | Which rules use the cut value. |
| [actors/actor-values.md](../actors/actor-values.md) | 5 | The order in which two perks work at the same entry point, when one adds and the other multiplies. |
| [actors/actor-values.md](../actors/actor-values.md) | 6 | What the values 0, 2 and 3 and the other numbers up to 76 are. |
| [actors/actor-values.md](../actors/actor-values.md) | 7 | At which value of Fatigue an actor falls and gets up again. |
| [actors/actor-values.md](../actors/actor-values.md) | 8 | What the edge values do: a Brain Condition below 0, a Speed Mult of exactly 0, an effect with a duration of 0 or a part of a second, and whether the first second of an effect counts at its start or at its end. |
| [actors/actor-values.md](../actors/actor-values.md) | 9 | Whether effects of the same base effect add up or replace each other. |
| [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md) | 1 | In which order the list is searched, and how often (C3, C4, C5). |
| [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md) | 2 | What the hour and the duration count, which number means any, and what a task does that runs past midnight (C8, C9). |
| [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md) | 3 | At which distance a Travel is done, what a person does then, and how fast he walks and runs (C21, C28). |
| [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md) | 4 | What a person does at the end of a patrol that does not repeat, and where he goes on after a fight (C24, C26). |
| [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md) | 5 | How far and how often a person in a Wander moves, and how a Sandbox chooses among the things near him (C22, C23). |
| [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md) | 6 | What happens to the people whose cell is not loaded (C30). |
| [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md) | 7 | What the mark 0x100000 is (C15). |
| [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md) | 8 | Whether a task that was interrupted starts from its beginning or goes on. |
| [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md) | 9 | What the hours of the meals and of sleep in a Sandbox are. |
| [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md) | 10 | Wanted pages of the GECK Wiki, none of them saved. |
| [actors/factions.md](../actors/factions.md) | 1 | Who attacks whom at which aggression (C13, C15). |
| [actors/factions.md](../actors/factions.md) | 2 | What two people are to each other who share or do not share factions (C9, C10), and whether the relations of races count as well (C7). |
| [actors/factions.md](../actors/factions.md) | 3 | Where the steps of fame and infamy are, and what makes a faction hostile to the player (C29). |
| [actors/factions.md](../actors/factions.md) | 4 | What the modifier of a relation does. |
| [actors/factions.md](../actors/factions.md) | 5 | When somebody runs away (C16), and what evil and special combat do (C5). |
| [actors/factions.md](../actors/factions.md) | 6 | What happens in a theft step by step. |
| [actors/factions.md](../actors/factions.md) | 7 | How long a crime is remembered, and how far an alarm goes. |
| [actors/factions.md](../actors/factions.md) | 8 | What the clothes of a faction do to the relations of the player (C30), and who sees through them. |
| [actors/factions.md](../actors/factions.md) | 9 | Wanted pages of the GECK Wiki, none of them saved. |
| [actors/noticing.md](../actors/noticing.md) | 1 | The formula and the values of the settings (C17, C18, C16). |
| [actors/noticing.md](../actors/noticing.md) | 2 | How often the value is worked out, and how long somebody searches (C6, C24). |
| [actors/noticing.md](../actors/noticing.md) | 3 | Whether the value of exactly 0 counts as noticed (C1). |
| [actors/noticing.md](../actors/noticing.md) | 4 | Whether an ally who has noticed somebody tells the others. |
| [actors/noticing.md](../actors/noticing.md) | 5 | How a closed door, glass or a bush counts for the line of sight, and to which part of the body it is drawn. |
| [actors/noticing.md](../actors/noticing.md) | 6 | How invisible people are noticed by others (C15). |
| [actors/noticing.md](../actors/noticing.md) | 7 | How far a sound of each of the three levels is heard (C13, C21). |
| [actors/noticing.md](../actors/noticing.md) | 8 | Two faults of the original touch this and need not be copied. |
| [actors/noticing.md](../actors/noticing.md) | 9 | Wanted pages of the GECK Wiki, none of them saved. |
| [combat/hit-damage.md](../combat/hit-damage.md) | 1 | The formula of the skill factor and of the critical chance. |
| [combat/hit-damage.md](../combat/hit-damage.md) | 2 | Whether anything in the rule for the armour is rounded, and whether it holds as it is written here. |
| [combat/hit-damage.md](../combat/hit-damage.md) | 3 | What the corrections are. |
| [combat/hit-damage.md](../combat/hit-damage.md) | 4 | Where fDamageWeaponMult works, what the scale and the factor of the player's nerve are, and whether the damage in the record of a shotgun is that of a pellet or of the shot. |
| [combat/hit-damage.md](../combat/hit-damage.md) | 5 | Whether the condition of a weapon works by C6 or by the settings of C7. |
| [combat/hit-damage.md](../combat/hit-damage.md) | 6 | Whether a direct hit of a round that explodes does damage of its own. |
| [combat/hit-damage.md](../combat/hit-damage.md) | 7 | What a block with a weapon or a shield does to the damage. |
| [combat/hit-damage.md](../combat/hit-damage.md) | 8 | The factor of a power attack, of a special attack in V.A.T.S., and what the wear of a weapon is for each shot. |
| [combat/hit-damage.md](../combat/hit-damage.md) | 9 | How the damage of an explosion falls off with the distance. |
| [combat/hit-damage.md](../combat/hit-damage.md) | 10 | What a limb factor of 0 or below does. |
| [combat/hit-damage.md](../combat/hit-damage.md) | 11 | The numbers of the parts of the body (C31 and C32). |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | 1 | Whether the result script of a stage with the mark Complete Quest runs (C16 and C17), and whether the quest runs on (C7 and C8). |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | 2 | Which items of a stage run, and in which order the marks and the script are applied. |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | 3 | What becomes of an objective that is completed and was never shown, or that is hidden after it was completed. |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | 4 | Whether the result script of a stage has finished when the next line of the script that set the stage runs. |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | 5 | Whether setting a stage starts a quest that was stopped when that stage was already set before, and what GetStage returns before any stage was set. |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | 6 | Whether the targets of an objective that is completed are still shown on the compass. |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | 7 | The name of the INI setting behind the 5 seconds, and which file holds it. |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | 8 | When the script of a quest runs for the first time after the quest was started, and what becomes of the rest of the delay when it is changed. |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | 9 | What the next quest of an item does. |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | 10 | What the reset of a quest puts back: stages, objectives, variables. |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | 11 | The order in which the scripts of several quests run in the same frame. |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 1 | Whether OR binds more tightly than AND everywhere, and what an empty list and a missing reference give (C11 and C12). |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 2 | Which bits of the first byte hold the comparison. |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 3 | Which lists are evaluated in every frame, and at which moments the others are. |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 4 | Which line of a topic is said when several could be (C27 and C28), whether a line said once is said once for everybody, and when a choice is shown (C24). |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 5 | Whether the conditions after the first one that fails are still evaluated. |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 6 | How the comparison treats two floating point numbers that are nearly equal. |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 7 | What decides a speech challenge: the skill needed for each difficulty stands on no saved page. |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 8 | What the marks Low Intelligence and High Intelligence ask of the player: the pages give the names alone. |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 9 | Which end of the priorities comes first in the list of the player, how a tie is decided, and what counts for a topic with lines of several quests. |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 10 | What happens when no greeting passes: whether the actor says nothing or the conversation does not open. |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 11 | Whether Say Once A Day means 24 hours or the date of the calendar. |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 12 | On whom a condition runs when the bit for the target is set and the field on whom it runs names somebody else. |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 13 | What Info Refusal, Run For Rumors and Always Darken do beyond their names. |
| [inventory/leveled-lists.md](../inventory/leveled-lists.md) | 1 | Which entries a list without the mark 1 draws from (C8), how an entry is drawn, when the chance of nothing is tested, and what the marks 2 and 4 do (C10 to C13). |
| [inventory/leveled-lists.md](../inventory/leveled-lists.md) | 2 | What the two settings on the difference of levels do (C14), and with which value the game comes. |
| [inventory/leveled-lists.md](../inventory/leveled-lists.md) | 3 | Which level counts for items in a container and for items that a script adds: the level of the player or that of the zone. |
| [inventory/leveled-lists.md](../inventory/leveled-lists.md) | 4 | By how much each difficulty moves the level. |
| [inventory/leveled-lists.md](../inventory/leveled-lists.md) | 5 | Whether the level of a zone is fixed again after the zone has been reset, and what the level of an actor with a factor is in a zone. |
| [inventory/leveled-lists.md](../inventory/leveled-lists.md) | 6 | The page Leveled Item and the page Encounter Zone of the wiki are not saved. |
| [inventory/stacks.md](../inventory/stacks.md) | 1 | What can be taken up (C3), what happens at the end of a count (C6), and from which stack a script takes (C7). |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 1 | From which moment the three days run (C8 and C9). |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 2 | What a reset restores and what happens to the things of the player (C16 and C20). |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 3 | Which owner counts when a reference, its container and its cell name different ones (C25). |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 4 | Whether a theft that is noticed costs karma too, and how much. |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 5 | Whether the clock stands still in normal play. |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 6 | For exterior cells no page says whether each cell has a time of its own when the player walks along its border. |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 7 | How the next weather is drawn, how often, and in which order region, cell and worldspace are asked. |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 8 | How many days a month has in the game, and whether leap years exist (C32), and what GameDaysPassed holds at the start of a game (C33). |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 9 | What the clock does when a script writes the day, the month or the year. |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 10 | Whether an expired cell with a quest reference in it is reset. |
| [world/ground-for-paths.md](../world/ground-for-paths.md) | 1 | What the edge numbers count, and in which space the corners lie (C4, C5). |
| [world/ground-for-paths.md](../world/ground-for-paths.md) | 2 | What the first number of a connection means, what the list NVCA is, what the marks without a name are, and what the second list of NAVI joins (C2, C7, C14, C15, C20). |
| [world/ground-for-paths.md](../world/ground-for-paths.md) | 3 | What a preferred triangle, water and a turn cost (C26). |
| [world/ground-for-paths.md](../world/ground-for-paths.md) | 4 | How somebody goes through a door, and what he does at a locked one (C19, C28). |
| [world/ground-for-paths.md](../world/ground-for-paths.md) | 5 | From which height a drop is refused, if from any, and which value fPathingLargeActorRadius has. |
| [world/ground-for-paths.md](../world/ground-for-paths.md) | 6 | What a person does when the way becomes closed while he walks it. |
| [world/ground-for-paths.md](../world/ground-for-paths.md) | 7 | Whether the original finds ways over meshes of cells that are not loaded. |
| [world/ground-for-paths.md](../world/ground-for-paths.md) | 8 | Two pages say that meshes of a plugin without the mark of a master file stop working in the original (GECK Wiki, TTW Mod Conversion Package and Guidelines, and Bethsoft Tutorial Navmesh). |
| [world/ground-for-paths.md](../world/ground-for-paths.md) | 9 | Wanted pages of the GECK Wiki, none of them saved. |

## Still hypothesis

61 claims of this group are tagged hypothesis.

| Spec file | Claim ids |
| --- | --- |
| [actors/actor-values.md](../actors/actor-values.md) | C17, C21, C34, C38 |
| [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md) | C3, C4, C5, C9, C21, C22, C30 |
| [actors/factions.md](../actors/factions.md) | C9, C10, C13, C15, C29 |
| [actors/noticing.md](../actors/noticing.md) | C6, C17, C18, C24 |
| [combat/hit-damage.md](../combat/hit-damage.md) | C9, C12, C21, C26, C28, C34, C36, C42, C46 |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | C19, C24 |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | C4, C11, C12, C21, C24, C27, C28 |
| [inventory/leveled-lists.md](../inventory/leveled-lists.md) | C8, C10, C11, C12, C13, C14, C18, C20 |
| [inventory/stacks.md](../inventory/stacks.md) | C3, C6, C7 |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | C16, C20, C25, C28, C32, C33 |
| [world/ground-for-paths.md](../world/ground-for-paths.md) | C4, C5, C15, C19, C26, C28 |
