---
topic: simulation-specs
system: coverage
status: draft
---

# Specs: First systems of the simulation (actors, combat, quests, dialogue, inventory, world)

## Scope

The spec files of this group, counted by the rule of [the map](README.md#how-the-counts-are-made): 6 spec files, 207 claims (173 documented, 0 observed, 0 analysed, 34 hypothesis, 0 refuted). Counts, names, ids and the files' own question sentences only; what a claim says is in its spec file. Open questions are quoted from the spec files and the observation files; none is answered here.

Function and event pages of script extenders that these files cite for a fact about the original game stay on the to-do lists of their own groups: what the function itself does has no claim yet.

## Spec files

| Spec file | Claims | documented | observed | analysed | hypothesis | refuted | Open questions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [actors/actor-values.md](../actors/actor-values.md) | 44 | 40 | 0 | 0 | 4 | 0 | 9 |
| [combat/hit-damage.md](../combat/hit-damage.md) | 46 | 37 | 0 | 0 | 9 | 0 | 11 |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | 28 | 26 | 0 | 0 | 2 | 0 | 11 |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | 35 | 28 | 0 | 0 | 7 | 0 | 13 |
| [inventory/leveled-lists.md](../inventory/leveled-lists.md) | 23 | 15 | 0 | 0 | 8 | 0 | 6 |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 31 | 27 | 0 | 0 | 4 | 0 | 9 |
| **Total** | 207 | 173 | 0 | 0 | 34 | 0 | 59 |

## Pages cited

Pages the spec files of this group name in their Sources tables; the saved date is the one the spec file states. A page counts as covered in [the map](README.md) when its address is the source of a claim.

| Page | Address | Saved | Cited by |
| --- | --- | --- | --- |
| GECK Wiki, Stats List | https://geckwiki.com/index.php?title=Stats_List&oldid=35783 | 2026-11-21 | actor-values, hit-damage |
| fopdoc, NPC_ | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html | read 2026-12-24 | actor-values, leveled-lists |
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
| GECK Wiki, GetThresholdedActorValue | https://geckwiki.com/index.php?title=GetThresholdedActorValue&oldid=30352 | 2026-11-21 | actor-values |
| GECK Wiki, SetSpeedMult | https://geckwiki.com/index.php?title=SetSpeedMult&oldid=22297 | 2026-11-21 | actor-values |
| GECK Wiki, GetEncumbranceRate | https://geckwiki.com/index.php?title=GetEncumbranceRate&oldid=29434 | 2026-11-21 | actor-values |
| GECK Wiki, Settings | https://geckwiki.com/index.php?title=Settings&oldid=34339 | 2026-11-21 | actor-values, hit-damage, time-and-cell-reset |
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
| GECK Wiki, GetNthPerkEntryFunction | https://geckwiki.com/index.php?title=GetNthPerkEntryFunction&oldid=29914 | 2026-11-21 | actor-values |
| GECK Wiki, GetPerkModifier | https://geckwiki.com/index.php?title=GetPerkModifier&oldid=29952 | 2026-11-21 | actor-values, conditions-and-topics |
| GECK Wiki, HasPerkRank | https://geckwiki.com/index.php?title=HasPerkRank&oldid=34315 | 2026-11-21 | actor-values |
| GECK Wiki, GetAltPerkRank | https://geckwiki.com/index.php?title=GetAltPerkRank&oldid=34033 | 2026-11-21 | actor-values |
| GECK Wiki, GetPerkConditions | https://geckwiki.com/index.php?title=GetPerkConditions&oldid=40270 | 2026-11-21 | actor-values |
| GECK Wiki, One:OnDamageCalc | https://geckwiki.com/index.php?title=One:OnDamageCalc&oldid=41176 | 2026-11-21 | hit-damage |
| GECK Wiki, One:OnPreDamageCalc | https://geckwiki.com/index.php?title=One:OnPreDamageCalc&oldid=41168 | 2026-11-21 | hit-damage |
| GECK Wiki, GetOnDamageCalcFlag | https://geckwiki.com/index.php?title=GetOnDamageCalcFlag&oldid=41074 | 2026-11-21 | hit-damage |
| GECK Wiki, One:OnCritChanceCalc | https://geckwiki.com/index.php?title=One:OnCritChanceCalc&oldid=41166 | 2026-11-21 | hit-damage |
| GECK Wiki, SetConditionDamagePenalty | https://geckwiki.com/index.php?title=SetConditionDamagePenalty&oldid=38906 | 2026-11-21 | hit-damage |
| GECK Wiki, Weapons | https://geckwiki.com/index.php?title=Weapons&oldid=41177 | 2026-11-21 | hit-damage |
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
| GECK Wiki, OnHit | https://geckwiki.com/index.php?title=OnHit&oldid=32832 | 2026-11-21 | hit-damage |
| GECK Wiki, OnHitWith | https://geckwiki.com/index.php?title=OnHitWith&oldid=32847 | 2026-11-21 | hit-damage |
| GECK Wiki, GetHitExtendedFlag | https://geckwiki.com/index.php?title=GetHitExtendedFlag&oldid=36572 | 2026-11-21 | hit-damage |
| GECK Wiki, OnDeath | https://geckwiki.com/index.php?title=OnDeath&oldid=32842 | 2026-11-21 | hit-damage |
| GECK Wiki, SetJohnnyOnDyingEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnDyingEventHandler&oldid=30819 | 2026-11-21 | hit-damage |
| GECK Wiki, GetQuestFlag | https://geckwiki.com/index.php?title=GetQuestFlag&oldid=38689 | 2026-11-21 | stages-and-objectives, conditions-and-topics |
| GECK Wiki, Quest and Dialogue Tutorial | https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 | 2026-11-21 | stages-and-objectives, conditions-and-topics |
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
| fopdoc, CTDA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html | read 2026-12-24 | conditions-and-topics |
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
| GECK Wiki, Bethsoft Tutorial NPC population | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424 | 2026-11-21 | leveled-lists |
| fopdoc, ECZN | https://tes5edit.github.io/fopdoc/FalloutNV/Records/ECZN.html | read 2026-12-24 | leveled-lists, time-and-cell-reset |
| GECK Wiki, GetZoneFlag | https://geckwiki.com/index.php?title=GetZoneFlag&oldid=31619 | 2026-11-21 | leveled-lists |
| GECK Wiki, GetCellEncounterZone | https://geckwiki.com/index.php?title=GetCellEncounterZone&oldid=40233 | 2026-11-21 | leveled-lists |
| GECK Wiki, GetWorldspaceEncounterZone | https://geckwiki.com/index.php?title=GetWorldspaceEncounterZone&oldid=31777 | 2026-11-21 | leveled-lists |
| GECK Wiki, GetRefEncounterZone | https://geckwiki.com/index.php?title=GetRefEncounterZone&oldid=31774 | 2026-11-21 | leveled-lists |
| GECK Wiki, GetZoneLevel | https://geckwiki.com/index.php?title=GetZoneLevel&oldid=30802 | 2026-11-21 | leveled-lists |
| fopdoc, REFR | https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html | read 2026-12-24 | leveled-lists |
| GECK Wiki, Bethsoft Tutorial Non-NPC population | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Non-NPC_population&oldid=34426 | 2026-11-21 | leveled-lists |
| fopdoc, ACBS | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html | read 2026-12-24 | leveled-lists |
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
| fopdoc, FACT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html | read 2026-12-24 | time-and-cell-reset |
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

## Observation files

| Observation | Status | Date | Question | First sentence of the result |
| --- | --- | --- | --- | --- |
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
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 1 | From which moment the three days run (C8 and C9). |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 2 | What a reset restores and what happens to the things of the player (C16 and C20). |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 3 | Which owner counts when a reference, its container and its cell name different ones (C25). |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 4 | Whether a theft that is noticed costs karma too, and how much. |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 5 | Whether the clock stands still in normal play. |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 6 | For exterior cells no page says whether each cell has a time of its own when the player walks along its border. |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 7 | How the next weather is drawn, how often, and in which order region, cell and worldspace are asked. |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 8 | How many days a month has in the game, and whether leap years exist. |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | 9 | Whether an expired cell with a quest reference in it is reset. |

## Still hypothesis

34 claims of this group are tagged hypothesis.

| Spec file | Claim ids |
| --- | --- |
| [actors/actor-values.md](../actors/actor-values.md) | C17, C21, C34, C38 |
| [combat/hit-damage.md](../combat/hit-damage.md) | C9, C12, C21, C26, C28, C34, C36, C42, C46 |
| [quests/stages-and-objectives.md](../quests/stages-and-objectives.md) | C19, C24 |
| [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md) | C4, C11, C12, C21, C24, C27, C28 |
| [inventory/leveled-lists.md](../inventory/leveled-lists.md) | C8, C10, C11, C12, C13, C14, C18, C20 |
| [world/time-and-cell-reset.md](../world/time-and-cell-reset.md) | C16, C20, C25, C28 |
