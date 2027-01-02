# Every documented script function

Written from `names/`, `families.toml` and the rows of `catalogue/` by `nvdata_script::every_function`. Do not edit this page: change one of them and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

Every function that a public page documents is here once, with a link to its page. **State** says how far it is: "no row" when only its name is known here, "row" when a row says what it takes and returns, and "body" when code is bound to that row. What the rows say is in [FUNCTIONS.md](FUNCTIONS.md), and the [README](README.md#every-function-by-name) says where the names come from.

The families stand in the order in which their functions are built. It is the order of [the design page](../../docs/design/old-mods.md#the-families-of-functions) until [#635](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/635) has counted which functions the mods call: no such count is known yet for any function. Inside a family the functions stand by their names.

**Page wanted** counts the functions whose own page is not saved, so that nothing but the name is known from it. Their link leads to a page that names them. The game has more functions than are listed: the page that lists them all is wanted too.

A function with several origins counts for each of them, and once under **All**.

| Origin | Id | Functions | With a row | With a body | Page wanted |
| --- | --- | ---: | ---: | ---: | ---: |
| The game | `vanilla` | 399 | 270 | 17 | 393 |
| JIP LN NVSE | `jip-ln` | 1050 | 72 | 47 | 0 |
| xNVSE | `xnvse` | 602 | 132 | 0 | 0 |
| JohnnyGuitar NVSE | `johnnyguitar` | 359 | 24 | 18 | 0 |
| FOSE | `fose` | 211 | 93 | 0 | 0 |
| SUP NVSE | `sup` | 183 | 0 | 0 | 0 |
| ShowOff xNVSE | `showoff` | 173 | 4 | 1 | 0 |
| Command Extender | `command-extender` | 167 | 21 | 3 | 0 |
| ButcherPete FOSE | `butcherpete-fose` | 132 | 28 | 22 | 0 |
| itr-nvse | `itr-nvse` | 119 | 0 | 0 | 0 |
| 1111 NVSE | `1111` | 54 | 0 | 0 | 0 |
| CacheUI | `cacheui` | 50 | 0 | 0 | 0 |
| AnhNVSE | `anhnvse` | 46 | 0 | 0 | 0 |
| ppNVSE | `ppnvse` | 45 | 0 | 0 | 0 |
| kNVSE | `knvse` | 29 | 0 | 0 | 0 |
| JIP PP LN NVSE | `jip-pp-ln` | 24 | 0 | 0 | 0 |
| Vheyes-nvse | `vheyes-nvse` | 21 | 0 | 0 | 0 |
| ewmb NVSE | `ewmb` | 10 | 0 | 0 | 0 |
| The Mod Configuration Menu | `mcm` | 9 | 0 | 0 | 0 |
| hNVSE | `hnvse` | 2 | 0 | 0 | 0 |
| Clear Command NVSE | `clear-command` | 1 | 0 | 0 | 0 |
| Climate Control NVSE | `climate-control` | 1 | 1 | 1 | 0 |
| PostalOut NVSE | `postalout` | 1 | 0 | 0 | 0 |
| lStewieAl's Tweaks | `tweaks` | 1 | 0 | 0 | 0 |
| **All** | | 3169 | 503 | 84 | 393 |

| Order | Family | Functions | With a row | With a body | Page wanted |
| ---: | --- | ---: | ---: | ---: | ---: |
| 1 | Arrays, strings, maths, bits | 278 | 29 | 0 | 1 |
| 2 | Script, user functions, events | 133 | 5 | 1 | 5 |
| 3 | Files, INI, plugins, settings | 192 | 41 | 0 | 13 |
| 4 | Mod data in the save | 26 | 10 | 0 | 0 |
| 5 | UI, menus, HUD, messages | 247 | 20 | 1 | 10 |
| 6 | Input: keys, controller, hotkeys | 75 | 23 | 0 | 3 |
| 7 | Inventory, items, lists, recipes | 244 | 50 | 3 | 40 |
| 8 | Actors, their values, perks, factions, AI | 598 | 117 | 0 | 190 |
| 9 | References, cells, worldspaces, movement | 324 | 71 | 11 | 61 |
| 10 | Weapons, armour, ammunition, projectiles | 308 | 16 | 0 | 12 |
| 11 | Effects, quests, dialogue | 144 | 38 | 9 | 40 |
| 12 | Sound, music, radio | 76 | 4 | 0 | 3 |
| 13 | Weather, light, water, textures, grass | 177 | 62 | 57 | 15 |
| 14 | Not sorted on the wiki | 347 | 17 | 2 | 0 |

## 1. Arrays, strings, maths, bits

| Function | Origins | State |
| --- | --- | --- |
| [`ActorValueToString`](https://geckwiki.com/index.php?title=ActorValueToString) | xnvse | no row |
| [`ActorValueToStringC`](https://geckwiki.com/index.php?title=ActorValueToStringC) | xnvse | no row |
| [`AdvanceSeed`](https://geckwiki.com/index.php?title=AdvanceSeed) | showoff | no row |
| [`ApplyEasing`](https://geckwiki.com/index.php?title=ApplyEasing) | showoff | no row |
| [`ApplyEasingAlt`](https://geckwiki.com/index.php?title=ApplyEasingAlt) | showoff | no row |
| [`Ar_All`](https://geckwiki.com/index.php?title=Ar_All) | xnvse | no row |
| [`Ar_Any`](https://geckwiki.com/index.php?title=Ar_Any) | xnvse | no row |
| [`Ar_Append`](https://geckwiki.com/index.php?title=Ar_Append) | xnvse | no row |
| [`Ar_BadNumericIndex`](https://geckwiki.com/index.php?title=Ar_BadNumericIndex) | xnvse | no row |
| [`Ar_BadStringIndex`](https://geckwiki.com/index.php?title=Ar_BadStringIndex) | xnvse | no row |
| [`Ar_Construct`](https://geckwiki.com/index.php?title=Ar_Construct) | xnvse | no row |
| [`Ar_Copy`](https://geckwiki.com/index.php?title=Ar_Copy) | xnvse | no row |
| [`Ar_CustomSort`](https://geckwiki.com/index.php?title=Ar_CustomSort) | xnvse | no row |
| [`Ar_DeepCopy`](https://geckwiki.com/index.php?title=Ar_DeepCopy) | xnvse | no row |
| [`Ar_DeepEquals`](https://geckwiki.com/index.php?title=Ar_DeepEquals) | xnvse | no row |
| [`Ar_Dump`](https://geckwiki.com/index.php?title=Ar_Dump) | xnvse | no row |
| [`Ar_DumpF`](https://geckwiki.com/index.php?title=Ar_DumpF) | xnvse | no row |
| [`Ar_DumpID`](https://geckwiki.com/index.php?title=Ar_DumpID) | xnvse | no row |
| [`Ar_Erase`](https://geckwiki.com/index.php?title=Ar_Erase) | xnvse | no row |
| [`Ar_Filter`](https://geckwiki.com/index.php?title=Ar_Filter) | xnvse | no row |
| [`Ar_Find`](https://geckwiki.com/index.php?title=Ar_Find) | xnvse | no row |
| [`Ar_FindWhere`](https://geckwiki.com/index.php?title=Ar_FindWhere) | xnvse | no row |
| [`Ar_First`](https://geckwiki.com/index.php?title=Ar_First) | xnvse | no row |
| [`Ar_ForEach`](https://geckwiki.com/index.php?title=Ar_ForEach) | xnvse | no row |
| [`Ar_Generate`](https://geckwiki.com/index.php?title=Ar_Generate) | xnvse | no row |
| [`Ar_GetRandomKey`](https://geckwiki.com/index.php?title=Ar_GetRandomKey) | sup | no row |
| [`Ar_GetRandomKeyMap`](https://geckwiki.com/index.php?title=Ar_GetRandomKeyMap) | sup | no row |
| [`Ar_HasInvalidRefs`](https://geckwiki.com/index.php?title=Ar_HasInvalidRefs) | sup | no row |
| [`Ar_HasKey`](https://geckwiki.com/index.php?title=Ar_HasKey) | xnvse | no row |
| [`Ar_Init`](https://geckwiki.com/index.php?title=Ar_Init) | xnvse | no row |
| [`Ar_Insert`](https://geckwiki.com/index.php?title=Ar_Insert) | xnvse | no row |
| [`Ar_InsertRange`](https://geckwiki.com/index.php?title=Ar_InsertRange) | xnvse | no row |
| [`Ar_Keys`](https://geckwiki.com/index.php?title=Ar_Keys) | xnvse | no row |
| [`Ar_Last`](https://geckwiki.com/index.php?title=Ar_Last) | xnvse | no row |
| [`Ar_List`](https://geckwiki.com/index.php?title=Ar_List) | xnvse | no row |
| [`Ar_Map`](https://geckwiki.com/index.php?title=Ar_Map) | xnvse | no row |
| [`Ar_MapTo`](https://geckwiki.com/index.php?title=Ar_MapTo) | xnvse | no row |
| [`Ar_Max`](https://geckwiki.com/index.php?title=Ar_Max) | anhnvse | no row |
| [`Ar_Min`](https://geckwiki.com/index.php?title=Ar_Min) | anhnvse | no row |
| [`Ar_Next`](https://geckwiki.com/index.php?title=Ar_Next) | xnvse | no row |
| [`Ar_Null`](https://geckwiki.com/index.php?title=Ar_Null) | xnvse | no row |
| [`Ar_Packed`](https://geckwiki.com/index.php?title=Ar_Packed) | xnvse | no row |
| [`Ar_Prev`](https://geckwiki.com/index.php?title=Ar_Prev) | xnvse | no row |
| [`Ar_Range`](https://geckwiki.com/index.php?title=Ar_Range) | xnvse | no row |
| [`Ar_RangeMath`](https://geckwiki.com/index.php?title=Ar_RangeMath) | anhnvse | no row |
| [`Ar_Resize`](https://geckwiki.com/index.php?title=Ar_Resize) | xnvse | no row |
| [`Ar_SetFloatsFrom`](https://geckwiki.com/index.php?title=Ar_SetFloatsFrom) | sup | no row |
| [`Ar_Shuffle`](https://geckwiki.com/index.php?title=Ar_Shuffle) | johnnyguitar | no row |
| [`Ar_Size`](https://geckwiki.com/index.php?title=Ar_Size) | xnvse | no row |
| [`Ar_Sort`](https://geckwiki.com/index.php?title=Ar_Sort) | xnvse | no row |
| [`Ar_SortAlpha`](https://geckwiki.com/index.php?title=Ar_SortAlpha) | xnvse | no row |
| [`Ar_SortEditor`](https://geckwiki.com/index.php?title=Ar_SortEditor) | johnnyguitar | no row |
| [`Ar_Unique`](https://geckwiki.com/index.php?title=Ar_Unique) | xnvse | no row |
| [`ArrayToString`](https://geckwiki.com/index.php?title=ArrayToString) | anhnvse | no row |
| [`AsciiToChar`](https://geckwiki.com/index.php?title=AsciiToChar) | xnvse | row |
| [`Ceil`](https://geckwiki.com/index.php?title=Ceil) | xnvse, fose | row |
| [`CenterOnCellAlt`](https://geckwiki.com/index.php?title=CenterOnCellAlt) | itr-nvse | no row |
| [`CharToAscii`](https://geckwiki.com/index.php?title=CharToAscii) | xnvse | row |
| [`Clamp`](https://geckwiki.com/index.php?title=Clamp) | johnnyguitar, butcherpete-fose | row |
| [`ClearBit`](https://geckwiki.com/index.php?title=ClearBit) | xnvse | row |
| [`ClipboardToString`](https://geckwiki.com/index.php?title=ClipboardToString) | sup | no row |
| [`Cosh`](https://geckwiki.com/index.php?title=Cosh) | anhnvse | no row |
| [`DegToRad`](https://geckwiki.com/index.php?title=DegToRad) | anhnvse | no row |
| [`Exp`](https://geckwiki.com/index.php?title=Exp) | xnvse, fose | row |
| [`Facos`](https://geckwiki.com/index.php?title=Facos) | jip-ln, butcherpete-fose | no row |
| [`Fasin`](https://geckwiki.com/index.php?title=Fasin) | jip-ln | no row |
| [`Fatan`](https://geckwiki.com/index.php?title=Fatan) | jip-ln | no row |
| [`Fatan2`](https://geckwiki.com/index.php?title=Fatan2) | jip-ln, butcherpete-fose | no row |
| [`Fcos`](https://geckwiki.com/index.php?title=Fcos) | jip-ln | no row |
| [`Floor`](https://geckwiki.com/index.php?title=Floor) | xnvse, fose | row |
| [`Fmod`](https://geckwiki.com/index.php?title=Fmod) | xnvse, fose | no row |
| [`ForEachInList`](https://geckwiki.com/index.php?title=ForEachInList) | xnvse | no row |
| [`Fsin`](https://geckwiki.com/index.php?title=Fsin) | jip-ln | no row |
| [`Fsqrt`](https://geckwiki.com/index.php?title=Fsqrt) | jip-ln | no row |
| [`Ftan`](https://geckwiki.com/index.php?title=Ftan) | jip-ln | no row |
| [`GenerateBezierPoint`](https://geckwiki.com/index.php?title=GenerateBezierPoint) | anhnvse | no row |
| [`GetActorBaseFlagsHigh`](https://geckwiki.com/index.php?title=GetActorBaseFlagsHigh) | xnvse | no row |
| [`GetActorBaseFlagsLow`](https://geckwiki.com/index.php?title=GetActorBaseFlagsLow) | xnvse | no row |
| [`GetAllModLocalData`](https://geckwiki.com/index.php?title=GetAllModLocalData) | xnvse | no row |
| [`GetAngleQuadrant`](https://geckwiki.com/index.php?title=GetAngleQuadrant) | anhnvse | no row |
| [`GetBasePackages`](https://geckwiki.com/index.php?title=GetBasePackages) | xnvse | no row |
| [`GetBaseSpellListLevSpells`](https://geckwiki.com/index.php?title=GetBaseSpellListLevSpells) | xnvse | no row |
| [`GetBaseSpellListSpells`](https://geckwiki.com/index.php?title=GetBaseSpellListSpells) | xnvse | no row |
| [`GetBipedIconPath`](https://geckwiki.com/index.php?title=GetBipedIconPath) | xnvse | no row |
| [`GetBit`](https://geckwiki.com/index.php?title=GetBit) | xnvse | row |
| [`GetBufferedCellsAlt`](https://geckwiki.com/index.php?title=GetBufferedCellsAlt) | johnnyguitar | no row |
| [`GetCompassHostiles`](https://geckwiki.com/index.php?title=GetCompassHostiles) | johnnyguitar | no row |
| [`GetCurrentQuestObjectiveTeleportLinks`](https://geckwiki.com/index.php?title=GetCurrentQuestObjectiveTeleportLinks) | xnvse | no row |
| [`GetCurrentQuestObjectiveTeleportLinksAlt`](https://geckwiki.com/index.php?title=GetCurrentQuestObjectiveTeleportLinksAlt) | sup | no row |
| [`GetCustomMapMarkerIcon`](https://geckwiki.com/index.php?title=GetCustomMapMarkerIcon) | johnnyguitar | no row |
| [`GetDefaultForms`](https://geckwiki.com/index.php?title=GetDefaultForms) | xnvse | no row |
| [`GetDistance2D`](https://geckwiki.com/index.php?title=GetDistance2D) | jip-ln | no row |
| [`GetDistance3D`](https://geckwiki.com/index.php?title=GetDistance3D) | jip-ln | no row |
| [`GetDistanceBetweenPoints`](https://geckwiki.com/index.php?title=GetDistanceBetweenPoints) | sup | no row |
| [`GetEquipmentBipedMask`](https://geckwiki.com/index.php?title=GetEquipmentBipedMask) | xnvse | no row |
| [`GetEquipmentSlotsMask`](https://geckwiki.com/index.php?title=GetEquipmentSlotsMask) | xnvse | no row |
| [`GetEquippedItemRefs`](https://geckwiki.com/index.php?title=GetEquippedItemRefs) | showoff | no row |
| [`GetEquippedItems`](https://geckwiki.com/index.php?title=GetEquippedItems) | showoff | no row |
| [`GetEventHandlers`](https://geckwiki.com/index.php?title=GetEventHandlers) | xnvse | no row |
| [`GetEyesFlags`](https://geckwiki.com/index.php?title=GetEyesFlags) | xnvse | no row |
| [`GetFactionRankNames`](https://geckwiki.com/index.php?title=GetFactionRankNames) | xnvse | no row |
| [`GetFalloutDirectory`](https://geckwiki.com/index.php?title=GetFalloutDirectory) | xnvse | no row |
| [`GetFlagsHigh`](https://geckwiki.com/index.php?title=GetFlagsHigh) | xnvse, command-extender | no row |
| [`GetFlagsLow`](https://geckwiki.com/index.php?title=GetFlagsLow) | xnvse, command-extender | no row |
| [`GetFormRecipesAlt`](https://geckwiki.com/index.php?title=GetFormRecipesAlt) | johnnyguitar | no row |
| [`GetHairFlags`](https://geckwiki.com/index.php?title=GetHairFlags) | xnvse | no row |
| [`GetHeadParts`](https://geckwiki.com/index.php?title=GetHeadParts) | xnvse | no row |
| [`GetHigherPriorityEventHandlers`](https://geckwiki.com/index.php?title=GetHigherPriorityEventHandlers) | xnvse | no row |
| [`GetIconPath`](https://geckwiki.com/index.php?title=GetIconPath) | xnvse | no row |
| [`GetInvRefsForItem`](https://geckwiki.com/index.php?title=GetInvRefsForItem) | xnvse | no row |
| [`GetKeyName`](https://geckwiki.com/index.php?title=GetKeyName) | xnvse | row |
| [`GetLevCharacterRefs`](https://geckwiki.com/index.php?title=GetLevCharacterRefs) | xnvse | no row |
| [`GetLevCreatureRefs`](https://geckwiki.com/index.php?title=GetLevCreatureRefs) | xnvse | no row |
| [`GetLowerPriorityEventHandlers`](https://geckwiki.com/index.php?title=GetLowerPriorityEventHandlers) | xnvse | no row |
| [`GetModelPath`](https://geckwiki.com/index.php?title=GetModelPath) | xnvse | no row |
| [`GetName`](https://geckwiki.com/index.php?title=GetName) | xnvse | no row |
| [`GetNearCells`](https://geckwiki.com/index.php?title=GetNearCells) | sup | no row |
| [`GetNearMapMarkers`](https://geckwiki.com/index.php?title=GetNearMapMarkers) | sup | no row |
| [`GetNthDefaultForm`](https://geckwiki.com/index.php?title=GetNthDefaultForm) | xnvse | no row |
| [`GetNthFactionRankName`](https://geckwiki.com/index.php?title=GetNthFactionRankName) | xnvse | no row |
| [`GetNthPathNode`](https://geckwiki.com/index.php?title=GetNthPathNode) | itr-nvse | no row |
| [`GetPathToRef`](https://geckwiki.com/index.php?title=GetPathToRef) | itr-nvse | no row |
| [`GetPosArray`](https://geckwiki.com/index.php?title=GetPosArray) | showoff | no row |
| [`GetRaceEyes`](https://geckwiki.com/index.php?title=GetRaceEyes) | xnvse | no row |
| [`GetRaceHairs`](https://geckwiki.com/index.php?title=GetRaceHairs) | xnvse | no row |
| [`GetRaceName`](https://geckwiki.com/index.php?title=GetRaceName) | xnvse | no row |
| [`GetRandomizerSeed`](https://geckwiki.com/index.php?title=GetRandomizerSeed) | showoff | no row |
| `GetRandomPercent`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetRandomPercentSeeded`](https://geckwiki.com/index.php?title=GetRandomPercentSeeded) | showoff | no row |
| [`GetRefs`](https://geckwiki.com/index.php?title=GetRefs) | xnvse | no row |
| [`GetRefsInCell`](https://geckwiki.com/index.php?title=GetRefsInCell) | xnvse | no row |
| [`GetStringGameSetting`](https://geckwiki.com/index.php?title=GetStringGameSetting) | xnvse | row |
| [`GetStringVariable`](https://geckwiki.com/index.php?title=GetStringVariable) | xnvse | no row |
| [`GetTexturePath`](https://geckwiki.com/index.php?title=GetTexturePath) | xnvse | no row |
| [`GetVector3DDistance`](https://geckwiki.com/index.php?title=GetVector3DDistance) | johnnyguitar | no row |
| [`GetWeaponsForMod`](https://geckwiki.com/index.php?title=GetWeaponsForMod) | johnnyguitar | no row |
| [`GetWindowsFonts`](https://geckwiki.com/index.php?title=GetWindowsFonts) | sup | no row |
| [`IntToBin`](https://geckwiki.com/index.php?title=IntToBin) | xnvse | no row |
| [`IsDigit`](https://geckwiki.com/index.php?title=IsDigit) | xnvse | row |
| [`IsLetter`](https://geckwiki.com/index.php?title=IsLetter) | xnvse | row |
| [`IsNumberNAN`](https://geckwiki.com/index.php?title=IsNumberNAN) | sup | no row |
| [`IsPrintable`](https://geckwiki.com/index.php?title=IsPrintable) | xnvse | row |
| [`IsPunctuation`](https://geckwiki.com/index.php?title=IsPunctuation) | xnvse | row |
| [`IsRigidBodyAtRest`](https://geckwiki.com/index.php?title=IsRigidBodyAtRest) | itr-nvse | no row |
| [`IsUpperCase`](https://geckwiki.com/index.php?title=IsUpperCase) | xnvse | no row |
| [`JSONGetValue`](https://geckwiki.com/index.php?title=JSONGetValue) | sup | no row |
| [`JSONIsFileValid`](https://geckwiki.com/index.php?title=JSONIsFileValid) | sup | no row |
| [`LeftShift`](https://geckwiki.com/index.php?title=LeftShift) | xnvse, fose | row |
| [`Lerp`](https://geckwiki.com/index.php?title=Lerp) | johnnyguitar, butcherpete-fose | row |
| [`Log10`](https://geckwiki.com/index.php?title=Log10) | xnvse, fose | row |
| [`LogicalAnd`](https://geckwiki.com/index.php?title=LogicalAnd) | xnvse, fose | row |
| [`LogicalNot`](https://geckwiki.com/index.php?title=LogicalNot) | xnvse, fose | row |
| [`LogicalOr`](https://geckwiki.com/index.php?title=LogicalOr) | xnvse, fose | row |
| [`LogicalXor`](https://geckwiki.com/index.php?title=LogicalXor) | xnvse, fose | row |
| [`Matrix3x3_GetQuaternion`](https://geckwiki.com/index.php?title=Matrix3x3_GetQuaternion) | showoff | no row |
| [`Matrix_ApplyOperationWithMatrix`](https://geckwiki.com/index.php?title=Matrix_ApplyOperationWithMatrix) | showoff | no row |
| [`Matrix_ApplyOperationWithScalar`](https://geckwiki.com/index.php?title=Matrix_ApplyOperationWithScalar) | showoff | no row |
| [`Matrix_Dump`](https://geckwiki.com/index.php?title=Matrix_Dump) | showoff | no row |
| [`Matrix_IsMatrix`](https://geckwiki.com/index.php?title=Matrix_IsMatrix) | showoff | no row |
| [`Matrix_Transpose`](https://geckwiki.com/index.php?title=Matrix_Transpose) | showoff | no row |
| [`NumToHex`](https://geckwiki.com/index.php?title=NumToHex) | xnvse | row |
| [`Pow`](https://geckwiki.com/index.php?title=Pow) | xnvse, fose | row |
| [`QFromAxisAngle`](https://geckwiki.com/index.php?title=QFromAxisAngle) | xnvse | no row |
| [`QFromAxisAngleAlt`](https://geckwiki.com/index.php?title=QFromAxisAngleAlt) | anhnvse | no row |
| [`QFromAxisAngleEx`](https://geckwiki.com/index.php?title=QFromAxisAngleEx) | xnvse | no row |
| [`QFromEuler`](https://geckwiki.com/index.php?title=QFromEuler) | xnvse | no row |
| [`QFromEulerEx`](https://geckwiki.com/index.php?title=QFromEulerEx) | xnvse | no row |
| [`QInterpolate`](https://geckwiki.com/index.php?title=QInterpolate) | xnvse | no row |
| [`QInterpolateAlt`](https://geckwiki.com/index.php?title=QInterpolateAlt) | anhnvse | no row |
| [`QInterpolateEx`](https://geckwiki.com/index.php?title=QInterpolateEx) | xnvse | no row |
| [`QMultQuatQuat`](https://geckwiki.com/index.php?title=QMultQuatQuat) | xnvse | no row |
| [`QMultQuatQuatAlt`](https://geckwiki.com/index.php?title=QMultQuatQuatAlt) | anhnvse | no row |
| [`QMultQuatQuatEx`](https://geckwiki.com/index.php?title=QMultQuatQuatEx) | xnvse | no row |
| [`QMultQuatVector3`](https://geckwiki.com/index.php?title=QMultQuatVector3) | xnvse | no row |
| [`QMultQuatVector3Alt`](https://geckwiki.com/index.php?title=QMultQuatVector3Alt) | anhnvse | no row |
| [`QMultQuatVector3Ex`](https://geckwiki.com/index.php?title=QMultQuatVector3Ex) | xnvse | no row |
| [`QNormalize`](https://geckwiki.com/index.php?title=QNormalize) | xnvse | no row |
| [`QNormalizeAlt`](https://geckwiki.com/index.php?title=QNormalizeAlt) | anhnvse | no row |
| [`QNormalizeEx`](https://geckwiki.com/index.php?title=QNormalizeEx) | xnvse | no row |
| [`QToEuler`](https://geckwiki.com/index.php?title=QToEuler) | xnvse | no row |
| [`QToEulerEx`](https://geckwiki.com/index.php?title=QToEulerEx) | xnvse | no row |
| [`Quaternion_GetMatrix`](https://geckwiki.com/index.php?title=Quaternion_GetMatrix) | showoff | no row |
| [`RadToDeg`](https://geckwiki.com/index.php?title=RadToDeg) | anhnvse | no row |
| [`Rand`](https://geckwiki.com/index.php?title=Rand) | xnvse | row |
| [`RandSeeded`](https://geckwiki.com/index.php?title=RandSeeded) | showoff | no row |
| [`RefMapArrayDestroy`](https://geckwiki.com/index.php?title=RefMapArrayDestroy) | jip-ln | no row |
| [`RefMapArrayErase`](https://geckwiki.com/index.php?title=RefMapArrayErase) | jip-ln | no row |
| [`RefMapArrayGetAll`](https://geckwiki.com/index.php?title=RefMapArrayGetAll) | jip-ln | no row |
| [`RefMapArrayGetFirst`](https://geckwiki.com/index.php?title=RefMapArrayGetFirst) | jip-ln | no row |
| [`RefMapArrayGetFloat`](https://geckwiki.com/index.php?title=RefMapArrayGetFloat) | jip-ln | no row |
| [`RefMapArrayGetKeys`](https://geckwiki.com/index.php?title=RefMapArrayGetKeys) | jip-ln | no row |
| [`RefMapArrayGetNext`](https://geckwiki.com/index.php?title=RefMapArrayGetNext) | jip-ln | no row |
| [`RefMapArrayGetRef`](https://geckwiki.com/index.php?title=RefMapArrayGetRef) | jip-ln | no row |
| [`RefMapArrayGetSize`](https://geckwiki.com/index.php?title=RefMapArrayGetSize) | jip-ln | no row |
| [`RefMapArrayGetString`](https://geckwiki.com/index.php?title=RefMapArrayGetString) | jip-ln | no row |
| [`RefMapArrayGetType`](https://geckwiki.com/index.php?title=RefMapArrayGetType) | jip-ln | no row |
| [`RefMapArraySetFloat`](https://geckwiki.com/index.php?title=RefMapArraySetFloat) | jip-ln | no row |
| [`RefMapArraySetRef`](https://geckwiki.com/index.php?title=RefMapArraySetRef) | jip-ln | no row |
| [`RefMapArraySetString`](https://geckwiki.com/index.php?title=RefMapArraySetString) | jip-ln | no row |
| [`RefMapArrayValidate`](https://geckwiki.com/index.php?title=RefMapArrayValidate) | jip-ln | no row |
| [`Remap`](https://geckwiki.com/index.php?title=Remap) | johnnyguitar, butcherpete-fose | no row |
| [`RightShift`](https://geckwiki.com/index.php?title=RightShift) | xnvse, fose | row |
| [`Round`](https://geckwiki.com/index.php?title=Round) | sup | no row |
| [`RoundAlt`](https://geckwiki.com/index.php?title=RoundAlt) | sup | no row |
| [`ScancodeToChar`](https://geckwiki.com/index.php?title=ScancodeToChar) | anhnvse | no row |
| [`SetActorBaseFlagsHigh`](https://geckwiki.com/index.php?title=SetActorBaseFlagsHigh) | xnvse | no row |
| [`SetActorBaseFlagsLow`](https://geckwiki.com/index.php?title=SetActorBaseFlagsLow) | xnvse | no row |
| [`SetBipedIconPathEx`](https://geckwiki.com/index.php?title=SetBipedIconPathEx) | xnvse, command-extender | no row |
| [`SetBipedModelPathEx`](https://geckwiki.com/index.php?title=SetBipedModelPathEx) | xnvse | no row |
| [`SetBit`](https://geckwiki.com/index.php?title=SetBit) | xnvse | no row |
| [`SetDisablePlayerControlsHUDVisibilityFlags`](https://geckwiki.com/index.php?title=SetDisablePlayerControlsHUDVisibilityFlags) | johnnyguitar | no row |
| [`SetEquipmentBipedMask`](https://geckwiki.com/index.php?title=SetEquipmentBipedMask) | xnvse | no row |
| [`SetEquipmentSlotsMask`](https://geckwiki.com/index.php?title=SetEquipmentSlotsMask) | xnvse | no row |
| [`SetEyesFlags`](https://geckwiki.com/index.php?title=SetEyesFlags) | xnvse | no row |
| [`SetFlagsHigh`](https://geckwiki.com/index.php?title=SetFlagsHigh) | xnvse, command-extender | no row |
| [`SetFlagsLow`](https://geckwiki.com/index.php?title=SetFlagsLow) | xnvse, command-extender | no row |
| [`SetHairFlags`](https://geckwiki.com/index.php?title=SetHairFlags) | xnvse | no row |
| [`SetIconPath`](https://geckwiki.com/index.php?title=SetIconPath) | xnvse | no row |
| [`SetIconPathEx`](https://geckwiki.com/index.php?title=SetIconPathEx) | xnvse | no row |
| [`SetModelPath`](https://geckwiki.com/index.php?title=SetModelPath) | xnvse, butcherpete-fose | no row |
| [`SetModelPathEx`](https://geckwiki.com/index.php?title=SetModelPathEx) | xnvse | no row |
| [`SetNameEx`](https://geckwiki.com/index.php?title=SetNameEx) | xnvse | no row |
| [`SetNthFactionRankNameEx`](https://geckwiki.com/index.php?title=SetNthFactionRankNameEx) | xnvse | no row |
| [`SetRandomizerSeed`](https://geckwiki.com/index.php?title=SetRandomizerSeed) | showoff | no row |
| [`SetSeedUsingForm`](https://geckwiki.com/index.php?title=SetSeedUsingForm) | showoff | no row |
| [`SetStringVariable`](https://geckwiki.com/index.php?title=SetStringVariable) | xnvse | no row |
| [`SetTexturePath`](https://geckwiki.com/index.php?title=SetTexturePath) | xnvse, butcherpete-fose | no row |
| [`Sign`](https://geckwiki.com/index.php?title=Sign) | johnnyguitar | row |
| [`Sinh`](https://geckwiki.com/index.php?title=Sinh) | anhnvse | no row |
| [`SplitStringToRef`](https://geckwiki.com/index.php?title=SplitStringToRef) | cacheui | no row |
| [`StringContainsCyrillic`](https://geckwiki.com/index.php?title=StringContainsCyrillic) | sup | no row |
| [`StringToClipboard`](https://geckwiki.com/index.php?title=StringToClipboard) | sup | no row |
| [`Sv_Capitalize`](https://geckwiki.com/index.php?title=Sv_Capitalize) | anhnvse | no row |
| [`Sv_Compare`](https://geckwiki.com/index.php?title=Sv_Compare) | xnvse | no row |
| [`Sv_Construct`](https://geckwiki.com/index.php?title=Sv_Construct) | xnvse | no row |
| [`Sv_Count`](https://geckwiki.com/index.php?title=Sv_Count) | xnvse | no row |
| [`Sv_Destruct`](https://geckwiki.com/index.php?title=Sv_Destruct) | xnvse | no row |
| [`Sv_Erase`](https://geckwiki.com/index.php?title=Sv_Erase) | xnvse | no row |
| [`Sv_Find`](https://geckwiki.com/index.php?title=Sv_Find) | xnvse | no row |
| [`Sv_GetChar`](https://geckwiki.com/index.php?title=Sv_GetChar) | xnvse | no row |
| [`Sv_Insert`](https://geckwiki.com/index.php?title=Sv_Insert) | xnvse | no row |
| [`Sv_Join`](https://geckwiki.com/index.php?title=Sv_Join) | itr-nvse | no row |
| [`Sv_Length`](https://geckwiki.com/index.php?title=Sv_Length) | xnvse | no row |
| [`Sv_PadEnd`](https://geckwiki.com/index.php?title=Sv_PadEnd) | anhnvse | no row |
| [`Sv_PadStart`](https://geckwiki.com/index.php?title=Sv_PadStart) | anhnvse | no row |
| [`Sv_Percentify`](https://geckwiki.com/index.php?title=Sv_Percentify) | xnvse | no row |
| [`Sv_RegexMatch`](https://geckwiki.com/index.php?title=Sv_RegexMatch) | jip-ln | no row |
| [`Sv_RegexReplace`](https://geckwiki.com/index.php?title=Sv_RegexReplace) | jip-ln | no row |
| [`Sv_RegexSearch`](https://geckwiki.com/index.php?title=Sv_RegexSearch) | jip-ln | no row |
| [`Sv_Replace`](https://geckwiki.com/index.php?title=Sv_Replace) | xnvse | no row |
| [`Sv_Reverse`](https://geckwiki.com/index.php?title=Sv_Reverse) | itr-nvse | no row |
| [`Sv_Set`](https://geckwiki.com/index.php?title=Sv_Set) | xnvse | no row |
| [`Sv_Split`](https://geckwiki.com/index.php?title=Sv_Split) | xnvse | no row |
| [`Sv_SubString`](https://geckwiki.com/index.php?title=Sv_SubString) | xnvse | no row |
| [`Sv_ToLower`](https://geckwiki.com/index.php?title=Sv_ToLower) | xnvse | no row |
| [`Sv_ToNumeric`](https://geckwiki.com/index.php?title=Sv_ToNumeric) | xnvse | no row |
| [`Sv_ToUpper`](https://geckwiki.com/index.php?title=Sv_ToUpper) | xnvse | no row |
| [`Sv_TrimStr`](https://geckwiki.com/index.php?title=Sv_TrimStr) | itr-nvse | no row |
| [`Tanh`](https://geckwiki.com/index.php?title=Tanh) | anhnvse | no row |
| [`TextToQRCode`](https://geckwiki.com/index.php?title=TextToQRCode) | sup | no row |
| [`ToANSIChar`](https://geckwiki.com/index.php?title=ToANSIChar) | showoff | no row |
| [`ToLower`](https://geckwiki.com/index.php?title=ToLower) | xnvse | row |
| [`ToNumber`](https://geckwiki.com/index.php?title=ToNumber) | xnvse | no row |
| [`ToString`](https://geckwiki.com/index.php?title=ToString) | xnvse | no row |
| [`ToUpper`](https://geckwiki.com/index.php?title=ToUpper) | xnvse | row |
| [`TranslitText`](https://geckwiki.com/index.php?title=TranslitText) | sup | no row |
| [`UpdateTubeMesh`](https://geckwiki.com/index.php?title=UpdateTubeMesh) | anhnvse | no row |
| [`V3Crossproduct`](https://geckwiki.com/index.php?title=V3Crossproduct) | xnvse | no row |
| [`V3CrossproductAlt`](https://geckwiki.com/index.php?title=V3CrossproductAlt) | anhnvse | no row |
| [`V3CrossproductEx`](https://geckwiki.com/index.php?title=V3CrossproductEx) | xnvse | no row |
| [`V3Dotproduct`](https://geckwiki.com/index.php?title=V3Dotproduct) | anhnvse | no row |
| [`V3Length`](https://geckwiki.com/index.php?title=V3Length) | xnvse | no row |
| [`V3Lerp`](https://geckwiki.com/index.php?title=V3Lerp) | anhnvse | no row |
| [`V3Mult`](https://geckwiki.com/index.php?title=V3Mult) | anhnvse | no row |
| [`V3MultByScalar`](https://geckwiki.com/index.php?title=V3MultByScalar) | anhnvse | no row |
| [`V3Normalize`](https://geckwiki.com/index.php?title=V3Normalize) | xnvse | no row |
| [`V3NormalizeAlt`](https://geckwiki.com/index.php?title=V3NormalizeAlt) | anhnvse | no row |
| [`V3NormalizeEx`](https://geckwiki.com/index.php?title=V3NormalizeEx) | xnvse | no row |

## 2. Script, user functions, events

| Function | Origins | State |
| --- | --- | --- |
| [`AddNoteNS`](https://geckwiki.com/index.php?title=AddNoteNS) | jip-ln, command-extender | no row |
| [`AddScriptVariable`](https://geckwiki.com/index.php?title=AddScriptVariable) | jip-ln | no row |
| [`AttachAshPileEx`](https://geckwiki.com/index.php?title=AttachAshPileEx) | jip-ln | no row |
| [`Call`](https://geckwiki.com/index.php?title=Call) | xnvse | no row |
| [`CallFunctionCond`](https://geckwiki.com/index.php?title=CallFunctionCond) | xnvse | no row |
| [`CallLoop`](https://geckwiki.com/index.php?title=CallLoop) | ppnvse | no row |
| [`ClearShowoffSavedData`](https://geckwiki.com/index.php?title=ClearShowoffSavedData) | showoff | no row |
| [`CompareScripts`](https://geckwiki.com/index.php?title=CompareScripts) | xnvse | no row |
| [`CompileScript`](https://geckwiki.com/index.php?title=CompileScript) | xnvse | no row |
| [`ConditionPrint`](https://geckwiki.com/index.php?title=ConditionPrint) | showoff | no row |
| [`CrosshairRefInList`](https://geckwiki.com/index.php?title=CrosshairRefInList) | jip-ln | no row |
| [`DecompileScript`](https://geckwiki.com/index.php?title=DecompileScript) | xnvse, butcherpete-fose | no row |
| [`DispatchEvent`](https://geckwiki.com/index.php?title=DispatchEvent) | xnvse | no row |
| [`DispatchEventAlt`](https://geckwiki.com/index.php?title=DispatchEventAlt) | xnvse | no row |
| [`DumpEventHandlers`](https://geckwiki.com/index.php?title=DumpEventHandlers) | xnvse | no row |
| [`Eval`](https://geckwiki.com/index.php?title=Eval) | xnvse | no row |
| [`EvaluateString`](https://geckwiki.com/index.php?title=EvaluateString) | ppnvse | no row |
| [`FakeScriptEvent`](https://geckwiki.com/index.php?title=FakeScriptEvent) | jip-ln | no row |
| [`ForEach`](https://geckwiki.com/index.php?title=ForEach) | xnvse | no row |
| `GetActionRef`, page wanted, [named here](https://geckwiki.com/index.php?title=OnTrigger) | vanilla | row |
| [`GetAgeClass`](https://geckwiki.com/index.php?title=GetAgeClass) | xnvse | no row |
| [`GetAmmoSpeed`](https://geckwiki.com/index.php?title=GetAmmoSpeed) | xnvse | no row |
| [`GetArrayVariable`](https://geckwiki.com/index.php?title=GetArrayVariable) | xnvse | no row |
| [`GetBaseHealth`](https://geckwiki.com/index.php?title=GetBaseHealth) | xnvse, fose | no row |
| [`GetCrippledLimbsAsBitMask`](https://geckwiki.com/index.php?title=GetCrippledLimbsAsBitMask) | showoff | no row |
| [`GetCurrentEventName`](https://geckwiki.com/index.php?title=GetCurrentEventName) | xnvse | no row |
| [`GetCurrentScript`](https://geckwiki.com/index.php?title=GetCurrentScript) | xnvse | no row |
| [`GetDelayElapsed`](https://geckwiki.com/index.php?title=GetDelayElapsed) | jip-ln | no row |
| [`GetDialogueSpeaker`](https://geckwiki.com/index.php?title=GetDialogueSpeaker) | xnvse | no row |
| [`GetDialogueSubject`](https://geckwiki.com/index.php?title=GetDialogueSubject) | xnvse | no row |
| [`GetEquippedItemsAsBitMask`](https://geckwiki.com/index.php?title=GetEquippedItemsAsBitMask) | showoff | no row |
| [`GetEquippedWeaponCanUseAmmo`](https://geckwiki.com/index.php?title=GetEquippedWeaponCanUseAmmo) | xnvse | no row |
| [`GetEquippedWeaponUsesAmmoList`](https://geckwiki.com/index.php?title=GetEquippedWeaponUsesAmmoList) | xnvse | no row |
| [`GetEquipType`](https://geckwiki.com/index.php?title=GetEquipType) | xnvse, fose | row |
| [`GetHeadingAngleAlt`](https://geckwiki.com/index.php?title=GetHeadingAngleAlt) | sup | no row |
| [`GetHeadingAngleBetweenPoints`](https://geckwiki.com/index.php?title=GetHeadingAngleBetweenPoints) | sup | no row |
| [`GetItemValue`](https://geckwiki.com/index.php?title=GetItemValue) | xnvse, fose | no row |
| [`GetModLocalData`](https://geckwiki.com/index.php?title=GetModLocalData) | xnvse | no row |
| [`GetNthExplicitRef`](https://geckwiki.com/index.php?title=GetNthExplicitRef) | xnvse | no row |
| [`GetNumBrokenEquippedItems`](https://geckwiki.com/index.php?title=GetNumBrokenEquippedItems) | showoff | no row |
| [`GetNumCrippledLimbs`](https://geckwiki.com/index.php?title=GetNumCrippledLimbs) | showoff | no row |
| [`GetNumExplicitRefs`](https://geckwiki.com/index.php?title=GetNumExplicitRefs) | xnvse | no row |
| [`GetPCHasSleepWaitOverride`](https://geckwiki.com/index.php?title=GetPCHasSleepWaitOverride) | showoff | no row |
| `GetQuestVariable`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetRefVariable`](https://geckwiki.com/index.php?title=GetRefVariable) | xnvse | no row |
| [`GetScript`](https://geckwiki.com/index.php?title=GetScript) | xnvse, fose | no row |
| [`GetScriptDisabled`](https://geckwiki.com/index.php?title=GetScriptDisabled) | jip-ln | no row |
| [`GetScriptEventDisabled`](https://geckwiki.com/index.php?title=GetScriptEventDisabled) | jip-ln | no row |
| `GetScriptVariable`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetSelf`, page wanted, [named here](https://geckwiki.com/index.php?title=Calling_reference) | vanilla | row |
| [`GetTFC`](https://geckwiki.com/index.php?title=GetTFC) | xnvse | no row |
| [`GetVariable`](https://geckwiki.com/index.php?title=GetVariable) | xnvse | no row |
| [`GetWeaponCanUseAmmo`](https://geckwiki.com/index.php?title=GetWeaponCanUseAmmo) | xnvse | no row |
| [`GetWeaponRegenRate`](https://geckwiki.com/index.php?title=GetWeaponRegenRate) | xnvse | no row |
| [`HasAmmoEquipped`](https://geckwiki.com/index.php?title=HasAmmoEquipped) | xnvse | no row |
| [`HasScriptBlock`](https://geckwiki.com/index.php?title=HasScriptBlock) | jip-ln | no row |
| [`HasScriptCommand`](https://geckwiki.com/index.php?title=HasScriptCommand) | xnvse | no row |
| [`HasVariable`](https://geckwiki.com/index.php?title=HasVariable) | xnvse | no row |
| [`HasVariableAdded`](https://geckwiki.com/index.php?title=HasVariableAdded) | jip-ln | no row |
| `IsActionRef`, page wanted, [named here](https://geckwiki.com/index.php?title=OnTrigger) | vanilla | row |
| [`IsEquippedAmmoInList`](https://geckwiki.com/index.php?title=IsEquippedAmmoInList) | xnvse | no row |
| [`IsEventHandlerFirst`](https://geckwiki.com/index.php?title=IsEventHandlerFirst) | xnvse | no row |
| [`IsEventHandlerLast`](https://geckwiki.com/index.php?title=IsEventHandlerLast) | xnvse | no row |
| [`IsLimbCrippled`](https://geckwiki.com/index.php?title=IsLimbCrippled) | showoff | no row |
| [`IsNight`](https://geckwiki.com/index.php?title=IsNight) | showoff, butcherpete-fose | body |
| [`IsReferenceCloned`](https://geckwiki.com/index.php?title=IsReferenceCloned) | showoff | no row |
| [`IsScripted`](https://geckwiki.com/index.php?title=IsScripted) | xnvse, fose | no row |
| [`IsScriptWaiting`](https://geckwiki.com/index.php?title=IsScriptWaiting) | jip-ln | no row |
| [`Let`](https://geckwiki.com/index.php?title=Let) | xnvse | no row |
| [`ModLocalDataExists`](https://geckwiki.com/index.php?title=ModLocalDataExists) | xnvse | no row |
| [`OnButtonDown`](https://geckwiki.com/index.php?title=OnButtonDown) | jip-ln | no row |
| [`OnButtonUp`](https://geckwiki.com/index.php?title=OnButtonUp) | jip-ln | no row |
| [`OnControlDown`](https://geckwiki.com/index.php?title=OnControlDown) | jip-ln | no row |
| [`OnControlUp`](https://geckwiki.com/index.php?title=OnControlUp) | jip-ln | no row |
| [`OnCrosshairOff`](https://geckwiki.com/index.php?title=OnCrosshairOff) | jip-ln | no row |
| [`OnCrosshairOn`](https://geckwiki.com/index.php?title=OnCrosshairOn) | jip-ln | no row |
| [`OnKeyDown`](https://geckwiki.com/index.php?title=OnKeyDown) | jip-ln | no row |
| [`OnKeyUp`](https://geckwiki.com/index.php?title=OnKeyUp) | jip-ln | no row |
| [`OnPlayerGrab`](https://geckwiki.com/index.php?title=OnPlayerGrab) | jip-ln | no row |
| [`OnPlayerRelease`](https://geckwiki.com/index.php?title=OnPlayerRelease) | jip-ln | no row |
| [`PlayerHasNightVisionActive`](https://geckwiki.com/index.php?title=PlayerHasNightVisionActive) | showoff | no row |
| [`PlayerIsDrinkingPlacedWater`](https://geckwiki.com/index.php?title=PlayerIsDrinkingPlacedWater) | showoff | no row |
| [`RegisterSRScript`](https://geckwiki.com/index.php?title=RegisterSRScript) | jip-ln | no row |
| [`RemoveAllAddedVariables`](https://geckwiki.com/index.php?title=RemoveAllAddedVariables) | jip-ln | no row |
| [`RemoveEventHandler`](https://geckwiki.com/index.php?title=RemoveEventHandler) | xnvse | no row |
| [`RemoveModLocalData`](https://geckwiki.com/index.php?title=RemoveModLocalData) | xnvse | no row |
| [`RemoveScript`](https://geckwiki.com/index.php?title=RemoveScript) | xnvse, fose | no row |
| [`RemoveScriptVariable`](https://geckwiki.com/index.php?title=RemoveScriptVariable) | jip-ln | no row |
| [`ResetAllVariables`](https://geckwiki.com/index.php?title=ResetAllVariables) | xnvse | no row |
| [`RunBatchScript`](https://geckwiki.com/index.php?title=RunBatchScript) | jip-ln | no row |
| [`RunScript`](https://geckwiki.com/index.php?title=RunScript) | xnvse | no row |
| [`RunScriptSnippet`](https://geckwiki.com/index.php?title=RunScriptSnippet) | jip-ln | no row |
| [`ScriptWait`](https://geckwiki.com/index.php?title=ScriptWait) | jip-ln | no row |
| [`SetDelayElapsed`](https://geckwiki.com/index.php?title=SetDelayElapsed) | jip-ln | no row |
| [`SetEventHandler`](https://geckwiki.com/index.php?title=SetEventHandler) | xnvse | no row |
| [`SetEventHandlerAlt`](https://geckwiki.com/index.php?title=SetEventHandlerAlt) | xnvse | no row |
| [`SetFrameControllerLoop`](https://geckwiki.com/index.php?title=SetFrameControllerLoop) | cacheui | no row |
| [`SetFunctionValue`](https://geckwiki.com/index.php?title=SetFunctionValue) | xnvse | no row |
| [`SetJohnnyOnAddPerkEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnAddPerkEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnChallengeCompleteEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnChallengeCompleteEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnCompleteQuestEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnCompleteQuestEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnCrosshairEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnCrosshairEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnDyingEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnDyingEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnFailQuestEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnFailQuestEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnKeyboardControllerSelectionChangeEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnKeyboardControllerSelectionChangeEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnLimbGoneEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnLimbGoneEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnRadioPostSoundAttachEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnRadioPostSoundAttachEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnRemovePerkEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnRemovePerkEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnRenderUpdateEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnRenderUpdateEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnSettingsUpdateEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnSettingsUpdateEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnSleepWaitEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnSleepWaitEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnStartQuestEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnStartQuestEventHandler) | johnnyguitar | no row |
| [`SetJohnnyOnStopQuestEventHandler`](https://geckwiki.com/index.php?title=SetJohnnyOnStopQuestEventHandler) | johnnyguitar | no row |
| [`SetJohnnySeenDataEventHandler`](https://geckwiki.com/index.php?title=SetJohnnySeenDataEventHandler) | johnnyguitar | no row |
| [`SetModLocalData`](https://geckwiki.com/index.php?title=SetModLocalData) | xnvse | no row |
| [`SetOnActorValueChangeEventHandler`](https://geckwiki.com/index.php?title=SetOnActorValueChangeEventHandler) | johnnyguitar | no row |
| [`SetOnNPCActorValueChangeEventHandler`](https://geckwiki.com/index.php?title=SetOnNPCActorValueChangeEventHandler) | johnnyguitar | no row |
| [`SetOnNPCResponseEventHandler`](https://geckwiki.com/index.php?title=SetOnNPCResponseEventHandler) | johnnyguitar | no row |
| [`SetOnProcessLevelChangeEventHandler`](https://geckwiki.com/index.php?title=SetOnProcessLevelChangeEventHandler) | johnnyguitar | no row |
| [`SetOnQuestStageEventHandler`](https://geckwiki.com/index.php?title=SetOnQuestStageEventHandler) | jip-ln | no row |
| [`SetOnReputationChangeEventHandler`](https://geckwiki.com/index.php?title=SetOnReputationChangeEventHandler) | johnnyguitar | no row |
| [`SetOnTriggerDownEventHandler`](https://geckwiki.com/index.php?title=SetOnTriggerDownEventHandler) | jip-ln | no row |
| [`SetOnTriggerUpEventHandler`](https://geckwiki.com/index.php?title=SetOnTriggerUpEventHandler) | jip-ln | no row |
| [`SetPermanent`](https://geckwiki.com/index.php?title=SetPermanent) | xnvse | no row |
| [`SetRefVariable`](https://geckwiki.com/index.php?title=SetRefVariable) | xnvse | no row |
| [`SetScript`](https://geckwiki.com/index.php?title=SetScript) | xnvse, fose | no row |
| [`SetScriptDisabled`](https://geckwiki.com/index.php?title=SetScriptDisabled) | jip-ln | no row |
| [`SetScriptEventDisabled`](https://geckwiki.com/index.php?title=SetScriptEventDisabled) | jip-ln | no row |
| [`SetShowOffOnCornerMessageEventHandler`](https://geckwiki.com/index.php?title=SetShowOffOnCornerMessageEventHandler) | showoff | no row |
| [`SetVariable`](https://geckwiki.com/index.php?title=SetVariable) | xnvse | no row |
| [`StopScriptWaiting`](https://geckwiki.com/index.php?title=StopScriptWaiting) | jip-ln | no row |
| [`ValidateRegex`](https://geckwiki.com/index.php?title=ValidateRegex) | xnvse | no row |
| [`While`](https://geckwiki.com/index.php?title=While) | xnvse | no row |

## 3. Files, INI, plugins, settings

| Function | Origins | State |
| --- | --- | --- |
| [`AsmBreak`](https://geckwiki.com/index.php?title=AsmBreak) | johnnyguitar | no row |
| [`Assert`](https://geckwiki.com/index.php?title=Assert) | xnvse | no row |
| `Autosave`, page wanted, [named here](https://geckwiki.com/index.php?title=LoadGame) | vanilla | row |
| [`AX_Dump`](https://geckwiki.com/index.php?title=AX_Dump) | ppnvse | no row |
| [`AX_Erase`](https://geckwiki.com/index.php?title=AX_Erase) | ppnvse | no row |
| [`AX_Exists`](https://geckwiki.com/index.php?title=AX_Exists) | ppnvse | no row |
| [`AX_Find`](https://geckwiki.com/index.php?title=AX_Find) | ppnvse | no row |
| [`AX_Get`](https://geckwiki.com/index.php?title=AX_Get) | ppnvse | no row |
| [`AX_GetType`](https://geckwiki.com/index.php?title=AX_GetType) | ppnvse | no row |
| [`AX_Null`](https://geckwiki.com/index.php?title=AX_Null) | ppnvse | no row |
| [`BuildRef`](https://geckwiki.com/index.php?title=BuildRef) | xnvse, command-extender | row |
| [`Clear`](https://geckwiki.com/index.php?title=Clear) | clear-command | no row |
| [`ClearFileCacheShowOff`](https://geckwiki.com/index.php?title=ClearFileCacheShowOff) | showoff | no row |
| [`Con_GetINISetting`](https://geckwiki.com/index.php?title=Con_GetINISetting) | xnvse, fose | no row |
| [`Con_Inv`](https://geckwiki.com/index.php?title=Con_Inv) | xnvse | no row |
| [`Con_RefreshINI`](https://geckwiki.com/index.php?title=Con_RefreshINI) | xnvse, fose | no row |
| [`Con_SaveINI`](https://geckwiki.com/index.php?title=Con_SaveINI) | xnvse, fose | no row |
| [`Con_SCOF`](https://geckwiki.com/index.php?title=Con_SCOF) | xnvse | no row |
| [`Con_SetGameSetting`](https://geckwiki.com/index.php?title=Con_SetGameSetting) | xnvse, fose | no row |
| [`Con_SetINISetting`](https://geckwiki.com/index.php?title=Con_SetINISetting) | xnvse, fose | no row |
| [`Con_ShowVars`](https://geckwiki.com/index.php?title=Con_ShowVars) | xnvse | no row |
| [`Con_SQV`](https://geckwiki.com/index.php?title=Con_SQV) | xnvse | no row |
| [`Con_TDT`](https://geckwiki.com/index.php?title=Con_TDT) | xnvse | no row |
| [`CreateFolder`](https://geckwiki.com/index.php?title=CreateFolder) | showoff | no row |
| [`DebugPrint`](https://geckwiki.com/index.php?title=DebugPrint) | xnvse, fose | no row |
| [`DebugPrintVar`](https://geckwiki.com/index.php?title=DebugPrintVar) | xnvse | no row |
| [`DrawGraphicsToDDSTextureAndSave`](https://geckwiki.com/index.php?title=DrawGraphicsToDDSTextureAndSave) | sup | no row |
| [`DumpDocs`](https://geckwiki.com/index.php?title=DumpDocs) | xnvse | no row |
| [`ExcelArrayFromFile`](https://geckwiki.com/index.php?title=ExcelArrayFromFile) | sup | no row |
| [`ExcelArrayToFile`](https://geckwiki.com/index.php?title=ExcelArrayToFile) | sup | no row |
| [`ExcelEraseCell`](https://geckwiki.com/index.php?title=ExcelEraseCell) | sup | no row |
| [`ExcelEraseSheet`](https://geckwiki.com/index.php?title=ExcelEraseSheet) | sup | no row |
| [`ExcelGetCellValueType`](https://geckwiki.com/index.php?title=ExcelGetCellValueType) | sup | no row |
| [`ExcelGetColCount`](https://geckwiki.com/index.php?title=ExcelGetColCount) | sup | no row |
| [`ExcelGetRowCount`](https://geckwiki.com/index.php?title=ExcelGetRowCount) | sup | no row |
| [`ExcelGetWorkSheetCount`](https://geckwiki.com/index.php?title=ExcelGetWorkSheetCount) | sup | no row |
| [`ExcelReadFloat`](https://geckwiki.com/index.php?title=ExcelReadFloat) | sup | no row |
| [`ExcelReadString`](https://geckwiki.com/index.php?title=ExcelReadString) | sup | no row |
| [`ExcelSetSheetName`](https://geckwiki.com/index.php?title=ExcelSetSheetName) | sup | no row |
| [`ExcelWriteFloat`](https://geckwiki.com/index.php?title=ExcelWriteFloat) | sup | no row |
| [`ExcelWriteString`](https://geckwiki.com/index.php?title=ExcelWriteString) | sup | no row |
| [`FileExists`](https://geckwiki.com/index.php?title=FileExists) | jip-ln, command-extender | row |
| `ForceSave`, page wanted, [named here](https://geckwiki.com/index.php?title=LoadGame) | vanilla | row |
| [`FreezeAmmoRegen`](https://geckwiki.com/index.php?title=FreezeAmmoRegen) | showoff | no row |
| [`GameGetSecondsPassed`](https://geckwiki.com/index.php?title=GameGetSecondsPassed) | johnnyguitar | no row |
| [`GetCallingScript`](https://geckwiki.com/index.php?title=GetCallingScript) | xnvse | no row |
| [`GetConsoleOutputFileName`](https://geckwiki.com/index.php?title=GetConsoleOutputFileName) | xnvse | no row |
| `GetCurrentTime`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetDayOfWeek`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetDebugMode`](https://geckwiki.com/index.php?title=GetDebugMode) | xnvse, fose | row |
| [`GetDebugModeState`](https://geckwiki.com/index.php?title=GetDebugModeState) | jip-ln, command-extender | no row |
| [`GetDebugSelection`](https://geckwiki.com/index.php?title=GetDebugSelection) | xnvse | no row |
| [`GetDefaultHeapSize`](https://geckwiki.com/index.php?title=GetDefaultHeapSize) | johnnyguitar | no row |
| [`GetFacegenModelFlag`](https://geckwiki.com/index.php?title=GetFacegenModelFlag) | johnnyguitar | no row |
| [`GetFilesInFolder`](https://geckwiki.com/index.php?title=GetFilesInFolder) | jip-ln | no row |
| [`GetFileSize`](https://geckwiki.com/index.php?title=GetFileSize) | sup | no row |
| [`GetFileTime`](https://geckwiki.com/index.php?title=GetFileTime) | sup | no row |
| [`GetFileTimeSTR`](https://geckwiki.com/index.php?title=GetFileTimeSTR) | sup | no row |
| [`GetFoldersInFolder`](https://geckwiki.com/index.php?title=GetFoldersInFolder) | jip-ln | no row |
| [`GetFormFromMod`](https://geckwiki.com/index.php?title=GetFormFromMod) | jip-ln | no row |
| [`GetFormMods`](https://geckwiki.com/index.php?title=GetFormMods) | jip-ln | no row |
| [`GetFormOverrideIndex`](https://geckwiki.com/index.php?title=GetFormOverrideIndex) | johnnyguitar | no row |
| [`GetFormTraitSize`](https://geckwiki.com/index.php?title=GetFormTraitSize) | ppnvse | no row |
| [`GetFormTraitType`](https://geckwiki.com/index.php?title=GetFormTraitType) | ppnvse | no row |
| [`GetFOSEBeta`](https://fose.silverlock.org/fose_command_doc.html) | fose | no row |
| [`GetFOSERevision`](https://fose.silverlock.org/fose_command_doc.html) | fose | no row |
| [`GetFOSEVersion`](https://fose.silverlock.org/fose_command_doc.html) | fose | no row |
| `GetGameSetting`, page wanted, [named here](https://geckwiki.com/index.php?title=GetNumericGameSetting) | vanilla | row |
| [`GetGameSettings`](https://geckwiki.com/index.php?title=GetGameSettings) | jip-ln | no row |
| [`GetGlobalRef`](https://geckwiki.com/index.php?title=GetGlobalRef) | jip-ln, command-extender | no row |
| `GetGlobalValue`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetGlobalVariable`](https://geckwiki.com/index.php?title=GetGlobalVariable) | jip-ln, command-extender | row |
| [`GetINIFloat`](https://geckwiki.com/index.php?title=GetINIFloat) | jip-ln, command-extender | row |
| [`GetINIFloatOrCreate_Cached`](https://geckwiki.com/index.php?title=GetINIFloatOrCreate_Cached) | showoff | no row |
| [`GetINIFloatOrDefault_Cached`](https://geckwiki.com/index.php?title=GetINIFloatOrDefault_Cached) | showoff | no row |
| [`GetINISection`](https://geckwiki.com/index.php?title=GetINISection) | jip-ln | no row |
| [`GetINISectionNames`](https://geckwiki.com/index.php?title=GetINISectionNames) | jip-ln | no row |
| [`GetINIString`](https://geckwiki.com/index.php?title=GetINIString) | jip-ln | row |
| [`GetINIStringOrCreate_Cached`](https://geckwiki.com/index.php?title=GetINIStringOrCreate_Cached) | showoff | no row |
| [`GetINIStringOrDefault_Cached`](https://geckwiki.com/index.php?title=GetINIStringOrDefault_Cached) | showoff | no row |
| [`GetIsLAA`](https://geckwiki.com/index.php?title=GetIsLAA) | jip-ln, command-extender | no row |
| [`GetLoadedSaveSize`](https://geckwiki.com/index.php?title=GetLoadedSaveSize) | sup | no row |
| [`GetLoadOrderChanged`](https://geckwiki.com/index.php?title=GetLoadOrderChanged) | jip-ln | no row |
| [`GetMaxOf`](https://geckwiki.com/index.php?title=GetMaxOf) | jip-ln, command-extender | row |
| [`GetMinOf`](https://geckwiki.com/index.php?title=GetMinOf) | jip-ln, command-extender | row |
| [`GetModIndex`](https://geckwiki.com/index.php?title=GetModIndex) | xnvse, fose | row |
| [`GetModName`](https://geckwiki.com/index.php?title=GetModName) | jip-ln | no row |
| [`GetNthModName`](https://geckwiki.com/index.php?title=GetNthModName) | xnvse | row |
| [`GetNumericGameSetting`](https://geckwiki.com/index.php?title=GetNumericGameSetting) | xnvse, fose | no row |
| [`GetNumericINISetting`](https://geckwiki.com/index.php?title=GetNumericINISetting) | xnvse, fose | no row |
| [`GetNumLoadedMods`](https://geckwiki.com/index.php?title=GetNumLoadedMods) | xnvse, fose | row |
| [`GetNVSEBeta`](https://geckwiki.com/index.php?title=GetNVSEBeta) | xnvse | row |
| [`GetNVSERevision`](https://geckwiki.com/index.php?title=GetNVSERevision) | xnvse | row |
| [`GetNVSEVersion`](https://geckwiki.com/index.php?title=GetNVSEVersion) | xnvse | row |
| [`GetObjectType`](https://geckwiki.com/index.php?title=GetObjectType) | xnvse, fose | row |
| [`GetOptionalPatch`](https://geckwiki.com/index.php?title=GetOptionalPatch) | jip-ln | no row |
| [`GetPermanent`](https://geckwiki.com/index.php?title=GetPermanent) | xnvse | no row |
| [`GetPluginHeaderVersion`](https://geckwiki.com/index.php?title=GetPluginHeaderVersion) | jip-ln | no row |
| [`GetPluginVersion`](https://geckwiki.com/index.php?title=GetPluginVersion) | xnvse | row |
| [`GetRaceBodyModelPath`](https://geckwiki.com/index.php?title=GetRaceBodyModelPath) | johnnyguitar | no row |
| [`GetRaceHeadModelPath`](https://geckwiki.com/index.php?title=GetRaceHeadModelPath) | johnnyguitar | no row |
| [`GetRandomInRange`](https://geckwiki.com/index.php?title=GetRandomInRange) | jip-ln | no row |
| [`GetSavedSaveSize`](https://geckwiki.com/index.php?title=GetSavedSaveSize) | sup | no row |
| `GetSecondsPassed`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetSelfModIndex`](https://geckwiki.com/index.php?title=GetSelfModIndex) | jip-ln | no row |
| [`GetSessionTime`](https://geckwiki.com/index.php?title=GetSessionTime) | jip-ln | no row |
| [`GetShowOffDebugMode`](https://geckwiki.com/index.php?title=GetShowOffDebugMode) | showoff | no row |
| [`GetSourceModIndex`](https://geckwiki.com/index.php?title=GetSourceModIndex) | xnvse, fose | row |
| [`GetStringINISetting`](https://geckwiki.com/index.php?title=GetStringINISetting) | xnvse | no row |
| [`GetTimePlayed`](https://geckwiki.com/index.php?title=GetTimePlayed) | johnnyguitar | no row |
| [`GetUserTime`](https://geckwiki.com/index.php?title=GetUserTime) | xnvse | no row |
| [`HasConsoleOutputFileName`](https://geckwiki.com/index.php?title=HasConsoleOutputFileName) | xnvse | no row |
| [`HasFormTrait`](https://geckwiki.com/index.php?title=HasFormTrait) | ppnvse | no row |
| [`HasINISetting_Cached`](https://geckwiki.com/index.php?title=HasINISetting_Cached) | showoff | no row |
| [`IsBaseForm`](https://geckwiki.com/index.php?title=IsBaseForm) | showoff | row |
| [`IsBSALoaded`](https://geckwiki.com/index.php?title=IsBSALoaded) | johnnyguitar | row |
| [`IsDLLLoaded`](https://geckwiki.com/index.php?title=IsDLLLoaded) | johnnyguitar, butcherpete-fose | no row |
| [`IsFormOverridden`](https://geckwiki.com/index.php?title=IsFormOverridden) | jip-ln | no row |
| [`IsFormValid`](https://geckwiki.com/index.php?title=IsFormValid) | xnvse, fose | row |
| [`IsModLoaded`](https://geckwiki.com/index.php?title=IsModLoaded) | xnvse, fose | row |
| [`IsOutsideMainThread`](https://geckwiki.com/index.php?title=IsOutsideMainThread) | showoff | no row |
| [`IsPersistent`](https://geckwiki.com/index.php?title=IsPersistent) | xnvse, fose | row |
| [`IsPluginInstalled`](https://geckwiki.com/index.php?title=IsPluginInstalled) | xnvse | row |
| [`IsProgramRunning`](https://geckwiki.com/index.php?title=IsProgramRunning) | sup | no row |
| `IsPS3`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`IsReference`](https://geckwiki.com/index.php?title=IsReference) | xnvse, fose | row |
| `IsTimePassing`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsWin32`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsXBox`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`MD5File`](https://geckwiki.com/index.php?title=MD5File) | johnnyguitar | no row |
| [`MessageBoxEx`](https://geckwiki.com/index.php?title=MessageBoxEx) | xnvse, butcherpete-fose | no row |
| [`MessageEx`](https://geckwiki.com/index.php?title=MessageEx) | xnvse | no row |
| [`ModNumericGameSetting`](https://geckwiki.com/index.php?title=ModNumericGameSetting) | showoff | no row |
| [`ModNumericINISetting`](https://geckwiki.com/index.php?title=ModNumericINISetting) | showoff | no row |
| [`OpenFileDialogBox`](https://geckwiki.com/index.php?title=OpenFileDialogBox) | sup | no row |
| [`OpenFolder`](https://geckwiki.com/index.php?title=OpenFolder) | sup | no row |
| [`OpenFolderDialogBox`](https://geckwiki.com/index.php?title=OpenFolderDialogBox) | sup | no row |
| [`PReadFile`](https://geckwiki.com/index.php?title=PReadFile) | ppnvse | no row |
| [`Print`](https://geckwiki.com/index.php?title=Print) | xnvse | no row |
| [`PrintActiveTile`](https://geckwiki.com/index.php?title=PrintActiveTile) | xnvse, fose | no row |
| [`PrintDebug`](https://geckwiki.com/index.php?title=PrintDebug) | xnvse | no row |
| [`PrintDebugF`](https://geckwiki.com/index.php?title=PrintDebugF) | xnvse | no row |
| [`PrintF`](https://geckwiki.com/index.php?title=PrintF) | xnvse | no row |
| [`PrintToConsole`](https://geckwiki.com/index.php?title=PrintToConsole) | xnvse, fose | no row |
| [`PrintVar`](https://geckwiki.com/index.php?title=PrintVar) | xnvse | no row |
| [`PWriteFile`](https://geckwiki.com/index.php?title=PWriteFile) | ppnvse | no row |
| [`PWriteFileAlt`](https://geckwiki.com/index.php?title=PWriteFileAlt) | ppnvse | no row |
| [`ReadArrayFromFile`](https://geckwiki.com/index.php?title=ReadArrayFromFile) | jip-ln | no row |
| [`ReadFromJSON`](https://geckwiki.com/index.php?title=ReadFromJSON) | showoff | no row |
| [`ReadINIFloatFromFile`](https://geckwiki.com/index.php?title=ReadINIFloatFromFile) | sup | no row |
| [`ReadINIFloatFromFileAlt`](https://geckwiki.com/index.php?title=ReadINIFloatFromFileAlt) | sup | no row |
| [`ReadINISectionKeysFromFile`](https://geckwiki.com/index.php?title=ReadINISectionKeysFromFile) | sup | no row |
| [`ReadINISectionsFromFile`](https://geckwiki.com/index.php?title=ReadINISectionsFromFile) | sup | no row |
| [`ReadINIStringFromFile`](https://geckwiki.com/index.php?title=ReadINIStringFromFile) | sup | no row |
| [`ReadStringFromFile`](https://geckwiki.com/index.php?title=ReadStringFromFile) | jip-ln | no row |
| [`RefAddr`](https://geckwiki.com/index.php?title=RefAddr) | johnnyguitar | no row |
| [`RefToString`](https://geckwiki.com/index.php?title=RefToString) | jip-ln | no row |
| [`ReloadIniCache`](https://geckwiki.com/index.php?title=ReloadIniCache) | showoff | no row |
| [`RemoveINIKey`](https://geckwiki.com/index.php?title=RemoveINIKey) | jip-ln | no row |
| [`RemoveINISection`](https://geckwiki.com/index.php?title=RemoveINISection) | jip-ln | no row |
| [`SaveCachedIniFile`](https://geckwiki.com/index.php?title=SaveCachedIniFile) | showoff | no row |
| [`Search`](https://geckwiki.com/index.php?title=Search) | jip-ln, command-extender | no row |
| [`SetBipedIconPathAlt`](https://geckwiki.com/index.php?title=SetBipedIconPathAlt) | johnnyguitar, butcherpete-fose | no row |
| [`SetDebugMode`](https://geckwiki.com/index.php?title=SetDebugMode) | xnvse, fose | row |
| [`SetGlobalRef`](https://geckwiki.com/index.php?title=SetGlobalRef) | jip-ln, command-extender | no row |
| `SetGlobalTimeMultiplier`, page wanted, [named here](https://geckwiki.com/index.php?title=GetGlobalTimeMultiplier) | vanilla | row |
| [`SetGlobalValue`](https://geckwiki.com/index.php?title=SetGlobalValue) | jip-ln | no row |
| [`SetGlobalVariable`](https://geckwiki.com/index.php?title=SetGlobalVariable) | jip-ln, command-extender | no row |
| [`SetINIFloat`](https://geckwiki.com/index.php?title=SetINIFloat) | jip-ln, command-extender | row |
| [`SetINIInteger_Cached`](https://geckwiki.com/index.php?title=SetINIInteger_Cached) | showoff | no row |
| [`SetINISection`](https://geckwiki.com/index.php?title=SetINISection) | jip-ln | no row |
| [`SetINIString`](https://geckwiki.com/index.php?title=SetINIString) | jip-ln | row |
| [`SetINIValue_Cached`](https://geckwiki.com/index.php?title=SetINIValue_Cached) | showoff | no row |
| [`SetNumericGameSetting`](https://geckwiki.com/index.php?title=SetNumericGameSetting) | xnvse, fose | row |
| [`SetNumericINISetting`](https://geckwiki.com/index.php?title=SetNumericINISetting) | xnvse, fose | row |
| [`SetOptionalPatch`](https://geckwiki.com/index.php?title=SetOptionalPatch) | jip-ln | no row |
| [`SetShowOffDebugMode`](https://geckwiki.com/index.php?title=SetShowOffDebugMode) | showoff | no row |
| [`SetStringGameSettingEx`](https://geckwiki.com/index.php?title=SetStringGameSettingEx) | xnvse | no row |
| [`SetStringINISetting`](https://geckwiki.com/index.php?title=SetStringINISetting) | xnvse | no row |
| [`SHA1File`](https://geckwiki.com/index.php?title=SHA1File) | johnnyguitar | no row |
| [`SortUIListBox`](https://geckwiki.com/index.php?title=SortUIListBox) | xnvse | no row |
| [`StewieGetValue`](https://geckwiki.com/index.php?title=StewieGetValue) | tweaks | no row |
| [`StringToRef`](https://geckwiki.com/index.php?title=StringToRef) | jip-ln | no row |
| `SystemSave`, page wanted, [named here](https://geckwiki.com/index.php?title=ToggleDisableSaves) | vanilla | row |
| [`TestExpr`](https://geckwiki.com/index.php?title=TestExpr) | xnvse | no row |
| [`ToggleDisableSaves`](https://geckwiki.com/index.php?title=ToggleDisableSaves) | johnnyguitar | no row |
| [`TypeOf`](https://geckwiki.com/index.php?title=TypeOf) | xnvse | no row |
| [`ValidateModIndex`](https://geckwiki.com/index.php?title=ValidateModIndex) | jip-ln, command-extender | no row |
| [`WriteArrayToFile`](https://geckwiki.com/index.php?title=WriteArrayToFile) | jip-ln | no row |
| [`WriteStringToFile`](https://geckwiki.com/index.php?title=WriteStringToFile) | jip-ln | no row |
| [`WriteToJSON`](https://geckwiki.com/index.php?title=WriteToJSON) | showoff | no row |
| [`WriteToXML`](https://geckwiki.com/index.php?title=WriteToXML) | cacheui | no row |

## 4. Mod data in the save

| Function | Origins | State |
| --- | --- | --- |
| [`AuxiliaryVariableErase`](https://geckwiki.com/index.php?title=AuxiliaryVariableErase) | jip-ln, command-extender | row |
| [`AuxiliaryVariableEraseAll`](https://geckwiki.com/index.php?title=AuxiliaryVariableEraseAll) | jip-ln, command-extender | row |
| [`AuxiliaryVariableGetAll`](https://geckwiki.com/index.php?title=AuxiliaryVariableGetAll) | jip-ln | no row |
| [`AuxiliaryVariableGetAsArray`](https://geckwiki.com/index.php?title=AuxiliaryVariableGetAsArray) | jip-ln | no row |
| [`AuxiliaryVariableGetFloat`](https://geckwiki.com/index.php?title=AuxiliaryVariableGetFloat) | jip-ln, command-extender | row |
| [`AuxiliaryVariableGetRef`](https://geckwiki.com/index.php?title=AuxiliaryVariableGetRef) | jip-ln, command-extender | row |
| [`AuxiliaryVariableGetSize`](https://geckwiki.com/index.php?title=AuxiliaryVariableGetSize) | jip-ln, command-extender | row |
| [`AuxiliaryVariableGetString`](https://geckwiki.com/index.php?title=AuxiliaryVariableGetString) | jip-ln | row |
| [`AuxiliaryVariableGetType`](https://geckwiki.com/index.php?title=AuxiliaryVariableGetType) | jip-ln, command-extender | row |
| [`AuxiliaryVariableSetFloat`](https://geckwiki.com/index.php?title=AuxiliaryVariableSetFloat) | jip-ln, command-extender | row |
| [`AuxiliaryVariableSetFromArray`](https://geckwiki.com/index.php?title=AuxiliaryVariableSetFromArray) | jip-ln | no row |
| [`AuxiliaryVariableSetRef`](https://geckwiki.com/index.php?title=AuxiliaryVariableSetRef) | jip-ln, command-extender | row |
| [`AuxiliaryVariableSetString`](https://geckwiki.com/index.php?title=AuxiliaryVariableSetString) | jip-ln | row |
| [`AuxTimerPaused`](https://geckwiki.com/index.php?title=AuxTimerPaused) | showoff | no row |
| [`AuxTimerStart`](https://geckwiki.com/index.php?title=AuxTimerStart) | showoff | no row |
| [`AuxTimerStop`](https://geckwiki.com/index.php?title=AuxTimerStop) | showoff | no row |
| [`AuxTimerTimeElapsed`](https://geckwiki.com/index.php?title=AuxTimerTimeElapsed) | showoff | no row |
| [`AuxTimerTimeLeft`](https://geckwiki.com/index.php?title=AuxTimerTimeLeft) | showoff | no row |
| [`AuxTimerTimeToCountdown`](https://geckwiki.com/index.php?title=AuxTimerTimeToCountdown) | showoff | no row |
| [`AuxVarGetFltCond`](https://geckwiki.com/index.php?title=AuxVarGetFltCond) | jip-ln | no row |
| [`AX_Set`](https://geckwiki.com/index.php?title=AX_Set) | ppnvse | no row |
| [`AX_Size`](https://geckwiki.com/index.php?title=AX_Size) | ppnvse | no row |
| [`GetFormTrait`](https://geckwiki.com/index.php?title=GetFormTrait) | ppnvse | no row |
| [`SetOnAuxTimerStartHandler`](https://geckwiki.com/index.php?title=SetOnAuxTimerStartHandler) | showoff | no row |
| [`SetOnAuxTimerStopHandler`](https://geckwiki.com/index.php?title=SetOnAuxTimerStopHandler) | showoff | no row |
| [`SetOnAuxTimerUpdateHandler`](https://geckwiki.com/index.php?title=SetOnAuxTimerUpdateHandler) | showoff | no row |

## 5. UI, menus, HUD, messages

| Function | Origins | State |
| --- | --- | --- |
| [`AddTerminalMenuItem`](https://geckwiki.com/index.php?title=AddTerminalMenuItem) | johnnyguitar | no row |
| [`AddTileFromTemplate`](https://geckwiki.com/index.php?title=AddTileFromTemplate) | jip-ln, butcherpete-fose | no row |
| [`AddTraitToTile`](https://geckwiki.com/index.php?title=AddTraitToTile) | cacheui | no row |
| [`CacheUI`](https://geckwiki.com/index.php?title=CacheUI) | cacheui | no row |
| [`CacheUIAlt`](https://geckwiki.com/index.php?title=CacheUIAlt) | cacheui | no row |
| [`CacheUIDump`](https://geckwiki.com/index.php?title=CacheUIDump) | cacheui | no row |
| [`CacheUIDumpAlt`](https://geckwiki.com/index.php?title=CacheUIDumpAlt) | cacheui | no row |
| [`CacheUIErase`](https://geckwiki.com/index.php?title=CacheUIErase) | cacheui | no row |
| [`CacheUIEraseAlt`](https://geckwiki.com/index.php?title=CacheUIEraseAlt) | cacheui | no row |
| [`CacheUIFloat`](https://geckwiki.com/index.php?title=CacheUIFloat) | cacheui | no row |
| [`CacheUIFloatAlt`](https://geckwiki.com/index.php?title=CacheUIFloatAlt) | cacheui | no row |
| [`CacheUIGetFloat`](https://geckwiki.com/index.php?title=CacheUIGetFloat) | cacheui | no row |
| [`CacheUIGetFloatAlt`](https://geckwiki.com/index.php?title=CacheUIGetFloatAlt) | cacheui | no row |
| [`CacheUIGetString`](https://geckwiki.com/index.php?title=CacheUIGetString) | cacheui | no row |
| [`CacheUIGetStringAlt`](https://geckwiki.com/index.php?title=CacheUIGetStringAlt) | cacheui | no row |
| [`CacheUIGradual`](https://geckwiki.com/index.php?title=CacheUIGradual) | cacheui | no row |
| [`CacheUIGradualAlt`](https://geckwiki.com/index.php?title=CacheUIGradualAlt) | cacheui | no row |
| [`CacheUIGradualDelay`](https://geckwiki.com/index.php?title=CacheUIGradualDelay) | cacheui | no row |
| [`CacheUIGradualDelayAlt`](https://geckwiki.com/index.php?title=CacheUIGradualDelayAlt) | cacheui | no row |
| [`CacheUIMod`](https://geckwiki.com/index.php?title=CacheUIMod) | cacheui | no row |
| [`CacheUIModAlt`](https://geckwiki.com/index.php?title=CacheUIModAlt) | cacheui | no row |
| [`CacheUIRange`](https://geckwiki.com/index.php?title=CacheUIRange) | cacheui | no row |
| [`CacheUIRangeAlt`](https://geckwiki.com/index.php?title=CacheUIRangeAlt) | cacheui | no row |
| [`CacheUIRangeGradual`](https://geckwiki.com/index.php?title=CacheUIRangeGradual) | cacheui | no row |
| [`CacheUIRangeGradualAlt`](https://geckwiki.com/index.php?title=CacheUIRangeGradualAlt) | cacheui | no row |
| [`CacheUIRangeGradualDelay`](https://geckwiki.com/index.php?title=CacheUIRangeGradualDelay) | cacheui | no row |
| [`CacheUIRangeGradualDelayAlt`](https://geckwiki.com/index.php?title=CacheUIRangeGradualDelayAlt) | cacheui | no row |
| [`CacheUIRangeMod`](https://geckwiki.com/index.php?title=CacheUIRangeMod) | cacheui | no row |
| [`CacheUIRangeModAlt`](https://geckwiki.com/index.php?title=CacheUIRangeModAlt) | cacheui | no row |
| [`CacheUIString`](https://geckwiki.com/index.php?title=CacheUIString) | cacheui | no row |
| [`CacheUIStringAlt`](https://geckwiki.com/index.php?title=CacheUIStringAlt) | cacheui | no row |
| [`CacheUIStringReveal`](https://geckwiki.com/index.php?title=CacheUIStringReveal) | cacheui | no row |
| [`CacheUIStringRevealAlt`](https://geckwiki.com/index.php?title=CacheUIStringRevealAlt) | cacheui | no row |
| [`CaptureScreenshot`](https://geckwiki.com/index.php?title=CaptureScreenshot) | sup | no row |
| [`CaptureScreenshotAlt`](https://geckwiki.com/index.php?title=CaptureScreenshotAlt) | sup | no row |
| [`ClearCinematicTextQueue`](https://geckwiki.com/index.php?title=ClearCinematicTextQueue) | showoff | no row |
| [`ClearCustomMapMarker`](https://geckwiki.com/index.php?title=ClearCustomMapMarker) | johnnyguitar | no row |
| [`ClearMessageQueue`](https://geckwiki.com/index.php?title=ClearMessageQueue) | jip-ln, butcherpete-fose | no row |
| [`ClickMenuButton`](https://geckwiki.com/index.php?title=ClickMenuButton) | jip-ln, command-extender | no row |
| [`ClickMenuTile`](https://geckwiki.com/index.php?title=ClickMenuTile) | jip-ln, command-extender | no row |
| [`CloseActiveMenu`](https://geckwiki.com/index.php?title=CloseActiveMenu) | jip-ln, command-extender | no row |
| [`Con_CloseAllMenus`](https://geckwiki.com/index.php?title=Con_CloseAllMenus) | xnvse, fose | no row |
| [`Con_ToggleMenus`](https://geckwiki.com/index.php?title=Con_ToggleMenus) | xnvse | no row |
| [`DebugTextCreate`](https://geckwiki.com/index.php?title=DebugTextCreate) | sup | no row |
| [`DebugTextDestroy`](https://geckwiki.com/index.php?title=DebugTextDestroy) | sup | no row |
| [`DebugTextExists`](https://geckwiki.com/index.php?title=DebugTextExists) | sup | no row |
| [`DebugTextSetPos`](https://geckwiki.com/index.php?title=DebugTextSetPos) | sup | no row |
| [`DebugTextSetString`](https://geckwiki.com/index.php?title=DebugTextSetString) | sup | no row |
| [`DebugTextSetZoom`](https://geckwiki.com/index.php?title=DebugTextSetZoom) | sup | no row |
| [`DeleteScreenshot`](https://geckwiki.com/index.php?title=DeleteScreenshot) | sup | no row |
| [`DisableMenuArrowKeys`](https://geckwiki.com/index.php?title=DisableMenuArrowKeys) | johnnyguitar | no row |
| [`DumpLoadOrder`](https://geckwiki.com/index.php?title=DumpLoadOrder) | sup | no row |
| [`DumpTileInfo`](https://geckwiki.com/index.php?title=DumpTileInfo) | sup | no row |
| [`DumpTileInfoAll`](https://geckwiki.com/index.php?title=DumpTileInfoAll) | sup | no row |
| [`DumpTileInfoToArray`](https://geckwiki.com/index.php?title=DumpTileInfoToArray) | sup | no row |
| [`EnableMenuArrowKeys`](https://geckwiki.com/index.php?title=EnableMenuArrowKeys) | johnnyguitar | no row |
| `ForceTerminalBack`, page wanted, [named here](https://www.nexusmods.com/newvegas/mods/66347) | vanilla | row |
| [`GetActiveMenuMode`](https://geckwiki.com/index.php?title=GetActiveMenuMode) | jip-ln, butcherpete-fose | row |
| [`GetActiveUIComponentFullName`](https://geckwiki.com/index.php?title=GetActiveUIComponentFullName) | jip-ln | no row |
| [`GetActiveUIComponentID`](https://geckwiki.com/index.php?title=GetActiveUIComponentID) | jip-ln | no row |
| [`GetActiveUIComponentName`](https://geckwiki.com/index.php?title=GetActiveUIComponentName) | jip-ln | no row |
| [`GetBarterGoldAlt`](https://geckwiki.com/index.php?title=GetBarterGoldAlt) | jip-ln | no row |
| [`GetBarterItems`](https://geckwiki.com/index.php?title=GetBarterItems) | jip-ln | no row |
| [`GetBarterPriceMult`](https://geckwiki.com/index.php?title=GetBarterPriceMult) | jip-ln | no row |
| [`GetCompassTargets`](https://geckwiki.com/index.php?title=GetCompassTargets) | showoff | no row |
| [`GetCrosshairRef`](https://geckwiki.com/index.php?title=GetCrosshairRef) | xnvse, fose | row |
| [`GetCursorPos`](https://geckwiki.com/index.php?title=GetCursorPos) | jip-ln, command-extender | no row |
| [`GetCursorTrait`](https://geckwiki.com/index.php?title=GetCursorTrait) | sup | no row |
| [`GetCustomMapMarker`](https://geckwiki.com/index.php?title=GetCustomMapMarker) | johnnyguitar | no row |
| [`GetDefaultMessageTime`](https://geckwiki.com/index.php?title=GetDefaultMessageTime) | jip-ln | no row |
| [`GetFontFile`](https://geckwiki.com/index.php?title=GetFontFile) | jip-ln | no row |
| [`GetFontTrait`](https://geckwiki.com/index.php?title=GetFontTrait) | sup | no row |
| [`GetHUDShudderPower`](https://geckwiki.com/index.php?title=GetHUDShudderPower) | johnnyguitar | no row |
| [`GetHUDVisibilityFlags`](https://geckwiki.com/index.php?title=GetHUDVisibilityFlags) | sup | no row |
| [`GetHUDVisibilityOverride`](https://geckwiki.com/index.php?title=GetHUDVisibilityOverride) | johnnyguitar | no row |
| [`GetLoadScreenTexture`](https://geckwiki.com/index.php?title=GetLoadScreenTexture) | jip-ln | no row |
| [`GetLoadScreenType`](https://geckwiki.com/index.php?title=GetLoadScreenType) | jip-ln | no row |
| [`GetLoadScreenTypeTextRGB`](https://geckwiki.com/index.php?title=GetLoadScreenTypeTextRGB) | jip-ln | no row |
| [`GetMCMFloat`](https://geckwiki.com/index.php?title=GetMCMFloat) | mcm | no row |
| [`GetMCMListWidth`](https://geckwiki.com/index.php?title=GetMCMListWidth) | mcm | no row |
| [`GetMenuItemFilter`](https://geckwiki.com/index.php?title=GetMenuItemFilter) | jip-ln, butcherpete-fose | no row |
| [`GetMenuItemListRefs`](https://geckwiki.com/index.php?title=GetMenuItemListRefs) | jip-ln | no row |
| [`GetMenuTargetRef`](https://geckwiki.com/index.php?title=GetMenuTargetRef) | jip-ln | no row |
| [`GetMessageDisabled`](https://geckwiki.com/index.php?title=GetMessageDisabled) | jip-ln | no row |
| [`GetMessageFlags`](https://geckwiki.com/index.php?title=GetMessageFlags) | jip-ln, butcherpete-fose | no row |
| [`GetMessageIconPath`](https://geckwiki.com/index.php?title=GetMessageIconPath) | johnnyguitar | no row |
| [`GetModINISetting`](https://geckwiki.com/index.php?title=GetModINISetting) | mcm | no row |
| [`GetMouseMovement`](https://geckwiki.com/index.php?title=GetMouseMovement) | sup | no row |
| [`GetMousePosition`](https://geckwiki.com/index.php?title=GetMousePosition) | sup | no row |
| [`GetMouseWheelMovement`](https://geckwiki.com/index.php?title=GetMouseWheelMovement) | sup | no row |
| [`GetNearestCompassHostileDirection`](https://geckwiki.com/index.php?title=GetNearestCompassHostileDirection) | johnnyguitar | no row |
| [`GetNumQueuedCornerMessages`](https://geckwiki.com/index.php?title=GetNumQueuedCornerMessages) | showoff | no row |
| [`GetPipBoyMode`](https://geckwiki.com/index.php?title=GetPipBoyMode) | johnnyguitar, butcherpete-fose | no row |
| [`GetRecipeMenuCategory`](https://geckwiki.com/index.php?title=GetRecipeMenuCategory) | jip-ln | no row |
| [`GetRecipeMenuSelection`](https://geckwiki.com/index.php?title=GetRecipeMenuSelection) | jip-ln | no row |
| [`GetRefCount`](https://geckwiki.com/index.php?title=GetRefCount) | xnvse, fose | row |
| [`GetScreenTrait`](https://geckwiki.com/index.php?title=GetScreenTrait) | sup | no row |
| [`GetSelectedItemRef`](https://geckwiki.com/index.php?title=GetSelectedItemRef) | jip-ln | no row |
| [`GetStringUIDimensions`](https://geckwiki.com/index.php?title=GetStringUIDimensions) | jip-ln | no row |
| [`GetSystemColor`](https://geckwiki.com/index.php?title=GetSystemColor) | johnnyguitar, butcherpete-fose | no row |
| [`GetSystemColorAlt`](https://geckwiki.com/index.php?title=GetSystemColorAlt) | johnnyguitar | no row |
| [`GetTerminalMenuItemCount`](https://geckwiki.com/index.php?title=GetTerminalMenuItemCount) | johnnyguitar | no row |
| [`GetTerminalMenuItemNote`](https://geckwiki.com/index.php?title=GetTerminalMenuItemNote) | johnnyguitar | no row |
| [`GetTerminalMenuItemSubmenu`](https://geckwiki.com/index.php?title=GetTerminalMenuItemSubmenu) | johnnyguitar | no row |
| [`GetTerminalMenuItemText`](https://geckwiki.com/index.php?title=GetTerminalMenuItemText) | johnnyguitar | no row |
| [`GetUIElementType`](https://geckwiki.com/index.php?title=GetUIElementType) | sup | no row |
| [`GetUIFloat`](https://geckwiki.com/index.php?title=GetUIFloat) | xnvse, fose | row |
| [`GetUIFloatAlt`](https://geckwiki.com/index.php?title=GetUIFloatAlt) | xnvse | row |
| [`GetUIFloatGradualActiveForTile`](https://geckwiki.com/index.php?title=GetUIFloatGradualActiveForTile) | sup | no row |
| [`GetUIFloatGradualActiveForTileTrait`](https://geckwiki.com/index.php?title=GetUIFloatGradualActiveForTileTrait) | sup | no row |
| [`GetUIFloatGradualMode`](https://geckwiki.com/index.php?title=GetUIFloatGradualMode) | sup | no row |
| [`GetUIFloatGradualTimer`](https://geckwiki.com/index.php?title=GetUIFloatGradualTimer) | sup | no row |
| [`GetUIFloatInherited`](https://geckwiki.com/index.php?title=GetUIFloatInherited) | xnvse | no row |
| [`GetUIString`](https://geckwiki.com/index.php?title=GetUIString) | jip-ln | row |
| [`GetUIValueType`](https://geckwiki.com/index.php?title=GetUIValueType) | sup | no row |
| [`GetWorldSpaceMapTexture`](https://geckwiki.com/index.php?title=GetWorldSpaceMapTexture) | johnnyguitar | no row |
| [`HideItemBarterEx`](https://geckwiki.com/index.php?title=HideItemBarterEx) | johnnyguitar | no row |
| [`HudBarCreate`](https://geckwiki.com/index.php?title=HudBarCreate) | sup | no row |
| [`HudBarDestroy`](https://geckwiki.com/index.php?title=HudBarDestroy) | sup | no row |
| [`HudBarDestroyAllBars`](https://geckwiki.com/index.php?title=HudBarDestroyAllBars) | sup | no row |
| [`HudBarGetAllBars`](https://geckwiki.com/index.php?title=HudBarGetAllBars) | sup | no row |
| [`HudBarGetBarTrait`](https://geckwiki.com/index.php?title=HudBarGetBarTrait) | sup | no row |
| [`HudBarGetDebugInfo`](https://geckwiki.com/index.php?title=HudBarGetDebugInfo) | sup | no row |
| [`HudBarGetDebugInfoAll`](https://geckwiki.com/index.php?title=HudBarGetDebugInfoAll) | sup | no row |
| [`HudBarGetElementUIPath`](https://geckwiki.com/index.php?title=HudBarGetElementUIPath) | sup | no row |
| [`HudBarGetVisible`](https://geckwiki.com/index.php?title=HudBarGetVisible) | sup | no row |
| [`HudBarSetAlpha`](https://geckwiki.com/index.php?title=HudBarSetAlpha) | sup | no row |
| [`HudBarSetAutoPos`](https://geckwiki.com/index.php?title=HudBarSetAutoPos) | sup | no row |
| [`HudBarSetBarTrait`](https://geckwiki.com/index.php?title=HudBarSetBarTrait) | sup | no row |
| [`HudBarSetColor`](https://geckwiki.com/index.php?title=HudBarSetColor) | sup | no row |
| [`HudBarSetDepth`](https://geckwiki.com/index.php?title=HudBarSetDepth) | sup | no row |
| [`HudBarSetFormList`](https://geckwiki.com/index.php?title=HudBarSetFormList) | sup | no row |
| [`HudBarSetIndent`](https://geckwiki.com/index.php?title=HudBarSetIndent) | sup | no row |
| [`HudBarSetItem`](https://geckwiki.com/index.php?title=HudBarSetItem) | sup | no row |
| [`HudBarSetMeterTrait`](https://geckwiki.com/index.php?title=HudBarSetMeterTrait) | sup | no row |
| [`HudBarSetPos`](https://geckwiki.com/index.php?title=HudBarSetPos) | sup | no row |
| [`HudBarSetRotation`](https://geckwiki.com/index.php?title=HudBarSetRotation) | sup | no row |
| [`HudBarSetSize`](https://geckwiki.com/index.php?title=HudBarSetSize) | sup | no row |
| [`HudBarSetSizeAlt`](https://geckwiki.com/index.php?title=HudBarSetSizeAlt) | sup | no row |
| [`HudBarSetSystemColor`](https://geckwiki.com/index.php?title=HudBarSetSystemColor) | sup | no row |
| [`HudBarSetTextString`](https://geckwiki.com/index.php?title=HudBarSetTextString) | sup | no row |
| [`HudBarSetTextTrait`](https://geckwiki.com/index.php?title=HudBarSetTextTrait) | sup | no row |
| [`HudBarSetTexture`](https://geckwiki.com/index.php?title=HudBarSetTexture) | sup | no row |
| [`HudBarSetValueFloat`](https://geckwiki.com/index.php?title=HudBarSetValueFloat) | sup | no row |
| [`HudBarSetValueMax`](https://geckwiki.com/index.php?title=HudBarSetValueMax) | sup | no row |
| [`HudBarSetValuePercentage`](https://geckwiki.com/index.php?title=HudBarSetValuePercentage) | sup | no row |
| [`HudBarSetValueScriptVar`](https://geckwiki.com/index.php?title=HudBarSetValueScriptVar) | sup | no row |
| [`HudBarSetValueUDF`](https://geckwiki.com/index.php?title=HudBarSetValueUDF) | sup | no row |
| [`HudBarSetVisible`](https://geckwiki.com/index.php?title=HudBarSetVisible) | sup | no row |
| [`HudBarSetZoom`](https://geckwiki.com/index.php?title=HudBarSetZoom) | sup | no row |
| [`HudBarShowBar`](https://geckwiki.com/index.php?title=HudBarShowBar) | sup | no row |
| [`InjectUIComponent`](https://geckwiki.com/index.php?title=InjectUIComponent) | jip-ln, command-extender | no row |
| [`InjectUIXML`](https://geckwiki.com/index.php?title=InjectUIXML) | jip-ln, command-extender | no row |
| [`IsCompassHostile`](https://geckwiki.com/index.php?title=IsCompassHostile) | johnnyguitar | no row |
| [`IsComponentLoaded`](https://geckwiki.com/index.php?title=IsComponentLoaded) | jip-ln, command-extender | no row |
| [`IsInCharGen`](https://geckwiki.com/index.php?title=IsInCharGen) | jip-ln | no row |
| [`IsItemBarterHiddenEx`](https://geckwiki.com/index.php?title=IsItemBarterHiddenEx) | johnnyguitar | no row |
| [`IsLevelUpMenuEnabled`](https://geckwiki.com/index.php?title=IsLevelUpMenuEnabled) | johnnyguitar, command-extender | no row |
| [`IsMenuPaused`](https://geckwiki.com/index.php?title=IsMenuPaused) | johnnyguitar | no row |
| [`MenuMode`](https://geckwiki.com/index.php?title=MenuMode_(Function)) | vanilla | row |
| [`MessageBoxExAlt`](https://geckwiki.com/index.php?title=MessageBoxExAlt) | jip-ln | no row |
| [`MessageExAlt`](https://geckwiki.com/index.php?title=MessageExAlt) | jip-ln, butcherpete-fose | no row |
| [`ModUIFloat`](https://geckwiki.com/index.php?title=ModUIFloat) | xnvse | no row |
| [`PlaceAtReticleAlt`](https://geckwiki.com/index.php?title=PlaceAtReticleAlt) | showoff | no row |
| [`PushUIQuestToTop`](https://geckwiki.com/index.php?title=PushUIQuestToTop) | johnnyguitar | no row |
| [`QueueCinematicText`](https://geckwiki.com/index.php?title=QueueCinematicText) | johnnyguitar | no row |
| [`QueueObjectiveText`](https://geckwiki.com/index.php?title=QueueObjectiveText) | johnnyguitar | no row |
| [`RefreshItemsList`](https://geckwiki.com/index.php?title=RefreshItemsList) | jip-ln, command-extender | no row |
| [`RefreshTerminalMenu`](https://geckwiki.com/index.php?title=RefreshTerminalMenu) | johnnyguitar | no row |
| [`RemoveTerminalMenuItem`](https://geckwiki.com/index.php?title=RemoveTerminalMenuItem) | johnnyguitar | no row |
| [`RemoveTileScript`](https://geckwiki.com/index.php?title=RemoveTileScript) | cacheui | no row |
| [`SetBarterPriceMult`](https://geckwiki.com/index.php?title=SetBarterPriceMult) | jip-ln | no row |
| [`SetCursorPos`](https://geckwiki.com/index.php?title=SetCursorPos) | jip-ln, command-extender | no row |
| [`SetCursorTrait`](https://geckwiki.com/index.php?title=SetCursorTrait) | sup | no row |
| [`SetCursorTraitGradual`](https://geckwiki.com/index.php?title=SetCursorTraitGradual) | sup | no row |
| [`SetCustomMapMarker`](https://geckwiki.com/index.php?title=SetCustomMapMarker) | johnnyguitar | no row |
| [`SetCustomMapMarkerIcon`](https://geckwiki.com/index.php?title=SetCustomMapMarkerIcon) | johnnyguitar, butcherpete-fose | no row |
| [`SetCustomReputationChangeIcon`](https://geckwiki.com/index.php?title=SetCustomReputationChangeIcon) | johnnyguitar | no row |
| [`SetDefaultMessageTime`](https://geckwiki.com/index.php?title=SetDefaultMessageTime) | jip-ln | no row |
| [`SetFontFile`](https://geckwiki.com/index.php?title=SetFontFile) | jip-ln | no row |
| [`SetFOVRatio`](https://geckwiki.com/index.php?title=SetFOVRatio) | cacheui | no row |
| [`SetHUDShudderPower`](https://geckwiki.com/index.php?title=SetHUDShudderPower) | johnnyguitar | no row |
| [`SetHUDVisibilityFlags`](https://geckwiki.com/index.php?title=SetHUDVisibilityFlags) | sup | no row |
| [`SetHUDVisibilityOverride`](https://geckwiki.com/index.php?title=SetHUDVisibilityOverride) | johnnyguitar | no row |
| [`SetLevelUpMenuCanExitEarly`](https://geckwiki.com/index.php?title=SetLevelUpMenuCanExitEarly) | showoff | no row |
| [`SetLoadScreenTexture`](https://geckwiki.com/index.php?title=SetLoadScreenTexture) | jip-ln | no row |
| [`SetLoadScreenType`](https://geckwiki.com/index.php?title=SetLoadScreenType) | jip-ln | no row |
| [`SetLoadScreenTypeTextRGB`](https://geckwiki.com/index.php?title=SetLoadScreenTypeTextRGB) | jip-ln | no row |
| `SetLocationSpecificLoadScreensOnly`, page wanted, [named here](https://geckwiki.com/index.php?title=GetLocationSpecificLoadScreensOnly) | vanilla | row |
| [`SetMCMFloat`](https://geckwiki.com/index.php?title=SetMCMFloat) | mcm | no row |
| [`SetMCMFloatMass`](https://geckwiki.com/index.php?title=SetMCMFloatMass) | mcm | no row |
| [`SetMCMModList`](https://geckwiki.com/index.php?title=SetMCMModList) | mcm | no row |
| [`SetMCMString`](https://geckwiki.com/index.php?title=SetMCMString) | mcm | no row |
| [`SetMCMStringMass`](https://geckwiki.com/index.php?title=SetMCMStringMass) | mcm | no row |
| [`SetMessageDisabled`](https://geckwiki.com/index.php?title=SetMessageDisabled) | jip-ln | no row |
| [`SetMessageDisplayTime`](https://geckwiki.com/index.php?title=SetMessageDisplayTime) | jip-ln, butcherpete-fose | no row |
| [`SetMessageFlags`](https://geckwiki.com/index.php?title=SetMessageFlags) | jip-ln, butcherpete-fose | no row |
| [`SetMessageIconPath`](https://geckwiki.com/index.php?title=SetMessageIconPath) | johnnyguitar | no row |
| [`SetModINISetting`](https://geckwiki.com/index.php?title=SetModINISetting) | mcm | no row |
| [`SetOnMenuClickEventHandler`](https://geckwiki.com/index.php?title=SetOnMenuClickEventHandler) | jip-ln | no row |
| [`SetOnMenuCloseEventHandler`](https://geckwiki.com/index.php?title=SetOnMenuCloseEventHandler) | jip-ln | no row |
| [`SetOnMenuOpenEventHandler`](https://geckwiki.com/index.php?title=SetOnMenuOpenEventHandler) | jip-ln | no row |
| [`SetOnMouseoverChangeEventHandler`](https://geckwiki.com/index.php?title=SetOnMouseoverChangeEventHandler) | jip-ln | no row |
| [`SetRefCount`](https://geckwiki.com/index.php?title=SetRefCount) | xnvse | row |
| [`SetSystemColor`](https://geckwiki.com/index.php?title=SetSystemColor) | jip-ln, butcherpete-fose | no row |
| [`SetTerminalMenuItemNote`](https://geckwiki.com/index.php?title=SetTerminalMenuItemNote) | johnnyguitar | no row |
| [`SetTerminalMenuItemSubmenu`](https://geckwiki.com/index.php?title=SetTerminalMenuItemSubmenu) | johnnyguitar | no row |
| [`SetTerminalMenuItemText`](https://geckwiki.com/index.php?title=SetTerminalMenuItemText) | johnnyguitar | no row |
| [`SetTerminalUIModel`](https://geckwiki.com/index.php?title=SetTerminalUIModel) | jip-ln, butcherpete-fose | no row |
| [`SetTextInputExtendedProps`](https://geckwiki.com/index.php?title=SetTextInputExtendedProps) | jip-ln | no row |
| [`SetTextInputString`](https://geckwiki.com/index.php?title=SetTextInputString) | jip-ln | no row |
| [`SetTileScript`](https://geckwiki.com/index.php?title=SetTileScript) | cacheui | no row |
| [`SetUIAlphaMap`](https://geckwiki.com/index.php?title=SetUIAlphaMap) | itr-nvse | no row |
| [`SetUIFloat`](https://geckwiki.com/index.php?title=SetUIFloat) | xnvse, fose | row |
| [`SetUIFloatAlt`](https://geckwiki.com/index.php?title=SetUIFloatAlt) | xnvse | row |
| [`SetUIFloatGradual`](https://geckwiki.com/index.php?title=SetUIFloatGradual) | jip-ln, butcherpete-fose | no row |
| [`SetUIFloatMultiple`](https://geckwiki.com/index.php?title=SetUIFloatMultiple) | sup | no row |
| [`SetUIString`](https://geckwiki.com/index.php?title=SetUIString) | xnvse, fose | row |
| [`SetUIStringAlt`](https://geckwiki.com/index.php?title=SetUIStringAlt) | xnvse | no row |
| [`SetUIStringEx`](https://geckwiki.com/index.php?title=SetUIStringEx) | xnvse, fose | no row |
| [`SetUIStringReveal`](https://geckwiki.com/index.php?title=SetUIStringReveal) | cacheui | no row |
| [`SetUITexOffset`](https://geckwiki.com/index.php?title=SetUITexOffset) | itr-nvse | no row |
| [`SetUITypewriter`](https://geckwiki.com/index.php?title=SetUITypewriter) | cacheui | no row |
| `ShowAllMapMarkers`, page wanted, [named here](https://geckwiki.com/index.php?title=SetMapMarkerTravel) | vanilla | row |
| `ShowBarberMenu`, page wanted, [named here](https://geckwiki.com/index.php?title=ShowBarberMenuEx) | vanilla | row |
| [`ShowLevelUpMenu`](https://geckwiki.com/index.php?title=ShowLevelUpMenu) | xnvse, command-extender | no row |
| `ShowMap`, page wanted, [named here](https://geckwiki.com/index.php?title=SetMapMarkerTravel) | vanilla | row |
| `ShowMessage`, page wanted, [named here](https://geckwiki.com/index.php?title=Adding_an_Options_Menu) | vanilla | body |
| [`ShowPauseMenu`](https://geckwiki.com/index.php?title=ShowPauseMenu) | showoff | no row |
| `ShowPlasticSurgeonMenu`, page wanted, [named here](https://geckwiki.com/index.php?title=ShowBarberMenuEx) | vanilla | row |
| [`ShowQuantityMenu`](https://geckwiki.com/index.php?title=ShowQuantityMenu) | jip-ln | no row |
| `ShowRaceMenu`, page wanted, [named here](https://geckwiki.com/index.php?title=MenuMode_(Function)) | vanilla | row |
| `ShowSleepWaitMenu`, page wanted, [named here](https://www.nexusmods.com/newvegas/mods/72541) | vanilla | row |
| [`ShowTextInputMenu`](https://geckwiki.com/index.php?title=ShowTextInputMenu) | jip-ln | no row |
| [`ToggleCraftingMessages`](https://geckwiki.com/index.php?title=ToggleCraftingMessages) | jip-ln | no row |
| [`ToggleHUDCursor`](https://geckwiki.com/index.php?title=ToggleHUDCursor) | jip-ln | no row |
| [`ToggleLevelUpMenu`](https://geckwiki.com/index.php?title=ToggleLevelUpMenu) | johnnyguitar, command-extender | no row |
| [`ToggleNthPipboyLight`](https://geckwiki.com/index.php?title=ToggleNthPipboyLight) | johnnyguitar | no row |
| [`TogglePipBoy`](https://geckwiki.com/index.php?title=TogglePipBoy) | johnnyguitar, command-extender | no row |
| [`TogglePipBoyLight`](https://geckwiki.com/index.php?title=TogglePipBoyLight) | jip-ln | no row |
| [`TriggerScreenSplatterEx`](https://geckwiki.com/index.php?title=TriggerScreenSplatterEx) | johnnyguitar | no row |
| [`UnloadUIComponent`](https://geckwiki.com/index.php?title=UnloadUIComponent) | jip-ln, command-extender | no row |
| [`UnwatchTileValue`](https://geckwiki.com/index.php?title=UnwatchTileValue) | itr-nvse | no row |
| [`UpdateCrosshairPrompt`](https://geckwiki.com/index.php?title=UpdateCrosshairPrompt) | johnnyguitar | no row |
| [`UpdateRepairMenu`](https://geckwiki.com/index.php?title=UpdateRepairMenu) | johnnyguitar | no row |
| [`WatchTileValue`](https://geckwiki.com/index.php?title=WatchTileValue) | itr-nvse | no row |
| `WhichServiceMenu`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |

## 6. Input: keys, controller, hotkeys

| Function | Origins | State |
| --- | --- | --- |
| [`ClearAllHotkeys`](https://geckwiki.com/index.php?title=ClearAllHotkeys) | jip-ln | no row |
| [`ClearHotkey`](https://geckwiki.com/index.php?title=ClearHotkey) | xnvse, butcherpete-fose | no row |
| [`DisableButton`](https://geckwiki.com/index.php?title=DisableButton) | jip-ln, command-extender | no row |
| [`DisableControl`](https://geckwiki.com/index.php?title=DisableControl) | xnvse, fose | row |
| [`DisableKey`](https://geckwiki.com/index.php?title=DisableKey) | xnvse, fose | row |
| [`DisableKeyEx`](https://geckwiki.com/index.php?title=DisableKeyEx) | itr-nvse | no row |
| `DisablePlayerControls`, page wanted, [named here](https://geckwiki.com/index.php?title=IsPlayerLookingAround) | vanilla | row |
| [`DisableTrigger`](https://geckwiki.com/index.php?title=DisableTrigger) | jip-ln, command-extender | no row |
| [`EnableButton`](https://geckwiki.com/index.php?title=EnableButton) | jip-ln, command-extender | no row |
| [`EnableControl`](https://geckwiki.com/index.php?title=EnableControl) | xnvse, fose | row |
| [`EnableKey`](https://geckwiki.com/index.php?title=EnableKey) | xnvse, fose | row |
| [`EnableKeyEx`](https://geckwiki.com/index.php?title=EnableKeyEx) | itr-nvse | no row |
| `EnablePlayerControls`, page wanted, [named here](https://geckwiki.com/index.php?title=ToggleVanityWheel) | vanilla | row |
| [`EnableTrigger`](https://geckwiki.com/index.php?title=EnableTrigger) | jip-ln, command-extender | no row |
| [`FakeMouseMovement`](https://geckwiki.com/index.php?title=FakeMouseMovement) | sup | no row |
| [`GetAltControl`](https://geckwiki.com/index.php?title=GetAltControl) | xnvse, fose | row |
| `GetButtonPressed`, page wanted, [named here](https://geckwiki.com/index.php?title=MessageBoxEx) | vanilla | row |
| [`GetControl`](https://geckwiki.com/index.php?title=GetControl) | xnvse, fose | row |
| [`GetControlCodeByID`](https://geckwiki.com/index.php?title=GetControlCodeByID) | jip-pp-ln | no row |
| [`GetController`](https://geckwiki.com/index.php?title=GetController) | jip-ln, command-extender | no row |
| [`GetDeadZoneLS`](https://geckwiki.com/index.php?title=GetDeadZoneLS) | jip-ln, command-extender | no row |
| [`GetDeadZoneRS`](https://geckwiki.com/index.php?title=GetDeadZoneRS) | jip-ln, command-extender | no row |
| [`GetDisabledKeys`](https://geckwiki.com/index.php?title=GetDisabledKeys) | xnvse | no row |
| [`GetHotkeyItem`](https://geckwiki.com/index.php?title=GetHotkeyItem) | xnvse, fose | no row |
| [`GetHotkeySlot`](https://geckwiki.com/index.php?title=GetHotkeySlot) | johnnyguitar | no row |
| [`GetKeyPress`](https://geckwiki.com/index.php?title=GetKeyPress) | xnvse, fose | row |
| [`GetLeftStickX`](https://geckwiki.com/index.php?title=GetLeftStickX) | jip-ln, command-extender | no row |
| [`GetLeftStickY`](https://geckwiki.com/index.php?title=GetLeftStickY) | jip-ln, command-extender | no row |
| [`GetLeftTrigger`](https://geckwiki.com/index.php?title=GetLeftTrigger) | jip-ln, command-extender | no row |
| [`GetMouseButtonPress`](https://geckwiki.com/index.php?title=GetMouseButtonPress) | xnvse, fose | no row |
| [`GetNumKeysPressed`](https://geckwiki.com/index.php?title=GetNumKeysPressed) | xnvse, fose | row |
| [`GetNumMouseButtonsPressed`](https://geckwiki.com/index.php?title=GetNumMouseButtonsPressed) | xnvse, fose | row |
| [`GetPressedButtons`](https://geckwiki.com/index.php?title=GetPressedButtons) | jip-ln, command-extender | no row |
| [`GetPressedKeys`](https://geckwiki.com/index.php?title=GetPressedKeys) | xnvse | no row |
| [`GetRightStickX`](https://geckwiki.com/index.php?title=GetRightStickX) | jip-ln, command-extender | no row |
| [`GetRightStickY`](https://geckwiki.com/index.php?title=GetRightStickY) | jip-ln, command-extender | no row |
| [`GetRightTrigger`](https://geckwiki.com/index.php?title=GetRightTrigger) | jip-ln, command-extender | no row |
| [`HoldButton`](https://geckwiki.com/index.php?title=HoldButton) | jip-ln, command-extender | no row |
| [`HoldControl`](https://geckwiki.com/index.php?title=HoldControl) | jip-ln | no row |
| [`HoldKey`](https://geckwiki.com/index.php?title=HoldKey) | xnvse, fose | row |
| [`HoldTrigger`](https://geckwiki.com/index.php?title=HoldTrigger) | jip-ln, command-extender | no row |
| [`IsButtonDisabled`](https://geckwiki.com/index.php?title=IsButtonDisabled) | jip-ln, command-extender | no row |
| [`IsButtonHeld`](https://geckwiki.com/index.php?title=IsButtonHeld) | jip-ln, command-extender | no row |
| [`IsButtonPressed`](https://geckwiki.com/index.php?title=IsButtonPressed) | jip-ln, command-extender | no row |
| [`IsControl`](https://geckwiki.com/index.php?title=IsControl) | xnvse, fose | row |
| [`IsControlDisabled`](https://geckwiki.com/index.php?title=IsControlDisabled) | xnvse, fose | row |
| [`IsControlPressed`](https://geckwiki.com/index.php?title=IsControlPressed) | xnvse, fose | row |
| [`IsKeyDisabled`](https://geckwiki.com/index.php?title=IsKeyDisabled) | xnvse, fose | row |
| [`IsKeyPressed`](https://geckwiki.com/index.php?title=IsKeyPressed) | xnvse, fose | row |
| [`IsStickDisabled`](https://geckwiki.com/index.php?title=IsStickDisabled) | jip-ln | no row |
| [`IsTriggerDisabled`](https://geckwiki.com/index.php?title=IsTriggerDisabled) | jip-ln, command-extender | no row |
| [`IsTriggerHeld`](https://geckwiki.com/index.php?title=IsTriggerHeld) | jip-ln, command-extender | no row |
| [`MenuHoldKey`](https://geckwiki.com/index.php?title=MenuHoldKey) | xnvse, fose | no row |
| [`MenuReleaseKey`](https://geckwiki.com/index.php?title=MenuReleaseKey) | xnvse, fose | no row |
| [`MenuTapKey`](https://geckwiki.com/index.php?title=MenuTapKey) | xnvse, fose | no row |
| [`ReleaseButton`](https://geckwiki.com/index.php?title=ReleaseButton) | jip-ln, command-extender | no row |
| [`ReleaseControl`](https://geckwiki.com/index.php?title=ReleaseControl) | jip-ln | no row |
| [`ReleaseKey`](https://geckwiki.com/index.php?title=ReleaseKey) | xnvse, fose | row |
| [`ReleaseTrigger`](https://geckwiki.com/index.php?title=ReleaseTrigger) | jip-ln, command-extender | no row |
| [`RestoreHotkeys`](https://geckwiki.com/index.php?title=RestoreHotkeys) | jip-ln | no row |
| [`SaveHotkeys`](https://geckwiki.com/index.php?title=SaveHotkeys) | jip-ln | no row |
| [`SetAltControl`](https://geckwiki.com/index.php?title=SetAltControl) | xnvse, fose | row |
| [`SetControl`](https://geckwiki.com/index.php?title=SetControl) | xnvse, fose | row |
| [`SetDeadZoneLS`](https://geckwiki.com/index.php?title=SetDeadZoneLS) | jip-ln, command-extender | no row |
| [`SetDeadZoneRS`](https://geckwiki.com/index.php?title=SetDeadZoneRS) | jip-ln, command-extender | no row |
| [`SetHotkey`](https://geckwiki.com/index.php?title=SetHotkey) | jip-ln | no row |
| [`SetHotkeyItem`](https://geckwiki.com/index.php?title=SetHotkeyItem) | xnvse, butcherpete-fose | no row |
| [`SetIsControl`](https://geckwiki.com/index.php?title=SetIsControl) | xnvse, fose | no row |
| [`SetStickDisabled`](https://geckwiki.com/index.php?title=SetStickDisabled) | jip-ln | no row |
| [`TapButton`](https://geckwiki.com/index.php?title=TapButton) | jip-ln, command-extender | no row |
| [`TapControl`](https://geckwiki.com/index.php?title=TapControl) | xnvse, fose | row |
| [`TapKey`](https://geckwiki.com/index.php?title=TapKey) | xnvse, fose | row |
| [`TapTrigger`](https://geckwiki.com/index.php?title=TapTrigger) | jip-ln, command-extender | no row |
| [`ToggleMouseMovement`](https://geckwiki.com/index.php?title=ToggleMouseMovement) | jip-ln | no row |
| [`ToggleVanityWheel`](https://geckwiki.com/index.php?title=ToggleVanityWheel) | jip-ln | no row |

## 7. Inventory, items, lists, recipes

| Function | Origins | State |
| --- | --- | --- |
| `AddFormToFormList`, page wanted, [named here](https://geckwiki.com/index.php?title=ListAddForm) | vanilla | row |
| `AddItem`, page wanted, [named here](https://geckwiki.com/index.php?title=How_to_give_an_NPC_random_but_persistent_clothing) | vanilla | body |
| [`AddItemAlt`](https://geckwiki.com/index.php?title=AddItemAlt) | jip-ln | no row |
| `AddItemHealthPercent`, page wanted, [named here](https://geckwiki.com/index.php?title=AddItemHealthPercentOwner) | vanilla | row |
| [`AddItemHealthPercentOwner`](https://geckwiki.com/index.php?title=AddItemHealthPercentOwner) | xnvse | no row |
| [`AddItemOwnership`](https://geckwiki.com/index.php?title=AddItemOwnership) | xnvse, butcherpete-fose | no row |
| `AddItemToLeveledList`, page wanted, [named here](https://geckwiki.com/index.php?title=RemoveFormFromLeveledList) | vanilla | row |
| `AddNote`, page wanted, [named here](https://geckwiki.com/index.php?title=AddNoteNS) | vanilla | row |
| [`AddNoteQuest`](https://geckwiki.com/index.php?title=AddNoteQuest) | johnnyguitar | no row |
| [`AddRecipeCondition`](https://geckwiki.com/index.php?title=AddRecipeCondition) | jip-ln | no row |
| [`AddRecipeInputForm`](https://geckwiki.com/index.php?title=AddRecipeInputForm) | jip-ln | no row |
| [`AddRecipeOutputForm`](https://geckwiki.com/index.php?title=AddRecipeOutputForm) | jip-ln | no row |
| [`AssignKeyword`](https://geckwiki.com/index.php?title=AssignKeyword) | jip-ln | no row |
| [`BaseAddItem`](https://geckwiki.com/index.php?title=BaseAddItem) | jip-ln | no row |
| [`BaseAddItemHealth`](https://geckwiki.com/index.php?title=BaseAddItemHealth) | jip-ln | no row |
| [`BaseGetItemCount`](https://geckwiki.com/index.php?title=BaseGetItemCount) | jip-ln | no row |
| [`BaseRemoveItem`](https://geckwiki.com/index.php?title=BaseRemoveItem) | jip-ln | no row |
| [`CopyIR`](https://geckwiki.com/index.php?title=CopyIR) | xnvse | no row |
| [`CopyIRAlt`](https://geckwiki.com/index.php?title=CopyIRAlt) | xnvse | no row |
| [`CreateTempRef`](https://geckwiki.com/index.php?title=CreateTempRef) | xnvse | no row |
| `Drop`, page wanted, [named here](https://geckwiki.com/index.php?title=DropAlt) | vanilla | row |
| [`DropAlt`](https://geckwiki.com/index.php?title=DropAlt) | jip-ln | no row |
| `DropMe`, page wanted, [named here](https://geckwiki.com/index.php?title=DropMeAlt) | vanilla | row |
| [`DropMeAlt`](https://geckwiki.com/index.php?title=DropMeAlt) | jip-ln | no row |
| [`DumpFormList`](https://geckwiki.com/index.php?title=DumpFormList) | showoff | no row |
| [`DumpLevList`](https://geckwiki.com/index.php?title=DumpLevList) | jip-ln | no row |
| `EquipItem`, page wanted, [named here](https://geckwiki.com/index.php?title=Force_an_actor_to_equip_new_stuff) | vanilla | row |
| [`EquipItem2`](https://geckwiki.com/index.php?title=EquipItem2) | xnvse | no row |
| [`EquipItemAlt`](https://geckwiki.com/index.php?title=EquipItemAlt) | jip-ln, command-extender | no row |
| [`EquipItemData`](https://geckwiki.com/index.php?title=EquipItemData) | jip-ln | no row |
| [`EquipMe`](https://geckwiki.com/index.php?title=EquipMe) | xnvse | no row |
| [`GetActivatorPrompt`](https://geckwiki.com/index.php?title=GetActivatorPrompt) | jip-ln | no row |
| [`GetActivatorRadioStation`](https://geckwiki.com/index.php?title=GetActivatorRadioStation) | jip-ln | no row |
| [`GetActivatorSoundActivate`](https://geckwiki.com/index.php?title=GetActivatorSoundActivate) | jip-ln | no row |
| [`GetActivatorSoundLooping`](https://geckwiki.com/index.php?title=GetActivatorSoundLooping) | jip-ln | no row |
| [`GetActivatorWaterType`](https://geckwiki.com/index.php?title=GetActivatorWaterType) | jip-ln | no row |
| [`GetAllItemRefs`](https://geckwiki.com/index.php?title=GetAllItemRefs) | jip-ln | no row |
| [`GetAllItems`](https://geckwiki.com/index.php?title=GetAllItems) | jip-ln | no row |
| [`GetAmmoName`](https://geckwiki.com/index.php?title=GetAmmoName) | showoff | no row |
| [`GetArmorEffectiveDR`](https://geckwiki.com/index.php?title=GetArmorEffectiveDR) | jip-ln | no row |
| [`GetArmorEffectiveDT`](https://geckwiki.com/index.php?title=GetArmorEffectiveDT) | jip-ln | no row |
| [`GetAvailableRecipes`](https://geckwiki.com/index.php?title=GetAvailableRecipes) | itr-nvse | no row |
| `GetBarterGold`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetBaseForm`](https://geckwiki.com/index.php?title=GetBaseForm) | xnvse | row |
| [`GetBaseItems`](https://geckwiki.com/index.php?title=GetBaseItems) | jip-ln | no row |
| [`GetBookFlags`](https://geckwiki.com/index.php?title=GetBookFlags) | johnnyguitar | no row |
| [`GetBookSkill`](https://geckwiki.com/index.php?title=GetBookSkill) | johnnyguitar | no row |
| [`GetCalculatedItemValue`](https://geckwiki.com/index.php?title=GetCalculatedItemValue) | showoff | no row |
| [`GetCasinoBJ17Stand`](https://geckwiki.com/index.php?title=GetCasinoBJ17Stand) | jip-ln | no row |
| [`GetCasinoBJPayout`](https://geckwiki.com/index.php?title=GetCasinoBJPayout) | jip-ln | no row |
| [`GetCasinoChip`](https://geckwiki.com/index.php?title=GetCasinoChip) | johnnyguitar | no row |
| [`GetCasinoMaxWinnings`](https://geckwiki.com/index.php?title=GetCasinoMaxWinnings) | jip-ln | no row |
| [`GetCasinoNumDecks`](https://geckwiki.com/index.php?title=GetCasinoNumDecks) | jip-ln | no row |
| [`GetCasinoReelStops`](https://geckwiki.com/index.php?title=GetCasinoReelStops) | jip-ln | no row |
| [`GetCasinoShufflePercent`](https://geckwiki.com/index.php?title=GetCasinoShufflePercent) | jip-ln | no row |
| [`GetCasinoWinnings`](https://geckwiki.com/index.php?title=GetCasinoWinnings) | johnnyguitar | no row |
| `GetCasinoWinningsLevel`, page wanted, [named here](https://geckwiki.com/index.php?title=GetCasinoBan) | vanilla | row |
| `GetCasinoWinningStage`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetChanceNone`](https://geckwiki.com/index.php?title=GetChanceNone) | jip-ln, command-extender | no row |
| [`GetChanceNoneGlobal`](https://geckwiki.com/index.php?title=GetChanceNoneGlobal) | jip-ln, command-extender | no row |
| `GetContainer`, page wanted, [named here](https://geckwiki.com/index.php?title=OnDrop) | vanilla | row |
| `GetContainerInventoryCount`, page wanted, [named here](https://geckwiki.com/index.php?title=GetInventoryWeight) | vanilla | row |
| `GetDefaultOpen`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetDoorTeleportRot`](https://geckwiki.com/index.php?title=GetDoorTeleportX/Y/Z/Rot) | xnvse | no row |
| [`GetDoorTeleportX`](https://geckwiki.com/index.php?title=GetDoorTeleportX/Y/Z/Rot) | xnvse | no row |
| [`GetDoorTeleportY`](https://geckwiki.com/index.php?title=GetDoorTeleportX/Y/Z/Rot) | xnvse | no row |
| [`GetDoorTeleportZ`](https://geckwiki.com/index.php?title=GetDoorTeleportX/Y/Z/Rot) | xnvse | no row |
| `GetEquipped`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetEquippedCurrentHealth`](https://geckwiki.com/index.php?title=GetEquippedCurrentHealth) | xnvse, fose | no row |
| [`GetEquippedItemRefForItem`](https://geckwiki.com/index.php?title=GetEquippedItemRefForItem) | showoff | no row |
| [`GetFirstRefForItem`](https://geckwiki.com/index.php?title=GetFirstRefForItem) | xnvse | no row |
| [`GetFormRecipeOutputs`](https://geckwiki.com/index.php?title=GetFormRecipeOutputs) | jip-ln | no row |
| [`GetFormRecipes`](https://geckwiki.com/index.php?title=GetFormRecipes) | jip-ln | no row |
| `GetGold`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetHasNote`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetHotkeyItemRef`](https://geckwiki.com/index.php?title=GetHotkeyItemRef) | jip-ln | no row |
| [`GetInventoryObject`](https://geckwiki.com/index.php?title=GetInventoryObject) | xnvse, fose | row |
| [`GetInventoryWeight`](https://geckwiki.com/index.php?title=GetInventoryWeight) | jip-ln, butcherpete-fose | no row |
| `GetIsLockBroken`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetIsObjectType`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetIsUsedItem`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetIsUsedItemEquipType`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetIsUsedItemType`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetItemCanHaveHealth`](https://geckwiki.com/index.php?title=GetItemCanHaveHealth) | showoff | no row |
| `GetItemCount`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | body |
| [`GetItemEffectString`](https://geckwiki.com/index.php?title=GetItemEffectString) | johnnyguitar | no row |
| [`GetItemHotkeyIconPath`](https://geckwiki.com/index.php?title=GetItemHotkeyIconPath) | showoff | no row |
| [`GetItemRefCurrentHealth`](https://geckwiki.com/index.php?title=GetItemRefCurrentHealth) | jip-ln | no row |
| [`GetKeywordForms`](https://geckwiki.com/index.php?title=GetKeywordForms) | jip-ln | no row |
| [`GetLeveledListFlags`](https://geckwiki.com/index.php?title=GetLeveledListFlags) | jip-ln, command-extender | no row |
| [`GetLevItemIndexByForm`](https://geckwiki.com/index.php?title=GetLevItemIndexByForm) | jip-ln, command-extender | no row |
| [`GetLevItemIndexByLevel`](https://geckwiki.com/index.php?title=GetLevItemIndexByLevel) | jip-ln, command-extender | no row |
| [`GetLinkedDoor`](https://geckwiki.com/index.php?title=GetLinkedDoor) | xnvse, fose | row |
| [`GetListForms`](https://geckwiki.com/index.php?title=GetListForms) | xnvse | no row |
| `GetLocked`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetLockedOut`](https://geckwiki.com/index.php?title=GetLockedOut) | jip-ln | no row |
| `GetLockLevel`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetNextRefForItem`](https://geckwiki.com/index.php?title=GetNextRefForItem) | xnvse | no row |
| [`GetNoteImage`](https://geckwiki.com/index.php?title=GetNoteImage) | johnnyguitar | no row |
| [`GetNoteQuestList`](https://geckwiki.com/index.php?title=GetNoteQuestList) | johnnyguitar | no row |
| [`GetNoteSound`](https://geckwiki.com/index.php?title=GetNoteSound) | johnnyguitar | no row |
| [`GetNoteSpeaker`](https://geckwiki.com/index.php?title=GetNoteSpeaker) | johnnyguitar | no row |
| [`GetNoteTopic`](https://geckwiki.com/index.php?title=GetNoteTopic) | johnnyguitar | no row |
| [`GetNoteType`](https://geckwiki.com/index.php?title=GetNoteType) | johnnyguitar | no row |
| [`GetNoUnequip`](https://geckwiki.com/index.php?title=GetNoUnequip) | jip-ln | no row |
| [`GetNthLevItem`](https://geckwiki.com/index.php?title=GetNthLevItem) | jip-ln, command-extender | no row |
| [`GetNthLevItemCount`](https://geckwiki.com/index.php?title=GetNthLevItemCount) | jip-ln, command-extender | no row |
| [`GetNthLevItemLevel`](https://geckwiki.com/index.php?title=GetNthLevItemLevel) | jip-ln, command-extender | no row |
| [`GetNumItems`](https://geckwiki.com/index.php?title=GetNumItems) | xnvse, fose | row |
| [`GetNumLevItems`](https://geckwiki.com/index.php?title=GetNumLevItems) | jip-ln, command-extender | no row |
| [`GetOpenKey`](https://geckwiki.com/index.php?title=GetOpenKey) | xnvse, fose | row |
| `GetOpenState`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetOwner`](https://geckwiki.com/index.php?title=GetOwner) | xnvse, fose | row |
| [`GetPaired`](https://geckwiki.com/index.php?title=GetPaired) | xnvse | no row |
| [`GetPasswordNote`](https://geckwiki.com/index.php?title=GetPasswordNote) | jip-ln | no row |
| [`GetRecipeCategory`](https://geckwiki.com/index.php?title=GetRecipeCategory) | jip-ln | no row |
| [`GetRecipeCategoryFlags`](https://geckwiki.com/index.php?title=GetRecipeCategoryFlags) | johnnyguitar | no row |
| [`GetRecipeInputCount`](https://geckwiki.com/index.php?title=GetRecipeInputCount) | jip-ln | no row |
| [`GetRecipeInputForms`](https://geckwiki.com/index.php?title=GetRecipeInputForms) | jip-ln | no row |
| [`GetRecipeOutputCount`](https://geckwiki.com/index.php?title=GetRecipeOutputCount) | jip-ln | no row |
| [`GetRecipeOutputForms`](https://geckwiki.com/index.php?title=GetRecipeOutputForms) | jip-ln | no row |
| [`GetRecipeRequiredSkill`](https://geckwiki.com/index.php?title=GetRecipeRequiredSkill) | jip-ln | no row |
| [`GetRecipeRequiredSkillLevel`](https://geckwiki.com/index.php?title=GetRecipeRequiredSkillLevel) | jip-ln | no row |
| [`GetRecipeSubcategory`](https://geckwiki.com/index.php?title=GetRecipeSubcategory) | jip-ln | no row |
| [`GetSelfAsInventoryRef`](https://geckwiki.com/index.php?title=GetSelfAsInventoryRef) | jip-ln | no row |
| [`GetSoldItemInvRef`](https://geckwiki.com/index.php?title=GetSoldItemInvRef) | xnvse | no row |
| [`GetTerminalLock`](https://geckwiki.com/index.php?title=GetTerminalLock) | jip-ln | no row |
| [`GetTokenRef`](https://geckwiki.com/index.php?title=GetTokenRef) | xnvse | no row |
| [`GetTokenValue`](https://geckwiki.com/index.php?title=GetTokenValue) | xnvse | no row |
| `GetUsedItemActivate`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetUsedItemLevel`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetValueAlt`](https://geckwiki.com/index.php?title=GetValueAlt) | jip-ln | no row |
| [`GetWeaponRefModFlags`](https://geckwiki.com/index.php?title=GetWeaponRefModFlags) | jip-ln | no row |
| [`GetWeight`](https://geckwiki.com/index.php?title=GetWeight) | xnvse, fose | row |
| [`HasKeyword`](https://geckwiki.com/index.php?title=HasKeyword) | jip-ln | no row |
| [`HasOwnership`](https://geckwiki.com/index.php?title=HasOwnership) | xnvse | no row |
| `IsCellOwner`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`IsEquipped`](https://geckwiki.com/index.php?title=IsEquipped) | xnvse | no row |
| `IsInList`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`IsInventoryRef`](https://geckwiki.com/index.php?title=IsInventoryRef) | xnvse | no row |
| [`IsItemUnique`](https://geckwiki.com/index.php?title=IsItemUnique) | jip-ln | no row |
| [`IsLoadDoor`](https://geckwiki.com/index.php?title=IsLoadDoor) | xnvse, butcherpete-fose | no row |
| [`IsOwned`](https://geckwiki.com/index.php?title=IsOwned) | xnvse, butcherpete-fose | no row |
| `IsOwner`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`IsRefInList`](https://geckwiki.com/index.php?title=IsRefInList) | xnvse, command-extender | row |
| [`LeveledListAddForm`](https://geckwiki.com/index.php?title=LeveledListAddForm) | jip-ln, command-extender | no row |
| [`LeveledListClear`](https://geckwiki.com/index.php?title=LeveledListClear) | jip-ln, command-extender | no row |
| [`LeveledListHasFormDeep`](https://geckwiki.com/index.php?title=LeveledListHasFormDeep) | jip-ln | no row |
| [`LeveledListRemoveForm`](https://geckwiki.com/index.php?title=LeveledListRemoveForm) | jip-ln, command-extender | no row |
| [`LeveledListReplaceForm`](https://geckwiki.com/index.php?title=LeveledListReplaceForm) | jip-ln, command-extender | no row |
| [`ListAddArray`](https://geckwiki.com/index.php?title=ListAddArray) | showoff | no row |
| [`ListAddForm`](https://geckwiki.com/index.php?title=ListAddForm) | xnvse, fose | row |
| [`ListAddList`](https://geckwiki.com/index.php?title=ListAddList) | showoff | no row |
| [`ListAddReference`](https://geckwiki.com/index.php?title=ListAddReference) | xnvse, fose | row |
| [`ListClear`](https://geckwiki.com/index.php?title=ListClear) | xnvse, command-extender | row |
| [`ListGetCount`](https://geckwiki.com/index.php?title=ListGetCount) | xnvse, fose | row |
| [`ListGetFormIndex`](https://geckwiki.com/index.php?title=ListGetFormIndex) | xnvse, fose | row |
| [`ListGetNthForm`](https://geckwiki.com/index.php?title=ListGetNthForm) | xnvse, fose | row |
| [`ListRemoveForm`](https://geckwiki.com/index.php?title=ListRemoveForm) | xnvse, fose | row |
| [`ListRemoveNthForm`](https://geckwiki.com/index.php?title=ListRemoveNthForm) | xnvse, fose | row |
| [`ListReplaceForm`](https://geckwiki.com/index.php?title=ListReplaceForm) | xnvse, fose | row |
| [`ListReplaceNthForm`](https://geckwiki.com/index.php?title=ListReplaceNthForm) | xnvse, fose | row |
| [`MarkActivatorAshPile`](https://geckwiki.com/index.php?title=MarkActivatorAshPile) | jip-ln | no row |
| `OpenTeammateContainer`, page wanted, [named here](https://geckwiki.com/index.php?title=GetTeammates) | vanilla | row |
| [`PlayerHasKey`](https://geckwiki.com/index.php?title=PlayerHasKey) | jip-ln | no row |
| [`PlayHolotape`](https://geckwiki.com/index.php?title=PlayHolotape) | johnnyguitar | no row |
| [`RefreshInventoryWeight`](https://geckwiki.com/index.php?title=RefreshInventoryWeight) | jip-pp-ln | no row |
| `RemoveAllItems`, page wanted, [named here](https://geckwiki.com/index.php?title=GetInvRefsForItem) | vanilla | row |
| [`RemoveAllItemsShowOff`](https://geckwiki.com/index.php?title=RemoveAllItemsShowOff) | showoff | no row |
| `RemoveAllTypedItems`, page wanted, [named here](https://geckwiki.com/index.php?title=GetInvRefsForItem) | vanilla | row |
| [`RemoveFormFromFormList`](https://geckwiki.com/index.php?title=RemoveFormFromFormList) | showoff | no row |
| [`RemoveFormFromLeveledList`](https://geckwiki.com/index.php?title=RemoveFormFromLeveledList) | showoff | no row |
| `RemoveItem`, page wanted, [named here](https://geckwiki.com/index.php?title=RemoveItemTarget) | vanilla | body |
| [`RemoveItemTarget`](https://geckwiki.com/index.php?title=RemoveItemTarget) | jip-ln | no row |
| `RemoveMe`, page wanted, [named here](https://geckwiki.com/index.php?title=UnequipMe) | vanilla | row |
| [`RemoveMeIR`](https://geckwiki.com/index.php?title=RemoveMeIR) | xnvse | no row |
| [`RemoveMeIRAlt`](https://geckwiki.com/index.php?title=RemoveMeIRAlt) | jip-ln | no row |
| `RemoveNote`, page wanted, [named here](https://geckwiki.com/index.php?title=AddNoteNS) | vanilla | row |
| [`RemoveNoteQuest`](https://geckwiki.com/index.php?title=RemoveNoteQuest) | johnnyguitar | no row |
| [`RemoveNthLevItem`](https://geckwiki.com/index.php?title=RemoveNthLevItem) | jip-ln, command-extender | no row |
| [`RemoveRecipeInputForm`](https://geckwiki.com/index.php?title=RemoveRecipeInputForm) | jip-ln | no row |
| [`RemoveRecipeOutputForm`](https://geckwiki.com/index.php?title=RemoveRecipeOutputForm) | jip-ln | no row |
| [`ReplaceRecipeInputForm`](https://geckwiki.com/index.php?title=ReplaceRecipeInputForm) | jip-ln | no row |
| [`ReplaceRecipeOutputForm`](https://geckwiki.com/index.php?title=ReplaceRecipeOutputForm) | jip-ln | no row |
| [`SetActivatorPrompt`](https://geckwiki.com/index.php?title=SetActivatorPrompt) | jip-ln | no row |
| [`SetActivatorRadioStation`](https://geckwiki.com/index.php?title=SetActivatorRadioStation) | jip-ln | no row |
| [`SetActivatorSoundActivate`](https://geckwiki.com/index.php?title=SetActivatorSoundActivate) | jip-ln | no row |
| [`SetActivatorSoundLooping`](https://geckwiki.com/index.php?title=SetActivatorSoundLooping) | jip-ln | no row |
| [`SetActivatorWaterType`](https://geckwiki.com/index.php?title=SetActivatorWaterType) | jip-ln | no row |
| [`SetAmmoName`](https://geckwiki.com/index.php?title=SetAmmoName) | showoff | no row |
| [`SetBaseItemValue`](https://geckwiki.com/index.php?title=SetBaseItemValue) | xnvse, fose | row |
| [`SetBookFlags`](https://geckwiki.com/index.php?title=SetBookFlags) | johnnyguitar | no row |
| [`SetBookSkill`](https://geckwiki.com/index.php?title=SetBookSkill) | johnnyguitar | no row |
| [`SetCasinoBJ17Stand`](https://geckwiki.com/index.php?title=SetCasinoBJ17Stand) | jip-ln | no row |
| [`SetCasinoBJPayout`](https://geckwiki.com/index.php?title=SetCasinoBJPayout) | jip-ln | no row |
| [`SetCasinoChip`](https://geckwiki.com/index.php?title=SetCasinoChip) | johnnyguitar | no row |
| [`SetCasinoMaxWinnings`](https://geckwiki.com/index.php?title=SetCasinoMaxWinnings) | jip-ln | no row |
| [`SetCasinoNumDecks`](https://geckwiki.com/index.php?title=SetCasinoNumDecks) | jip-ln | no row |
| [`SetCasinoReelStops`](https://geckwiki.com/index.php?title=SetCasinoReelStops) | jip-ln | no row |
| [`SetCasinoShufflePercent`](https://geckwiki.com/index.php?title=SetCasinoShufflePercent) | jip-ln | no row |
| [`SetCasinoWinnings`](https://geckwiki.com/index.php?title=SetCasinoWinnings) | johnnyguitar | no row |
| [`SetChanceNone`](https://geckwiki.com/index.php?title=SetChanceNone) | jip-ln, command-extender | no row |
| [`SetChanceNoneGlobal`](https://geckwiki.com/index.php?title=SetChanceNoneGlobal) | jip-ln, command-extender | no row |
| [`SetCurrentHealth`](https://geckwiki.com/index.php?title=SetCurrentHealth) | xnvse | row |
| [`SetDoorTeleport`](https://geckwiki.com/index.php?title=SetDoorTeleport) | xnvse | no row |
| [`SetHotkeyItemRef`](https://geckwiki.com/index.php?title=SetHotkeyItemRef) | jip-ln | no row |
| [`SetItemHotkeyIconPath`](https://geckwiki.com/index.php?title=SetItemHotkeyIconPath) | showoff | no row |
| [`SetItemRefCurrentHealth`](https://geckwiki.com/index.php?title=SetItemRefCurrentHealth) | jip-ln | no row |
| `SetItemValue`, page wanted, [named here](https://geckwiki.com/index.php?title=SetBaseItemValue) | vanilla | row |
| [`SetLeveledListFlags`](https://geckwiki.com/index.php?title=SetLeveledListFlags) | jip-ln, command-extender | no row |
| [`SetLockedOut`](https://geckwiki.com/index.php?title=SetLockedOut) | jip-ln | no row |
| `SetMerchantContainer`, page wanted, [named here](https://geckwiki.com/index.php?title=GetMerchantContainer) | vanilla | row |
| [`SetNoteImage`](https://geckwiki.com/index.php?title=SetNoteImage) | johnnyguitar | no row |
| [`SetNoteRead`](https://geckwiki.com/index.php?title=SetNoteRead) | johnnyguitar, command-extender | no row |
| [`SetNoteSound`](https://geckwiki.com/index.php?title=SetNoteSound) | johnnyguitar | no row |
| [`SetNoteSpeaker`](https://geckwiki.com/index.php?title=SetNoteSpeaker) | johnnyguitar | no row |
| [`SetNoteTopic`](https://geckwiki.com/index.php?title=SetNoteTopic) | johnnyguitar | no row |
| [`SetNoteType`](https://geckwiki.com/index.php?title=SetNoteType) | johnnyguitar | no row |
| [`SetNoUnequip`](https://geckwiki.com/index.php?title=SetNoUnequip) | jip-ln | no row |
| [`SetNthLevItem`](https://geckwiki.com/index.php?title=SetNthLevItem) | jip-ln, command-extender | no row |
| [`SetNthLevItemCount`](https://geckwiki.com/index.php?title=SetNthLevItemCount) | jip-ln, command-extender | no row |
| [`SetNthLevItemLevel`](https://geckwiki.com/index.php?title=SetNthLevItemLevel) | jip-ln, command-extender | no row |
| [`SetObjectHealth`](https://geckwiki.com/index.php?title=SetObjectHealth) | xnvse, fose | no row |
| [`SetOnUseAidItemEventHandler`](https://geckwiki.com/index.php?title=SetOnUseAidItemEventHandler) | jip-ln | no row |
| [`SetOpenKey`](https://geckwiki.com/index.php?title=SetOpenKey) | xnvse, fose | no row |
| [`SetOwnershipTemp`](https://geckwiki.com/index.php?title=SetOwnershipTemp) | showoff | no row |
| [`SetPasswordNote`](https://geckwiki.com/index.php?title=SetPasswordNote) | jip-ln | no row |
| [`SetRecipeCategory`](https://geckwiki.com/index.php?title=SetRecipeCategory) | jip-ln | no row |
| [`SetRecipeInputCount`](https://geckwiki.com/index.php?title=SetRecipeInputCount) | jip-ln | no row |
| [`SetRecipeOutputCount`](https://geckwiki.com/index.php?title=SetRecipeOutputCount) | jip-ln | no row |
| [`SetRecipeRequiredSkill`](https://geckwiki.com/index.php?title=SetRecipeRequiredSkill) | jip-ln | no row |
| [`SetRecipeRequiredSkillLevel`](https://geckwiki.com/index.php?title=SetRecipeRequiredSkillLevel) | jip-ln | no row |
| [`SetRecipeSubcategory`](https://geckwiki.com/index.php?title=SetRecipeSubcategory) | jip-ln | no row |
| [`SetTokenRef`](https://geckwiki.com/index.php?title=SetTokenRef) | xnvse | no row |
| [`SetTokenValue`](https://geckwiki.com/index.php?title=SetTokenValue) | xnvse | no row |
| [`SetTokenValueAndRef`](https://geckwiki.com/index.php?title=SetTokenValueAndRef) | xnvse | no row |
| [`SetValueAlt`](https://geckwiki.com/index.php?title=SetValueAlt) | jip-ln | no row |
| [`SetWeaponRefModFlags`](https://geckwiki.com/index.php?title=SetWeaponRefModFlags) | jip-ln | no row |
| [`SetWeight`](https://geckwiki.com/index.php?title=SetWeight) | xnvse, fose | row |
| [`StopHolotape`](https://geckwiki.com/index.php?title=StopHolotape) | johnnyguitar | no row |
| [`ToggleItemUnique`](https://geckwiki.com/index.php?title=ToggleItemUnique) | jip-ln | no row |
| `UnequipItem`, page wanted, [named here](https://geckwiki.com/index.php?title=GetEquippedObject) | vanilla | row |
| [`UnequipItemAlt`](https://geckwiki.com/index.php?title=UnequipItemAlt) | jip-ln | no row |
| [`UnequipMe`](https://geckwiki.com/index.php?title=UnequipMe) | xnvse | no row |

## 8. Actors, their values, perks, factions, AI

| Function | Origins | State |
| --- | --- | --- |
| [`ActorHasBaseFlag`](https://geckwiki.com/index.php?title=ActorHasBaseFlag) | showoff | no row |
| [`ActorHasEffect`](https://geckwiki.com/index.php?title=ActorHasEffect) | jip-ln | no row |
| [`AddBaseEffectListEffect`](https://geckwiki.com/index.php?title=AddBaseEffectListEffect) | jip-ln | no row |
| [`AddPackageAt`](https://geckwiki.com/index.php?title=AddPackageAt) | xnvse | no row |
| `AddPerk`, page wanted, [named here](https://geckwiki.com/index.php?title=GetAltPerkRank) | vanilla | row |
| `AddScriptPackage`, page wanted, [named here](https://geckwiki.com/index.php?title=AddPackageAt) | vanilla | row |
| `AddSpell`, page wanted, [named here](https://geckwiki.com/index.php?title=AddSpellNS) | vanilla | row |
| `AddToFaction`, page wanted, [named here](https://geckwiki.com/index.php?title=Adding_items_to_vendors) | vanilla | row |
| `AttachAshPile`, page wanted, [named here](https://geckwiki.com/index.php?title=AttachAshPileEx) | vanilla | row |
| [`CanFireWeapon`](https://geckwiki.com/index.php?title=CanFireWeapon) | knvse | no row |
| `ChallengeLocked`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`ClearFallDamageMult`](https://geckwiki.com/index.php?title=ClearFallDamageMult) | itr-nvse | no row |
| [`CopyFaceGenFrom`](https://geckwiki.com/index.php?title=CopyFaceGenFrom) | jip-ln | no row |
| `CreateDetectionEvent`, page wanted, [named here](https://geckwiki.com/index.php?title=GetDetectionValue) | vanilla | row |
| [`CreatureHasModel`](https://geckwiki.com/index.php?title=CreatureHasModel) | jip-ln, command-extender | no row |
| [`CrippleLimb`](https://geckwiki.com/index.php?title=CrippleLimb) | jip-ln | no row |
| `DamageActorValue`, page wanted, [named here](https://geckwiki.com/index.php?title=GetActorValueDamage) | vanilla | row |
| [`DamageActorValueAlt`](https://geckwiki.com/index.php?title=DamageActorValueAlt) | johnnyguitar | no row |
| [`DisableCrouching`](https://geckwiki.com/index.php?title=DisableCrouching) | itr-nvse | no row |
| [`DisablePlayerControlsAlt`](https://geckwiki.com/index.php?title=DisablePlayerControlsAlt) | xnvse | row |
| [`DisablePlayerControlsAltEx`](https://geckwiki.com/index.php?title=DisablePlayerControlsAltEx) | xnvse | no row |
| [`DismemberLimb`](https://geckwiki.com/index.php?title=DismemberLimb) | jip-ln | no row |
| [`DonnerReedKuruParty`](https://geckwiki.com/index.php?title=DonnerReedKuruParty) | jip-ln | no row |
| [`EnablePlayerControlsAlt`](https://geckwiki.com/index.php?title=EnablePlayerControlsAlt) | xnvse | row |
| [`EnablePlayerControlsAltEx`](https://geckwiki.com/index.php?title=EnablePlayerControlsAltEx) | xnvse | no row |
| [`EndVATScam`](https://geckwiki.com/index.php?title=EndVATScam) | xnvse | no row |
| [`EquippedWeaponHasModType`](https://geckwiki.com/index.php?title=EquippedWeaponHasModType) | jip-ln | no row |
| `EvaluatePackage`, page wanted, [named here](https://geckwiki.com/index.php?title=RemoveAllPackages) | vanilla | row |
| [`FaceGenRefreshAppearance`](https://geckwiki.com/index.php?title=FaceGenRefreshAppearance) | johnnyguitar | no row |
| [`FaceObject`](https://geckwiki.com/index.php?title=FaceObject) | jip-ln, command-extender | no row |
| [`FakeHit`](https://geckwiki.com/index.php?title=FakeHit) | itr-nvse | no row |
| [`FakeHitEx`](https://geckwiki.com/index.php?title=FakeHitEx) | itr-nvse | no row |
| [`FindClosestActor`](https://geckwiki.com/index.php?title=FindClosestActor) | sup | no row |
| [`FindClosestActorFromRef`](https://geckwiki.com/index.php?title=FindClosestActorFromRef) | sup | no row |
| [`FindRandomActor`](https://geckwiki.com/index.php?title=FindRandomActor) | sup | no row |
| [`FindRandomActorFromRef`](https://geckwiki.com/index.php?title=FindRandomActorFromRef) | sup | no row |
| [`FireWeaponEx`](https://geckwiki.com/index.php?title=FireWeaponEx) | jip-ln | no row |
| [`ForceActorDetectionValue`](https://geckwiki.com/index.php?title=ForceActorDetectionValue) | jip-ln | no row |
| `ForceActorValue`, page wanted, [named here](https://geckwiki.com/index.php?title=UnforceAV) | vanilla | row |
| [`ForceActorValueAlt`](https://geckwiki.com/index.php?title=ForceActorValueAlt) | johnnyguitar | no row |
| [`ForceCombatTarget`](https://geckwiki.com/index.php?title=ForceCombatTarget) | itr-nvse | no row |
| [`ForceCrouch`](https://geckwiki.com/index.php?title=ForceCrouch) | itr-nvse | no row |
| [`ForceFireWeapon`](https://geckwiki.com/index.php?title=ForceFireWeapon) | knvse | no row |
| `ForceFlee`, page wanted, [named here](https://geckwiki.com/index.php?title=IsFleeing) | vanilla | row |
| [`ForcePlayIdle`](https://geckwiki.com/index.php?title=ForcePlayIdle) | knvse, butcherpete-fose | no row |
| [`ForceReload`](https://geckwiki.com/index.php?title=ForceReload) | itr-nvse | no row |
| [`ForceSay`](https://geckwiki.com/index.php?title=ForceSay) | itr-nvse | no row |
| [`ForceStopIdle`](https://geckwiki.com/index.php?title=ForceStopIdle) | knvse, butcherpete-fose | no row |
| [`ForceWeaponJamAnim`](https://geckwiki.com/index.php?title=ForceWeaponJamAnim) | showoff | no row |
| [`FreePlayer`](https://geckwiki.com/index.php?title=FreePlayer) | jip-ln, command-extender | no row |
| [`Gesture`](https://geckwiki.com/index.php?title=Gesture) | itr-nvse | no row |
| [`GetActiveFactions`](https://geckwiki.com/index.php?title=GetActiveFactions) | xnvse | no row |
| [`GetActiveRanks`](https://geckwiki.com/index.php?title=GetActiveRanks) | xnvse | no row |
| `GetActorAggroRadiusViolated`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetActorAlpha`](https://geckwiki.com/index.php?title=GetActorAlpha) | jip-ln | no row |
| `GetActorCrimePlayerEnemy`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetActorDiveBreath`](https://geckwiki.com/index.php?title=GetActorDiveBreath) | jip-ln | no row |
| `GetActorFactionPlayerEnemy`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetActorGravityMult`](https://geckwiki.com/index.php?title=GetActorGravityMult) | jip-ln, butcherpete-fose | no row |
| [`GetActorLeveledList`](https://geckwiki.com/index.php?title=GetActorLeveledList) | jip-ln | no row |
| [`GetActorLevelingData`](https://geckwiki.com/index.php?title=GetActorLevelingData) | jip-ln | no row |
| [`GetActorLightAmount`](https://geckwiki.com/index.php?title=GetActorLightAmount) | jip-ln | no row |
| [`GetActorMovementFlags`](https://geckwiki.com/index.php?title=GetActorMovementFlags) | jip-ln | no row |
| [`GetActorProcessingLevel`](https://geckwiki.com/index.php?title=GetActorProcessingLevel) | jip-ln | no row |
| [`GetActorsByProcessingLevel`](https://geckwiki.com/index.php?title=GetActorsByProcessingLevel) | jip-ln | no row |
| `GetActorsInHigh`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetActorTemplate`](https://geckwiki.com/index.php?title=GetActorTemplate) | jip-ln | no row |
| [`GetActorTemplateFlag`](https://geckwiki.com/index.php?title=GetActorTemplateFlag) | jip-ln | no row |
| [`GetActorTiltAngle`](https://geckwiki.com/index.php?title=GetActorTiltAngle) | jip-ln | no row |
| `GetActorValue`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetActorValueAlt`](https://geckwiki.com/index.php?title=GetActorValueAlt) | johnnyguitar | no row |
| [`GetActorValueDamage`](https://geckwiki.com/index.php?title=GetActorValueDamage) | showoff | no row |
| [`GetActorValueModifier`](https://geckwiki.com/index.php?title=GetActorValueModifier) | jip-ln | no row |
| [`GetActorValueName`](https://geckwiki.com/index.php?title=GetActorValueName) | showoff | no row |
| [`GetActorVelocity`](https://geckwiki.com/index.php?title=GetActorVelocity) | jip-ln, butcherpete-fose | no row |
| [`GetActorVelocityAlt`](https://geckwiki.com/index.php?title=GetActorVelocityAlt) | jip-ln | no row |
| [`GetActorVoiceType`](https://geckwiki.com/index.php?title=GetActorVoiceType) | jip-ln | no row |
| `GetAlarmed`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetAlertNS`](https://geckwiki.com/index.php?title=GetAlertNS) | itr-nvse | no row |
| [`GetAllPerks`](https://geckwiki.com/index.php?title=GetAllPerks) | jip-ln | no row |
| [`GetAltPerkRank`](https://geckwiki.com/index.php?title=GetAltPerkRank) | xnvse | row |
| `GetAmountSoldStolen`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetArmourPenetrated`](https://geckwiki.com/index.php?title=GetArmourPenetrated) | jip-ln | no row |
| [`GetAshPileSource`](https://geckwiki.com/index.php?title=GetAshPileSource) | jip-ln | no row |
| `GetAttacked`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetAvailablePerks`](https://geckwiki.com/index.php?title=GetAvailablePerks) | johnnyguitar | no row |
| `GetBaseActorValue`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetBaseActorValueAlt`](https://geckwiki.com/index.php?title=GetBaseActorValueAlt) | jip-ln | no row |
| [`GetBaseEquippedWeight`](https://geckwiki.com/index.php?title=GetBaseEquippedWeight) | showoff | no row |
| [`GetBaseFactionRank`](https://geckwiki.com/index.php?title=GetBaseFactionRank) | jip-ln | no row |
| [`GetBaseFactions`](https://geckwiki.com/index.php?title=GetBaseFactions) | xnvse | no row |
| [`GetBaseKarma`](https://geckwiki.com/index.php?title=GetBaseKarma) | jip-ln | no row |
| [`GetBaseNthFaction`](https://geckwiki.com/index.php?title=GetBaseNthFaction) | xnvse | no row |
| [`GetBaseNthRank`](https://geckwiki.com/index.php?title=GetBaseNthRank) | xnvse | no row |
| [`GetBaseNumFactions`](https://geckwiki.com/index.php?title=GetBaseNumFactions) | xnvse | no row |
| [`GetBaseRanks`](https://geckwiki.com/index.php?title=GetBaseRanks) | xnvse | no row |
| [`GetBodyPartData`](https://geckwiki.com/index.php?title=GetBodyPartData) | jip-ln | no row |
| [`GetBodyPartDataHasPart`](https://geckwiki.com/index.php?title=GetBodyPartDataHasPart) | jip-ln | no row |
| [`GetBodyPartDataRagdoll`](https://geckwiki.com/index.php?title=GetBodyPartDataRagdoll) | jip-ln | no row |
| [`GetBodyPartDataSkeleton`](https://geckwiki.com/index.php?title=GetBodyPartDataSkeleton) | jip-ln | no row |
| [`GetBodyPartFlag`](https://geckwiki.com/index.php?title=GetBodyPartFlag) | jip-ln | no row |
| [`GetBodyPartName`](https://geckwiki.com/index.php?title=GetBodyPartName) | jip-ln | no row |
| [`GetBodyPartReplacementModel`](https://geckwiki.com/index.php?title=GetBodyPartReplacementModel) | jip-ln | no row |
| [`GetBodyPartTraitForm`](https://geckwiki.com/index.php?title=GetBodyPartTraitForm) | jip-ln | no row |
| [`GetBodyPartTraitNumeric`](https://geckwiki.com/index.php?title=GetBodyPartTraitNumeric) | jip-ln | no row |
| [`GetCalculatedAPCost`](https://geckwiki.com/index.php?title=GetCalculatedAPCost) | showoff | no row |
| [`GetCalculatedEquippedWeight`](https://geckwiki.com/index.php?title=GetCalculatedEquippedWeight) | showoff | no row |
| [`GetCalculatedMaxCarryWeight`](https://geckwiki.com/index.php?title=GetCalculatedMaxCarryWeight) | showoff | no row |
| [`GetCalculatedPerkPoints`](https://geckwiki.com/index.php?title=GetCalculatedPerkPoints) | showoff | no row |
| [`GetCalculatedSkillPoints`](https://geckwiki.com/index.php?title=GetCalculatedSkillPoints) | showoff | no row |
| `GetCannibal`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetCasinoBan`](https://geckwiki.com/index.php?title=GetCasinoBan) | itr-nvse | no row |
| `GetCauseofDeath`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetChallengeCompleted`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetChallengeFlags`](https://geckwiki.com/index.php?title=GetChallengeFlags) | jip-ln | no row |
| [`GetChallengeForm1`](https://geckwiki.com/index.php?title=GetChallengeForm1) | jip-ln | no row |
| [`GetChallengeForm2`](https://geckwiki.com/index.php?title=GetChallengeForm2) | jip-ln | no row |
| [`GetChallengeInterval`](https://geckwiki.com/index.php?title=GetChallengeInterval) | jip-ln | no row |
| [`GetChallengeProgress`](https://geckwiki.com/index.php?title=GetChallengeProgress) | showoff | no row |
| [`GetChallengeThreshold`](https://geckwiki.com/index.php?title=GetChallengeThreshold) | jip-ln | no row |
| [`GetChallengeType`](https://geckwiki.com/index.php?title=GetChallengeType) | jip-ln | no row |
| [`GetChallengeValue1`](https://geckwiki.com/index.php?title=GetChallengeValue1) | jip-ln | no row |
| [`GetChallengeValue2`](https://geckwiki.com/index.php?title=GetChallengeValue2) | jip-ln | no row |
| [`GetChallengeValue3`](https://geckwiki.com/index.php?title=GetChallengeValue3) | jip-ln | no row |
| `GetClassDefaultMatch`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetClassFlag`](https://geckwiki.com/index.php?title=GetClassFlag) | jip-ln | no row |
| [`GetClassTraitNumeric`](https://geckwiki.com/index.php?title=GetClassTraitNumeric) | jip-ln | no row |
| [`GetCombatAllies`](https://geckwiki.com/index.php?title=GetCombatAllies) | jip-ln | no row |
| [`GetCombatDisabled`](https://geckwiki.com/index.php?title=GetCombatDisabled) | jip-ln | no row |
| [`GetCombatStyle`](https://geckwiki.com/index.php?title=GetCombatStyle) | jip-ln | no row |
| [`GetCombatStyleFlag`](https://geckwiki.com/index.php?title=GetCombatStyleFlag) | jip-ln | no row |
| [`GetCombatStyleTraitNumeric`](https://geckwiki.com/index.php?title=GetCombatStyleTraitNumeric) | jip-ln | no row |
| `GetCombatTarget`, page wanted, [named here](https://geckwiki.com/index.php?title=GetCombatTargets) | vanilla | row |
| [`GetCombatTargets`](https://geckwiki.com/index.php?title=GetCombatTargets) | jip-ln | no row |
| `GetConcussed`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetCreatureCombatSkill`](https://geckwiki.com/index.php?title=GetCreatureCombatSkill) | johnnyguitar | no row |
| [`GetCreatureDamage`](https://geckwiki.com/index.php?title=GetCreatureDamage) | jip-ln | no row |
| [`GetCreatureFootWeight`](https://geckwiki.com/index.php?title=GetCreatureFootWeight) | showoff | no row |
| [`GetCreatureModels`](https://geckwiki.com/index.php?title=GetCreatureModels) | jip-ln | no row |
| [`GetCreatureReach`](https://geckwiki.com/index.php?title=GetCreatureReach) | jip-ln | no row |
| [`GetCreatureSoundsTemplate`](https://geckwiki.com/index.php?title=GetCreatureSoundsTemplate) | jip-ln | no row |
| [`GetCreatureTurningSpeed`](https://geckwiki.com/index.php?title=GetCreatureTurningSpeed) | showoff | no row |
| [`GetCreatureType`](https://geckwiki.com/index.php?title=GetCreatureType) | jip-ln, butcherpete-fose | no row |
| [`GetCreatureWeaponList`](https://geckwiki.com/index.php?title=GetCreatureWeaponList) | jip-ln | no row |
| `GetCrime`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetCurrentAIPackage`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetCurrentAIProcedure`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetCurrentAmmo`](https://geckwiki.com/index.php?title=GetCurrentAmmo) | jip-ln | no row |
| [`GetCurrentAmmoRounds`](https://geckwiki.com/index.php?title=GetCurrentAmmoRounds) | jip-ln | no row |
| [`GetCurrentFurnitureRef`](https://geckwiki.com/index.php?title=GetCurrentFurnitureRef) | johnnyguitar | no row |
| [`GetCurrentHealth`](https://geckwiki.com/index.php?title=GetCurrentHealth) | xnvse, fose | row |
| [`GetCurrentPackage`](https://geckwiki.com/index.php?title=GetCurrentPackage) | xnvse | no row |
| [`GetCurrentStablePackage`](https://geckwiki.com/index.php?title=GetCurrentStablePackage) | jip-ln | no row |
| `GetDead`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetDeadCount`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetDeathItem`](https://geckwiki.com/index.php?title=GetDeathItem) | jip-ln | no row |
| `GetDetected`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetDetectedActors`](https://geckwiki.com/index.php?title=GetDetectedActors) | jip-ln | no row |
| [`GetDetectingActors`](https://geckwiki.com/index.php?title=GetDetectingActors) | jip-ln | no row |
| `GetDetectionLevel`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetDetectionValue`](https://geckwiki.com/index.php?title=GetDetectionValue) | jip-ln | no row |
| [`GetDialogueTarget`](https://geckwiki.com/index.php?title=GetDialogueTarget) | xnvse | no row |
| `GetDisease`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetDisposition`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetDroppedRefs`](https://geckwiki.com/index.php?title=GetDroppedRefs) | jip-ln | no row |
| [`GetEligiblePerks`](https://geckwiki.com/index.php?title=GetEligiblePerks) | itr-nvse | no row |
| [`GetEncumbranceRate`](https://geckwiki.com/index.php?title=GetEncumbranceRate) | jip-ln | no row |
| [`GetEquippedData`](https://geckwiki.com/index.php?title=GetEquippedData) | jip-ln | no row |
| [`GetEquippedEx`](https://geckwiki.com/index.php?title=GetEquippedEx) | jip-ln | no row |
| [`GetEquippedItemRef`](https://geckwiki.com/index.php?title=GetEquippedItemRef) | jip-ln | row |
| [`GetEquippedWeaponPoison`](https://geckwiki.com/index.php?title=GetEquippedWeaponPoison) | jip-ln | no row |
| [`GetExcludedCombatActions`](https://geckwiki.com/index.php?title=GetExcludedCombatActions) | jip-ln | no row |
| [`GetExtraMiscStat`](https://geckwiki.com/index.php?title=GetExtraMiscStat) | johnnyguitar | no row |
| [`GetEyes`](https://geckwiki.com/index.php?title=GetEyes) | xnvse, fose | no row |
| `GetFactionCombatReaction`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetFactionFlags`](https://geckwiki.com/index.php?title=GetFactionFlags) | johnnyguitar | no row |
| [`GetFactionMembers`](https://geckwiki.com/index.php?title=GetFactionMembers) | johnnyguitar | no row |
| `GetFactionRank`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetFactionRankDifference`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetFactionRankFemaleNames`](https://geckwiki.com/index.php?title=GetFactionRankFemaleNames) | xnvse | no row |
| `GetFactionRelation`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetFactionReputationType`](https://geckwiki.com/index.php?title=GetFactionReputationType) | jip-ln | no row |
| [`GetFactions`](https://geckwiki.com/index.php?title=GetFactions) | jip-ln | no row |
| [`GetFallDamageMult`](https://geckwiki.com/index.php?title=GetFallDamageMult) | itr-nvse | no row |
| [`GetFallTimeElapsed`](https://geckwiki.com/index.php?title=GetFallTimeElapsed) | jip-ln, butcherpete-fose | no row |
| [`GetFallTimeRemaining`](https://geckwiki.com/index.php?title=GetFallTimeRemaining) | jip-ln, butcherpete-fose | no row |
| `GetFatiguePercentage`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetFollowers`](https://geckwiki.com/index.php?title=GetFollowers) | jip-ln | no row |
| `GetForceHitReaction`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetFriendHit`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetGroundMaterial`](https://geckwiki.com/index.php?title=GetGroundMaterial) | jip-ln | no row |
| `GetGroupMemberCount`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetGroupTargetCount`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetHair`](https://geckwiki.com/index.php?title=GetHair) | xnvse, fose | no row |
| [`GetHairColor`](https://geckwiki.com/index.php?title=GetHairColor) | xnvse | no row |
| [`GetHairColorAlt`](https://geckwiki.com/index.php?title=GetHairColorAlt) | itr-nvse | no row |
| [`GetHairLength`](https://geckwiki.com/index.php?title=GetHairLength) | xnvse, fose | no row |
| `GetHealthPercentage`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetHit3DData`](https://geckwiki.com/index.php?title=GetHit3DData) | jip-ln | no row |
| [`GetHitAttacker`](https://geckwiki.com/index.php?title=GetHitAttacker) | jip-ln | no row |
| [`GetHitBaseWeaponDamage`](https://geckwiki.com/index.php?title=GetHitBaseWeaponDamage) | jip-ln | no row |
| [`GetHitExtendedFlag`](https://geckwiki.com/index.php?title=GetHitExtendedFlag) | jip-ln | no row |
| [`GetHitFatigueDamage`](https://geckwiki.com/index.php?title=GetHitFatigueDamage) | jip-ln | no row |
| [`GetHitHealthDamage`](https://geckwiki.com/index.php?title=GetHitHealthDamage) | jip-ln | no row |
| [`GetHitLimbDamage`](https://geckwiki.com/index.php?title=GetHitLimbDamage) | jip-ln | no row |
| `GetHitLocation`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetHitLocationLingering`](https://geckwiki.com/index.php?title=GetHitLocationLingering) | showoff | no row |
| [`GetHitProjectile`](https://geckwiki.com/index.php?title=GetHitProjectile) | jip-ln | no row |
| [`GetHitWeapon`](https://geckwiki.com/index.php?title=GetHitWeapon) | jip-ln | no row |
| `GetIgnoreCrime`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetIgnoreFriendlyHits`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetImpactMaterialType`](https://geckwiki.com/index.php?title=GetImpactMaterialType) | jip-ln | no row |
| `GetInFaction`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetInFactionList`](https://geckwiki.com/index.php?title=GetInFactionList) | jip-ln | no row |
| [`GetInterruptPackage`](https://geckwiki.com/index.php?title=GetInterruptPackage) | jip-ln | no row |
| [`GetIsActivationPromptShown`](https://geckwiki.com/index.php?title=GetIsActivationPromptShown) | showoff | no row |
| `GetIsAlerted`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetIsAlignment`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetIsClass`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetIsClassDefault`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetIsCreature`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetIsCreatureType`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetIsCurrentPackage`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetIsGhost`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetIsPlayableRace`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetIsPlayerOverencumbered`](https://geckwiki.com/index.php?title=GetIsPlayerOverencumbered) | showoff | no row |
| [`GetIsPoisoned`](https://geckwiki.com/index.php?title=GetIsPoisoned) | jip-ln | no row |
| `GetIsRace`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetIsRagdolled`](https://geckwiki.com/index.php?title=GetIsRagdolled) | jip-ln, butcherpete-fose | no row |
| `GetIsSex`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetIsVoiceType`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetKiller`](https://geckwiki.com/index.php?title=GetKiller) | jip-ln, butcherpete-fose | row |
| `GetKillingBlowLimb`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetKillXP`](https://geckwiki.com/index.php?title=GetKillXP) | jip-ln, butcherpete-fose | no row |
| `GetKnockedState`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetLastHitCritical`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetLastPlayerAction`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetLevel`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetLeveledActorBase`](https://geckwiki.com/index.php?title=GetLeveledActorBase) | jip-ln | no row |
| [`GetLevelUpMenuCurrentPage`](https://geckwiki.com/index.php?title=GetLevelUpMenuCurrentPage) | showoff | no row |
| [`GetLevelUpMenuPoints`](https://geckwiki.com/index.php?title=GetLevelUpMenuPoints) | showoff | no row |
| [`GetLifeState`](https://geckwiki.com/index.php?title=GetLifeState) | johnnyguitar | row |
| `GetMajorCrimeCount`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetMerchantContainer`](https://geckwiki.com/index.php?title=GetMerchantContainer) | jip-ln | no row |
| `GetMinorCrimeCount`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetNearestCompassHostile`](https://geckwiki.com/index.php?title=GetNearestCompassHostile) | johnnyguitar | no row |
| [`GetNoWeaponSearch`](https://geckwiki.com/index.php?title=GetNoWeaponSearch) | itr-nvse | no row |
| [`GetNthPackage`](https://geckwiki.com/index.php?title=GetNthPackage) | xnvse | no row |
| [`GetNthPerkEntryForm`](https://geckwiki.com/index.php?title=GetNthPerkEntryForm) | jip-ln, command-extender | no row |
| [`GetNthPerkEntryFunction`](https://geckwiki.com/index.php?title=GetNthPerkEntryFunction) | jip-ln, command-extender | no row |
| [`GetNthPerkEntryString`](https://geckwiki.com/index.php?title=GetNthPerkEntryString) | jip-ln | no row |
| [`GetNthPerkEntryType`](https://geckwiki.com/index.php?title=GetNthPerkEntryType) | jip-ln, command-extender | no row |
| [`GetNthPerkEntryValue1`](https://geckwiki.com/index.php?title=GetNthPerkEntryValue1) | jip-ln, command-extender | no row |
| [`GetNthPerkEntryValue2`](https://geckwiki.com/index.php?title=GetNthPerkEntryValue2) | jip-ln, command-extender | no row |
| [`GetNumActorsInRangeFromRef`](https://geckwiki.com/index.php?title=GetNumActorsInRangeFromRef) | showoff | no row |
| [`GetNumCombatActorsFromActor`](https://geckwiki.com/index.php?title=GetNumCombatActorsFromActor) | showoff | no row |
| [`GetNumCompassHostiles`](https://geckwiki.com/index.php?title=GetNumCompassHostiles) | showoff | no row |
| [`GetNumRanks`](https://geckwiki.com/index.php?title=GetNumRanks) | xnvse | no row |
| [`GetObjectUnderFeet`](https://geckwiki.com/index.php?title=GetObjectUnderFeet) | jip-ln | no row |
| `GetOffersServicesNow`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetOwningFactionRequiredRank`](https://geckwiki.com/index.php?title=GetOwningFactionRequiredRank) | xnvse, fose | no row |
| [`GetPackageCount`](https://geckwiki.com/index.php?title=GetPackageCount) | xnvse | no row |
| [`GetPackageFlag`](https://geckwiki.com/index.php?title=GetPackageFlag) | jip-ln | no row |
| [`GetPackageLocation`](https://geckwiki.com/index.php?title=GetPackageLocation) | xnvse | no row |
| [`GetPackageLocationRadius`](https://geckwiki.com/index.php?title=GetPackageLocationRadius) | xnvse | no row |
| [`GetPackageTargetDistance`](https://geckwiki.com/index.php?title=GetPackageTargetDistance) | xnvse | no row |
| [`GetParentCellOwningFactionRequiredRank`](https://geckwiki.com/index.php?title=GetParentCellOwningFactionRequiredRank) | xnvse, fose | no row |
| [`GetPCCanFastTravel`](https://geckwiki.com/index.php?title=GetPCCanFastTravel) | showoff, butcherpete-fose | no row |
| [`GetPCCanUsePowerArmor`](https://geckwiki.com/index.php?title=GetPCCanUsePowerArmor) | jip-ln | no row |
| `GetPCEnemyofFaction`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetPCExpelled`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetPCFactionAttack`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetPCFactionMurder`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetPCHasScriptedFastTravelOverride`](https://geckwiki.com/index.php?title=GetPCHasScriptedFastTravelOverride) | showoff | no row |
| `GetPCInFaction`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetPCIsClass`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetPCIsRace`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetPCIsSex`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetPCMiscStat`](https://geckwiki.com/index.php?title=GetPCMiscStat) | vanilla | row |
| [`GetPerkBlockers`](https://geckwiki.com/index.php?title=GetPerkBlockers) | itr-nvse | no row |
| [`GetPerkConditions`](https://geckwiki.com/index.php?title=GetPerkConditions) | itr-nvse | no row |
| [`GetPerkEligibility`](https://geckwiki.com/index.php?title=GetPerkEligibility) | itr-nvse | no row |
| [`GetPerkEntryCount`](https://geckwiki.com/index.php?title=GetPerkEntryCount) | jip-ln, command-extender | no row |
| [`GetPerkFlag`](https://geckwiki.com/index.php?title=GetPerkFlag) | jip-ln | no row |
| [`GetPerkLevel`](https://geckwiki.com/index.php?title=GetPerkLevel) | jip-ln, command-extender | no row |
| [`GetPerkModifier`](https://geckwiki.com/index.php?title=GetPerkModifier) | jip-ln, command-extender | no row |
| [`GetPerkRank`](https://geckwiki.com/index.php?title=GetPerkRank) | xnvse | row |
| [`GetPerksForForm`](https://geckwiki.com/index.php?title=GetPerksForForm) | itr-nvse | no row |
| `GetPermanentActorValue`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetPlayedIdle`](https://geckwiki.com/index.php?title=GetPlayedIdle) | jip-ln, butcherpete-fose | no row |
| [`GetPlayerCanPickpocketEquippedItems`](https://geckwiki.com/index.php?title=GetPlayerCanPickpocketEquippedItems) | showoff | no row |
| `GetPlayerControlsDisabled`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetPlayerControlsDisabledAlt`](https://geckwiki.com/index.php?title=GetPlayerControlsDisabledAlt) | xnvse | row |
| [`GetPlayerControlsDisabledAltEx`](https://geckwiki.com/index.php?title=GetPlayerControlsDisabledAltEx) | xnvse | no row |
| [`GetPlayerCurrentAmmo`](https://geckwiki.com/index.php?title=GetPlayerCurrentAmmo) | xnvse, command-extender | no row |
| [`GetPlayerCurrentAmmoRounds`](https://geckwiki.com/index.php?title=GetPlayerCurrentAmmoRounds) | xnvse, command-extender | no row |
| `GetPlayerHasLastRiddenHorse`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetPlayerKarmaTitle`](https://geckwiki.com/index.php?title=GetPlayerKarmaTitle) | johnnyguitar | no row |
| `GetPlayerTeammate`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetPlayerTeammateCount`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetPreventWeaponSwitch`](https://geckwiki.com/index.php?title=GetPreventWeaponSwitch) | itr-nvse | no row |
| [`GetRace`](https://geckwiki.com/index.php?title=GetRace) | xnvse | row |
| `GetRadiationLevel`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetRadiationLevelAlt`](https://geckwiki.com/index.php?title=GetRadiationLevelAlt) | jip-ln, butcherpete-fose | no row |
| `GetReputation`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetReputationPct`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetReputationThreshold`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetRestrained`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetRunSpeed`](https://geckwiki.com/index.php?title=GetRunSpeed) | johnnyguitar | no row |
| `GetSandman`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetServiceFlag`](https://geckwiki.com/index.php?title=GetServiceFlag) | jip-ln | no row |
| `GetShouldAttack`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetSitting`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetSkeletonModel`](https://geckwiki.com/index.php?title=GetSkeletonModel) | jip-ln | no row |
| `GetSleeping`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetTargetDetectedLocation`](https://geckwiki.com/index.php?title=GetTargetDetectedLocation) | itr-nvse | no row |
| [`GetTargetInitialLocation`](https://geckwiki.com/index.php?title=GetTargetInitialLocation) | itr-nvse | no row |
| [`GetTargetLastFullyVisibleLocation`](https://geckwiki.com/index.php?title=GetTargetLastFullyVisibleLocation) | itr-nvse | no row |
| [`GetTargetLastSeenLocation`](https://geckwiki.com/index.php?title=GetTargetLastSeenLocation) | itr-nvse | no row |
| [`GetTargetUnreachable`](https://geckwiki.com/index.php?title=GetTargetUnreachable) | jip-ln | no row |
| [`GetTeammates`](https://geckwiki.com/index.php?title=GetTeammates) | jip-ln | no row |
| `GetThreatRatio`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetThresholdedActorValue`](https://geckwiki.com/index.php?title=GetThresholdedActorValue) | johnnyguitar | no row |
| `GetTimeDead`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetTrespassWarningLevel`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetUnconscious`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetVampire`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetVATSBackAreaFree`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetVATSBackTargetVisible`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetVATSFrontAreaFree`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetVATSFrontTargetVisible`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetVATSLeftAreaFree`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetVATSLeftTargetVisible`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetVATSMaxEngageDistance`](https://geckwiki.com/index.php?title=GetVATSMaxEngageDistance) | showoff | no row |
| `GetVATSMode`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetVATSRightAreaFree`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetVATSRightTargetVisible`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetVATSTargetable`](https://geckwiki.com/index.php?title=GetVATSTargetable) | showoff | no row |
| `GetVatsTargetHeight`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetVATSTargets`](https://geckwiki.com/index.php?title=GetVATSTargets) | jip-ln | no row |
| `GetVATSValue`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetWalkSpeed`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetWaterImmersionPerc`](https://geckwiki.com/index.php?title=GetWaterImmersionPerc) | jip-ln, command-extender | no row |
| [`GetWeaponVATSTraitNumeric`](https://geckwiki.com/index.php?title=GetWeaponVATSTraitNumeric) | johnnyguitar | no row |
| [`GetWheelDisabled`](https://geckwiki.com/index.php?title=GetWheelDisabled) | jip-ln | no row |
| `GetXPForNextLevel`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetYieldTimer`](https://geckwiki.com/index.php?title=GetYieldTimer) | johnnyguitar | no row |
| `HasBeenEaten`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `HasFriendDisposition`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `HasPerk`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`HasPerkRank`](https://geckwiki.com/index.php?title=HasPerkRank) | jip-ln, command-extender | no row |
| [`HolsterWeapon`](https://geckwiki.com/index.php?title=HolsterWeapon) | jip-ln, command-extender | no row |
| [`InitExtraMiscStat`](https://geckwiki.com/index.php?title=InitExtraMiscStat) | johnnyguitar | no row |
| `IsActor`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`IsActorAlt`](https://geckwiki.com/index.php?title=IsActorAlt) | showoff | no row |
| `IsActorAVictim`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsActorEvil`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`IsActorInvisibleToPlayer`](https://geckwiki.com/index.php?title=IsActorInvisibleToPlayer) | showoff | no row |
| `IsActorUsingATorch`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsAlwaysHardcore`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsAnimPlaying`, page wanted, [named here](https://geckwiki.com/index.php?title=IsAnimPlayingAlt) | vanilla | row |
| [`IsAnimPlayingExCond`](https://geckwiki.com/index.php?title=IsAnimPlayingExCond) | showoff | no row |
| [`IsAttacking`](https://geckwiki.com/index.php?title=IsAttacking) | jip-ln | no row |
| `IsChild`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsCombatTarget`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsContinuingPackagePCNear`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`IsEquippedWeaponScoped`](https://geckwiki.com/index.php?title=IsEquippedWeaponScoped) | jip-ln | no row |
| [`IsEquippedWeaponSilenced`](https://geckwiki.com/index.php?title=IsEquippedWeaponSilenced) | jip-ln | no row |
| `IsEssential`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsFacingUp`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`IsFleeing`](https://geckwiki.com/index.php?title=IsFleeing) | jip-ln | no row |
| `IsGoreDisabled`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsGreetingPlayer`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsGuard`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsHardcore`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsHorseStolen`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`IsIdlePlayingEx`](https://geckwiki.com/index.php?title=IsIdlePlayingEx) | jip-ln, butcherpete-fose | no row |
| [`IsInAir`](https://geckwiki.com/index.php?title=IsInAir) | jip-ln, command-extender | no row |
| `IsInCombat`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`IsInCombatWith`](https://geckwiki.com/index.php?title=IsInCombatWith) | jip-ln | no row |
| `IsInCriticalStage`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsInDangerousWater`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`IsInWater`](https://geckwiki.com/index.php?title=IsInWater) | jip-ln, butcherpete-fose | no row |
| [`IsJumping`](https://geckwiki.com/index.php?title=IsJumping) | showoff | no row |
| `IsKiller`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsKillerObject`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsLeftUp`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsLimbGone`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsPC1stPerson`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsPCAMurderer`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsPCSleeping`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsPlayerActionActive`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`IsPlayerLookingAround`](https://geckwiki.com/index.php?title=IsPlayerLookingAround) | showoff | no row |
| [`IsPlayerOverencumbered`](https://geckwiki.com/index.php?title=IsPlayerOverencumbered) | sup | no row |
| `IsPlayersLastRiddenHorse`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`IsPlayerSwimming`](https://geckwiki.com/index.php?title=IsPlayerSwimming) | xnvse, command-extender | no row |
| `IsPlayerTagSkill`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`IsRaceInList`](https://geckwiki.com/index.php?title=IsRaceInList) | jip-ln | no row |
| `IsRidingHorse`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsRunning`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`IsSaying`](https://geckwiki.com/index.php?title=IsSaying) | itr-nvse | no row |
| `IsShieldOut`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsSneaking`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`IsSpellTargetAlt`](https://geckwiki.com/index.php?title=IsSpellTargetAlt) | jip-ln, butcherpete-fose | no row |
| [`IsSpellTargetList`](https://geckwiki.com/index.php?title=IsSpellTargetList) | jip-ln | no row |
| `IsSwimming`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsTalking`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsTorchOut`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`IsTrait`](https://geckwiki.com/index.php?title=IsTrait) | jip-ln | no row |
| `IsTrespassing`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsWaiting`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsWeaponOut`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`Jump`](https://geckwiki.com/index.php?title=Jump) | johnnyguitar, command-extender | no row |
| `KillActor`, page wanted, [named here](https://geckwiki.com/index.php?title=KillAllHostiles) | vanilla | row |
| [`KillAll2`](https://geckwiki.com/index.php?title=KillAll2) | sup | no row |
| [`KillAllHostiles`](https://geckwiki.com/index.php?title=KillAllHostiles) | showoff | no row |
| [`LNGetAggroRadius`](https://geckwiki.com/index.php?title=LNGetAggroRadius) | jip-ln | no row |
| [`LNSetActorTemplate`](https://geckwiki.com/index.php?title=LNSetActorTemplate) | jip-ln | no row |
| [`LNSetAggroRadius`](https://geckwiki.com/index.php?title=LNSetAggroRadius) | jip-ln | no row |
| `ModActorValue`, page wanted, [named here](https://geckwiki.com/index.php?title=ModBaseActorValue) | vanilla | row |
| [`ModActorValueAlt`](https://geckwiki.com/index.php?title=ModActorValueAlt) | johnnyguitar | no row |
| [`ModBaseActorValue`](https://geckwiki.com/index.php?title=ModBaseActorValue) | jip-ln | no row |
| [`ModChallenge`](https://geckwiki.com/index.php?title=ModChallenge) | itr-nvse | no row |
| [`ModExtraMiscStat`](https://geckwiki.com/index.php?title=ModExtraMiscStat) | johnnyguitar | no row |
| `ModPCMiscStat`, page wanted, [named here](https://geckwiki.com/index.php?title=ShowOff:OnPCMiscStatChange) | vanilla | row |
| [`MoveAwayFrom`](https://geckwiki.com/index.php?title=MoveAwayFrom) | jip-ln | no row |
| [`PathToPoint`](https://geckwiki.com/index.php?title=PathToPoint) | johnnyguitar | no row |
| [`PathToRef`](https://geckwiki.com/index.php?title=PathToRef) | johnnyguitar | no row |
| `PlayGroup`, page wanted, [named here](https://geckwiki.com/index.php?title=PlayAnimSequence) | vanilla | row |
| `PlayIdle`, page wanted, [named here](https://geckwiki.com/index.php?title=StopIdle) | vanilla | row |
| [`PlayIdleEx`](https://geckwiki.com/index.php?title=PlayIdleEx) | jip-ln, butcherpete-fose | no row |
| [`PushActorAwayAlt`](https://geckwiki.com/index.php?title=PushActorAwayAlt) | jip-ln | no row |
| [`PushActorNoRagdoll`](https://geckwiki.com/index.php?title=PushActorNoRagdoll) | jip-ln | no row |
| [`RefillAmmo`](https://geckwiki.com/index.php?title=RefillAmmo) | itr-nvse, butcherpete-fose | no row |
| [`RefillPlayerAmmo`](https://geckwiki.com/index.php?title=RefillPlayerAmmo) | showoff | no row |
| [`ReloadEquippedModels`](https://geckwiki.com/index.php?title=ReloadEquippedModels) | jip-ln | no row |
| [`RemoveAllPackages`](https://geckwiki.com/index.php?title=RemoveAllPackages) | xnvse | no row |
| [`RemoveAllPerks`](https://geckwiki.com/index.php?title=RemoveAllPerks) | jip-ln | no row |
| [`RemoveBaseEffectListEffect`](https://geckwiki.com/index.php?title=RemoveBaseEffectListEffect) | jip-ln | no row |
| [`RemovePackageAt`](https://geckwiki.com/index.php?title=RemovePackageAt) | xnvse | no row |
| `RemovePerk`, page wanted, [named here](https://geckwiki.com/index.php?title=DecompileScript) | vanilla | row |
| `RemoveScriptPackage`, page wanted, [named here](https://geckwiki.com/index.php?title=RemovePackageAt) | vanilla | row |
| `RemoveSpell`, page wanted, [named here](https://geckwiki.com/index.php?title=Useful_Scripts) | vanilla | row |
| `ResetAI`, page wanted, [named here](https://geckwiki.com/index.php?title=RemoveAllPackages) | vanilla | row |
| [`ResetFallTime`](https://geckwiki.com/index.php?title=ResetFallTime) | jip-ln, butcherpete-fose | no row |
| `ResetHealth`, page wanted, [named here](https://geckwiki.com/index.php?title=SetCurrentHealth) | vanilla | row |
| `ResetXP`, page wanted, [named here](https://geckwiki.com/index.php?title=RewardXPExact) | vanilla | row |
| `RestoreActorValue`, page wanted, [named here](https://geckwiki.com/index.php?title=UnforceAV) | vanilla | row |
| [`RestoreActorValueAlt`](https://geckwiki.com/index.php?title=RestoreActorValueAlt) | johnnyguitar | no row |
| `ResurrectActor`, page wanted, [named here](https://geckwiki.com/index.php?title=KillAllHostiles) | vanilla | row |
| [`ResurrectActorEx`](https://geckwiki.com/index.php?title=ResurrectActorEx) | itr-nvse | no row |
| [`ResurrectAll`](https://geckwiki.com/index.php?title=ResurrectAll) | itr-nvse | no row |
| `RewardKarma`, page wanted, [named here](https://geckwiki.com/index.php?title=RewardKarmaAlt) | vanilla | row |
| [`RewardKarmaAlt`](https://geckwiki.com/index.php?title=RewardKarmaAlt) | johnnyguitar | no row |
| `RewardXP`, page wanted, [named here](https://geckwiki.com/index.php?title=RewardXPExact) | vanilla | row |
| `SameFaction`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `SameFactionAsPC`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `SameRace`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `SameRaceAsPC`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `SameSex`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `SameSexAsPC`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `SendAssaultAlarm`, page wanted, [named here](https://geckwiki.com/index.php?title=SendStealingAlarm) | vanilla | row |
| [`SendStealingAlarm`](https://geckwiki.com/index.php?title=SendStealingAlarm) | johnnyguitar | no row |
| `SendTrespassAlarm`, page wanted, [named here](https://geckwiki.com/index.php?title=SendTrespassAlarmAlt) | vanilla | row |
| [`SendTrespassAlarmAlt`](https://geckwiki.com/index.php?title=SendTrespassAlarmAlt) | johnnyguitar | no row |
| `SetActorAlpha`, page wanted, [named here](https://geckwiki.com/index.php?title=GetActorAlpha) | vanilla | row |
| [`SetActorDiveBreath`](https://geckwiki.com/index.php?title=SetActorDiveBreath) | jip-ln | no row |
| `SetActorFullName`, page wanted, [named here](https://geckwiki.com/index.php?title=SetName) | vanilla | row |
| [`SetActorGravityMult`](https://geckwiki.com/index.php?title=SetActorGravityMult) | jip-ln, butcherpete-fose | no row |
| [`SetActorLevelingData`](https://geckwiki.com/index.php?title=SetActorLevelingData) | jip-ln | no row |
| `SetActorRefEssential`, page wanted, [named here](https://www.nexusmods.com/newvegas/mods/58277) | vanilla | row |
| [`SetActorTemplateFlag`](https://geckwiki.com/index.php?title=SetActorTemplateFlag) | jip-ln | no row |
| [`SetActorTiltAngle`](https://geckwiki.com/index.php?title=SetActorTiltAngle) | jip-ln | no row |
| `SetActorValue`, page wanted, [named here](https://geckwiki.com/index.php?title=SetBaseActorValue) | vanilla | row |
| [`SetActorValueAlt`](https://geckwiki.com/index.php?title=SetActorValueAlt) | johnnyguitar | no row |
| [`SetActorVelocity`](https://geckwiki.com/index.php?title=SetActorVelocity) | jip-ln, butcherpete-fose | no row |
| [`SetActorVoiceType`](https://geckwiki.com/index.php?title=SetActorVoiceType) | jip-ln | no row |
| [`SetAlertNS`](https://geckwiki.com/index.php?title=SetAlertNS) | itr-nvse | no row |
| `SetAlly`, page wanted, [named here](https://geckwiki.com/index.php?title=SetEnemyTemp) | vanilla | row |
| [`SetAllyTemp`](https://geckwiki.com/index.php?title=SetAllyTemp) | showoff | no row |
| [`SetBaseActorValue`](https://geckwiki.com/index.php?title=SetBaseActorValue) | ewmb | no row |
| [`SetBaseFactionRank`](https://geckwiki.com/index.php?title=SetBaseFactionRank) | jip-ln | no row |
| [`SetBaseKarma`](https://geckwiki.com/index.php?title=SetBaseKarma) | jip-ln | no row |
| [`SetBodyPartData`](https://geckwiki.com/index.php?title=SetBodyPartData) | jip-ln | no row |
| [`SetBodyPartDataRagdoll`](https://geckwiki.com/index.php?title=SetBodyPartDataRagdoll) | jip-ln | no row |
| [`SetBodyPartDataSkeleton`](https://geckwiki.com/index.php?title=SetBodyPartDataSkeleton) | jip-ln | no row |
| [`SetBodyPartFlag`](https://geckwiki.com/index.php?title=SetBodyPartFlag) | jip-ln | no row |
| [`SetBodyPartName`](https://geckwiki.com/index.php?title=SetBodyPartName) | jip-ln | no row |
| [`SetBodyPartReplacementModel`](https://geckwiki.com/index.php?title=SetBodyPartReplacementModel) | jip-ln | no row |
| [`SetBodyPartTraitForm`](https://geckwiki.com/index.php?title=SetBodyPartTraitForm) | jip-ln | no row |
| [`SetBodyPartTraitNumeric`](https://geckwiki.com/index.php?title=SetBodyPartTraitNumeric) | jip-ln | no row |
| [`SetCasinoBan`](https://geckwiki.com/index.php?title=SetCasinoBan) | itr-nvse | no row |
| [`SetChallengeFlags`](https://geckwiki.com/index.php?title=SetChallengeFlags) | jip-ln | no row |
| [`SetChallengeForm1`](https://geckwiki.com/index.php?title=SetChallengeForm1) | jip-ln | no row |
| [`SetChallengeForm2`](https://geckwiki.com/index.php?title=SetChallengeForm2) | jip-ln | no row |
| [`SetChallengeInterval`](https://geckwiki.com/index.php?title=SetChallengeInterval) | jip-ln | no row |
| [`SetChallengeThreshold`](https://geckwiki.com/index.php?title=SetChallengeThreshold) | jip-ln | no row |
| [`SetChallengeValue1`](https://geckwiki.com/index.php?title=SetChallengeValue1) | jip-ln | no row |
| [`SetChallengeValue2`](https://geckwiki.com/index.php?title=SetChallengeValue2) | jip-ln | no row |
| [`SetChallengeValue3`](https://geckwiki.com/index.php?title=SetChallengeValue3) | jip-ln | no row |
| [`SetClassFlag`](https://geckwiki.com/index.php?title=SetClassFlag) | jip-ln | no row |
| [`SetClassTraitNumeric`](https://geckwiki.com/index.php?title=SetClassTraitNumeric) | jip-ln | no row |
| [`SetCombatDisabled`](https://geckwiki.com/index.php?title=SetCombatDisabled) | jip-ln | no row |
| `SetCombatStyle`, page wanted, [named here](https://geckwiki.com/index.php?title=GetCombatStyle) | vanilla | row |
| [`SetCombatStyleFlag`](https://geckwiki.com/index.php?title=SetCombatStyleFlag) | jip-ln | no row |
| [`SetCombatStyleTraitNumeric`](https://geckwiki.com/index.php?title=SetCombatStyleTraitNumeric) | jip-ln | no row |
| [`SetCreatureBaseScale`](https://geckwiki.com/index.php?title=SetCreatureBaseScale) | showoff | no row |
| [`SetCreatureCombatSkill`](https://geckwiki.com/index.php?title=SetCreatureCombatSkill) | itr-nvse | no row |
| [`SetCreatureDamage`](https://geckwiki.com/index.php?title=SetCreatureDamage) | jip-ln | no row |
| [`SetCreatureFootWeight`](https://geckwiki.com/index.php?title=SetCreatureFootWeight) | showoff | no row |
| [`SetCreatureReach`](https://geckwiki.com/index.php?title=SetCreatureReach) | showoff | no row |
| [`SetCreatureSoundsTemplate`](https://geckwiki.com/index.php?title=SetCreatureSoundsTemplate) | jip-ln | no row |
| [`SetCreatureTurningSpeed`](https://geckwiki.com/index.php?title=SetCreatureTurningSpeed) | showoff | no row |
| [`SetCRESkeletonModel`](https://geckwiki.com/index.php?title=SetCRESkeletonModel) | jip-ln, command-extender | no row |
| `SetCriticalStage`, page wanted, [named here](https://geckwiki.com/index.php?title=AttachAshPileEx) | vanilla | row |
| [`SetCurrentAmmoRounds`](https://geckwiki.com/index.php?title=SetCurrentAmmoRounds) | jip-ln | no row |
| [`SetDeathItem`](https://geckwiki.com/index.php?title=SetDeathItem) | jip-ln | no row |
| `SetEnemy`, page wanted, [named here](https://geckwiki.com/index.php?title=SetEnemyTemp) | vanilla | row |
| [`SetEnemyTemp`](https://geckwiki.com/index.php?title=SetEnemyTemp) | showoff | no row |
| [`SetEquippedData`](https://geckwiki.com/index.php?title=SetEquippedData) | jip-ln | no row |
| [`SetExcludedCombatActions`](https://geckwiki.com/index.php?title=SetExcludedCombatActions) | jip-ln | no row |
| [`SetEyes`](https://geckwiki.com/index.php?title=SetEyes) | xnvse, fose | no row |
| [`SetFactionFlags`](https://geckwiki.com/index.php?title=SetFactionFlags) | johnnyguitar | no row |
| [`SetFactionReputationType`](https://geckwiki.com/index.php?title=SetFactionReputationType) | jip-ln | no row |
| [`SetFallDamageMult`](https://geckwiki.com/index.php?title=SetFallDamageMult) | itr-nvse | no row |
| [`SetFullNameAlt`](https://geckwiki.com/index.php?title=SetFullNameAlt) | jip-ln | no row |
| [`SetHair`](https://geckwiki.com/index.php?title=SetHair) | xnvse, fose | no row |
| [`SetHairColor`](https://geckwiki.com/index.php?title=SetHairColor) | xnvse | no row |
| [`SetHairColorAlt`](https://geckwiki.com/index.php?title=SetHairColorAlt) | itr-nvse | no row |
| [`SetHairLength`](https://geckwiki.com/index.php?title=SetHairLength) | xnvse, fose | no row |
| [`SetImpactMaterialType`](https://geckwiki.com/index.php?title=SetImpactMaterialType) | jip-ln | no row |
| [`SetIsPCAMurderer`](https://geckwiki.com/index.php?title=SetIsPCAMurderer) | showoff | no row |
| `SetLevel`, page wanted, [named here](https://www.nexusmods.com/newvegas/mods/58277) | vanilla | row |
| [`SetLevelUpMenuCurrentPage`](https://geckwiki.com/index.php?title=SetLevelUpMenuCurrentPage) | showoff | no row |
| [`SetNoWeaponSearch`](https://geckwiki.com/index.php?title=SetNoWeaponSearch) | itr-nvse | no row |
| [`SetNPCSkeletonModel`](https://geckwiki.com/index.php?title=SetNPCSkeletonModel) | jip-ln, command-extender | no row |
| [`SetNthPackage`](https://geckwiki.com/index.php?title=SetNthPackage) | xnvse | no row |
| [`SetNthPerkEntryForm`](https://geckwiki.com/index.php?title=SetNthPerkEntryForm) | jip-ln, command-extender | no row |
| [`SetNthPerkEntryFunction`](https://geckwiki.com/index.php?title=SetNthPerkEntryFunction) | jip-ln, command-extender | no row |
| [`SetNthPerkEntryString`](https://geckwiki.com/index.php?title=SetNthPerkEntryString) | jip-ln, command-extender | no row |
| [`SetNthPerkEntryValue1`](https://geckwiki.com/index.php?title=SetNthPerkEntryValue1) | jip-ln, command-extender | no row |
| [`SetNthPerkEntryValue2`](https://geckwiki.com/index.php?title=SetNthPerkEntryValue2) | jip-ln, command-extender | no row |
| [`SetOnAnimActionEventHandler`](https://geckwiki.com/index.php?title=SetOnAnimActionEventHandler) | jip-ln | no row |
| [`SetOnCrippledLimbEventHandler`](https://geckwiki.com/index.php?title=SetOnCrippledLimbEventHandler) | jip-ln | no row |
| [`SetOnFireWeaponEventHandler`](https://geckwiki.com/index.php?title=SetOnFireWeaponEventHandler) | jip-ln | no row |
| [`SetOnHealthDamageEventHandler`](https://geckwiki.com/index.php?title=SetOnHealthDamageEventHandler) | jip-ln | no row |
| [`SetOnPlayGroupEventHandler`](https://geckwiki.com/index.php?title=SetOnPlayGroupEventHandler) | jip-ln | no row |
| [`SetOnRagdollEventHandler`](https://geckwiki.com/index.php?title=SetOnRagdollEventHandler) | jip-ln | no row |
| [`SetOnReloadWeaponEventHandler`](https://geckwiki.com/index.php?title=SetOnReloadWeaponEventHandler) | jip-ln | no row |
| [`SetOwningFactionRequiredRank`](https://geckwiki.com/index.php?title=SetOwningFactionRequiredRank) | xnvse | no row |
| [`SetPackageFlag`](https://geckwiki.com/index.php?title=SetPackageFlag) | jip-ln | no row |
| [`SetPackageLocationRadius`](https://geckwiki.com/index.php?title=SetPackageLocationRadius) | xnvse | no row |
| [`SetPackageLocationReference`](https://geckwiki.com/index.php?title=SetPackageLocationReference) | xnvse | no row |
| [`SetPackageTargetDistance`](https://geckwiki.com/index.php?title=SetPackageTargetDistance) | xnvse | no row |
| [`SetPackageTargetReference`](https://geckwiki.com/index.php?title=SetPackageTargetReference) | xnvse | no row |
| `SetPCCanUsePowerArmor`, page wanted, [named here](https://geckwiki.com/index.php?title=GetPCCanUsePowerArmor) | vanilla | row |
| [`SetPCHasSleepWaitOverride`](https://geckwiki.com/index.php?title=SetPCHasSleepWaitOverride) | showoff | no row |
| [`SetPerkFlag`](https://geckwiki.com/index.php?title=SetPerkFlag) | jip-ln | no row |
| [`SetPerkLevel`](https://geckwiki.com/index.php?title=SetPerkLevel) | jip-ln, command-extender | no row |
| [`SetPerkRank`](https://geckwiki.com/index.php?title=SetPerkRank) | jip-ln, command-extender | no row |
| [`SetPlayerCanPickpocketEquippedItems`](https://geckwiki.com/index.php?title=SetPlayerCanPickpocketEquippedItems) | showoff | no row |
| [`SetPlayerCurrentAmmoRounds`](https://geckwiki.com/index.php?title=SetPlayerCurrentAmmoRounds) | xnvse, command-extender | no row |
| [`SetPlayerMovementFlags`](https://geckwiki.com/index.php?title=SetPlayerMovementFlags) | johnnyguitar | no row |
| `SetPlayerTeammate`, page wanted, [named here](https://geckwiki.com/index.php?title=ToggleTeammateKillable) | vanilla | row |
| [`SetPreventWeaponSwitch`](https://geckwiki.com/index.php?title=SetPreventWeaponSwitch) | itr-nvse | no row |
| [`SetRace`](https://geckwiki.com/index.php?title=SetRace) | jip-ln | no row |
| [`SetRaceAlt`](https://geckwiki.com/index.php?title=SetRaceAlt) | itr-nvse | no row |
| `SetRestrained`, page wanted, [named here](https://geckwiki.com/index.php?title=SetCombatDisabled) | vanilla | row |
| [`SetServiceFlag`](https://geckwiki.com/index.php?title=SetServiceFlag) | jip-ln | no row |
| `SetSPECIALPoints`, page wanted, [named here](https://www.nexusmods.com/newvegas/mods/66347) | vanilla | row |
| [`SetSpeedMult`](https://geckwiki.com/index.php?title=SetSpeedMult) | jip-ln, command-extender | no row |
| `SetVatsTarget`, page wanted, [named here](https://geckwiki.com/index.php?title=GetVATSTargets) | vanilla | row |
| [`SetVATSTargetable`](https://geckwiki.com/index.php?title=SetVATSTargetable) | jip-ln | no row |
| [`SetWeaponOut`](https://geckwiki.com/index.php?title=SetWeaponOut) | jip-ln, command-extender | no row |
| [`SetWeaponVATSTraitNumeric`](https://geckwiki.com/index.php?title=SetWeaponVATSTraitNumeric) | johnnyguitar | no row |
| [`SetWheelDisabled`](https://geckwiki.com/index.php?title=SetWheelDisabled) | jip-ln | no row |
| [`SetYieldTimer`](https://geckwiki.com/index.php?title=SetYieldTimer) | johnnyguitar | no row |
| [`ShowBarberMenuEx`](https://geckwiki.com/index.php?title=ShowBarberMenuEx) | johnnyguitar | no row |
| [`ShowPerkMenu`](https://geckwiki.com/index.php?title=ShowPerkMenu) | showoff | no row |
| [`ShowSkillMenu`](https://geckwiki.com/index.php?title=ShowSkillMenu) | showoff | no row |
| `StopCombat`, page wanted, [named here](https://geckwiki.com/index.php?title=SetCombatDisabled) | vanilla | row |
| `StopCombatAlarmOnActor`, page wanted, [named here](https://geckwiki.com/index.php?title=Scripting_for_Beginners) | vanilla | row |
| [`StopIdle`](https://geckwiki.com/index.php?title=StopIdle) | jip-ln, command-extender | no row |
| [`StopVATSCam`](https://geckwiki.com/index.php?title=StopVATSCam) | johnnyguitar | no row |
| [`TestEquippedSlots`](https://geckwiki.com/index.php?title=TestEquippedSlots) | jip-ln | no row |
| [`ToggleCreatureModel`](https://geckwiki.com/index.php?title=ToggleCreatureModel) | jip-ln, command-extender | no row |
| [`ToggleNoGunWobble`](https://geckwiki.com/index.php?title=ToggleNoGunWobble) | jip-ln | no row |
| [`ToggleNoHealthReset`](https://geckwiki.com/index.php?title=ToggleNoHealthReset) | jip-ln | no row |
| [`ToggleTeammateKillable`](https://geckwiki.com/index.php?title=ToggleTeammateKillable) | jip-ln | no row |
| [`TravelToRef`](https://geckwiki.com/index.php?title=TravelToRef) | jip-ln | no row |
| [`Turn`](https://geckwiki.com/index.php?title=Turn) | jip-ln, command-extender | no row |
| [`UnequipItems`](https://geckwiki.com/index.php?title=UnequipItems) | showoff | no row |
| [`UnforceAV`](https://geckwiki.com/index.php?title=UnforceAV) | johnnyguitar | no row |
| [`UnsetAV`](https://geckwiki.com/index.php?title=UnsetAV) | johnnyguitar | no row |
| [`Update3D`](https://geckwiki.com/index.php?title=Update3D) | xnvse, command-extender | no row |
| [`Update3DAlt`](https://geckwiki.com/index.php?title=Update3DAlt) | johnnyguitar | no row |
| [`UpdatePlayer3D`](https://geckwiki.com/index.php?title=UpdatePlayer3D) | jip-ln | no row |
| [`UseAidItem`](https://geckwiki.com/index.php?title=UseAidItem) | itr-nvse | no row |

## 9. References, cells, worldspaces, movement

| Function | Origins | State |
| --- | --- | --- |
| `Activate`, page wanted, [named here](https://geckwiki.com/index.php?title=GetMineArmed) | vanilla | row |
| [`AddNavmeshObstacle`](https://geckwiki.com/index.php?title=AddNavmeshObstacle) | johnnyguitar | no row |
| [`AddPrimitive`](https://geckwiki.com/index.php?title=AddPrimitive) | jip-ln | no row |
| [`AddRefMapMarker`](https://geckwiki.com/index.php?title=AddRefMapMarker) | jip-ln | no row |
| [`AttachExtraCamera`](https://geckwiki.com/index.php?title=AttachExtraCamera) | jip-ln | no row |
| [`AttachFormModel`](https://geckwiki.com/index.php?title=AttachFormModel) | jip-pp-ln | no row |
| [`AttachLine`](https://geckwiki.com/index.php?title=AttachLine) | jip-ln | no row |
| [`AttachModel`](https://geckwiki.com/index.php?title=AttachModel) | jip-ln, jip-pp-ln | no row |
| [`AttachUIComponent`](https://geckwiki.com/index.php?title=AttachUIComponent) | jip-ln | no row |
| [`AttachUIXML`](https://geckwiki.com/index.php?title=AttachUIXML) | jip-ln | no row |
| [`ClampToGround`](https://geckwiki.com/index.php?title=ClampToGround) | jip-pp-ln | no row |
| `ClearDestruction`, page wanted, [named here](https://geckwiki.com/index.php?title=RemoveDestructionStage) | vanilla | row |
| [`ClearRefStamps`](https://geckwiki.com/index.php?title=ClearRefStamps) | vheyes-nvse | no row |
| [`ClearRuntimeNodes`](https://geckwiki.com/index.php?title=ClearRuntimeNodes) | jip-pp-ln | no row |
| [`CompareNames`](https://geckwiki.com/index.php?title=CompareNames) | xnvse, fose | no row |
| [`Con_SetVel`](https://geckwiki.com/index.php?title=Con_SetVel) | xnvse, fose | no row |
| [`CopyRuntimeNodes`](https://geckwiki.com/index.php?title=CopyRuntimeNodes) | jip-pp-ln | no row |
| [`DeferRefUpdate3D`](https://geckwiki.com/index.php?title=DeferRefUpdate3D) | vheyes-nvse | no row |
| [`DetachRef3D`](https://geckwiki.com/index.php?title=DetachRef3D) | vheyes-nvse | no row |
| `Disable`, page wanted, [named here](https://geckwiki.com/index.php?title=DisableAlt) | vanilla | body |
| `DisableNavmesh`, page wanted, [named here](https://geckwiki.com/index.php?title=DisableNavMeshAlt) | vanilla | row |
| [`Duplicate`](https://geckwiki.com/index.php?title=Duplicate_(command)) | itr-nvse | no row |
| [`EditorIDToFormID`](https://geckwiki.com/index.php?title=EditorIDToFormID) | johnnyguitar, command-extender | no row |
| `Enable`, page wanted, [named here](https://geckwiki.com/index.php?title=EnableAlt) | vanilla | body |
| `EnableFastTravel`, page wanted, [named here](https://geckwiki.com/index.php?title=GetPCHasScriptedFastTravelOverride) | vanilla | row |
| `EnableNavmesh`, page wanted, [named here](https://geckwiki.com/index.php?title=EnableNavMeshAlt) | vanilla | row |
| `EnterTrigger`, page wanted, [named here](https://geckwiki.com/index.php?title=OnTriggerEnter) | vanilla | row |
| `Exists`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`Get3DDistanceBetweenNiNodes`](https://geckwiki.com/index.php?title=Get3DDistanceBetweenNiNodes) | johnnyguitar | no row |
| [`Get3DDistanceFromHitToNiNode`](https://geckwiki.com/index.php?title=Get3DDistanceFromHitToNiNode) | johnnyguitar | no row |
| [`Get3DDistanceToNiNode`](https://geckwiki.com/index.php?title=Get3DDistanceToNiNode) | johnnyguitar | no row |
| [`GetAcousticSpace`](https://geckwiki.com/index.php?title=GetAcousticSpace) | johnnyguitar | no row |
| `GetAngle`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetAngleEx`](https://geckwiki.com/index.php?title=GetAngleEx) | jip-ln | no row |
| [`GetAngularVelocity`](https://geckwiki.com/index.php?title=GetAngularVelocity) | jip-ln | no row |
| [`GetAngularVelocityAlt`](https://geckwiki.com/index.php?title=GetAngularVelocityAlt) | jip-ln | no row |
| [`GetAnimSequenceFrequency`](https://geckwiki.com/index.php?title=GetAnimSequenceFrequency) | jip-ln | no row |
| [`GetBaseScale`](https://geckwiki.com/index.php?title=GetBaseScale) | johnnyguitar | no row |
| [`GetBestCoverFromThreat`](https://geckwiki.com/index.php?title=GetBestCoverFromThreat) | itr-nvse | no row |
| [`GetBlockTextureSet`](https://geckwiki.com/index.php?title=GetBlockTextureSet) | jip-ln | no row |
| [`GetBufferedCells`](https://geckwiki.com/index.php?title=GetBufferedCells) | jip-ln | no row |
| [`GetCellBuffered`](https://geckwiki.com/index.php?title=GetCellBuffered) | jip-ln | no row |
| [`GetCellClimate`](https://geckwiki.com/index.php?title=GetCellClimate) | jip-ln | body |
| [`GetCellCoords`](https://geckwiki.com/index.php?title=GetCellCoords) | jip-ln | no row |
| [`GetCellEncounterZone`](https://geckwiki.com/index.php?title=GetCellEncounterZone) | showoff | no row |
| [`GetCellFlag`](https://geckwiki.com/index.php?title=GetCellFlag) | jip-ln, command-extender | body |
| [`GetCellImageSpace`](https://geckwiki.com/index.php?title=GetCellImageSpace) | jip-ln, butcherpete-fose | no row |
| [`GetCellLightingTemplate`](https://geckwiki.com/index.php?title=GetCellLightingTemplate) | jip-ln | body |
| [`GetCellNoiseTexture`](https://geckwiki.com/index.php?title=GetCellNoiseTexture) | jip-ln | no row |
| [`GetCellNorthRotation`](https://geckwiki.com/index.php?title=GetCellNorthRotation) | jip-ln | no row |
| [`GetCellRegions`](https://geckwiki.com/index.php?title=GetCellRegions) | hnvse | no row |
| [`GetCellWaterForm`](https://geckwiki.com/index.php?title=GetCellWaterForm) | jip-ln | no row |
| [`GetCellWaterHeight`](https://geckwiki.com/index.php?title=GetCellWaterHeight) | jip-ln | no row |
| [`GetChildBlocks`](https://geckwiki.com/index.php?title=GetChildBlocks) | jip-ln | no row |
| [`GetCollisionObjLayerType`](https://geckwiki.com/index.php?title=GetCollisionObjLayerType) | jip-ln | no row |
| [`GetCollisionObjProperty`](https://geckwiki.com/index.php?title=GetCollisionObjProperty) | jip-ln, butcherpete-fose | no row |
| [`GetContactRefs`](https://geckwiki.com/index.php?title=GetContactRefs) | jip-ln | no row |
| [`GetCoverPointsInRadius`](https://geckwiki.com/index.php?title=GetCoverPointsInRadius) | itr-nvse | no row |
| [`GetCrosshairRefEx`](https://geckwiki.com/index.php?title=GetCrosshairRefEx) | jip-ln, butcherpete-fose | no row |
| `GetDisabled`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetDistance`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | body |
| [`GetDistanceToGround`](https://geckwiki.com/index.php?title=GetDistanceToGround) | itr-nvse | no row |
| [`GetDistanceToTerrain`](https://geckwiki.com/index.php?title=GetDistanceToTerrain) | itr-nvse | no row |
| [`GetEditorID`](https://geckwiki.com/index.php?title=GetEditorID) | johnnyguitar | row |
| [`GetEditorPosition`](https://geckwiki.com/index.php?title=GetEditorPosition) | jip-ln | no row |
| [`GetEnableChildren`](https://geckwiki.com/index.php?title=GetEnableChildren) | jip-ln | no row |
| [`GetEnemyHealthTarget`](https://geckwiki.com/index.php?title=GetEnemyHealthTarget) | jip-ln | no row |
| [`GetExteriorCell`](https://geckwiki.com/index.php?title=GetExteriorCell) | jip-ln | no row |
| [`GetFirstRefInCell`](https://geckwiki.com/index.php?title=GetFirstRefInCell) | xnvse, fose | row |
| [`GetFormFlag`](https://geckwiki.com/index.php?title=GetFormFlag) | jip-ln, butcherpete-fose | no row |
| [`GetFormIDString`](https://geckwiki.com/index.php?title=GetFormIDString) | xnvse | row |
| [`GetFormRefs`](https://geckwiki.com/index.php?title=GetFormRefs) | jip-ln | no row |
| `GetFurnitureMarkerID`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetHasContact`](https://geckwiki.com/index.php?title=GetHasContact) | jip-ln | no row |
| [`GetHasContactBase`](https://geckwiki.com/index.php?title=GetHasContactBase) | jip-ln | no row |
| [`GetHasContactType`](https://geckwiki.com/index.php?title=GetHasContactType) | jip-ln | no row |
| [`GetHasPhantom`](https://geckwiki.com/index.php?title=GetHasPhantom) | jip-ln | no row |
| `GetHeadingAngle`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetHeadingAngleX`](https://geckwiki.com/index.php?title=GetHeadingAngleX) | xnvse | no row |
| `GetInCell`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetInCellParam`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetInGridInCell`](https://geckwiki.com/index.php?title=GetInGridInCell) | xnvse | no row |
| `GetInSameCell`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetInteractionDisabled`](https://geckwiki.com/index.php?title=GetInteractionDisabled) | jip-ln | no row |
| [`GetInteractionDisabledType`](https://geckwiki.com/index.php?title=GetInteractionDisabledType) | jip-ln | no row |
| `GetInWorldspace`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetInZone`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetIsID`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetIsImmobile`](https://geckwiki.com/index.php?title=GetIsImmobile) | jip-ln | no row |
| [`GetIsItem`](https://geckwiki.com/index.php?title=GetIsItem) | jip-ln | no row |
| `GetIsReference`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetLinearVelocity`](https://geckwiki.com/index.php?title=GetLinearVelocity) | johnnyguitar | no row |
| [`GetLinearVelocityAlt`](https://geckwiki.com/index.php?title=GetLinearVelocityAlt) | jip-ln | no row |
| `GetLineOfSight`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetLinkedChildren`](https://geckwiki.com/index.php?title=GetLinkedChildren) | jip-ln | no row |
| `GetLinkedRef`, page wanted, [named here](https://geckwiki.com/index.php?title=GetLinkedChildren) | vanilla | row |
| [`GetLocationName`](https://geckwiki.com/index.php?title=GetLocationName) | johnnyguitar | no row |
| [`GetMapMarkerHidden`](https://geckwiki.com/index.php?title=GetMapMarkerHidden) | jip-ln | no row |
| [`GetMapMarkerName`](https://geckwiki.com/index.php?title=GetMapMarkerName) | jip-ln | no row |
| [`GetMapMarkerRep`](https://geckwiki.com/index.php?title=GetMapMarkerRep) | jip-ln | no row |
| [`GetMapMarkerTravel`](https://geckwiki.com/index.php?title=GetMapMarkerTravel) | jip-ln | no row |
| [`GetMapMarkerType`](https://geckwiki.com/index.php?title=GetMapMarkerType) | jip-ln | no row |
| `GetMapMarkerVisible`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetMaterialPropertyValue`](https://geckwiki.com/index.php?title=GetMaterialPropertyValue) | jip-ln, jip-pp-ln | no row |
| [`GetNameOfClass`](https://geckwiki.com/index.php?title=GetNameOfClass) | xnvse | no row |
| [`GetNearestNavMeshTriangle`](https://geckwiki.com/index.php?title=GetNearestNavMeshTriangle) | johnnyguitar | no row |
| [`GetNiBound`](https://geckwiki.com/index.php?title=GetNiBound) | johnnyguitar | no row |
| [`GetNifBlockFlag`](https://geckwiki.com/index.php?title=GetNifBlockFlag) | jip-ln, butcherpete-fose, jip-pp-ln | no row |
| [`GetNifBlockNumVerticles`](https://geckwiki.com/index.php?title=GetNifBlockNumVerticles) | sup | no row |
| [`GetNifBlockParentNodes`](https://geckwiki.com/index.php?title=GetNifBlockParentNodes) | jip-ln | no row |
| [`GetNifBlockRotation`](https://geckwiki.com/index.php?title=GetNifBlockRotation) | jip-ln, jip-pp-ln | no row |
| [`GetNifBlockRotationAlt`](https://geckwiki.com/index.php?title=GetNifBlockRotationAlt) | jip-ln, jip-pp-ln | no row |
| [`GetNifBlockScale`](https://geckwiki.com/index.php?title=GetNifBlockScale) | jip-ln, butcherpete-fose, jip-pp-ln | no row |
| [`GetNifBlockTranslation`](https://geckwiki.com/index.php?title=GetNifBlockTranslation) | jip-ln, jip-pp-ln | no row |
| [`GetNifBlockTranslationAlt`](https://geckwiki.com/index.php?title=GetNifBlockTranslationAlt) | jip-ln, jip-pp-ln | no row |
| [`GetNiLODLevel`](https://geckwiki.com/index.php?title=GetNiLODLevel) | johnnyguitar | no row |
| [`GetNiPSysModifierValue`](https://geckwiki.com/index.php?title=GetNiPSysModifierValue) | johnnyguitar | no row |
| [`GetNumRefs`](https://geckwiki.com/index.php?title=GetNumRefs) | xnvse, fose | row |
| [`GetNumRefsInCell`](https://geckwiki.com/index.php?title=GetNumRefsInCell) | xnvse, fose | row |
| [`GetObjectDimensions`](https://geckwiki.com/index.php?title=GetObjectDimensions) | jip-ln | no row |
| [`GetObjectVelocity`](https://geckwiki.com/index.php?title=GetObjectVelocity) | jip-ln | no row |
| [`GetOnContactWatch`](https://geckwiki.com/index.php?title=GetOnContactWatch) | itr-nvse | no row |
| `GetOwnerLastTarget`, page wanted, [named here](https://geckwiki.com/index.php?title=OnHit) | vanilla | row |
| [`GetOwnerOfCell`](https://geckwiki.com/index.php?title=GetOwnerOfCell) | jip-ln | no row |
| [`GetP2PRayCastRange`](https://geckwiki.com/index.php?title=GetP2PRayCastRange) | jip-ln | no row |
| [`GetParentCell`](https://geckwiki.com/index.php?title=GetParentCell) | xnvse, fose | row |
| [`GetParentCellOwner`](https://geckwiki.com/index.php?title=GetParentCellOwner) | xnvse, fose | no row |
| `GetParentRef`, page wanted, [named here](https://geckwiki.com/index.php?title=SetEnableParent) | vanilla | row |
| [`GetParentWorldspace`](https://geckwiki.com/index.php?title=GetParentWorldspace) | xnvse, fose | row |
| [`GetParticleEmitterSpawnRate`](https://geckwiki.com/index.php?title=GetParticleEmitterSpawnRate) | johnnyguitar | no row |
| [`GetPathLength`](https://geckwiki.com/index.php?title=GetPathLength) | itr-nvse | no row |
| [`GetPCMovedCell`](https://geckwiki.com/index.php?title=GetPCMovedCell) | jip-ln | no row |
| [`GetPlayerPerks`](https://geckwiki.com/index.php?title=GetPlayerPerks) | jip-ln | no row |
| [`GetPlayerRegions`](https://geckwiki.com/index.php?title=GetPlayerRegions) | jip-ln | no row |
| [`GetPointInNavMesh`](https://geckwiki.com/index.php?title=GetPointInNavMesh) | johnnyguitar | no row |
| [`GetPointRayCastPos`](https://geckwiki.com/index.php?title=GetPointRayCastPos) | jip-ln | no row |
| `GetPos`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetPosEx`](https://geckwiki.com/index.php?title=GetPosEx) | jip-ln | no row |
| [`GetPrimitiveBound`](https://geckwiki.com/index.php?title=GetPrimitiveBound) | jip-ln | no row |
| [`GetRaceFlag`](https://geckwiki.com/index.php?title=GetRaceFlag) | johnnyguitar | no row |
| [`GetRadiationExtraData`](https://geckwiki.com/index.php?title=GetRadiationExtraData) | showoff | no row |
| [`GetRawFormIDString`](https://geckwiki.com/index.php?title=GetRawFormIDString) | xnvse | no row |
| [`GetRayCastMaterial`](https://geckwiki.com/index.php?title=GetRayCastMaterial) | jip-ln | no row |
| [`GetRayCastPos`](https://geckwiki.com/index.php?title=GetRayCastPos) | jip-ln | no row |
| [`GetRayCastRef`](https://geckwiki.com/index.php?title=GetRayCastRef) | jip-ln | no row |
| [`GetRefActivationPromptOverride`](https://geckwiki.com/index.php?title=GetRefActivationPromptOverride) | johnnyguitar | no row |
| [`GetRefCloneQueueCount`](https://geckwiki.com/index.php?title=GetRefCloneQueueCount) | vheyes-nvse | no row |
| [`GetRefEncounterZone`](https://geckwiki.com/index.php?title=GetRefEncounterZone) | johnnyguitar | no row |
| [`GetReferenceFlag`](https://geckwiki.com/index.php?title=GetReferenceFlag) | jip-ln | no row |
| [`GetRefExteriorDoor`](https://geckwiki.com/index.php?title=GetRefExteriorDoor) | itr-nvse | no row |
| [`GetRefExtraData`](https://geckwiki.com/index.php?title=GetRefExtraData) | jip-ln | no row |
| [`GetRefsSortedByDistance`](https://geckwiki.com/index.php?title=GetRefsSortedByDistance) | itr-nvse | no row |
| [`GetRefType`](https://geckwiki.com/index.php?title=GetRefType) | jip-ln | no row |
| [`GetRegionMapName`](https://geckwiki.com/index.php?title=GetRegionMapName) | johnnyguitar | no row |
| [`GetRigidBodyMass`](https://geckwiki.com/index.php?title=GetRigidBodyMass) | jip-ln | no row |
| `GetScale`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetSelfAlt`](https://geckwiki.com/index.php?title=GetSelfAlt) | xnvse | row |
| `GetStartingAngle`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetStartingPos`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetSwitchNodeIndex`](https://geckwiki.com/index.php?title=GetSwitchNodeIndex) | johnnyguitar | no row |
| [`GetTeleportCell`](https://geckwiki.com/index.php?title=GetTeleportCell) | xnvse, fose | row |
| [`GetTeleportDoor`](https://geckwiki.com/index.php?title=GetTeleportDoor) | jip-ln | no row |
| [`GetTerminalMenuItemFlags`](https://geckwiki.com/index.php?title=GetTerminalMenuItemFlags) | johnnyguitar | no row |
| [`GetWorldspaceClimate`](https://geckwiki.com/index.php?title=GetWorldspaceClimate) | jip-ln | body |
| [`GetWorldspaceEncounterZone`](https://geckwiki.com/index.php?title=GetWorldspaceEncounterZone) | johnnyguitar | no row |
| [`GetWorldspaceImagespace`](https://geckwiki.com/index.php?title=GetWorldspaceImagespace) | jip-ln | no row |
| [`GetWorldspaceNoiseTexture`](https://geckwiki.com/index.php?title=GetWorldspaceNoiseTexture) | jip-ln | no row |
| [`GetWorldspaceOffsetScale`](https://geckwiki.com/index.php?title=GetWorldspaceOffsetScale) | itr-nvse | no row |
| [`GetWorldspaceOffsetX`](https://geckwiki.com/index.php?title=GetWorldspaceOffsetX) | itr-nvse | no row |
| [`GetWorldspaceOffsetY`](https://geckwiki.com/index.php?title=GetWorldspaceOffsetY) | itr-nvse | no row |
| [`GetWorldspaceParentWorldspace`](https://geckwiki.com/index.php?title=GetWorldspaceParentWorldspace) | jip-ln | no row |
| [`GetWorldspacePersistentCell`](https://geckwiki.com/index.php?title=GetWorldspacePersistentCell) | jip-ln | no row |
| [`GetZone`](https://geckwiki.com/index.php?title=GetZone) | jip-ln | no row |
| [`GetZoneFlag`](https://geckwiki.com/index.php?title=GetZoneFlag) | jip-ln | no row |
| [`GetZoneLevel`](https://geckwiki.com/index.php?title=GetZoneLevel) | anhnvse | no row |
| [`GetZoneMatchLevel`](https://geckwiki.com/index.php?title=GetZoneMatchLevel) | anhnvse | no row |
| [`GetZoneMinLevel`](https://geckwiki.com/index.php?title=GetZoneMinLevel) | anhnvse | no row |
| [`GetZoneOwner`](https://geckwiki.com/index.php?title=GetZoneOwner) | anhnvse | no row |
| [`GetZoneRespawns`](https://geckwiki.com/index.php?title=GetZoneRespawns) | showoff | no row |
| `HasLoaded3D`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`HasPrimitive`](https://geckwiki.com/index.php?title=HasPrimitive) | jip-ln | no row |
| [`HasRuntimeNode`](https://geckwiki.com/index.php?title=HasRuntimeNode) | jip-pp-ln | no row |
| [`InsertNode`](https://geckwiki.com/index.php?title=InsertNode) | jip-ln, jip-pp-ln | no row |
| [`IsAnimPlayingEx`](https://geckwiki.com/index.php?title=IsAnimPlayingEx) | jip-ln | no row |
| [`IsCellExpired`](https://geckwiki.com/index.php?title=IsCellExpired) | johnnyguitar, command-extender | no row |
| [`IsCellVisited`](https://geckwiki.com/index.php?title=IsCellVisited) | johnnyguitar, command-extender | no row |
| `IsCurrentFurnitureObj`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsCurrentFurnitureRef`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`IsGrabbable`](https://geckwiki.com/index.php?title=IsGrabbable) | jip-ln | no row |
| `IsInInterior`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsInMyOwnedCell`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`IsMapMarker`](https://geckwiki.com/index.php?title=IsMapMarker) | jip-ln | no row |
| [`IsMobile`](https://geckwiki.com/index.php?title=IsMobile) | jip-ln | no row |
| `IsMoving`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`IsNifBlockInterpolated`](https://geckwiki.com/index.php?title=IsNifBlockInterpolated) | sup | no row |
| [`IsParentActivateOnly`](https://geckwiki.com/index.php?title=IsParentActivateOnly) | jip-ln | no row |
| `IsPlayerGrabbedRef`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsPlayerInRegion`, page wanted, [named here](https://geckwiki.com/index.php?title=GetPlayerRegions) | vanilla | row |
| `IsPlayerMovingIntoNewSpace`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`IsPointOnNavmesh`](https://geckwiki.com/index.php?title=IsPointOnNavmesh) | itr-nvse | no row |
| [`IsRefMidClone`](https://geckwiki.com/index.php?title=IsRefMidClone) | vheyes-nvse | no row |
| `IsTurning`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsWaterObject`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`LNGetName`](https://geckwiki.com/index.php?title=LNGetName) | jip-ln | no row |
| [`LNSetName`](https://geckwiki.com/index.php?title=LNSetName) | jip-ln | no row |
| `MarkForDelete`, page wanted, [named here](https://geckwiki.com/index.php?title=DisableAlt) | vanilla | row |
| [`ModelHasBlock`](https://geckwiki.com/index.php?title=ModelHasBlock) | jip-ln, jip-pp-ln | no row |
| `MoveTo`, page wanted, [named here](https://geckwiki.com/index.php?title=MoveToContainer) | vanilla | row |
| [`MoveToCell`](https://geckwiki.com/index.php?title=MoveToCell) | jip-ln, butcherpete-fose | no row |
| [`MoveToContainer`](https://geckwiki.com/index.php?title=MoveToContainer) | jip-ln | no row |
| [`MoveToEditorPosition`](https://geckwiki.com/index.php?title=MoveToEditorPosition) | jip-ln | no row |
| [`MoveToFadeDelay`](https://geckwiki.com/index.php?title=MoveToFadeDelay) | jip-ln | no row |
| [`MoveToGround`](https://geckwiki.com/index.php?title=MoveToGround) | itr-nvse | no row |
| `MoveToMarkerWithFade`, page wanted, [named here](https://geckwiki.com/index.php?title=MoveToCell) | vanilla | row |
| [`MoveToNode`](https://geckwiki.com/index.php?title=MoveToNode) | jip-ln | no row |
| [`MoveToReticle`](https://geckwiki.com/index.php?title=MoveToReticle) | jip-ln | no row |
| [`MoveToTerrain`](https://geckwiki.com/index.php?title=MoveToTerrain) | itr-nvse | no row |
| [`NifBlockGetVerticles`](https://geckwiki.com/index.php?title=NifBlockGetVerticles) | sup | no row |
| [`NifBlockInterpolateRotation`](https://geckwiki.com/index.php?title=NifBlockInterpolateRotation) | sup | no row |
| [`NifBlockInterpolateScale`](https://geckwiki.com/index.php?title=NifBlockInterpolateScale) | sup | no row |
| [`NifBlockInterpolateSetTrait`](https://geckwiki.com/index.php?title=NifBlockInterpolateSetTrait) | sup | no row |
| [`NifBlockInterpolateStop`](https://geckwiki.com/index.php?title=NifBlockInterpolateStop) | sup | no row |
| [`NifBlockInterpolateTranslation`](https://geckwiki.com/index.php?title=NifBlockInterpolateTranslation) | sup | no row |
| [`OnCellEnter`](https://geckwiki.com/index.php?title=OnCellEnter) | jip-ln | no row |
| [`OnCellExit`](https://geckwiki.com/index.php?title=OnCellExit) | jip-ln | no row |
| [`PlaceAtCell`](https://geckwiki.com/index.php?title=PlaceAtCell) | jip-ln | no row |
| `PlaceAtMe`, page wanted, [named here](https://geckwiki.com/index.php?title=PlaceAtCell) | vanilla | row |
| `PlaceAtReticle`, page wanted, [named here](https://geckwiki.com/index.php?title=PlaceAtReticleAlt) | vanilla | row |
| `PlayerInRegion`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`ProjectExtraCamera`](https://geckwiki.com/index.php?title=ProjectExtraCamera) | jip-ln | no row |
| `PushActorAway`, page wanted, [named here](https://geckwiki.com/index.php?title=GetIsRagdolled) | vanilla | row |
| [`PushObject`](https://geckwiki.com/index.php?title=PushObject) | jip-ln | no row |
| [`QueueRef3D`](https://geckwiki.com/index.php?title=QueueRef3D) | vheyes-nvse | no row |
| [`QueueRefClone`](https://geckwiki.com/index.php?title=QueueRefClone) | vheyes-nvse | no row |
| [`QueueRefCloneHard`](https://geckwiki.com/index.php?title=QueueRefCloneHard) | vheyes-nvse | no row |
| [`RefHasExtraData`](https://geckwiki.com/index.php?title=RefHasExtraData) | jip-ln | no row |
| [`RefHasMapMarker`](https://geckwiki.com/index.php?title=RefHasMapMarker) | jip-ln | no row |
| [`RemoveNavmeshobstacle`](https://geckwiki.com/index.php?title=RemoveNavmeshobstacle) | johnnyguitar | no row |
| [`RemoveNifBlock`](https://geckwiki.com/index.php?title=RemoveNifBlock) | jip-ln, jip-pp-ln | no row |
| [`RemoveRefMapMarker`](https://geckwiki.com/index.php?title=RemoveRefMapMarker) | jip-ln | no row |
| [`RemoveSUPOnInterpolateFinishEvent`](https://geckwiki.com/index.php?title=RemoveSUPOnInterpolateFinishEvent) | sup | no row |
| [`RenameNifBlock`](https://geckwiki.com/index.php?title=RenameNifBlock) | jip-ln | no row |
| `ResetInterior`, page wanted, [named here](https://geckwiki.com/index.php?title=OnReset) | vanilla | row |
| [`RotateAroundPoint`](https://geckwiki.com/index.php?title=RotateAroundPoint) | jip-ln | no row |
| [`SetAcousticSpace`](https://geckwiki.com/index.php?title=SetAcousticSpace) | johnnyguitar | no row |
| `SetAngle`, page wanted, [named here](https://geckwiki.com/index.php?title=FaceObject) | vanilla | row |
| [`SetAngleEx`](https://geckwiki.com/index.php?title=SetAngleEx) | jip-ln | no row |
| [`SetAngularVelocity`](https://geckwiki.com/index.php?title=SetAngularVelocity) | jip-ln | no row |
| [`SetAngularVelocityEx`](https://geckwiki.com/index.php?title=SetAngularVelocityEx) | jip-ln | no row |
| [`SetAnimSequenceFrequency`](https://geckwiki.com/index.php?title=SetAnimSequenceFrequency) | jip-ln | no row |
| [`SetBaseForm`](https://geckwiki.com/index.php?title=SetBaseForm) | jip-ln | no row |
| [`SetCellClimate`](https://geckwiki.com/index.php?title=SetCellClimate) | jip-ln | body |
| [`SetCellEncounterZone`](https://geckwiki.com/index.php?title=SetCellEncounterZone) | johnnyguitar | no row |
| [`SetCellFlag`](https://geckwiki.com/index.php?title=SetCellFlag) | jip-ln, command-extender | body |
| `SetCellFullName`, page wanted, [named here](https://geckwiki.com/index.php?title=LNSetName) | vanilla | row |
| `SetCellImageSpace`, page wanted, [named here](https://geckwiki.com/index.php?title=GetCellImageSpace) | vanilla | row |
| [`SetCellLightingTemplate`](https://geckwiki.com/index.php?title=SetCellLightingTemplate) | jip-ln | body |
| [`SetCellNoiseTexture`](https://geckwiki.com/index.php?title=SetCellNoiseTexture) | jip-ln | no row |
| `SetCellOwnership`, page wanted, [named here](https://geckwiki.com/index.php?title=GetOwnerOfCell) | vanilla | row |
| [`SetCellWaterForm`](https://geckwiki.com/index.php?title=SetCellWaterForm) | jip-ln | no row |
| [`SetCellWaterHeight`](https://geckwiki.com/index.php?title=SetCellWaterHeight) | jip-ln | no row |
| [`SetCollisionObjLayerType`](https://geckwiki.com/index.php?title=SetCollisionObjLayerType) | jip-ln | no row |
| [`SetCollisionObjProperty`](https://geckwiki.com/index.php?title=SetCollisionObjProperty) | jip-ln | no row |
| `SetDestroyed`, page wanted, [named here](https://geckwiki.com/index.php?title=SetInteractionDisabled) | vanilla | row |
| [`SetEditorID`](https://geckwiki.com/index.php?title=SetEditorID) | xnvse | no row |
| [`SetEyeMesh`](https://geckwiki.com/index.php?title=SetEyeMesh) | itr-nvse | no row |
| [`SetFacegenModelFlag`](https://geckwiki.com/index.php?title=SetFacegenModelFlag) | johnnyguitar | no row |
| [`SetFormFlag`](https://geckwiki.com/index.php?title=SetFormFlag) | jip-ln, butcherpete-fose | no row |
| [`SetInteractionDisabled`](https://geckwiki.com/index.php?title=SetInteractionDisabled) | jip-ln | no row |
| [`SetInteractionDisabledType`](https://geckwiki.com/index.php?title=SetInteractionDisabledType) | jip-ln | no row |
| `SetLastExtDoorActivated`, page wanted, [named here](https://geckwiki.com/index.php?title=GetPCLastExteriorDoor) | vanilla | row |
| [`SetLinearVelocity`](https://geckwiki.com/index.php?title=SetLinearVelocity) | jip-ln | no row |
| [`SetLinkedReference`](https://geckwiki.com/index.php?title=SetLinkedReference) | jip-ln | no row |
| [`SetMapMarkerHidden`](https://geckwiki.com/index.php?title=SetMapMarkerHidden) | jip-ln | no row |
| [`SetMapMarkerName`](https://geckwiki.com/index.php?title=SetMapMarkerName) | jip-ln | no row |
| [`SetMapMarkerRep`](https://geckwiki.com/index.php?title=SetMapMarkerRep) | jip-ln | no row |
| [`SetMapMarkerTravel`](https://geckwiki.com/index.php?title=SetMapMarkerTravel) | jip-ln | no row |
| [`SetMapMarkerType`](https://geckwiki.com/index.php?title=SetMapMarkerType) | jip-ln | no row |
| [`SetMapMarkerVisible`](https://geckwiki.com/index.php?title=SetMapMarkerVisible) | jip-ln | no row |
| [`SetMaterialPropertyValue`](https://geckwiki.com/index.php?title=SetMaterialPropertyValue) | jip-ln | no row |
| [`SetName`](https://geckwiki.com/index.php?title=SetName) | xnvse, fose | row |
| [`SetNifBlockFlag`](https://geckwiki.com/index.php?title=SetNifBlockFlag) | jip-ln, butcherpete-fose | no row |
| [`SetNifBlockRotation`](https://geckwiki.com/index.php?title=SetNifBlockRotation) | jip-ln, butcherpete-fose, jip-pp-ln | no row |
| [`SetNifBlockScale`](https://geckwiki.com/index.php?title=SetNifBlockScale) | jip-ln, butcherpete-fose, jip-pp-ln | no row |
| [`SetNifBlockTranslation`](https://geckwiki.com/index.php?title=SetNifBlockTranslation) | jip-ln, butcherpete-fose, jip-pp-ln | no row |
| [`SetNiLODLevel`](https://geckwiki.com/index.php?title=SetNiLODLevel) | johnnyguitar | no row |
| [`SetNiPSysModifierValue`](https://geckwiki.com/index.php?title=SetNiPSysModifierValue) | johnnyguitar | no row |
| [`SetOnContactWatch`](https://geckwiki.com/index.php?title=SetOnContactWatch) | itr-nvse | no row |
| [`SetOnCriticalHitEventHandler`](https://geckwiki.com/index.php?title=SetOnCriticalHitEventHandler) | jip-ln | no row |
| [`SetOnHitEventHandler`](https://geckwiki.com/index.php?title=SetOnHitEventHandler) | jip-ln | no row |
| `SetOpenState`, page wanted, [named here](https://geckwiki.com/index.php?title=GetOpenKey) | vanilla | row |
| `SetOwnership`, page wanted, [named here](https://geckwiki.com/index.php?title=GetOwner) | vanilla | row |
| [`SetParticleEmitterSpawnRate`](https://geckwiki.com/index.php?title=SetParticleEmitterSpawnRate) | johnnyguitar | no row |
| [`SetPersistent`](https://geckwiki.com/index.php?title=SetPersistent) | jip-ln | no row |
| `SetPos`, page wanted, [named here](https://geckwiki.com/index.php?title=SetPosEx) | vanilla | row |
| [`SetPosEx`](https://geckwiki.com/index.php?title=SetPosEx) | jip-ln | no row |
| [`SetPrimitiveBound`](https://geckwiki.com/index.php?title=SetPrimitiveBound) | jip-ln | no row |
| [`SetRaceFlag`](https://geckwiki.com/index.php?title=SetRaceFlag) | johnnyguitar | no row |
| [`SetRadiationExtraData`](https://geckwiki.com/index.php?title=SetRadiationExtraData) | showoff | no row |
| [`SetRefEncounterZone`](https://geckwiki.com/index.php?title=SetRefEncounterZone) | johnnyguitar | no row |
| [`SetReferenceFlag`](https://geckwiki.com/index.php?title=SetReferenceFlag) | jip-ln | no row |
| [`SetRefExtraData`](https://geckwiki.com/index.php?title=SetRefExtraData) | jip-ln | no row |
| [`SetRefName`](https://geckwiki.com/index.php?title=SetRefName) | jip-ln | no row |
| [`SetRefrModelPath`](https://geckwiki.com/index.php?title=SetRefrModelPath) | jip-ln | no row |
| [`SetRegionMapName`](https://geckwiki.com/index.php?title=SetRegionMapName) | johnnyguitar | no row |
| `SetScale`, page wanted, [named here](https://geckwiki.com/index.php?title=SetNPCHeight) | vanilla | row |
| [`SetSUPOnInterpolateFinishEvent`](https://geckwiki.com/index.php?title=SetSUPOnInterpolateFinishEvent) | sup | no row |
| [`SetSwitchNodeIndex`](https://geckwiki.com/index.php?title=SetSwitchNodeIndex) | johnnyguitar | no row |
| [`SetTerminalMenuItemFlags`](https://geckwiki.com/index.php?title=SetTerminalMenuItemFlags) | johnnyguitar | no row |
| [`SetVelEx`](https://geckwiki.com/index.php?title=SetVelEx) | johnnyguitar, command-extender | no row |
| [`SetWorldspaceClimate`](https://geckwiki.com/index.php?title=SetWorldspaceClimate) | jip-ln | body |
| [`SetWorldspaceEncounterZone`](https://geckwiki.com/index.php?title=SetWorldspaceEncounterZone) | johnnyguitar | no row |
| [`SetWorldspaceImagespace`](https://geckwiki.com/index.php?title=SetWorldspaceImagespace) | jip-ln | no row |
| [`SetWorldspaceMapBounds`](https://geckwiki.com/index.php?title=SetWorldspaceMapBounds) | hnvse | no row |
| [`SetWorldspaceNoiseTexture`](https://geckwiki.com/index.php?title=SetWorldspaceNoiseTexture) | jip-ln | no row |
| [`SetZoneFlag`](https://geckwiki.com/index.php?title=SetZoneFlag) | jip-ln | no row |
| [`SetZoneMinLevel`](https://geckwiki.com/index.php?title=SetZoneMinLevel) | anhnvse | no row |
| [`SetZoneOwner`](https://geckwiki.com/index.php?title=SetZoneOwner) | anhnvse | no row |
| `SetZoneRespawns`, page wanted, [named here](https://geckwiki.com/index.php?title=GetZoneRespawns) | vanilla | row |
| [`StampRef`](https://geckwiki.com/index.php?title=StampRef) | vheyes-nvse | no row |
| [`SynchronizePosition`](https://geckwiki.com/index.php?title=SynchronizePosition) | jip-ln | no row |
| [`ToggleObjectCollision`](https://geckwiki.com/index.php?title=ToggleObjectCollision) | jip-ln | no row |
| [`TogglePurgeOnUnload`](https://geckwiki.com/index.php?title=TogglePurgeOnUnload) | jip-ln | no row |
| `Unlock`, page wanted, [named here](https://geckwiki.com/index.php?title=Useful_Scripts) | vanilla | row |

## 10. Weapons, armour, ammunition, projectiles

| Function | Origins | State |
| --- | --- | --- |
| [`AddAmmoEffect`](https://geckwiki.com/index.php?title=AddAmmoEffect) | jip-ln | no row |
| [`AddDestructionStage`](https://geckwiki.com/index.php?title=AddDestructionStage) | jip-ln | no row |
| [`ApplyAmmoEffects`](https://geckwiki.com/index.php?title=ApplyAmmoEffects) | 1111 | no row |
| [`ApplyWeaponPoison`](https://geckwiki.com/index.php?title=ApplyWeaponPoison) | johnnyguitar | no row |
| [`AttachMod`](https://geckwiki.com/index.php?title=AttachMod) | ppnvse | no row |
| [`ClearArmorAltTexture`](https://geckwiki.com/index.php?title=ClearArmorAltTexture) | johnnyguitar | no row |
| [`ClearWeaponAltTexture`](https://geckwiki.com/index.php?title=ClearWeaponAltTexture) | johnnyguitar | no row |
| [`ClearWeaponEmissiveColor`](https://geckwiki.com/index.php?title=ClearWeaponEmissiveColor) | itr-nvse | no row |
| [`ClearWeaponScopeUIModel`](https://geckwiki.com/index.php?title=ClearWeaponScopeUIModel) | johnnyguitar | no row |
| [`DeleteWeapAdditionalVectorValue`](https://geckwiki.com/index.php?title=DeleteWeapAdditionalVectorValue) | 1111 | no row |
| [`EjectCasing`](https://geckwiki.com/index.php?title=EjectCasing) | johnnyguitar | no row |
| [`FindWeaponAmmo`](https://geckwiki.com/index.php?title=FindWeaponAmmo) | ppnvse | no row |
| `FireWeapon`, page wanted, [named here](https://geckwiki.com/index.php?title=ForceFireWeapon) | vanilla | row |
| [`GetActorTotalArmorDR`](https://geckwiki.com/index.php?title=GetActorTotalArmorDR) | 1111 | no row |
| [`GetActorTotalArmorDT`](https://geckwiki.com/index.php?title=GetActorTotalArmorDT) | 1111 | no row |
| [`GetAkimboWeaponsAlt`](https://geckwiki.com/index.php?title=GetAkimboWeaponsAlt) | ppnvse | no row |
| [`GetAllAttachedMods`](https://geckwiki.com/index.php?title=GetAllAttachedMods) | ppnvse | no row |
| [`GetAllSlotMods`](https://geckwiki.com/index.php?title=GetAllSlotMods) | ppnvse | no row |
| [`GetAltTexturesEx`](https://geckwiki.com/index.php?title=GetAltTexturesEx) | johnnyguitar | no row |
| [`GetAmmoCasing`](https://geckwiki.com/index.php?title=GetAmmoCasing) | xnvse | no row |
| [`GetAmmoConsumedPercent`](https://geckwiki.com/index.php?title=GetAmmoConsumedPercent) | xnvse | no row |
| [`GetAmmoEffectTraitNumeric`](https://geckwiki.com/index.php?title=GetAmmoEffectTraitNumeric) | jip-ln | no row |
| [`GetAmmoProjectile`](https://geckwiki.com/index.php?title=GetAmmoProjectile) | jip-ln | no row |
| [`GetAmmoTraitNumeric`](https://geckwiki.com/index.php?title=GetAmmoTraitNumeric) | jip-ln | no row |
| [`GetArmorAltTextures`](https://geckwiki.com/index.php?title=GetArmorAltTextures) | johnnyguitar | no row |
| [`GetArmorAR`](https://fose.silverlock.org/fose_command_doc.html) | fose | no row |
| [`GetArmorArmorRatingAlt`](https://geckwiki.com/index.php?title=GetArmorArmorRatingAlt) | anhnvse | no row |
| [`GetArmorAudioTemplate`](https://geckwiki.com/index.php?title=GetArmorAudioTemplate) | jip-ln | no row |
| [`GetArmorClass`](https://geckwiki.com/index.php?title=GetArmorClass) | jip-ln | no row |
| [`GetArmorDT`](https://geckwiki.com/index.php?title=GetArmorDT) | xnvse | row |
| `GetArmorRating`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetArmorRatingUpperBody`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetArmorRCT`](https://geckwiki.com/index.php?title=GetArmorRCT) | jip-ln | no row |
| [`GetAttachedMod`](https://geckwiki.com/index.php?title=GetAttachedMod) | ppnvse | no row |
| [`GetAttackDamage`](https://geckwiki.com/index.php?title=GetAttackDamage) | xnvse, fose | row |
| [`GetBipedModelList`](https://geckwiki.com/index.php?title=GetBipedModelList) | jip-ln, command-extender | no row |
| [`GetBipedModelPath`](https://geckwiki.com/index.php?title=GetBipedModelPath) | xnvse | no row |
| [`GetCalculatedSpread`](https://geckwiki.com/index.php?title=GetCalculatedSpread) | johnnyguitar | no row |
| [`GetCalculatedSpreadAlt`](https://geckwiki.com/index.php?title=GetCalculatedSpreadAlt) | 1111 | no row |
| [`GetCalculatedWeaponDamage`](https://geckwiki.com/index.php?title=GetCalculatedWeaponDamage) | jip-ln | no row |
| [`GetCalculatedWeaponDegradation`](https://geckwiki.com/index.php?title=GetCalculatedWeaponDegradation) | jip-pp-ln | no row |
| [`GetCalculatedWeaponDPS`](https://geckwiki.com/index.php?title=GetCalculatedWeaponDPS) | johnnyguitar | no row |
| `GetClothingValue`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetCurrentSightingNode`](https://geckwiki.com/index.php?title=GetCurrentSightingNode) | ppnvse | no row |
| `GetDestroyed`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetDestructionDataHealth`](https://geckwiki.com/index.php?title=GetDestructionDataHealth) | jip-ln, butcherpete-fose | no row |
| [`GetDestructionDataNumStages`](https://geckwiki.com/index.php?title=GetDestructionDataNumStages) | jip-ln, butcherpete-fose | no row |
| [`GetDestructionDataTargetable`](https://geckwiki.com/index.php?title=GetDestructionDataTargetable) | jip-ln, butcherpete-fose | no row |
| `GetDestructionStage`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetDetonationTimer`](https://geckwiki.com/index.php?title=GetDetonationTimer) | jip-ln | no row |
| [`GetEquippedWeaponModFlags`](https://geckwiki.com/index.php?title=GetEquippedWeaponModFlags) | xnvse | no row |
| [`GetEquippedWeaponType`](https://geckwiki.com/index.php?title=GetEquippedWeaponType) | showoff | no row |
| [`GetExplosionFlag`](https://geckwiki.com/index.php?title=GetExplosionFlag) | jip-ln | no row |
| [`GetExplosionHitDamage`](https://geckwiki.com/index.php?title=GetExplosionHitDamage) | showoff | no row |
| [`GetExplosionRefRadius`](https://geckwiki.com/index.php?title=GetExplosionRefRadius) | showoff | no row |
| [`GetExplosionRefSource`](https://geckwiki.com/index.php?title=GetExplosionRefSource) | showoff | no row |
| [`GetExplosionTraitForm`](https://geckwiki.com/index.php?title=GetExplosionTraitForm) | jip-ln | no row |
| [`GetExplosionTraitNumeric`](https://geckwiki.com/index.php?title=GetExplosionTraitNumeric) | jip-ln | no row |
| [`GetImpactDataModel`](https://geckwiki.com/index.php?title=GetImpactDataModel) | jip-ln | no row |
| [`GetImpactDataSet`](https://geckwiki.com/index.php?title=GetImpactDataSet) | jip-ln | no row |
| [`GetImpactDataSetForm`](https://geckwiki.com/index.php?title=GetImpactDataSetForm) | jip-ln | no row |
| [`GetImpactDataTrait`](https://geckwiki.com/index.php?title=GetImpactDataTrait) | jip-ln | no row |
| [`GetMineArmed`](https://geckwiki.com/index.php?title=GetMineArmed) | jip-ln | no row |
| [`GetMineArmedEx`](https://geckwiki.com/index.php?title=GetMineArmedEx) | johnnyguitar | no row |
| [`GetNthAmmoEffect`](https://geckwiki.com/index.php?title=GetNthAmmoEffect) | jip-ln | no row |
| [`GetNthDestructionStageDebris`](https://geckwiki.com/index.php?title=GetNthDestructionStageDebris) | jip-ln, butcherpete-fose | no row |
| [`GetNthDestructionStageExplosion`](https://geckwiki.com/index.php?title=GetNthDestructionStageExplosion) | jip-ln, butcherpete-fose | no row |
| [`GetNthDestructionStageReplacement`](https://geckwiki.com/index.php?title=GetNthDestructionStageReplacement) | jip-ln | no row |
| [`GetNthDestructionStageTrait`](https://geckwiki.com/index.php?title=GetNthDestructionStageTrait) | jip-ln, butcherpete-fose | no row |
| [`GetNumAmmoEffects`](https://geckwiki.com/index.php?title=GetNumAmmoEffects) | jip-ln | no row |
| `GetPlantedExplosive`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetProjectileExplosion`](https://geckwiki.com/index.php?title=GetProjectileExplosion) | jip-ln | no row |
| [`GetProjectileFlag`](https://geckwiki.com/index.php?title=GetProjectileFlag) | jip-ln | no row |
| [`GetProjectileLight`](https://geckwiki.com/index.php?title=GetProjectileLight) | jip-ln | no row |
| [`GetProjectileMuzzleFlash`](https://geckwiki.com/index.php?title=GetProjectileMuzzleFlash) | jip-ln | no row |
| [`GetProjectileRefAmmo`](https://geckwiki.com/index.php?title=GetProjectileRefAmmo) | 1111 | no row |
| [`GetProjectileRefDamage`](https://geckwiki.com/index.php?title=GetProjectileRefDamage) | jip-ln | no row |
| [`GetProjectileRefDistanceTraveled`](https://geckwiki.com/index.php?title=GetProjectileRefDistanceTraveled) | jip-ln | no row |
| [`GetProjectileRefImpactMaterial`](https://geckwiki.com/index.php?title=GetProjectileRefImpactMaterial) | jip-ln | no row |
| [`GetProjectileRefImpactRef`](https://geckwiki.com/index.php?title=GetProjectileRefImpactRef) | jip-ln | no row |
| [`GetProjectileRefIsStuck`](https://geckwiki.com/index.php?title=GetProjectileRefIsStuck) | showoff | no row |
| [`GetProjectileRefLifeTime`](https://geckwiki.com/index.php?title=GetProjectileRefLifeTime) | jip-ln | no row |
| [`GetProjectileRefSource`](https://geckwiki.com/index.php?title=GetProjectileRefSource) | jip-ln | no row |
| [`GetProjectileRefSpeedMult`](https://geckwiki.com/index.php?title=GetProjectileRefSpeedMult) | jip-ln | no row |
| [`GetProjectileRefWeapon`](https://geckwiki.com/index.php?title=GetProjectileRefWeapon) | jip-ln | no row |
| [`GetProjectileTraitNumeric`](https://geckwiki.com/index.php?title=GetProjectileTraitNumeric) | jip-ln | no row |
| [`GetScopeModelPath`](https://geckwiki.com/index.php?title=GetScopeModelPath) | xnvse | no row |
| [`GetStaticForm`](https://geckwiki.com/index.php?title=GetStaticForm) | ppnvse | no row |
| [`GetStoredAmmoRounds`](https://geckwiki.com/index.php?title=GetStoredAmmoRounds) | vheyes-nvse | no row |
| [`GetStoredAmmoType`](https://geckwiki.com/index.php?title=GetStoredAmmoType) | vheyes-nvse | no row |
| [`GetWeapAdditionalFlag`](https://geckwiki.com/index.php?title=GetWeapAdditionalFlag) | 1111 | no row |
| [`GetWeapAdditionalVectorArray`](https://geckwiki.com/index.php?title=GetWeapAdditionalVectorArray) | 1111 | no row |
| [`GetWeapAdditionalVectorValue`](https://geckwiki.com/index.php?title=GetWeapAdditionalVectorValue) | 1111 | no row |
| [`GetWeapAdditionalVectorValueScale`](https://geckwiki.com/index.php?title=GetWeapAdditionalVectorValueScale) | 1111 | no row |
| [`GetWeapon1stPersonModel`](https://geckwiki.com/index.php?title=GetWeapon1stPersonModel) | johnnyguitar | no row |
| [`GetWeaponActionPoints`](https://geckwiki.com/index.php?title=GetWeaponActionPoints) | xnvse, fose | no row |
| [`GetWeaponAimArc`](https://geckwiki.com/index.php?title=GetWeaponAimArc) | xnvse, fose | no row |
| [`GetWeaponAltTextures`](https://geckwiki.com/index.php?title=GetWeaponAltTextures) | johnnyguitar | no row |
| [`GetWeaponAmmoUse`](https://geckwiki.com/index.php?title=GetWeaponAmmoUse) | xnvse, fose | no row |
| [`GetWeaponAnimAttackMult`](https://geckwiki.com/index.php?title=GetWeaponAnimAttackMult) | xnvse, fose | no row |
| [`GetWeaponAnimJamTime`](https://geckwiki.com/index.php?title=GetWeaponAnimJamTime) | xnvse, fose | no row |
| [`GetWeaponAnimMult`](https://geckwiki.com/index.php?title=GetWeaponAnimMult) | xnvse, fose | no row |
| [`GetWeaponAnimReloadTime`](https://geckwiki.com/index.php?title=GetWeaponAnimReloadTime) | xnvse, fose | no row |
| [`GetWeaponAnimShotsPerSec`](https://geckwiki.com/index.php?title=GetWeaponAnimShotsPerSec) | xnvse, fose | no row |
| [`GetWeaponAnimType`](https://geckwiki.com/index.php?title=GetWeaponAnimType) | vanilla | row |
| [`GetWeaponAttackAnimation`](https://geckwiki.com/index.php?title=GetWeaponAttackAnimation) | xnvse, fose | no row |
| [`GetWeaponBase`](https://geckwiki.com/index.php?title=GetWeaponBase) | ppnvse | no row |
| [`GetWeaponBaseVATSChance`](https://geckwiki.com/index.php?title=GetWeaponBaseVATSChance) | xnvse, fose | no row |
| [`GetWeaponClipRounds`](https://geckwiki.com/index.php?title=GetWeaponClipRounds) | xnvse, fose | row |
| [`GetWeaponCritChance`](https://geckwiki.com/index.php?title=GetWeaponCritChance) | xnvse, fose | no row |
| [`GetWeaponCritDamage`](https://geckwiki.com/index.php?title=GetWeaponCritDamage) | xnvse, fose | no row |
| [`GetWeaponCritEffect`](https://geckwiki.com/index.php?title=GetWeaponCritEffect) | xnvse, fose | no row |
| [`GetWeaponCritFlags`](https://geckwiki.com/index.php?title=GetWeaponCritFlags) | jip-ln | no row |
| [`GetWeaponDegradationMult`](https://geckwiki.com/index.php?title=GetWeaponDegradationMult) | ppnvse | no row |
| [`GetWeaponDetectionSoundLevel`](https://geckwiki.com/index.php?title=GetWeaponDetectionSoundLevel) | jip-ln | no row |
| [`GetWeaponFireDelayMax`](https://geckwiki.com/index.php?title=GetWeaponFireDelayMax) | xnvse, fose | no row |
| [`GetWeaponFireDelayMin`](https://geckwiki.com/index.php?title=GetWeaponFireDelayMin) | xnvse, fose | no row |
| [`GetWeaponFireRate`](https://geckwiki.com/index.php?title=GetWeaponFireRate) | xnvse, fose | no row |
| [`GetWeaponFlags1`](https://geckwiki.com/index.php?title=GetWeaponFlags1) | xnvse, command-extender | no row |
| [`GetWeaponFlags2`](https://geckwiki.com/index.php?title=GetWeaponFlags2) | xnvse, command-extender | no row |
| [`GetWeaponHandGrip`](https://geckwiki.com/index.php?title=GetWeaponHandGrip) | xnvse, fose | no row |
| [`GetWeaponHasScope`](https://geckwiki.com/index.php?title=GetWeaponHasScope) | xnvse, fose | no row |
| `GetWeaponHealthPerc`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetWeaponImpulseDistance`](https://geckwiki.com/index.php?title=GetWeaponImpulseDistance) | jip-ln | no row |
| [`GetWeaponIsAutomatic`](https://geckwiki.com/index.php?title=GetWeaponIsAutomatic) | xnvse, fose | no row |
| [`GetWeaponItemMod`](https://geckwiki.com/index.php?title=GetWeaponItemMod) | xnvse | no row |
| [`GetWeaponItemModEffect`](https://geckwiki.com/index.php?title=GetWeaponItemModEffect) | xnvse | no row |
| [`GetWeaponItemModValue1`](https://geckwiki.com/index.php?title=GetWeaponItemModValue1) | xnvse | no row |
| [`GetWeaponItemModValue2`](https://geckwiki.com/index.php?title=GetWeaponItemModValue2) | xnvse | no row |
| [`GetWeaponKillImpulse`](https://geckwiki.com/index.php?title=GetWeaponKillImpulse) | jip-ln | no row |
| [`GetWeaponLimbDamageMult`](https://geckwiki.com/index.php?title=GetWeaponLimbDamageMult) | xnvse, fose | no row |
| [`GetWeaponLongBursts`](https://geckwiki.com/index.php?title=GetWeaponLongBursts) | xnvse | no row |
| [`GetWeaponMaxRange`](https://geckwiki.com/index.php?title=GetWeaponMaxRange) | xnvse, fose | no row |
| [`GetWeaponMinRange`](https://geckwiki.com/index.php?title=GetWeaponMinRange) | xnvse, fose | no row |
| [`GetWeaponMinSpread`](https://geckwiki.com/index.php?title=GetWeaponMinSpread) | xnvse, fose | no row |
| [`GetWeaponModel`](https://geckwiki.com/index.php?title=GetWeaponModel) | jip-ln | no row |
| [`GetWeaponModReloadAnim`](https://geckwiki.com/index.php?title=GetWeaponModReloadAnim) | jip-ln | no row |
| [`GetWeaponNumProjectiles`](https://geckwiki.com/index.php?title=GetWeaponNumProjectiles) | xnvse, fose | no row |
| [`GetWeaponOnHitSetting`](https://geckwiki.com/index.php?title=GetWeaponOnHitSetting) | jip-ln | no row |
| [`GetWeaponProjectile`](https://geckwiki.com/index.php?title=GetWeaponProjectile) | xnvse, fose | no row |
| [`GetWeaponReach`](https://geckwiki.com/index.php?title=GetWeaponReach) | xnvse, fose | no row |
| [`GetWeaponReloadAnim`](https://geckwiki.com/index.php?title=GetWeaponReloadAnim) | xnvse, fose | no row |
| [`GetWeaponRequiredSkill`](https://geckwiki.com/index.php?title=GetWeaponRequiredSkill) | xnvse | no row |
| [`GetWeaponRequiredStrength`](https://geckwiki.com/index.php?title=GetWeaponRequiredStrength) | xnvse | no row |
| [`GetWeaponResistType`](https://geckwiki.com/index.php?title=GetWeaponResistType) | xnvse, fose | no row |
| [`GetWeaponRumbleDuration`](https://geckwiki.com/index.php?title=GetWeaponRumbleDuration) | xnvse, fose | no row |
| [`GetWeaponRumbleLeftMotor`](https://geckwiki.com/index.php?title=GetWeaponRumbleLeftMotor) | xnvse, fose | no row |
| [`GetWeaponRumbleRightMotor`](https://geckwiki.com/index.php?title=GetWeaponRumbleRightMotor) | xnvse, fose | no row |
| [`GetWeaponRumbleWaveLength`](https://geckwiki.com/index.php?title=GetWeaponRumbleWaveLength) | xnvse, fose | no row |
| [`GetWeaponScopeEffectShader`](https://geckwiki.com/index.php?title=GetWeaponScopeEffectShader) | 1111 | no row |
| [`GetWeaponSemiAutoFireDelay`](https://geckwiki.com/index.php?title=GetWeaponSemiAutoFireDelay) | jip-ln | no row |
| [`GetWeaponShellCasingModel`](https://geckwiki.com/index.php?title=GetWeaponShellCasingModel) | jip-ln | no row |
| [`GetWeaponSightFOV`](https://geckwiki.com/index.php?title=GetWeaponSightFOV) | xnvse, fose | no row |
| [`GetWeaponSightUsage`](https://geckwiki.com/index.php?title=GetWeaponSightUsage) | xnvse, fose | no row |
| [`GetWeaponSkill`](https://geckwiki.com/index.php?title=GetWeaponSkill) | xnvse, fose | row |
| [`GetWeaponSound`](https://geckwiki.com/index.php?title=GetWeaponSound) | jip-ln | no row |
| [`GetWeaponSpread`](https://geckwiki.com/index.php?title=GetWeaponSpread) | xnvse, fose | no row |
| [`GetWeaponType`](https://geckwiki.com/index.php?title=GetWeaponType) | xnvse, fose | row |
| [`GetWeaponVATSEffect`](https://geckwiki.com/index.php?title=GetWeaponVATSEffect) | jip-ln | no row |
| [`GetWeaponWorldModelPath`](https://geckwiki.com/index.php?title=GetWeaponWorldModelPath) | johnnyguitar | no row |
| [`HasAkimboSet`](https://geckwiki.com/index.php?title=HasAkimboSet) | ppnvse | no row |
| [`HasExtendedMods`](https://geckwiki.com/index.php?title=HasExtendedMods) | ppnvse | no row |
| [`IsAkimboForm`](https://geckwiki.com/index.php?title=IsAkimboForm) | ppnvse | no row |
| [`IsArmorAddon`](https://geckwiki.com/index.php?title=IsArmorAddon) | jip-ln | no row |
| [`IsEquippedWeaponMelee`](https://geckwiki.com/index.php?title=IsEquippedWeaponMelee) | showoff | no row |
| [`IsEquippedWeaponRanged`](https://geckwiki.com/index.php?title=IsEquippedWeaponRanged) | showoff | no row |
| [`IsFormInstance`](https://geckwiki.com/index.php?title=IsFormInstance) | ppnvse | no row |
| [`IsPowerArmor`](https://geckwiki.com/index.php?title=IsPowerArmor) | xnvse, fose | no row |
| `IsWeaponInList`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`IsWeaponInstance`](https://geckwiki.com/index.php?title=IsWeaponInstance) | ppnvse | no row |
| [`IsWeaponMelee`](https://geckwiki.com/index.php?title=IsWeaponMelee) | showoff | no row |
| [`IsWeaponRanged`](https://geckwiki.com/index.php?title=IsWeaponRanged) | showoff | no row |
| `IsWeaponSkillType`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`NewWeaponInstance`](https://geckwiki.com/index.php?title=NewWeaponInstance) | ppnvse | no row |
| [`OnAttachItemMod`](https://geckwiki.com/index.php?title=OnAttachItemMod) | ppnvse | no row |
| [`OnDetachItemMod`](https://geckwiki.com/index.php?title=OnDetachItemMod) | ppnvse | no row |
| [`RemoveAmmoEffect`](https://geckwiki.com/index.php?title=RemoveAmmoEffect) | jip-ln | no row |
| [`RemoveDestructionStage`](https://geckwiki.com/index.php?title=RemoveDestructionStage) | jip-ln | no row |
| [`SetAmmoCasing`](https://geckwiki.com/index.php?title=SetAmmoCasing) | jip-ln | no row |
| [`SetAmmoConsumedPercent`](https://geckwiki.com/index.php?title=SetAmmoConsumedPercent) | xnvse | no row |
| [`SetAmmoEffectTraitNumeric`](https://geckwiki.com/index.php?title=SetAmmoEffectTraitNumeric) | jip-ln | no row |
| [`SetAmmoEffectTraitNumericAlt`](https://geckwiki.com/index.php?title=SetAmmoEffectTraitNumericAlt) | 1111 | no row |
| [`SetAmmoProjectile`](https://geckwiki.com/index.php?title=SetAmmoProjectile) | jip-ln | no row |
| [`SetAmmoTraitNumeric`](https://geckwiki.com/index.php?title=SetAmmoTraitNumeric) | jip-ln | no row |
| [`SetArmorAltTexture`](https://geckwiki.com/index.php?title=SetArmorAltTexture) | johnnyguitar | no row |
| [`SetArmorArmorRating`](https://geckwiki.com/index.php?title=SetArmorArmorRating) | xnvse, command-extender | no row |
| [`SetArmorArmorRatingAlt`](https://geckwiki.com/index.php?title=SetArmorArmorRatingAlt) | anhnvse | no row |
| [`SetArmorAudioTemplate`](https://geckwiki.com/index.php?title=SetArmorAudioTemplate) | jip-ln | no row |
| [`SetArmorClass`](https://geckwiki.com/index.php?title=SetArmorClass) | jip-ln | no row |
| [`SetArmorDT`](https://geckwiki.com/index.php?title=SetArmorDT) | xnvse | no row |
| [`SetArmorRCT`](https://geckwiki.com/index.php?title=SetArmorRCT) | jip-ln | no row |
| [`SetAttackDamage`](https://geckwiki.com/index.php?title=SetAttackDamage) | xnvse, fose | row |
| [`SetBipedModelList`](https://geckwiki.com/index.php?title=SetBipedModelList) | jip-ln, command-extender | no row |
| [`SetBipedModelPathAlt`](https://geckwiki.com/index.php?title=SetBipedModelPathAlt) | jip-ln, command-extender | no row |
| [`SetDestructionDataHealth`](https://geckwiki.com/index.php?title=SetDestructionDataHealth) | jip-ln, butcherpete-fose | no row |
| [`SetDestructionDataTargetable`](https://geckwiki.com/index.php?title=SetDestructionDataTargetable) | jip-ln, butcherpete-fose | no row |
| [`SetDetonationTimer`](https://geckwiki.com/index.php?title=SetDetonationTimer) | jip-ln | no row |
| [`SetEmbeddedWeaponAV`](https://geckwiki.com/index.php?title=SetEmbeddedWeaponAV) | jip-ln | no row |
| [`SetEmbeddedWeaponNode`](https://geckwiki.com/index.php?title=SetEmbeddedWeaponNode) | jip-ln | no row |
| [`SetEquippedWeaponModFlags`](https://geckwiki.com/index.php?title=SetEquippedWeaponModFlags) | xnvse | no row |
| [`SetExplosionFlag`](https://geckwiki.com/index.php?title=SetExplosionFlag) | jip-ln | no row |
| [`SetExplosionHitDamage`](https://geckwiki.com/index.php?title=SetExplosionHitDamage) | showoff | no row |
| [`SetExplosionRefRadius`](https://geckwiki.com/index.php?title=SetExplosionRefRadius) | showoff | no row |
| [`SetExplosionRefSource`](https://geckwiki.com/index.php?title=SetExplosionRefSource) | showoff | no row |
| [`SetExplosionTraitForm`](https://geckwiki.com/index.php?title=SetExplosionTraitForm) | jip-ln | no row |
| [`SetExplosionTraitNumeric`](https://geckwiki.com/index.php?title=SetExplosionTraitNumeric) | jip-ln | no row |
| [`SetForceDrawHitscanProjectiles`](https://geckwiki.com/index.php?title=SetForceDrawHitscanProjectiles) | showoff | no row |
| [`SetImpactDataModel`](https://geckwiki.com/index.php?title=SetImpactDataModel) | jip-ln | no row |
| [`SetImpactDataSet`](https://geckwiki.com/index.php?title=SetImpactDataSet) | jip-ln | no row |
| [`SetImpactDataSetForm`](https://geckwiki.com/index.php?title=SetImpactDataSetForm) | jip-ln | no row |
| [`SetImpactDataTraitForm`](https://geckwiki.com/index.php?title=SetImpactDataTraitForm) | jip-ln | no row |
| [`SetImpactDataTraitNumeric`](https://geckwiki.com/index.php?title=SetImpactDataTraitNumeric) | jip-ln | no row |
| [`SetIsPowerArmor`](https://geckwiki.com/index.php?title=SetIsPowerArmor) | xnvse, fose | no row |
| [`SetNthDestructionStageDebris`](https://geckwiki.com/index.php?title=SetNthDestructionStageDebris) | jip-ln, butcherpete-fose | no row |
| [`SetNthDestructionStageExplosion`](https://geckwiki.com/index.php?title=SetNthDestructionStageExplosion) | jip-ln, butcherpete-fose | no row |
| [`SetNthDestructionStageReplacement`](https://geckwiki.com/index.php?title=SetNthDestructionStageReplacement) | jip-ln | no row |
| [`SetNthDestructionStageTrait`](https://geckwiki.com/index.php?title=SetNthDestructionStageTrait) | jip-ln, butcherpete-fose | no row |
| [`SetOnInstanceDeconstruct`](https://geckwiki.com/index.php?title=SetOnInstanceDeconstruct) | ppnvse | no row |
| [`SetOnInstanceReconstruct`](https://geckwiki.com/index.php?title=SetOnInstanceReconstruct) | ppnvse | no row |
| [`SetOnProjectileImpactEventHandler`](https://geckwiki.com/index.php?title=SetOnProjectileImpactEventHandler) | jip-ln | no row |
| [`SetProjectileExplosion`](https://geckwiki.com/index.php?title=SetProjectileExplosion) | jip-ln | no row |
| [`SetProjectileFlag`](https://geckwiki.com/index.php?title=SetProjectileFlag) | jip-ln | no row |
| [`SetProjectileLight`](https://geckwiki.com/index.php?title=SetProjectileLight) | jip-ln | no row |
| [`SetProjectileMuzzleFlash`](https://geckwiki.com/index.php?title=SetProjectileMuzzleFlash) | jip-ln | no row |
| [`SetProjectileRefDamage`](https://geckwiki.com/index.php?title=SetProjectileRefDamage) | jip-ln | no row |
| [`SetProjectileRefSource`](https://geckwiki.com/index.php?title=SetProjectileRefSource) | jip-ln | no row |
| [`SetProjectileRefSpeedMult`](https://geckwiki.com/index.php?title=SetProjectileRefSpeedMult) | jip-ln | no row |
| [`SetProjectileRefWeapon`](https://geckwiki.com/index.php?title=SetProjectileRefWeapon) | jip-ln | no row |
| [`SetProjectileTracerChanceOverride`](https://geckwiki.com/index.php?title=SetProjectileTracerChanceOverride) | showoff | no row |
| [`SetProjectileTraitNumeric`](https://geckwiki.com/index.php?title=SetProjectileTraitNumeric) | jip-ln | no row |
| [`SetScopeModelPath`](https://geckwiki.com/index.php?title=SetScopeModelPath) | xnvse, butcherpete-fose | no row |
| [`SetSightingNode`](https://geckwiki.com/index.php?title=SetSightingNode) | ppnvse | no row |
| [`SetWeapAdditionalVectorValue`](https://geckwiki.com/index.php?title=SetWeapAdditionalVectorValue) | 1111 | no row |
| [`SetWeapon1stPersonModel`](https://geckwiki.com/index.php?title=SetWeapon1stPersonModel) | johnnyguitar | no row |
| [`SetWeaponActionPoints`](https://geckwiki.com/index.php?title=SetWeaponActionPoints) | xnvse, fose | no row |
| [`SetWeaponAimArc`](https://geckwiki.com/index.php?title=SetWeaponAimArc) | xnvse, fose | no row |
| [`SetWeaponAltTexture`](https://geckwiki.com/index.php?title=SetWeaponAltTexture) | johnnyguitar | no row |
| [`SetWeaponAmmo`](https://geckwiki.com/index.php?title=SetWeaponAmmo) | xnvse, fose | no row |
| [`SetWeaponAmmoUse`](https://geckwiki.com/index.php?title=SetWeaponAmmoUse) | xnvse, fose | no row |
| [`SetWeaponAnimAttackMult`](https://geckwiki.com/index.php?title=SetWeaponAnimAttackMult) | xnvse, fose | no row |
| [`SetWeaponAnimJamTime`](https://geckwiki.com/index.php?title=SetWeaponAnimJamTime) | anhnvse | no row |
| [`SetWeaponAnimMult`](https://geckwiki.com/index.php?title=SetWeaponAnimMult) | xnvse, fose | no row |
| [`SetWeaponAnimReloadTime`](https://geckwiki.com/index.php?title=SetWeaponAnimReloadTime) | anhnvse | no row |
| [`SetWeaponAnimShotsPerSec`](https://geckwiki.com/index.php?title=SetWeaponAnimShotsPerSec) | anhnvse | no row |
| [`SetWeaponAttackAnimation`](https://geckwiki.com/index.php?title=SetWeaponAttackAnimation) | xnvse, fose | no row |
| [`SetWeaponBaseVATSChance`](https://geckwiki.com/index.php?title=SetWeaponBaseVATSChance) | xnvse, fose | no row |
| [`SetWeaponClipRounds`](https://geckwiki.com/index.php?title=SetWeaponClipRounds) | xnvse, fose | row |
| [`SetWeaponCritChance`](https://geckwiki.com/index.php?title=SetWeaponCritChance) | xnvse, fose | no row |
| [`SetWeaponCritDamage`](https://geckwiki.com/index.php?title=SetWeaponCritDamage) | xnvse, fose | no row |
| [`SetWeaponCritEffect`](https://geckwiki.com/index.php?title=SetWeaponCritEffect) | xnvse, fose | no row |
| [`SetWeaponCritFlags`](https://geckwiki.com/index.php?title=SetWeaponCritFlags) | jip-ln | no row |
| [`SetWeaponDegradationMult`](https://geckwiki.com/index.php?title=SetWeaponDegradationMult) | ppnvse | no row |
| [`SetWeaponDetectionSoundLevel`](https://geckwiki.com/index.php?title=SetWeaponDetectionSoundLevel) | jip-ln | no row |
| [`SetWeaponEmissiveColor`](https://geckwiki.com/index.php?title=SetWeaponEmissiveColor) | itr-nvse | no row |
| [`SetWeaponFireDelayMax`](https://geckwiki.com/index.php?title=SetWeaponFireDelayMax) | anhnvse | no row |
| [`SetWeaponFireDelayMin`](https://geckwiki.com/index.php?title=SetWeaponFireDelayMin) | anhnvse | no row |
| [`SetWeaponFireRate`](https://geckwiki.com/index.php?title=SetWeaponFireRate) | xnvse | no row |
| [`SetWeaponFlag`](https://geckwiki.com/index.php?title=SetWeaponFlag) | showoff | no row |
| [`SetWeaponFlags1`](https://geckwiki.com/index.php?title=SetWeaponFlags1) | xnvse, command-extender | no row |
| [`SetWeaponFlags2`](https://geckwiki.com/index.php?title=SetWeaponFlags2) | xnvse, command-extender | no row |
| [`SetWeaponHandGrip`](https://geckwiki.com/index.php?title=SetWeaponHandGrip) | xnvse, fose | no row |
| [`SetWeaponImpulseDistance`](https://geckwiki.com/index.php?title=SetWeaponImpulseDistance) | jip-ln | no row |
| [`SetWeaponIsAutomatic`](https://geckwiki.com/index.php?title=SetWeaponIsAutomatic) | xnvse, fose | no row |
| [`SetWeaponItemMod`](https://geckwiki.com/index.php?title=SetWeaponItemMod) | jip-ln | no row |
| [`SetWeaponItemModEffect`](https://geckwiki.com/index.php?title=SetWeaponItemModEffect) | jip-ln | no row |
| [`SetWeaponItemModEffectAlt`](https://geckwiki.com/index.php?title=SetWeaponItemModEffectAlt) | 1111 | no row |
| [`SetWeaponItemModValue`](https://geckwiki.com/index.php?title=SetWeaponItemModValue) | jip-ln | no row |
| [`SetWeaponItemModValue2`](https://geckwiki.com/index.php?title=SetWeaponItemModValue2) | 1111 | no row |
| [`SetWeaponKillImpulse`](https://geckwiki.com/index.php?title=SetWeaponKillImpulse) | jip-ln | no row |
| [`SetWeaponLimbDamageMult`](https://geckwiki.com/index.php?title=SetWeaponLimbDamageMult) | xnvse, fose | no row |
| [`SetWeaponLongBursts`](https://geckwiki.com/index.php?title=SetWeaponLongBursts) | xnvse | no row |
| [`SetWeaponMaxRange`](https://geckwiki.com/index.php?title=SetWeaponMaxRange) | xnvse, fose | no row |
| [`SetWeaponMinRange`](https://geckwiki.com/index.php?title=SetWeaponMinRange) | xnvse, fose | no row |
| [`SetWeaponMinSpread`](https://geckwiki.com/index.php?title=SetWeaponMinSpread) | xnvse, fose | no row |
| [`SetWeaponModel`](https://geckwiki.com/index.php?title=SetWeaponModel) | jip-ln | no row |
| [`SetWeaponModReloadAnim`](https://geckwiki.com/index.php?title=SetWeaponModReloadAnim) | jip-ln | no row |
| [`SetWeaponNumProjectiles`](https://geckwiki.com/index.php?title=SetWeaponNumProjectiles) | xnvse, fose | no row |
| [`SetWeaponOnHitSetting`](https://geckwiki.com/index.php?title=SetWeaponOnHitSetting) | jip-ln | no row |
| [`SetWeaponProjectile`](https://geckwiki.com/index.php?title=SetWeaponProjectile) | xnvse, fose | no row |
| [`SetWeaponReach`](https://geckwiki.com/index.php?title=SetWeaponReach) | xnvse, fose | no row |
| [`SetWeaponRegenRate`](https://geckwiki.com/index.php?title=SetWeaponRegenRate) | xnvse | no row |
| [`SetWeaponReloadAnim`](https://geckwiki.com/index.php?title=SetWeaponReloadAnim) | xnvse, fose | no row |
| [`SetWeaponRequiredSkill`](https://geckwiki.com/index.php?title=SetWeaponRequiredSkill) | xnvse | no row |
| [`SetWeaponRequiredStrength`](https://geckwiki.com/index.php?title=SetWeaponRequiredStrength) | xnvse | no row |
| [`SetWeaponResistType`](https://geckwiki.com/index.php?title=SetWeaponResistType) | xnvse | no row |
| [`SetWeaponRumbleDuration`](https://geckwiki.com/index.php?title=SetWeaponRumbleDuration) | anhnvse | no row |
| [`SetWeaponRumbleLeftMotor`](https://geckwiki.com/index.php?title=SetWeaponRumbleLeftMotor) | anhnvse | no row |
| [`SetWeaponRumbleRightMotor`](https://geckwiki.com/index.php?title=SetWeaponRumbleRightMotor) | anhnvse | no row |
| [`SetWeaponRumbleWavelength`](https://geckwiki.com/index.php?title=SetWeaponRumbleWavelength) | anhnvse | no row |
| [`SetWeaponScopeEffectShader`](https://geckwiki.com/index.php?title=SetWeaponScopeEffectShader) | 1111 | no row |
| [`SetWeaponScopeUIModel`](https://geckwiki.com/index.php?title=SetWeaponScopeUIModel) | johnnyguitar | no row |
| [`SetWeaponSemiAutoFireDelay`](https://geckwiki.com/index.php?title=SetWeaponSemiAutoFireDelay) | jip-ln | no row |
| [`SetWeaponShellCasingModel`](https://geckwiki.com/index.php?title=SetWeaponShellCasingModel) | jip-ln | no row |
| [`SetWeaponSightFOV`](https://geckwiki.com/index.php?title=SetWeaponSightFOV) | xnvse, fose | no row |
| [`SetWeaponSightUsage`](https://geckwiki.com/index.php?title=SetWeaponSightUsage) | xnvse, fose | no row |
| [`SetWeaponSkill`](https://geckwiki.com/index.php?title=SetWeaponSkill) | xnvse | no row |
| [`SetWeaponSound`](https://geckwiki.com/index.php?title=SetWeaponSound) | jip-ln | no row |
| [`SetWeaponSpread`](https://geckwiki.com/index.php?title=SetWeaponSpread) | xnvse, fose | no row |
| [`SetWeaponType`](https://geckwiki.com/index.php?title=SetWeaponType) | xnvse, fose | no row |
| [`SetWeaponVATSEffect`](https://geckwiki.com/index.php?title=SetWeaponVATSEffect) | jip-ln | no row |
| [`SetWeaponWorldModelPath`](https://geckwiki.com/index.php?title=SetWeaponWorldModelPath) | johnnyguitar | no row |
| [`SpawnTracingProjectile`](https://geckwiki.com/index.php?title=SpawnTracingProjectile) | showoff | no row |
| [`ToggleBipedSlotVisibility`](https://geckwiki.com/index.php?title=ToggleBipedSlotVisibility) | jip-ln, command-extender | no row |
| [`ToggleWeaponScopeUIModel`](https://geckwiki.com/index.php?title=ToggleWeaponScopeUIModel) | johnnyguitar | no row |
| `TriggerHitShader`, page wanted, [named here](https://geckwiki.com/index.php?title=SetCameraShake) | vanilla | row |
| `UseWeapon`, page wanted, [named here](https://geckwiki.com/index.php?title=FireWeaponEx) | vanilla | row |
| [`WeaponHasFlag`](https://geckwiki.com/index.php?title=WeaponHasFlag) | showoff | no row |
| [`WeaponHasModType`](https://geckwiki.com/index.php?title=WeaponHasModType) | jip-ln | no row |

## 11. Effects, quests, dialogue

| Function | Origins | State |
| --- | --- | --- |
| `AddAchievement`, page wanted, [named here](https://geckwiki.com/index.php?title=Toggling_Objects_Tutorial) | vanilla | row |
| [`AddDialogueTopicEntry`](https://geckwiki.com/index.php?title=AddDialogueTopicEntry) | itr-nvse | no row |
| [`AddNewEffect`](https://geckwiki.com/index.php?title=AddNewEffect) | jip-ln | no row |
| [`AddObjectiveTarget`](https://geckwiki.com/index.php?title=AddObjectiveTarget) | jip-ln | no row |
| [`AddSpellNS`](https://geckwiki.com/index.php?title=AddSpellNS) | xnvse, fose | no row |
| `AddTopic`, page wanted, [named here](https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial) | vanilla | row |
| [`CastImmediate`](https://geckwiki.com/index.php?title=CastImmediate) | jip-ln | no row |
| `CastImmediateOnSelf`, page wanted, [named here](https://geckwiki.com/index.php?title=CastImmediate) | vanilla | row |
| [`ClearActiveQuest`](https://geckwiki.com/index.php?title=ClearActiveQuest) | jip-ln | row |
| [`ClearDialogueTopicOverrides`](https://geckwiki.com/index.php?title=ClearDialogueTopicOverrides) | itr-nvse | no row |
| `CompleteQuest`, page wanted, [named here](https://geckwiki.com/index.php?title=FailQuest) | vanilla | row |
| [`DialogResponseAddRelatedTopic`](https://geckwiki.com/index.php?title=DialogResponseAddRelatedTopic) | johnnyguitar | no row |
| [`DialogResponseRelatedGetAll`](https://geckwiki.com/index.php?title=DialogResponseRelatedGetAll) | johnnyguitar | no row |
| `Dispel`, page wanted, [named here](https://geckwiki.com/index.php?title=CastImmediate) | vanilla | row |
| [`FailQuest`](https://geckwiki.com/index.php?title=FailQuest) | jip-ln, butcherpete-fose | no row |
| `ForceActiveQuest`, page wanted, [named here](https://geckwiki.com/index.php?title=SetCurrentQuest) | vanilla | row |
| [`GetActiveEffects`](https://geckwiki.com/index.php?title=GetActiveEffects) | jip-ln | no row |
| [`GetActiveEffectsInfo`](https://geckwiki.com/index.php?title=GetActiveEffectsInfo) | jip-pp-ln | no row |
| [`GetActiveObjectives`](https://geckwiki.com/index.php?title=GetActiveObjectives) | jip-ln | no row |
| [`GetActiveQuest`](https://geckwiki.com/index.php?title=GetActiveQuest) | jip-ln | no row |
| [`GetActorEffectType`](https://geckwiki.com/index.php?title=GetActorEffectType) | johnnyguitar | no row |
| [`GetActorUnarmedEffect`](https://geckwiki.com/index.php?title=GetActorUnarmedEffect) | jip-ln | no row |
| [`GetAddictionChance`](https://geckwiki.com/index.php?title=GetAddictionChance) | jip-ln | no row |
| [`GetAddictionEffect`](https://geckwiki.com/index.php?title=GetAddictionEffect) | jip-ln | no row |
| [`GetBaseEffectArchetype`](https://geckwiki.com/index.php?title=GetBaseEffectArchetype) | johnnyguitar | no row |
| [`GetBaseEffectAV`](https://geckwiki.com/index.php?title=GetBaseEffectAV) | johnnyguitar | no row |
| [`GetBaseEffectFlag`](https://geckwiki.com/index.php?title=GetBaseEffectFlag) | jip-ln | no row |
| [`GetBaseEffectScript`](https://geckwiki.com/index.php?title=GetBaseEffectScript) | jip-ln | no row |
| [`GetCurrentObjective`](https://geckwiki.com/index.php?title=GetCurrentObjective) | xnvse, fose | row |
| `GetDialogueEmotion`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetDialogueEmotionValue`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetDialogueInfoFlags`](https://geckwiki.com/index.php?title=GetDialogueInfoFlags) | itr-nvse | no row |
| [`GetDisplayedDialogueInfos`](https://geckwiki.com/index.php?title=GetDisplayedDialogueInfos) | itr-nvse | no row |
| [`GetEffectFlag`](https://geckwiki.com/index.php?title=GetEffectFlag) | jip-ln | no row |
| [`GetEffectShaderTexturePath`](https://geckwiki.com/index.php?title=GetEffectShaderTexturePath) | johnnyguitar | no row |
| [`GetEffectShaderTraitNumeric`](https://geckwiki.com/index.php?title=GetEffectShaderTraitNumeric) | johnnyguitar | no row |
| [`GetIngestibleFlag`](https://geckwiki.com/index.php?title=GetIngestibleFlag) | jip-ln | no row |
| [`GetIsPoison`](https://geckwiki.com/index.php?title=GetIsPoison) | jip-ln | no row |
| `GetNoRumors`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetNthActorEffect`](https://geckwiki.com/index.php?title=GetNthActorEffect) | jip-ln | no row |
| [`GetNthEffectBase`](https://geckwiki.com/index.php?title=GetNthEffectBase) | jip-ln | no row |
| [`GetNthEffectTraitNumeric`](https://geckwiki.com/index.php?title=GetNthEffectTraitNumeric) | jip-ln | no row |
| [`GetNthQuestObjective`](https://geckwiki.com/index.php?title=GetNthQuestObjective) | xnvse, fose | no row |
| [`GetNumActorEffects`](https://geckwiki.com/index.php?title=GetNumActorEffects) | jip-ln | no row |
| [`GetNumEffects`](https://geckwiki.com/index.php?title=GetNumEffects) | jip-ln | no row |
| [`GetObjectEffect`](https://geckwiki.com/index.php?title=GetObjectEffect) | xnvse, fose | no row |
| `GetObjectiveCompleted`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | body |
| `GetObjectiveDisplayed`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | body |
| [`GetObjectiveHasTarget`](https://geckwiki.com/index.php?title=GetObjectiveHasTarget) | jip-ln | no row |
| [`GetObjectiveTargets`](https://geckwiki.com/index.php?title=GetObjectiveTargets) | jip-ln | no row |
| [`GetObjectiveText`](https://geckwiki.com/index.php?title=GetObjectiveText) | jip-ln | no row |
| [`GetParentTopic`](https://geckwiki.com/index.php?title=GetParentTopic) | johnnyguitar | no row |
| `GetPersuasionNumber`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `GetQuestCompleted`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetQuestCompletedAlt`](https://geckwiki.com/index.php?title=GetQuestCompletedAlt) | anhnvse | no row |
| [`GetQuestDelay`](https://geckwiki.com/index.php?title=GetQuestDelay) | johnnyguitar | no row |
| [`GetQuestFailed`](https://geckwiki.com/index.php?title=GetQuestFailed) | johnnyguitar, command-extender | no row |
| [`GetQuestFlag`](https://geckwiki.com/index.php?title=GetQuestFlag) | jip-ln | no row |
| [`GetQuestObjectiveCount`](https://geckwiki.com/index.php?title=GetQuestObjectiveCount) | xnvse, fose | row |
| [`GetQuestObjectives`](https://geckwiki.com/index.php?title=GetQuestObjectives) | jip-ln | no row |
| `GetQuestRunning`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetQuests`](https://geckwiki.com/index.php?title=GetQuests) | jip-ln | no row |
| [`GetSaidOnce`](https://geckwiki.com/index.php?title=GetSaidOnce) | johnnyguitar | no row |
| `GetSpellUsageNum`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetSpellUsageNumEx`](https://geckwiki.com/index.php?title=GetSpellUsageNumEx) | showoff | no row |
| `GetStage`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | body |
| `GetStageDone`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetTalkedToPC`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `GetTalkedToPCParam`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetTempEffects`](https://geckwiki.com/index.php?title=GetTempEffects) | jip-ln | no row |
| [`GetTopicInfo`](https://geckwiki.com/index.php?title=GetTopicInfo) | johnnyguitar | no row |
| [`GetTopicPrompt`](https://geckwiki.com/index.php?title=GetTopicPrompt) | ppnvse | no row |
| `GetTotalPersuasionNumber`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `HasMagicEffect`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IncrementScriptedChallenge`, page wanted, [named here](https://geckwiki.com/index.php?title=CrippleLimb) | vanilla | row |
| `IsActorTalkingThroughActivator`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsImageSpaceActive`, page wanted, [named here](https://geckwiki.com/index.php?title=GetActiveIMODs) | vanilla | row |
| [`IsInDialogueWithPlayer`](https://geckwiki.com/index.php?title=IsInDialogueWithPlayer) | johnnyguitar | no row |
| [`IsQuestItem`](https://geckwiki.com/index.php?title=IsQuestItem) | xnvse, fose | row |
| [`IsSkillMagazine`](https://geckwiki.com/index.php?title=IsSkillMagazine) | jip-ln | no row |
| `IsSpellTarget`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsTalkingActivatorActor`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`ModNthTempEffectTimeLeft`](https://geckwiki.com/index.php?title=ModNthTempEffectTimeLeft) | johnnyguitar | no row |
| `PlayMagicShaderVisuals`, page wanted, [named here](https://geckwiki.com/index.php?title=ToggleObjectCollision) | vanilla | row |
| [`RemoveNthEffect`](https://geckwiki.com/index.php?title=RemoveNthEffect) | jip-ln | no row |
| [`RemoveNthTempEffect`](https://geckwiki.com/index.php?title=RemoveNthTempEffect) | jip-ln | no row |
| [`RemoveObjectiveTarget`](https://geckwiki.com/index.php?title=RemoveObjectiveTarget) | jip-ln | no row |
| `ResetQuest`, page wanted, [named here](https://geckwiki.com/index.php?title=ResetAllVariables) | vanilla | row |
| `Say`, page wanted, [named here](https://geckwiki.com/index.php?title=SayToDone) | vanilla | row |
| `SayTo`, page wanted, [named here](https://geckwiki.com/index.php?title=OnDeath) | vanilla | row |
| [`SayTo_GetTopic`](https://geckwiki.com/index.php?title=SayTo_GetTopic) | showoff | no row |
| [`SayTo_GetTopicInfo`](https://geckwiki.com/index.php?title=SayTo_GetTopicInfo) | showoff | no row |
| [`SetActiveEffectsInfo`](https://geckwiki.com/index.php?title=SetActiveEffectsInfo) | jip-pp-ln | no row |
| [`SetActorUnarmedEffect`](https://geckwiki.com/index.php?title=SetActorUnarmedEffect) | jip-ln | no row |
| [`SetAddictionChance`](https://geckwiki.com/index.php?title=SetAddictionChance) | jip-ln | no row |
| [`SetAddictionEffect`](https://geckwiki.com/index.php?title=SetAddictionEffect) | jip-ln | no row |
| [`SetBaseEffectFlag`](https://geckwiki.com/index.php?title=SetBaseEffectFlag) | jip-ln | no row |
| [`SetBaseEffectScript`](https://geckwiki.com/index.php?title=SetBaseEffectScript) | jip-ln | no row |
| [`SetCurrentQuest`](https://geckwiki.com/index.php?title=SetCurrentQuest) | xnvse, fose | row |
| [`SetDialogueInfoFlags`](https://geckwiki.com/index.php?title=SetDialogueInfoFlags) | itr-nvse | no row |
| [`SetDialogueTopicEntryAlpha`](https://geckwiki.com/index.php?title=SetDialogueTopicEntryAlpha) | itr-nvse | no row |
| [`SetDialogueTopicHidden`](https://geckwiki.com/index.php?title=SetDialogueTopicHidden) | itr-nvse | no row |
| [`SetDialogueTopicOrder`](https://geckwiki.com/index.php?title=SetDialogueTopicOrder) | itr-nvse | no row |
| [`SetEffectFlag`](https://geckwiki.com/index.php?title=SetEffectFlag) | jip-ln | no row |
| [`SetEffectShaderTexturePath`](https://geckwiki.com/index.php?title=SetEffectShaderTexturePath) | johnnyguitar | no row |
| [`SetEffectShaderTraitNumeric`](https://geckwiki.com/index.php?title=SetEffectShaderTraitNumeric) | johnnyguitar | no row |
| [`SetIngestibleFlag`](https://geckwiki.com/index.php?title=SetIngestibleFlag) | jip-ln | no row |
| [`SetNthEffectBase`](https://geckwiki.com/index.php?title=SetNthEffectBase) | jip-ln | no row |
| [`SetNthEffectTraitNumeric`](https://geckwiki.com/index.php?title=SetNthEffectTraitNumeric) | jip-ln | no row |
| [`SetObjectEffect`](https://geckwiki.com/index.php?title=SetObjectEffect) | jip-ln, command-extender | no row |
| `SetObjectiveCompleted`, page wanted, [named here](https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial) | vanilla | body |
| `SetObjectiveDisplayed`, page wanted, [named here](https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial) | vanilla | body |
| [`SetObjectiveNthTarget`](https://geckwiki.com/index.php?title=SetObjectiveNthTarget) | jip-ln | no row |
| [`SetObjectiveText`](https://geckwiki.com/index.php?title=SetObjectiveText) | jip-ln | no row |
| [`SetQuestDelay`](https://geckwiki.com/index.php?title=SetQuestDelay) | vanilla | body |
| [`SetQuestFlag`](https://geckwiki.com/index.php?title=SetQuestFlag) | jip-ln | no row |
| [`SetQuestItem`](https://geckwiki.com/index.php?title=SetQuestItem) | xnvse, fose | row |
| `SetQuestObject`, page wanted, [named here](https://geckwiki.com/index.php?title=SetQuestItem) | vanilla | row |
| [`SetSaidOnce`](https://geckwiki.com/index.php?title=SetSaidOnce) | johnnyguitar | no row |
| `SetStage`, page wanted, [named here](https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Basic_Quest) | vanilla | body |
| [`SetStageAlt`](https://geckwiki.com/index.php?title=SetStageAlt) | jip-ln | no row |
| `SetTalkingActivatorActor`, page wanted, [named here](https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)) | vanilla | row |
| `StartConversation`, page wanted, [named here](https://geckwiki.com/index.php?title=How_to_script_conversation_between_two_or_more_NPCs) | vanilla | row |
| `StartQuest`, page wanted, [named here](https://geckwiki.com/index.php?title=Quest_scripts) | vanilla | body |
| `StopMagicShaderVisuals`, page wanted, [named here](https://geckwiki.com/index.php?title=GetPlayingEffectShaders) | vanilla | row |
| `StopQuest`, page wanted, [named here](https://geckwiki.com/index.php?title=Quest_scripts) | vanilla | body |
| [`ToggleQuestMessages`](https://geckwiki.com/index.php?title=ToggleQuestMessages) | showoff | no row |
| [`TopicGetAllTopicInfos`](https://geckwiki.com/index.php?title=TopicGetAllTopicInfos) | sup | no row |
| [`TopicGetType`](https://geckwiki.com/index.php?title=TopicGetType) | sup | no row |
| [`TopicInfoAddChoice`](https://geckwiki.com/index.php?title=TopicInfoAddChoice) | sup | no row |
| [`TopicInfoGetAllChoices`](https://geckwiki.com/index.php?title=TopicInfoGetAllChoices) | sup | no row |
| [`TopicInfoGetChoiceCount`](https://geckwiki.com/index.php?title=TopicInfoGetChoiceCount) | sup | no row |
| [`TopicInfoGetResponseStrings`](https://geckwiki.com/index.php?title=TopicInfoGetResponseStrings) | showoff | no row |
| [`TopicInfoHasChoice`](https://geckwiki.com/index.php?title=TopicInfoHasChoice) | sup | no row |
| [`TopicInfoReplaceChoice`](https://geckwiki.com/index.php?title=TopicInfoReplaceChoice) | sup | no row |
| [`TopicInfoSetFlagsHigh`](https://geckwiki.com/index.php?title=TopicInfoSetFlagsHigh) | sup | no row |
| [`TopicInfoSetFlagsLow`](https://geckwiki.com/index.php?title=TopicInfoSetFlagsLow) | sup | no row |
| [`TopicInfoSetNthResponseString`](https://geckwiki.com/index.php?title=TopicInfoSetNthResponseString) | showoff | no row |
| [`TopicInfoSetPrompt`](https://geckwiki.com/index.php?title=TopicInfoSetPrompt) | sup | no row |
| [`TopicInfoSetResponseStrings`](https://geckwiki.com/index.php?title=TopicInfoSetResponseStrings) | showoff | no row |
| [`TopicInfoSetSaidOnce`](https://geckwiki.com/index.php?title=TopicInfoSetSaidOnce) | sup | no row |
| [`TopicSetFlags`](https://geckwiki.com/index.php?title=TopicSetFlags) | sup | no row |
| [`TopicSetPriority`](https://geckwiki.com/index.php?title=TopicSetPriority) | sup | no row |
| `TriggerScreenSplatter`, page wanted, [named here](https://geckwiki.com/index.php?title=TriggerScreenSplatterEx) | vanilla | row |

## 12. Sound, music, radio

| Function | Origins | State |
| --- | --- | --- |
| [`AudioMarkerGetController`](https://geckwiki.com/index.php?title=AudioMarkerGetController) | johnnyguitar | no row |
| [`AudioMarkerGetCurrent`](https://geckwiki.com/index.php?title=AudioMarkerGetCurrent) | johnnyguitar | no row |
| [`AudioMarkerGetProperty`](https://geckwiki.com/index.php?title=AudioMarkerGetProperty) | johnnyguitar | no row |
| [`AudioMarkerSetController`](https://geckwiki.com/index.php?title=AudioMarkerSetController) | johnnyguitar | no row |
| [`AudioMarkerSetProperty`](https://geckwiki.com/index.php?title=AudioMarkerSetProperty) | johnnyguitar | no row |
| [`ChangeRadioTrack`](https://geckwiki.com/index.php?title=ChangeRadioTrack) | itr-nvse | no row |
| [`ClearRadioQueue`](https://geckwiki.com/index.php?title=ClearRadioQueue) | itr-nvse | no row |
| [`GetAllGameRadios`](https://geckwiki.com/index.php?title=GetAllGameRadios) | johnnyguitar | no row |
| [`GetAvailableRadios`](https://geckwiki.com/index.php?title=GetAvailableRadios) | johnnyguitar | no row |
| [`GetContainerSound`](https://geckwiki.com/index.php?title=GetContainerSound) | johnnyguitar | no row |
| [`GetGameVolume`](https://geckwiki.com/index.php?title=GetGameVolume) | jip-ln, butcherpete-fose | no row |
| [`GetIngestibleConsumeSound`](https://geckwiki.com/index.php?title=GetIngestibleConsumeSound) | showoff | no row |
| [`GetMediaSetTraitNumeric`](https://geckwiki.com/index.php?title=GetMediaSetTraitNumeric) | johnnyguitar | no row |
| [`GetMediaSetTraitSound`](https://geckwiki.com/index.php?title=GetMediaSetTraitSound) | johnnyguitar | no row |
| [`GetMediaSetTraitString`](https://geckwiki.com/index.php?title=GetMediaSetTraitString) | johnnyguitar | no row |
| [`GetMusicTypeDB`](https://geckwiki.com/index.php?title=GetMusicTypeDB) | johnnyguitar | no row |
| [`GetMusicTypePath`](https://geckwiki.com/index.php?title=GetMusicTypePath) | johnnyguitar | no row |
| [`GetPickupSound`](https://geckwiki.com/index.php?title=GetPickupSound) | jip-ln | no row |
| [`GetPlayingRadioText`](https://geckwiki.com/index.php?title=GetPlayingRadioText) | itr-nvse | no row |
| [`GetPlayingRadioTrack`](https://geckwiki.com/index.php?title=GetPlayingRadioTrack) | itr-nvse | no row |
| [`GetPlayingRadioTrackFileName`](https://geckwiki.com/index.php?title=GetPlayingRadioTrackFileName) | itr-nvse | no row |
| [`GetPutdownSound`](https://geckwiki.com/index.php?title=GetPutdownSound) | jip-ln | no row |
| [`GetRadioBroadcastType`](https://geckwiki.com/index.php?title=GetRadioBroadcastType) | jip-ln, butcherpete-fose | no row |
| [`GetRadioPosRef`](https://geckwiki.com/index.php?title=GetRadioPosRef) | jip-ln, butcherpete-fose | no row |
| [`GetRadioQueueSize`](https://geckwiki.com/index.php?title=GetRadioQueueSize) | itr-nvse | no row |
| [`GetRadioRadius`](https://geckwiki.com/index.php?title=GetRadioRadius) | jip-ln, butcherpete-fose | no row |
| [`GetRadioStatic`](https://geckwiki.com/index.php?title=GetRadioStatic) | jip-ln, butcherpete-fose | no row |
| [`GetSoundFlag`](https://geckwiki.com/index.php?title=GetSoundFlag) | jip-ln | no row |
| [`GetSoundPlayers`](https://geckwiki.com/index.php?title=GetSoundPlayers) | jip-ln | no row |
| [`GetSoundSourceFile`](https://geckwiki.com/index.php?title=GetSoundSourceFile) | jip-ln | no row |
| [`GetSoundTraitNumeric`](https://geckwiki.com/index.php?title=GetSoundTraitNumeric) | jip-ln | no row |
| [`IsCombatMusicEnabled`](https://geckwiki.com/index.php?title=IsCombatMusicEnabled) | johnnyguitar, butcherpete-fose | no row |
| [`IsMusicPlaying`](https://geckwiki.com/index.php?title=IsMusicPlaying) | jip-ln | no row |
| [`IsRadioPlaying`](https://geckwiki.com/index.php?title=IsRadioPlaying) | itr-nvse | no row |
| [`IsRadioRef`](https://geckwiki.com/index.php?title=IsRadioRef) | jip-ln, butcherpete-fose | no row |
| [`IsRadioRefPlaying`](https://geckwiki.com/index.php?title=IsRadioRefPlaying) | johnnyguitar | no row |
| [`IsSoundPlaying`](https://geckwiki.com/index.php?title=IsSoundPlaying) | jip-ln, butcherpete-fose | no row |
| [`IsSoundPlayingFromPath`](https://geckwiki.com/index.php?title=IsSoundPlayingFromPath) | johnnyguitar | no row |
| [`PlayMusic`](https://geckwiki.com/index.php?title=PlayMusic) | vanilla | row |
| [`PlayRadioFile`](https://geckwiki.com/index.php?title=PlayRadioFile) | itr-nvse | no row |
| `PlaySound`, page wanted, [named here](https://geckwiki.com/index.php?title=StopSound) | vanilla | row |
| `PlaySound3D`, page wanted, [named here](https://geckwiki.com/index.php?title=StopSound) | vanilla | row |
| [`PlaySound3DFromPath`](https://geckwiki.com/index.php?title=PlaySound3DFromPath) | johnnyguitar | no row |
| [`PlaySound3DNode`](https://geckwiki.com/index.php?title=PlaySound3DNode) | jip-ln | no row |
| [`PlaySoundFade`](https://geckwiki.com/index.php?title=PlaySoundFade) | johnnyguitar, butcherpete-fose | no row |
| [`PlaySoundFile`](https://geckwiki.com/index.php?title=PlaySoundFile) | johnnyguitar | no row |
| [`PlaySoundFromPath`](https://geckwiki.com/index.php?title=PlaySoundFromPath) | johnnyguitar | no row |
| [`QueueRadioTrack`](https://geckwiki.com/index.php?title=QueueRadioTrack) | itr-nvse | no row |
| [`SetContainerSound`](https://geckwiki.com/index.php?title=SetContainerSound) | johnnyguitar | no row |
| [`SetExplosionSound`](https://geckwiki.com/index.php?title=SetExplosionSound) | johnnyguitar | no row |
| [`SetGameVolume`](https://geckwiki.com/index.php?title=SetGameVolume) | jip-ln, butcherpete-fose | no row |
| [`SetIngestibleConsumeSound`](https://geckwiki.com/index.php?title=SetIngestibleConsumeSound) | showoff | no row |
| [`SetMediaSetTraitNumeric`](https://geckwiki.com/index.php?title=SetMediaSetTraitNumeric) | johnnyguitar | no row |
| [`SetMediaSetTraitSound`](https://geckwiki.com/index.php?title=SetMediaSetTraitSound) | johnnyguitar | no row |
| [`SetMediaSetTraitString`](https://geckwiki.com/index.php?title=SetMediaSetTraitString) | johnnyguitar | no row |
| [`SetMusicState`](https://geckwiki.com/index.php?title=SetMusicState) | jip-ln | no row |
| [`SetMusicTypeDB`](https://geckwiki.com/index.php?title=SetMusicTypeDB) | johnnyguitar | no row |
| `SetNPCRadio`, page wanted, [named here](https://geckwiki.com/index.php?title=IsRadioRef) | vanilla | row |
| [`SetPickupSound`](https://geckwiki.com/index.php?title=SetPickupSound) | jip-ln | no row |
| [`SetProjectileSound`](https://geckwiki.com/index.php?title=SetProjectileSound) | johnnyguitar | no row |
| [`SetPutdownSound`](https://geckwiki.com/index.php?title=SetPutdownSound) | jip-ln | no row |
| [`SetRadioBroadcastType`](https://geckwiki.com/index.php?title=SetRadioBroadcastType) | jip-ln, butcherpete-fose | no row |
| [`SetRadioPosRef`](https://geckwiki.com/index.php?title=SetRadioPosRef) | jip-ln, butcherpete-fose | no row |
| [`SetRadioQueueLoop`](https://geckwiki.com/index.php?title=SetRadioQueueLoop) | itr-nvse | no row |
| [`SetRadioRadius`](https://geckwiki.com/index.php?title=SetRadioRadius) | jip-ln, butcherpete-fose | no row |
| [`SetRadioStatic`](https://geckwiki.com/index.php?title=SetRadioStatic) | jip-ln, butcherpete-fose | no row |
| [`SetSoundFlag`](https://geckwiki.com/index.php?title=SetSoundFlag) | jip-ln | no row |
| [`SetSoundSourceFile`](https://geckwiki.com/index.php?title=SetSoundSourceFile) | jip-ln | no row |
| [`SetSoundTraitNumeric`](https://geckwiki.com/index.php?title=SetSoundTraitNumeric) | jip-ln | no row |
| [`SetUIUpdateSound`](https://geckwiki.com/index.php?title=SetUIUpdateSound) | johnnyguitar | no row |
| [`StopSound`](https://geckwiki.com/index.php?title=StopSound) | jip-ln, butcherpete-fose | no row |
| [`StopSound3DFromPath`](https://geckwiki.com/index.php?title=StopSound3DFromPath) | johnnyguitar | no row |
| [`StopSoundAlt`](https://geckwiki.com/index.php?title=StopSoundAlt) | johnnyguitar, butcherpete-fose | no row |
| [`StopSoundFromPath`](https://geckwiki.com/index.php?title=StopSoundFromPath) | johnnyguitar | no row |
| [`ToggleCombatMusic`](https://geckwiki.com/index.php?title=ToggleCombatMusic) | johnnyguitar, butcherpete-fose | no row |
| [`TuneRadioRef`](https://geckwiki.com/index.php?title=TuneRadioRef) | johnnyguitar | no row |

## 13. Weather, light, water, textures, grass

| Function | Origins | State |
| --- | --- | --- |
| [`ActivateAnim`](https://geckwiki.com/index.php?title=ActivateAnim) | knvse | no row |
| [`AddAnimTextKey`](https://geckwiki.com/index.php?title=AddAnimTextKey) | knvse | no row |
| [`AllowAttack`](https://geckwiki.com/index.php?title=AllowAttack) | knvse | no row |
| [`BlendToAnim`](https://geckwiki.com/index.php?title=BlendToAnim) | knvse | no row |
| [`BlendToAnimFromPose`](https://geckwiki.com/index.php?title=BlendToAnimFromPose) | knvse | no row |
| `CanHaveFlames`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`ClearRegionWeathers`](https://geckwiki.com/index.php?title=ClearRegionWeathers) | johnnyguitar | body |
| [`ClimateAddWeatherType`](https://geckwiki.com/index.php?title=ClimateAddWeatherType) | jip-ln | body |
| [`ClimateRemoveWeatherType`](https://geckwiki.com/index.php?title=ClimateRemoveWeatherType) | jip-ln | body |
| [`con_SetCameraFOV`](https://fose.silverlock.org/fose_command_doc.html) | fose | no row |
| [`CopyAnimationsToForm`](https://geckwiki.com/index.php?title=CopyAnimationsToForm) | knvse | no row |
| [`CrossFadeAnims`](https://geckwiki.com/index.php?title=CrossFadeAnims) | knvse | no row |
| [`DeactivateAnim`](https://geckwiki.com/index.php?title=DeactivateAnim) | knvse | no row |
| [`ForceClimate`](https://geckwiki.com/index.php?title=ForceClimate) | jip-ln, butcherpete-fose | body |
| [`ForceHitStaggerReaction`](https://geckwiki.com/index.php?title=ForceHitStaggerReaction) | showoff | no row |
| [`ForceRecoilAnim`](https://geckwiki.com/index.php?title=ForceRecoilAnim) | showoff | no row |
| [`GetActiveAnims`](https://geckwiki.com/index.php?title=GetActiveAnims) | knvse | no row |
| [`GetActiveIMODs`](https://geckwiki.com/index.php?title=GetActiveIMODs) | jip-ln | no row |
| [`GetAimZoomFirstPersonOnly`](https://geckwiki.com/index.php?title=GetAimZoomFirstPersonOnly) | itr-nvse | no row |
| `GetAnimAction`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetAnimationAttributes`](https://geckwiki.com/index.php?title=GetAnimationAttributes) | knvse | no row |
| [`GetAnimationsByAnimGroup`](https://geckwiki.com/index.php?title=GetAnimationsByAnimGroup) | knvse | no row |
| [`GetAnimCurrentTime`](https://geckwiki.com/index.php?title=GetAnimCurrentTime) | knvse | no row |
| [`GetCalculatedAngleXForTFCCamera`](https://geckwiki.com/index.php?title=GetCalculatedAngleXForTFCCamera) | sup | no row |
| [`GetCalculatedAngleZForTFCCamera`](https://geckwiki.com/index.php?title=GetCalculatedAngleZForTFCCamera) | sup | no row |
| [`GetClimateNightSkyModel`](https://geckwiki.com/index.php?title=GetClimateNightSkyModel) | jip-ln | body |
| [`GetClimateNthWeatherChance`](https://geckwiki.com/index.php?title=GetClimateNthWeatherChance) | jip-ln | body |
| [`GetClimateNthWeatherGlobal`](https://geckwiki.com/index.php?title=GetClimateNthWeatherGlobal) | jip-ln | body |
| [`GetClimateNthWeatherType`](https://geckwiki.com/index.php?title=GetClimateNthWeatherType) | jip-ln | body |
| [`GetClimateNumWeatherTypes`](https://geckwiki.com/index.php?title=GetClimateNumWeatherTypes) | jip-ln | body |
| [`GetClimateSunGlareTexture`](https://geckwiki.com/index.php?title=GetClimateSunGlareTexture) | jip-ln | body |
| [`GetClimateSunTexture`](https://geckwiki.com/index.php?title=GetClimateSunTexture) | jip-ln | body |
| [`GetClimateTraitNumeric`](https://geckwiki.com/index.php?title=GetClimateTraitNumeric) | jip-ln, butcherpete-fose | body |
| [`GetCrosshairWater`](https://geckwiki.com/index.php?title=GetCrosshairWater) | jip-ln | no row |
| [`GetCurrentClimate`](https://geckwiki.com/index.php?title=GetCurrentClimate) | jip-ln, butcherpete-fose | body |
| [`GetCurrentSkyColor`](https://geckwiki.com/index.php?title=GetCurrentSkyColor) | johnnyguitar | no row |
| [`GetCurrentWeather`](https://geckwiki.com/index.php?title=GetCurrentWeather) | jip-ln, command-extender | body |
| `GetCurrentWeatherPercent`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetGlobalAnimTime`](https://geckwiki.com/index.php?title=GetGlobalAnimTime) | knvse | no row |
| [`GetGrassModel`](https://geckwiki.com/index.php?title=GetGrassModel) | jip-ln | no row |
| [`GetGrassTraitNumeric`](https://geckwiki.com/index.php?title=GetGrassTraitNumeric) | jip-ln | no row |
| `GetIdleDoneOnce`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetImageSpaceModTrait`](https://geckwiki.com/index.php?title=GetImageSpaceModTrait) | jip-ln, butcherpete-fose | no row |
| [`GetImageSpaceTrait`](https://geckwiki.com/index.php?title=GetImageSpaceTrait) | jip-ln, butcherpete-fose | no row |
| [`GetIMODAnimatable`](https://geckwiki.com/index.php?title=GetIMODAnimatable) | johnnyguitar | no row |
| [`GetInteriorLightingTraitNumeric`](https://geckwiki.com/index.php?title=GetInteriorLightingTraitNumeric) | johnnyguitar | body |
| `GetIsCurrentWeather`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| [`GetLandTextureNthGrass`](https://geckwiki.com/index.php?title=GetLandTextureNthGrass) | jip-ln | no row |
| [`GetLandTextureNumGrasses`](https://geckwiki.com/index.php?title=GetLandTextureNumGrasses) | jip-ln | no row |
| [`GetLandTextureTextureSet`](https://geckwiki.com/index.php?title=GetLandTextureTextureSet) | jip-ln | no row |
| [`GetLandTextureTraitNumeric`](https://geckwiki.com/index.php?title=GetLandTextureTraitNumeric) | jip-ln | no row |
| [`GetLandTextureUnderFeet`](https://geckwiki.com/index.php?title=GetLandTextureUnderFeet) | johnnyguitar | no row |
| [`GetLightFlag`](https://geckwiki.com/index.php?title=GetLightFlag) | jip-ln, butcherpete-fose | body |
| [`GetLightingTemplateCell`](https://geckwiki.com/index.php?title=GetLightingTemplateCell) | johnnyguitar | body |
| [`GetLightingTemplateTraitNumeric`](https://geckwiki.com/index.php?title=GetLightingTemplateTraitNumeric) | johnnyguitar, butcherpete-fose | body |
| [`GetLightTraitNumeric`](https://geckwiki.com/index.php?title=GetLightTraitNumeric) | jip-ln, butcherpete-fose | body |
| [`GetMoonAngle`](https://geckwiki.com/index.php?title=GetMoonAngle) | vheyes-nvse | no row |
| [`GetMoonDoomState`](https://geckwiki.com/index.php?title=GetMoonDoomState) | vheyes-nvse | no row |
| [`GetNthRegionWeatherChance`](https://geckwiki.com/index.php?title=GetNthRegionWeatherChance) | johnnyguitar | body |
| [`GetNthRegionWeatherGlobal`](https://geckwiki.com/index.php?title=GetNthRegionWeatherGlobal) | johnnyguitar | body |
| [`GetNthRegionWeatherType`](https://geckwiki.com/index.php?title=GetNthRegionWeatherType) | johnnyguitar | body |
| [`GetOutgoingWeather`](https://geckwiki.com/index.php?title=GetOutgoingWeather) | climate-control | body |
| [`GetPlayingAnimBySequenceType`](https://geckwiki.com/index.php?title=GetPlayingAnimBySequenceType) | knvse | no row |
| [`GetPlayingAnimSequencePaths`](https://geckwiki.com/index.php?title=GetPlayingAnimSequencePaths) | knvse | no row |
| [`GetRadius`](https://geckwiki.com/index.php?title=GetRadius) | jip-ln | body |
| [`GetRegionWeatherOverride`](https://geckwiki.com/index.php?title=GetRegionWeatherOverride) | johnnyguitar | body |
| [`GetRegionWeatherPriority`](https://geckwiki.com/index.php?title=GetRegionWeatherPriority) | johnnyguitar | body |
| [`GetRegionWeathers`](https://geckwiki.com/index.php?title=GetRegionWeathers) | johnnyguitar | no row |
| [`GetSequenceAnimGroup`](https://geckwiki.com/index.php?title=GetSequenceAnimGroup) | johnnyguitar, command-extender | no row |
| [`GetTextureFormat`](https://geckwiki.com/index.php?title=GetTextureFormat) | johnnyguitar | no row |
| [`GetTextureHeight`](https://geckwiki.com/index.php?title=GetTextureHeight) | johnnyguitar | no row |
| [`GetTextureMipMapCount`](https://geckwiki.com/index.php?title=GetTextureMipMapCount) | johnnyguitar | no row |
| [`GetTextureSetFlag`](https://geckwiki.com/index.php?title=GetTextureSetFlag) | jip-ln | no row |
| [`GetTextureSetTexture`](https://geckwiki.com/index.php?title=GetTextureSetTexture) | jip-ln | no row |
| [`GetTextureSetTraitNumeric`](https://geckwiki.com/index.php?title=GetTextureSetTraitNumeric) | jip-ln | no row |
| [`GetTextureWidth`](https://geckwiki.com/index.php?title=GetTextureWidth) | johnnyguitar | no row |
| [`GetTFCAngle`](https://geckwiki.com/index.php?title=GetTFCAngle) | sup | no row |
| [`GetTFCAngleEx`](https://geckwiki.com/index.php?title=GetTFCAngleEx) | sup | no row |
| [`GetTFCPos`](https://geckwiki.com/index.php?title=GetTFCPos) | sup | no row |
| [`GetTFCPosEx`](https://geckwiki.com/index.php?title=GetTFCPosEx) | sup | no row |
| [`GetTFCRot`](https://geckwiki.com/index.php?title=GetTFCRot) | sup | no row |
| [`GetTFCRotEx`](https://geckwiki.com/index.php?title=GetTFCRotEx) | sup | no row |
| [`GetWaterFormEffect`](https://geckwiki.com/index.php?title=GetWaterFormEffect) | jip-ln | no row |
| [`GetWaterNoiseTexture`](https://geckwiki.com/index.php?title=GetWaterNoiseTexture) | jip-ln | no row |
| [`GetWaterSound`](https://geckwiki.com/index.php?title=GetWaterSound) | jip-ln | no row |
| [`GetWaterTrait`](https://geckwiki.com/index.php?title=GetWaterTrait) | jip-ln | no row |
| [`GetWeatherImageSpaceMod`](https://geckwiki.com/index.php?title=GetWeatherImageSpaceMod) | jip-ln, butcherpete-fose | body |
| [`GetWeatherPrecipitationModel`](https://geckwiki.com/index.php?title=GetWeatherPrecipitationModel) | jip-ln | body |
| [`GetWeatherRGBColor`](https://geckwiki.com/index.php?title=GetWeatherRGBColor) | jip-ln | body |
| [`GetWeatherTexture`](https://geckwiki.com/index.php?title=GetWeatherTexture) | jip-ln | body |
| [`GetWeatherTraitNumeric`](https://geckwiki.com/index.php?title=GetWeatherTraitNumeric) | jip-ln | body |
| [`GetWindDirection`](https://geckwiki.com/index.php?title=GetWindDirection) | jip-ln, butcherpete-fose | body |
| `GetWindSpeed`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`GetWorldspaceWaterType`](https://geckwiki.com/index.php?title=GetWorldspaceWaterType) | jip-ln | no row |
| `HasFlames`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`IsAnimPlayingAlt`](https://geckwiki.com/index.php?title=IsAnimPlayingAlt) | knvse | no row |
| [`IsAnimSequencePlaying`](https://geckwiki.com/index.php?title=IsAnimSequencePlaying) | knvse | no row |
| `IsCloudy`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsIdlePlaying`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsLastIdlePlayed`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsPleasant`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| `IsRaining`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | row |
| `IsSnowing`, page wanted, [named here](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) | vanilla | no row |
| [`IsWeatherInRegion`](https://geckwiki.com/index.php?title=IsWeatherInRegion) | johnnyguitar | body |
| [`LandTextureAddGrass`](https://geckwiki.com/index.php?title=LandTextureAddGrass) | jip-ln | no row |
| [`LandTextureRemoveGrass`](https://geckwiki.com/index.php?title=LandTextureRemoveGrass) | jip-ln | no row |
| [`PlayAnimationPath`](https://geckwiki.com/index.php?title=PlayAnimationPath) | knvse | no row |
| [`PlayAnimSequence`](https://geckwiki.com/index.php?title=PlayAnimSequence) | jip-ln | no row |
| [`RefreshCurrentClimate`](https://geckwiki.com/index.php?title=RefreshCurrentClimate) | jip-ln, butcherpete-fose | body |
| [`RefreshIdle`](https://geckwiki.com/index.php?title=RefreshIdle) | johnnyguitar, butcherpete-fose | no row |
| [`RemoveRegionWeather`](https://geckwiki.com/index.php?title=RemoveRegionWeather) | johnnyguitar | body |
| [`SetActorAnimationPath`](https://geckwiki.com/index.php?title=SetActorAnimationPath) | knvse | no row |
| [`SetAimZoomFirstPersonOnly`](https://geckwiki.com/index.php?title=SetAimZoomFirstPersonOnly) | itr-nvse | no row |
| [`SetAnimAdditive`](https://geckwiki.com/index.php?title=SetAnimAdditive) | knvse | no row |
| [`SetAnimCurrentTime`](https://geckwiki.com/index.php?title=SetAnimCurrentTime) | knvse | no row |
| [`SetAnimTextKeys`](https://geckwiki.com/index.php?title=SetAnimTextKeys) | knvse | no row |
| [`SetAnimWeight`](https://geckwiki.com/index.php?title=SetAnimWeight) | knvse | no row |
| [`SetCameraAngle`](https://geckwiki.com/index.php?title=SetCameraAngle) | itr-nvse | no row |
| [`SetClimateNightSkyModel`](https://geckwiki.com/index.php?title=SetClimateNightSkyModel) | jip-ln | body |
| [`SetClimateSunGlareTexture`](https://geckwiki.com/index.php?title=SetClimateSunGlareTexture) | jip-ln, butcherpete-fose | body |
| [`SetClimateSunTexture`](https://geckwiki.com/index.php?title=SetClimateSunTexture) | jip-ln, butcherpete-fose | body |
| [`SetClimateTraitNumeric`](https://geckwiki.com/index.php?title=SetClimateTraitNumeric) | jip-ln, butcherpete-fose | body |
| [`SetCurrentClimate`](https://geckwiki.com/index.php?title=SetCurrentClimate) | jip-ln, butcherpete-fose | body |
| [`SetDialogueCameraAngle`](https://geckwiki.com/index.php?title=SetDialogueCameraAngle) | itr-nvse | no row |
| [`SetDialogueCameraDolly`](https://geckwiki.com/index.php?title=SetDialogueCameraDolly) | itr-nvse | no row |
| [`SetDialogueCameraEnabled`](https://geckwiki.com/index.php?title=SetDialogueCameraEnabled) | itr-nvse | no row |
| [`SetDialogueCameraFixedAngle`](https://geckwiki.com/index.php?title=SetDialogueCameraFixedAngle) | itr-nvse | no row |
| [`SetDialogueCameraMode`](https://geckwiki.com/index.php?title=SetDialogueCameraMode) | itr-nvse | no row |
| [`SetDialogueCameraShake`](https://geckwiki.com/index.php?title=SetDialogueCameraShake) | itr-nvse | no row |
| [`SetGlobalAnimTime`](https://geckwiki.com/index.php?title=SetGlobalAnimTime) | knvse | no row |
| [`SetGrassModel`](https://geckwiki.com/index.php?title=SetGrassModel) | jip-ln | no row |
| [`SetGrassTraitNumeric`](https://geckwiki.com/index.php?title=SetGrassTraitNumeric) | jip-ln | no row |
| [`SetImageSpaceModTrait`](https://geckwiki.com/index.php?title=SetImageSpaceModTrait) | jip-ln, butcherpete-fose | no row |
| [`SetImageSpaceTrait`](https://geckwiki.com/index.php?title=SetImageSpaceTrait) | jip-ln, butcherpete-fose | no row |
| [`SetIMODAnimatable`](https://geckwiki.com/index.php?title=SetIMODAnimatable) | johnnyguitar | no row |
| [`SetInteriorLightingTraitNumeric`](https://geckwiki.com/index.php?title=SetInteriorLightingTraitNumeric) | johnnyguitar | body |
| [`SetLandTextureTextureSet`](https://geckwiki.com/index.php?title=SetLandTextureTextureSet) | jip-ln, butcherpete-fose | no row |
| [`SetLandTextureTraitNumeric`](https://geckwiki.com/index.php?title=SetLandTextureTraitNumeric) | jip-ln | no row |
| [`SetLightFlag`](https://geckwiki.com/index.php?title=SetLightFlag) | jip-ln, butcherpete-fose | body |
| [`SetLightingTemplateCell`](https://geckwiki.com/index.php?title=SetLightingTemplateCell) | johnnyguitar | body |
| [`SetLightingTemplateTraitNumeric`](https://geckwiki.com/index.php?title=SetLightingTemplateTraitNumeric) | johnnyguitar, butcherpete-fose | body |
| [`SetLightTraitNumeric`](https://geckwiki.com/index.php?title=SetLightTraitNumeric) | jip-ln, butcherpete-fose | body |
| [`SetMoonDoom`](https://geckwiki.com/index.php?title=SetMoonDoom) | vheyes-nvse | no row |
| [`SetMoonDoomSet`](https://geckwiki.com/index.php?title=SetMoonDoomSet) | vheyes-nvse | no row |
| [`SetMoonFade`](https://geckwiki.com/index.php?title=SetMoonFade) | vheyes-nvse | no row |
| [`SetMoonFull`](https://geckwiki.com/index.php?title=SetMoonFull) | vheyes-nvse | no row |
| [`SetMoonGrowth`](https://geckwiki.com/index.php?title=SetMoonGrowth) | vheyes-nvse | no row |
| [`SetMoonScale`](https://geckwiki.com/index.php?title=SetMoonScale) | vheyes-nvse | no row |
| [`SetMoonShadowMult`](https://geckwiki.com/index.php?title=SetMoonShadowMult) | vheyes-nvse | no row |
| [`SetRadius`](https://geckwiki.com/index.php?title=SetRadius) | jip-ln | body |
| [`SetRegionWeatherOverride`](https://geckwiki.com/index.php?title=SetRegionWeatherOverride) | johnnyguitar | body |
| [`SetRegionWeatherPriority`](https://geckwiki.com/index.php?title=SetRegionWeatherPriority) | johnnyguitar | body |
| [`SetTextureSetFlag`](https://geckwiki.com/index.php?title=SetTextureSetFlag) | jip-ln | no row |
| [`SetTextureSetTexture`](https://geckwiki.com/index.php?title=SetTextureSetTexture) | jip-ln, butcherpete-fose | no row |
| [`SetTextureSetTraitNumeric`](https://geckwiki.com/index.php?title=SetTextureSetTraitNumeric) | jip-ln | no row |
| [`SetTFCAngle`](https://geckwiki.com/index.php?title=SetTFCAngle) | sup | no row |
| [`SetTFCAngleEx`](https://geckwiki.com/index.php?title=SetTFCAngleEx) | sup | no row |
| [`SetTFCPos`](https://geckwiki.com/index.php?title=SetTFCPos) | sup | no row |
| [`SetTFCPosEx`](https://geckwiki.com/index.php?title=SetTFCPosEx) | sup | no row |
| [`SetTFCRot`](https://geckwiki.com/index.php?title=SetTFCRot) | sup | no row |
| [`SetTFCRotEx`](https://geckwiki.com/index.php?title=SetTFCRotEx) | sup | no row |
| [`SetWaterFormEffect`](https://geckwiki.com/index.php?title=SetWaterFormEffect) | jip-ln | no row |
| [`SetWaterNoiseTexture`](https://geckwiki.com/index.php?title=SetWaterNoiseTexture) | jip-ln | no row |
| [`SetWaterSound`](https://geckwiki.com/index.php?title=SetWaterSound) | jip-ln | no row |
| [`SetWaterTrait`](https://geckwiki.com/index.php?title=SetWaterTrait) | jip-ln | no row |
| [`SetWeaponAnimationPath`](https://geckwiki.com/index.php?title=SetWeaponAnimationPath) | knvse | no row |
| `SetWeather`, page wanted, [named here](https://geckwiki.com/index.php?title=RefreshCurrentClimate) | vanilla | body |
| [`SetWeatherImageSpaceMod`](https://geckwiki.com/index.php?title=SetWeatherImageSpaceMod) | jip-ln, butcherpete-fose | body |
| [`SetWeatherPrecipitationModel`](https://geckwiki.com/index.php?title=SetWeatherPrecipitationModel) | jip-ln, butcherpete-fose | body |
| [`SetWeatherRGBColor`](https://geckwiki.com/index.php?title=SetWeatherRGBColor) | jip-ln | body |
| [`SetWeatherTexture`](https://geckwiki.com/index.php?title=SetWeatherTexture) | jip-ln, butcherpete-fose | body |
| [`SetWeatherTraitNumeric`](https://geckwiki.com/index.php?title=SetWeatherTraitNumeric) | jip-ln | body |
| [`SetWeatherTransitionTimeOverride`](https://geckwiki.com/index.php?title=SetWeatherTransitionTimeOverride) | jip-ln | body |
| [`SetWindDirection`](https://geckwiki.com/index.php?title=SetWindDirection) | jip-ln, butcherpete-fose | body |
| [`SetWorldspaceWaterType`](https://geckwiki.com/index.php?title=SetWorldspaceWaterType) | jip-ln | no row |
| `SwapTexture`, page wanted, [named here](https://geckwiki.com/index.php?title=DrawGraphicsToDDSTextureAndSave) | vanilla | row |
| [`TriggerLightningFX`](https://geckwiki.com/index.php?title=TriggerLightningFX) | jip-ln, butcherpete-fose | body |

## 14. Not sorted on the wiki

| Function | Origins | State |
| --- | --- | --- |
| [`AddAnimation`](https://geckwiki.com/index.php?title=AddAnimation) | xnvse | no row |
| [`AddConditionFormOne`](https://geckwiki.com/index.php?title=AddConditionFormOne) | 1111 | no row |
| [`AddConditionFormThree`](https://geckwiki.com/index.php?title=AddConditionFormThree) | 1111 | no row |
| [`AddConditionFormTwo`](https://geckwiki.com/index.php?title=AddConditionFormTwo) | 1111 | no row |
| [`AddRaceEye`](https://geckwiki.com/index.php?title=AddRaceEye) | itr-nvse | no row |
| [`AddRegionWeather`](https://geckwiki.com/index.php?title=AddRegionWeather) | johnnyguitar | body |
| [`AllocatePlayer`](https://geckwiki.com/index.php?title=AllocatePlayer) | sup | no row |
| [`Ar_Cat`](https://geckwiki.com/index.php?title=Ar_Cat) | jip-ln | no row |
| [`ArmQueuedConsoleCommand`](https://geckwiki.com/index.php?title=ArmQueuedConsoleCommand) | vheyes-nvse | no row |
| [`Break`](https://geckwiki.com/index.php?title=Break) | xnvse | no row |
| [`CallAfterFrames`](https://geckwiki.com/index.php?title=CallAfterFrames) | xnvse | no row |
| [`CallAfterSeconds`](https://geckwiki.com/index.php?title=CallAfterSeconds) | xnvse | no row |
| [`CallForSeconds`](https://geckwiki.com/index.php?title=CallForSeconds) | xnvse | no row |
| [`CallFunctionNextFrame`](https://geckwiki.com/index.php?title=CallFunctionNextFrame) | sup | no row |
| [`CallPerMobileObject`](https://geckwiki.com/index.php?title=CallPerMobileObject) | johnnyguitar | no row |
| [`CallPerMobileObjectEx`](https://geckwiki.com/index.php?title=CallPerMobileObjectEx) | johnnyguitar | no row |
| [`CallPerRef`](https://geckwiki.com/index.php?title=CallPerRef) | johnnyguitar | no row |
| [`CallPerRefEx`](https://geckwiki.com/index.php?title=CallPerRefEx) | johnnyguitar | no row |
| [`CallWhen`](https://geckwiki.com/index.php?title=CallWhen) | xnvse | no row |
| [`CallWhile`](https://geckwiki.com/index.php?title=CallWhile) | xnvse | no row |
| [`CallWhilePerSeconds`](https://geckwiki.com/index.php?title=CallWhilePerSeconds) | xnvse | no row |
| [`CanPathToRef`](https://geckwiki.com/index.php?title=CanPathToRef) | itr-nvse | no row |
| [`ClearDeadActors`](https://geckwiki.com/index.php?title=ClearDeadActors) | jip-ln | no row |
| [`ClearEyeMesh`](https://geckwiki.com/index.php?title=ClearEyeMesh) | itr-nvse | no row |
| [`ClearJIPSavedData`](https://geckwiki.com/index.php?title=ClearJIPSavedData) | jip-ln | no row |
| [`ClearRaceEyes`](https://geckwiki.com/index.php?title=ClearRaceEyes) | itr-nvse | no row |
| [`Con_LoadGame`](https://geckwiki.com/index.php?title=Con_LoadGame) | xnvse, fose | no row |
| [`Con_QuitGame`](https://geckwiki.com/index.php?title=Con_QuitGame) | xnvse, fose | no row |
| [`Con_Save`](https://geckwiki.com/index.php?title=Con_Save) | xnvse, fose | no row |
| [`Con_SetUFOCamSpeedMult`](https://geckwiki.com/index.php?title=Con_SetUFOCamSpeedMult) | xnvse | no row |
| [`Con_TCL`](https://geckwiki.com/index.php?title=Con_TCL) | xnvse | no row |
| [`Con_TFC`](https://geckwiki.com/index.php?title=Con_TFC) | xnvse | no row |
| [`Con_TFIK`](https://geckwiki.com/index.php?title=Con_TFIK) | xnvse | no row |
| [`Console`](https://geckwiki.com/index.php?title=Console) | jip-ln | no row |
| [`Continue`](https://geckwiki.com/index.php?title=Continue) | xnvse | no row |
| [`CreateAnonymousDetectionSoundAt`](https://geckwiki.com/index.php?title=CreateAnonymousDetectionSoundAt) | itr-nvse | no row |
| [`CreateDetectionSoundAt`](https://geckwiki.com/index.php?title=CreateDetectionSoundAt) | itr-nvse | no row |
| [`CreateFormInstance`](https://geckwiki.com/index.php?title=CreateFormInstance) | ppnvse | no row |
| [`CUICreateQueue`](https://geckwiki.com/index.php?title=CUICreateQueue) | cacheui | no row |
| [`CUIGetQueue`](https://geckwiki.com/index.php?title=CUIGetQueue) | cacheui | no row |
| [`CUIGetQueueSize`](https://geckwiki.com/index.php?title=CUIGetQueueSize) | cacheui | no row |
| [`CUIQueueCycle`](https://geckwiki.com/index.php?title=CUIQueueCycle) | cacheui | no row |
| [`CUIQueueFloat`](https://geckwiki.com/index.php?title=CUIQueueFloat) | cacheui | no row |
| [`DeactivateAllHighlightsAlt`](https://geckwiki.com/index.php?title=DeactivateAllHighlightsAlt) | johnnyguitar | no row |
| [`DelAnimation`](https://geckwiki.com/index.php?title=DelAnimation) | xnvse | no row |
| [`DelAnimations`](https://geckwiki.com/index.php?title=DelAnimations) | xnvse | no row |
| [`DeleteConditionFormOne`](https://geckwiki.com/index.php?title=DeleteConditionFormOne) | 1111 | no row |
| [`DeleteConditionFormThree`](https://geckwiki.com/index.php?title=DeleteConditionFormThree) | 1111 | no row |
| [`DeleteConditionFormTwo`](https://geckwiki.com/index.php?title=DeleteConditionFormTwo) | 1111 | no row |
| [`DisableAlt`](https://geckwiki.com/index.php?title=DisableAlt) | showoff, butcherpete-fose | no row |
| [`DisableMuzzleFlashLights`](https://geckwiki.com/index.php?title=DisableMuzzleFlashLights) | johnnyguitar | no row |
| [`DisableNavMeshAlt`](https://geckwiki.com/index.php?title=DisableNavMeshAlt) | jip-ln, command-extender | no row |
| [`DumpCommandWikiDoc`](https://geckwiki.com/index.php?title=DumpCommandWikiDoc) | xnvse | no row |
| [`EnableAlt`](https://geckwiki.com/index.php?title=EnableAlt) | showoff, butcherpete-fose | no row |
| [`EnableNavMeshAlt`](https://geckwiki.com/index.php?title=EnableNavMeshAlt) | jip-ln, command-extender | no row |
| [`EvalConditionListFormOne`](https://geckwiki.com/index.php?title=EvalConditionListFormOne) | 1111 | no row |
| [`EvalConditionListFormThree`](https://geckwiki.com/index.php?title=EvalConditionListFormThree) | 1111 | no row |
| [`EvalConditionListFormTwo`](https://geckwiki.com/index.php?title=EvalConditionListFormTwo) | 1111 | no row |
| [`ExitGame`](https://geckwiki.com/index.php?title=ExitGame) | vanilla | row |
| [`ExitGameAlt`](https://geckwiki.com/index.php?title=ExitGameAlt) | johnnyguitar | no row |
| [`FaceGenGetNthProperty`](https://geckwiki.com/index.php?title=FaceGenGetNthProperty) | johnnyguitar | no row |
| [`FaceGenSetNthProperty`](https://geckwiki.com/index.php?title=FaceGenSetNthProperty) | johnnyguitar | no row |
| [`FakeImpact`](https://geckwiki.com/index.php?title=FakeImpact) | itr-nvse | no row |
| [`FastTravel`](https://geckwiki.com/index.php?title=FastTravel) | ewmb | no row |
| [`FastTravelEx`](https://geckwiki.com/index.php?title=FastTravelEx) | ewmb | no row |
| [`FreezeTime`](https://geckwiki.com/index.php?title=FreezeTime) | jip-ln, command-extender | no row |
| [`GenericAddForm`](https://geckwiki.com/index.php?title=GenericAddForm) | xnvse | no row |
| [`GenericDeleteForm`](https://geckwiki.com/index.php?title=GenericDeleteForm) | xnvse | no row |
| [`GenericGetForm`](https://geckwiki.com/index.php?title=GenericGetForm) | xnvse | no row |
| [`GenericReplaceForm`](https://geckwiki.com/index.php?title=GenericReplaceForm) | xnvse | no row |
| [`GetActorFadeState`](https://geckwiki.com/index.php?title=GetActorFadeState) | showoff | no row |
| [`GetActorValueModifierAlt`](https://geckwiki.com/index.php?title=GetActorValueModifierAlt) | johnnyguitar | no row |
| [`GetAddedItemRefShowOff`](https://geckwiki.com/index.php?title=GetAddedItemRefShowOff) | showoff | no row |
| [`GetAlphaPropertyValue`](https://geckwiki.com/index.php?title=GetAlphaPropertyValue) | johnnyguitar | no row |
| [`GetAlwaysRun`](https://geckwiki.com/index.php?title=GetAlwaysRun) | jip-ln, command-extender | no row |
| [`GetAnglesBetweenPoints`](https://geckwiki.com/index.php?title=GetAnglesBetweenPoints) | jip-ln | no row |
| [`GetAnimObjectIdle`](https://geckwiki.com/index.php?title=GetAnimObjectIdle) | jip-ln | no row |
| [`GetAutoMove`](https://geckwiki.com/index.php?title=GetAutoMove) | jip-ln, command-extender | no row |
| [`GetBaseObject`](https://geckwiki.com/index.php?title=GetBaseObject) | xnvse, fose | row |
| [`GetBodyPartTraitString`](https://geckwiki.com/index.php?title=GetBodyPartTraitString) | johnnyguitar | no row |
| [`GetCalculatedActorSpread`](https://geckwiki.com/index.php?title=GetCalculatedActorSpread) | showoff | no row |
| [`GetCalculatedPos`](https://geckwiki.com/index.php?title=GetCalculatedPos) | sup | no row |
| [`GetCalculatedPosAlt`](https://geckwiki.com/index.php?title=GetCalculatedPosAlt) | sup | no row |
| [`GetCameraFOV`](https://geckwiki.com/index.php?title=GetCameraFOV) | anhnvse | no row |
| [`GetCameraShotFlags`](https://geckwiki.com/index.php?title=GetCameraShotFlags) | johnnyguitar | no row |
| [`GetCameraShotImageSpaceModifier`](https://geckwiki.com/index.php?title=GetCameraShotImageSpaceModifier) | johnnyguitar | no row |
| [`GetCameraShotTraitNumeric`](https://geckwiki.com/index.php?title=GetCameraShotTraitNumeric) | johnnyguitar | no row |
| [`GetCameraTranslation`](https://geckwiki.com/index.php?title=GetCameraTranslation) | johnnyguitar | no row |
| [`GetCellRefs`](https://geckwiki.com/index.php?title=GetCellRefs) | jip-ln | no row |
| [`GetClass`](https://geckwiki.com/index.php?title=GetClass) | xnvse | no row |
| [`GetCommandOpcode`](https://geckwiki.com/index.php?title=GetCommandOpcode) | xnvse | no row |
| [`GetCompassMarkers`](https://geckwiki.com/index.php?title=GetCompassMarkers) | cacheui | no row |
| [`GetConditionFormOneCount`](https://geckwiki.com/index.php?title=GetConditionFormOneCount) | 1111 | no row |
| [`GetConditionFormOneFloat`](https://geckwiki.com/index.php?title=GetConditionFormOneFloat) | 1111 | no row |
| [`GetConditionFormOneForm`](https://geckwiki.com/index.php?title=GetConditionFormOneForm) | 1111 | no row |
| [`GetConditionFormOneInt`](https://geckwiki.com/index.php?title=GetConditionFormOneInt) | 1111 | no row |
| [`GetConditionFormThreeCount`](https://geckwiki.com/index.php?title=GetConditionFormThreeCount) | 1111 | no row |
| [`GetConditionFormThreeFloat`](https://geckwiki.com/index.php?title=GetConditionFormThreeFloat) | 1111 | no row |
| [`GetConditionFormThreeForm`](https://geckwiki.com/index.php?title=GetConditionFormThreeForm) | 1111 | no row |
| [`GetConditionFormThreeInt`](https://geckwiki.com/index.php?title=GetConditionFormThreeInt) | 1111 | no row |
| [`GetConditionFormTwoCount`](https://geckwiki.com/index.php?title=GetConditionFormTwoCount) | 1111 | no row |
| [`GetConditionFormTwoFloat`](https://geckwiki.com/index.php?title=GetConditionFormTwoFloat) | 1111 | no row |
| [`GetConditionFormTwoForm`](https://geckwiki.com/index.php?title=GetConditionFormTwoForm) | 1111 | no row |
| [`GetConditionFormTwoInt`](https://geckwiki.com/index.php?title=GetConditionFormTwoInt) | 1111 | no row |
| [`GetConsoleEcho`](https://geckwiki.com/index.php?title=GetConsoleEcho) | xnvse | no row |
| [`GetContainerRespawns`](https://geckwiki.com/index.php?title=GetContainerRespawns) | jip-ln | no row |
| [`GetEquippedObject`](https://geckwiki.com/index.php?title=GetEquippedObject) | xnvse, fose | row |
| [`GetEquippedWeapon`](https://geckwiki.com/index.php?title=GetEquippedWeapon) | showoff | row |
| [`GetEquippedWeaponRef`](https://geckwiki.com/index.php?title=GetEquippedWeaponRef) | showoff | row |
| [`GetExteriorCellState`](https://geckwiki.com/index.php?title=GetExteriorCellState) | ewmb | no row |
| [`GetFirstRef`](https://geckwiki.com/index.php?title=GetFirstRef) | xnvse, fose | row |
| [`GetFormCountType`](https://geckwiki.com/index.php?title=GetFormCountType) | jip-ln | no row |
| [`GetFormDescription`](https://geckwiki.com/index.php?title=GetFormDescription) | jip-ln | no row |
| [`GetFPS`](https://geckwiki.com/index.php?title=GetFPS) | cacheui | no row |
| [`GetGameDaysPassed`](https://geckwiki.com/index.php?title=GetGameDaysPassed) | jip-ln, butcherpete-fose | row |
| [`GetGameDifficulty`](https://geckwiki.com/index.php?title=GetGameDifficulty) | jip-ln, command-extender | no row |
| [`GetGameLoaded`](https://geckwiki.com/index.php?title=GetGameLoaded) | xnvse, fose | row |
| [`GetGameRestarted`](https://geckwiki.com/index.php?title=GetGameRestarted) | xnvse, fose | row |
| [`GetGitHubLatestReleaseTag`](https://geckwiki.com/index.php?title=GetGitHubLatestReleaseTag) | sup | no row |
| [`GetGlobalTimeMultiplier`](https://geckwiki.com/index.php?title=GetGlobalTimeMultiplier) | jip-ln | no row |
| [`GetGrenadeHoldTime`](https://geckwiki.com/index.php?title=GetGrenadeHoldTime) | johnnyguitar | no row |
| [`GetGrenadeTimeHeld`](https://geckwiki.com/index.php?title=GetGrenadeTimeHeld) | sup | no row |
| [`GetGridsToLoad`](https://geckwiki.com/index.php?title=GetGridsToLoad) | xnvse | no row |
| [`GetHardcoreStageEffect`](https://geckwiki.com/index.php?title=GetHardcoreStageEffect) | jip-ln | no row |
| [`GetHardcoreStageThreshold`](https://geckwiki.com/index.php?title=GetHardcoreStageThreshold) | jip-ln | no row |
| [`GetHardcoreTracking`](https://geckwiki.com/index.php?title=GetHardcoreTracking) | jip-ln | no row |
| [`GetIdleAnimPath`](https://geckwiki.com/index.php?title=GetIdleAnimPath) | jip-ln | no row |
| [`GetIdleLoopTimes`](https://geckwiki.com/index.php?title=GetIdleLoopTimes) | jip-ln | no row |
| [`GetIdleMarkerAnimations`](https://geckwiki.com/index.php?title=GetIdleMarkerAnimations) | johnnyguitar | no row |
| [`GetIdleMarkerTraitNumeric`](https://geckwiki.com/index.php?title=GetIdleMarkerTraitNumeric) | johnnyguitar | no row |
| [`GetInGrid`](https://geckwiki.com/index.php?title=GetInGrid) | xnvse | no row |
| [`GetItemModFlags`](https://geckwiki.com/index.php?title=GetItemModFlags) | itr-nvse | no row |
| [`GetJohnnyPatch`](https://geckwiki.com/index.php?title=GetJohnnyPatch) | johnnyguitar | no row |
| [`GetLightAmountAtPoint`](https://geckwiki.com/index.php?title=GetLightAmountAtPoint) | jip-ln | no row |
| [`GetLNVersion`](https://geckwiki.com/index.php?title=GetLNVersion) | jip-ln | no row |
| [`GetLoadedType`](https://geckwiki.com/index.php?title=GetLoadedType) | jip-ln, command-extender | no row |
| [`GetLoadedTypeArray`](https://geckwiki.com/index.php?title=GetLoadedTypeArray) | jip-ln | no row |
| [`GetLocalGravity`](https://geckwiki.com/index.php?title=GetLocalGravity) | jip-ln, command-extender | no row |
| [`GetLocalRefIndex`](https://geckwiki.com/index.php?title=GetLocalRefIndex) | xnvse | row |
| [`GetLocationSpecificLoadScreensOnly`](https://geckwiki.com/index.php?title=GetLocationSpecificLoadScreensOnly) | johnnyguitar | no row |
| [`GetLockPickMenuValue`](https://geckwiki.com/index.php?title=GetLockPickMenuValue) | sup | no row |
| [`GetMessageDisplayTime`](https://geckwiki.com/index.php?title=GetMessageDisplayTime) | jip-ln | no row |
| [`GetModTraitSTR`](https://geckwiki.com/index.php?title=GetModTraitSTR) | sup | no row |
| [`GetMoonPhase`](https://geckwiki.com/index.php?title=GetMoonPhase) | johnnyguitar | body |
| [`GetMoonTexture`](https://geckwiki.com/index.php?title=GetMoonTexture) | jip-ln | no row |
| [`GetNextRef`](https://geckwiki.com/index.php?title=GetNextRef) | xnvse, fose | row |
| [`GetNexusModVersion`](https://geckwiki.com/index.php?title=GetNexusModVersion) | sup | no row |
| [`GetNexusModVersionAPI`](https://geckwiki.com/index.php?title=GetNexusModVersionAPI) | sup | no row |
| [`GetNexusModVersionMulti`](https://geckwiki.com/index.php?title=GetNexusModVersionMulti) | sup | no row |
| [`GetNoteRead`](https://geckwiki.com/index.php?title=GetNoteRead) | jip-ln, command-extender | no row |
| [`GetNPCHeight`](https://geckwiki.com/index.php?title=GetNPCHeight) | xnvse | no row |
| [`GetNPCWeight`](https://geckwiki.com/index.php?title=GetNPCWeight) | xnvse | no row |
| [`GetNthAnimation`](https://geckwiki.com/index.php?title=GetNthAnimation) | xnvse | no row |
| [`GetNVSEOnlineVersion`](https://geckwiki.com/index.php?title=GetNVSEOnlineVersion) | sup | no row |
| [`GetNVSEVersionFull`](https://geckwiki.com/index.php?title=GetNVSEVersionFull) | jip-ln | no row |
| [`GetOnDamageCalcAdditionalNumb`](https://geckwiki.com/index.php?title=GetOnDamageCalcAdditionalNumb) | 1111 | no row |
| [`GetOnDamageCalcFlag`](https://geckwiki.com/index.php?title=GetOnDamageCalcFlag) | 1111 | no row |
| [`GetOnDamageCalcNumb`](https://geckwiki.com/index.php?title=GetOnDamageCalcNumb) | 1111 | no row |
| [`GetOnDamageCalcRef`](https://geckwiki.com/index.php?title=GetOnDamageCalcRef) | 1111 | no row |
| [`GetPastebinRawTextArray`](https://geckwiki.com/index.php?title=GetPastebinRawTextArray) | sup | no row |
| [`GetPastebinRawTextString`](https://geckwiki.com/index.php?title=GetPastebinRawTextString) | sup | no row |
| [`GetPathDistanceToRef`](https://geckwiki.com/index.php?title=GetPathDistanceToRef) | itr-nvse | no row |
| [`GetPathNodeCount`](https://geckwiki.com/index.php?title=GetPathNodeCount) | itr-nvse | no row |
| [`GetPCCanFastTravelWithMessage`](https://geckwiki.com/index.php?title=GetPCCanFastTravelWithMessage) | ewmb | no row |
| [`GetPCDetectionState`](https://geckwiki.com/index.php?title=GetPCDetectionState) | jip-ln | no row |
| [`GetPCFastTravelled`](https://geckwiki.com/index.php?title=GetPCFastTravelled) | jip-ln | no row |
| [`GetPCLastExteriorDoor`](https://geckwiki.com/index.php?title=GetPCLastExteriorDoor) | jip-ln | no row |
| [`GetPCTrait`](https://geckwiki.com/index.php?title=GetPCTrait) | sup | no row |
| [`GetPCUsingIronSights`](https://geckwiki.com/index.php?title=GetPCUsingIronSights) | jip-ln | no row |
| [`GetPCUsingScope`](https://geckwiki.com/index.php?title=GetPCUsingScope) | jip-ln | no row |
| [`GetPipboyRadio`](https://geckwiki.com/index.php?title=GetPipboyRadio) | jip-ln, butcherpete-fose | no row |
| [`GetPixelFromBMP`](https://geckwiki.com/index.php?title=GetPixelFromBMP) | johnnyguitar | no row |
| [`GetPlayerCameraRotation`](https://geckwiki.com/index.php?title=GetPlayerCameraRotation) | ppnvse | no row |
| [`GetPlayerCamFOV`](https://geckwiki.com/index.php?title=GetPlayerCamFOV) | johnnyguitar | no row |
| [`GetPlayerLocation`](https://geckwiki.com/index.php?title=GetPlayerLocation) | cacheui | no row |
| [`GetPlayingEffectShaders`](https://geckwiki.com/index.php?title=GetPlayingEffectShaders) | johnnyguitar | no row |
| [`GetPrimitiveType`](https://geckwiki.com/index.php?title=GetPrimitiveType) | johnnyguitar | no row |
| [`GetQuestObjectiveLinks`](https://geckwiki.com/index.php?title=GetQuestObjectiveLinks) | cacheui | no row |
| [`GetQuestObjectiveLinksAlt`](https://geckwiki.com/index.php?title=GetQuestObjectiveLinksAlt) | cacheui | no row |
| [`GetRefNextTeleportDoor`](https://geckwiki.com/index.php?title=GetRefNextTeleportDoor) | itr-nvse | no row |
| [`GetRepairList`](https://geckwiki.com/index.php?title=GetRepairList) | xnvse, fose | no row |
| [`GetReticleNode`](https://geckwiki.com/index.php?title=GetReticleNode) | jip-ln | no row |
| [`GetReticlePos`](https://geckwiki.com/index.php?title=GetReticlePos) | jip-ln | no row |
| [`GetReticlePosAlt`](https://geckwiki.com/index.php?title=GetReticlePosAlt) | jip-ln | no row |
| [`GetReticleRange`](https://geckwiki.com/index.php?title=GetReticleRange) | jip-ln | no row |
| [`GetReticleTargetLimb`](https://geckwiki.com/index.php?title=GetReticleTargetLimb) | jip-ln | no row |
| [`GetRGBColor`](https://geckwiki.com/index.php?title=GetRGBColor) | johnnyguitar | no row |
| [`GetSaveName`](https://geckwiki.com/index.php?title=GetSaveName) | sup | no row |
| [`GetShowQuestItems`](https://geckwiki.com/index.php?title=GetShowQuestItems) | jip-ln | no row |
| [`GetSleepWaitMenuState`](https://geckwiki.com/index.php?title=GetSleepWaitMenuState) | johnnyguitar | no row |
| [`GetStencilPropertyValue`](https://geckwiki.com/index.php?title=GetStencilPropertyValue) | johnnyguitar | no row |
| [`GetStringHash`](https://geckwiki.com/index.php?title=GetStringHash) | jip-ln | no row |
| [`GetStringSetting`](https://geckwiki.com/index.php?title=GetStringSetting) | jip-ln | no row |
| [`GetSUPVersion`](https://geckwiki.com/index.php?title=GetSUPVersion) | sup | no row |
| [`GetTalkingActivatorActor`](https://geckwiki.com/index.php?title=GetTalkingActivatorActor) | johnnyguitar | no row |
| [`GetTempIngestibleEffects`](https://geckwiki.com/index.php?title=GetTempIngestibleEffects) | johnnyguitar | no row |
| [`GetTerrainHeight`](https://geckwiki.com/index.php?title=GetTerrainHeight) | jip-ln | no row |
| [`GetTimeStamp`](https://geckwiki.com/index.php?title=GetTimeStamp) | jip-ln | no row |
| [`GetUserWindowsLanguage`](https://geckwiki.com/index.php?title=GetUserWindowsLanguage) | sup | no row |
| [`GetViewmodelClipDistance`](https://geckwiki.com/index.php?title=GetViewmodelClipDistance) | johnnyguitar | no row |
| [`GetVisibleContainerInventoryCount`](https://geckwiki.com/index.php?title=GetVisibleContainerInventoryCount) | itr-nvse | no row |
| [`GetWaypointPath`](https://geckwiki.com/index.php?title=GetWaypointPath) | ewmb | no row |
| [`GetWeaponAmmo`](https://geckwiki.com/index.php?title=GetWeaponAmmo) | xnvse, fose | row |
| [`GetWorldspaceFlag`](https://geckwiki.com/index.php?title=GetWorldspaceFlag) | jip-ln, command-extender, butcherpete-fose | no row |
| [`Goto`](https://geckwiki.com/index.php?title=Goto) | xnvse, fose | no row |
| [`HasEffectShader`](https://geckwiki.com/index.php?title=HasEffectShader) | jip-ln, xnvse | no row |
| [`HasHealthDamageEffect`](https://geckwiki.com/index.php?title=HasHealthDamageEffect) | johnnyguitar | no row |
| [`HasKeywordCond`](https://geckwiki.com/index.php?title=HasKeywordCond) | jip-ln | no row |
| [`HighlightAdditionalReferenceAlt`](https://geckwiki.com/index.php?title=HighlightAdditionalReferenceAlt) | showoff | no row |
| [`HighlightBodyPartAlt`](https://geckwiki.com/index.php?title=HighlightBodyPartAlt) | johnnyguitar | no row |
| [`HSVtoRGB`](https://geckwiki.com/index.php?title=HSVtoRGB) | johnnyguitar | no row |
| [`IsAiming`](https://geckwiki.com/index.php?title=IsAiming) | showoff | no row |
| [`IsBlockingOrAiming`](https://geckwiki.com/index.php?title=IsBlockingOrAiming) | showoff | no row |
| [`IsCellExpiredEx`](https://geckwiki.com/index.php?title=IsCellExpiredEx) | ewmb | no row |
| [`IsCellVisitedEx`](https://geckwiki.com/index.php?title=IsCellVisitedEx) | ewmb | no row |
| [`IsClonedForm`](https://geckwiki.com/index.php?title=IsClonedForm) | xnvse, fose | no row |
| [`IsCrimeOrEnemy`](https://geckwiki.com/index.php?title=IsCrimeOrEnemy) | johnnyguitar | no row |
| [`IsFakeVATSActive`](https://geckwiki.com/index.php?title=IsFakeVATSActive) | cacheui | no row |
| [`IsFormLoading`](https://geckwiki.com/index.php?title=IsFormLoading) | showoff | no row |
| [`IsHostilesNearby`](https://geckwiki.com/index.php?title=IsHostilesNearby) | johnnyguitar | no row |
| [`IsInKillCam`](https://geckwiki.com/index.php?title=IsInKillCam) | jip-ln | no row |
| [`IsNexusAPIKeyValid`](https://geckwiki.com/index.php?title=IsNexusAPIKeyValid) | sup | no row |
| [`IsNiSequenceActive`](https://geckwiki.com/index.php?title=IsNiSequenceActive) | johnnyguitar | no row |
| [`IsPCInCombat`](https://geckwiki.com/index.php?title=IsPCInCombat) | jip-ln, command-extender | no row |
| [`IsPlayable`](https://geckwiki.com/index.php?title=IsPlayable) | xnvse, butcherpete-fose | row |
| [`IsPlayerIdlePlaying`](https://geckwiki.com/index.php?title=IsPlayerIdlePlaying) | postalout | no row |
| [`IsScriptMarkedOnLoad`](https://geckwiki.com/index.php?title=IsScriptMarkedOnLoad) | sup | no row |
| [`IsThirdPerson`](https://geckwiki.com/index.php?title=IsThirdPerson) | ppnvse | no row |
| [`Label`](https://geckwiki.com/index.php?title=Label) | xnvse, fose | no row |
| [`LNIsPlayable`](https://geckwiki.com/index.php?title=LNIsPlayable) | jip-ln | no row |
| [`LNSetIsPlayable`](https://geckwiki.com/index.php?title=LNSetIsPlayable) | jip-ln | no row |
| [`Loop`](https://geckwiki.com/index.php?title=Loop) | xnvse | no row |
| [`MarkScriptOnLoad`](https://geckwiki.com/index.php?title=MarkScriptOnLoad) | sup | no row |
| [`ModLogPrint`](https://geckwiki.com/index.php?title=ModLogPrint) | jip-ln | no row |
| [`NumberToWords`](https://geckwiki.com/index.php?title=NumberToWords) | sup | no row |
| [`OpenNexusModPage`](https://geckwiki.com/index.php?title=OpenNexusModPage) | sup | no row |
| [`OpenNexusUserPage`](https://geckwiki.com/index.php?title=OpenNexusUserPage) | sup | no row |
| [`OutputLocalMapPicturesOverride`](https://geckwiki.com/index.php?title=OutputLocalMapPicturesOverride) | xnvse | no row |
| [`PatchFreezeTime`](https://geckwiki.com/index.php?title=PatchFreezeTime) | showoff, butcherpete-fose | no row |
| [`PickFromList`](https://geckwiki.com/index.php?title=PickFromList) | jip-ln | no row |
| [`PickOneOf`](https://geckwiki.com/index.php?title=PickOneOf) | xnvse | no row |
| [`Ragdoll`](https://geckwiki.com/index.php?title=Ragdoll_(Function)) | itr-nvse | no row |
| [`RagdollLimb`](https://geckwiki.com/index.php?title=RagdollLimb) | itr-nvse | no row |
| [`RemapLand`](https://geckwiki.com/index.php?title=RemapLand) | johnnyguitar | no row |
| [`RemoveHighlightedRef`](https://geckwiki.com/index.php?title=RemoveHighlightedRef) | johnnyguitar | no row |
| [`RemovePrimitive`](https://geckwiki.com/index.php?title=RemovePrimitive) | johnnyguitar | no row |
| [`RemoveRaceEye`](https://geckwiki.com/index.php?title=RemoveRaceEye) | itr-nvse | no row |
| [`RemoveScopeModelPath`](https://geckwiki.com/index.php?title=RemoveScopeModelPath) | johnnyguitar | no row |
| [`ReplaceItemInInventory`](https://geckwiki.com/index.php?title=ReplaceItemInInventory) | ppnvse | no row |
| [`ResetInteriorAlt`](https://geckwiki.com/index.php?title=ResetInteriorAlt) | showoff | no row |
| [`RewardXPExact`](https://geckwiki.com/index.php?title=RewardXPExact) | jip-ln | no row |
| [`RGBtoHSV`](https://geckwiki.com/index.php?title=RGBtoHSV) | johnnyguitar | no row |
| [`RollCredits`](https://geckwiki.com/index.php?title=RollCredits) | johnnyguitar | no row |
| [`SetAlphaPropertyValue`](https://geckwiki.com/index.php?title=SetAlphaPropertyValue) | johnnyguitar | no row |
| [`SetAlwaysRun`](https://geckwiki.com/index.php?title=SetAlwaysRun) | johnnyguitar | no row |
| [`SetAnimObjectIdle`](https://geckwiki.com/index.php?title=SetAnimObjectIdle) | jip-ln | no row |
| [`SetArmorConditionPenalty`](https://geckwiki.com/index.php?title=SetArmorConditionPenalty) | jip-ln | no row |
| [`SetAutoMove`](https://geckwiki.com/index.php?title=SetAutoMove) | johnnyguitar | no row |
| [`SetBobbyPinHealth`](https://geckwiki.com/index.php?title=SetBobbyPinHealth) | sup | no row |
| [`SetCameraRotate`](https://geckwiki.com/index.php?title=SetCameraRotate) | johnnyguitar | no row |
| [`SetCameraShake`](https://geckwiki.com/index.php?title=SetCameraShake) | johnnyguitar, command-extender | no row |
| [`SetCameraShakeNoHUDShudder`](https://geckwiki.com/index.php?title=SetCameraShakeNoHUDShudder) | johnnyguitar, command-extender | no row |
| [`SetCameraShotFlags`](https://geckwiki.com/index.php?title=SetCameraShotFlags) | johnnyguitar | no row |
| [`SetCameraShotImageSpaceModifier`](https://geckwiki.com/index.php?title=SetCameraShotImageSpaceModifier) | johnnyguitar | no row |
| [`SetCameraShotTraitNumeric`](https://geckwiki.com/index.php?title=SetCameraShotTraitNumeric) | johnnyguitar | no row |
| [`SetCameraTranslate`](https://geckwiki.com/index.php?title=SetCameraTranslate) | johnnyguitar | no row |
| [`SetCaughtPCPickpocketting`](https://geckwiki.com/index.php?title=SetCaughtPCPickpocketting) | sup | no row |
| [`SetConditionDamagePenalty`](https://geckwiki.com/index.php?title=SetConditionDamagePenalty) | jip-ln | no row |
| [`SetConditionFormOneFloat`](https://geckwiki.com/index.php?title=SetConditionFormOneFloat) | 1111 | no row |
| [`SetConditionFormOneForm`](https://geckwiki.com/index.php?title=SetConditionFormOneForm) | 1111 | no row |
| [`SetConditionFormOneInt`](https://geckwiki.com/index.php?title=SetConditionFormOneInt) | 1111 | no row |
| [`SetConditionFormThreeFloat`](https://geckwiki.com/index.php?title=SetConditionFormThreeFloat) | 1111 | no row |
| [`SetConditionFormThreeForm`](https://geckwiki.com/index.php?title=SetConditionFormThreeForm) | 1111 | no row |
| [`SetConditionFormThreeInt`](https://geckwiki.com/index.php?title=SetConditionFormThreeInt) | 1111 | no row |
| [`SetConditionFormTwoFloat`](https://geckwiki.com/index.php?title=SetConditionFormTwoFloat) | 1111 | no row |
| [`SetConditionFormTwoForm`](https://geckwiki.com/index.php?title=SetConditionFormTwoForm) | 1111 | no row |
| [`SetConditionFormTwoInt`](https://geckwiki.com/index.php?title=SetConditionFormTwoInt) | 1111 | no row |
| [`SetConsoleEcho`](https://geckwiki.com/index.php?title=SetConsoleEcho) | xnvse | no row |
| [`SetContainerRespawns`](https://geckwiki.com/index.php?title=SetContainerRespawns) | jip-ln | no row |
| [`SetDamageToArmorMaxPercent`](https://geckwiki.com/index.php?title=SetDamageToArmorMaxPercent) | jip-ln | no row |
| [`SetDialogueCameraAngleEnabled`](https://geckwiki.com/index.php?title=SetDialogueCameraAngleEnabled) | itr-nvse | no row |
| [`SetEnableParent`](https://geckwiki.com/index.php?title=SetEnableParent) | showoff | no row |
| [`SetEnemyHealthTarget`](https://geckwiki.com/index.php?title=SetEnemyHealthTarget) | ewmb | no row |
| [`SetEquippedCurrentHealth`](https://geckwiki.com/index.php?title=SetEquippedCurrentHealth) | xnvse, fose | no row |
| [`SetEquipType`](https://geckwiki.com/index.php?title=SetEquipType) | johnnyguitar | no row |
| [`SetFormDescription`](https://geckwiki.com/index.php?title=SetFormDescription) | jip-ln | no row |
| [`SetGameDifficulty`](https://geckwiki.com/index.php?title=SetGameDifficulty) | jip-ln, command-extender | no row |
| [`SetGameHour`](https://geckwiki.com/index.php?title=SetGameHour) | jip-ln, command-extender | row |
| [`SetGameMainLoopCallback`](https://geckwiki.com/index.php?title=SetGameMainLoopCallback) | jip-ln | no row |
| [`SetHardcoreStageEffect`](https://geckwiki.com/index.php?title=SetHardcoreStageEffect) | jip-ln | no row |
| [`SetHardcoreStageThreshold`](https://geckwiki.com/index.php?title=SetHardcoreStageThreshold) | jip-ln | no row |
| [`SetIdleAnimPath`](https://geckwiki.com/index.php?title=SetIdleAnimPath) | jip-ln | no row |
| [`SetIdleLoopTimes`](https://geckwiki.com/index.php?title=SetIdleLoopTimes) | jip-ln | no row |
| [`SetIdleMarkerAnimation`](https://geckwiki.com/index.php?title=SetIdleMarkerAnimation) | johnnyguitar | no row |
| [`SetIdleMarkerAnimations`](https://geckwiki.com/index.php?title=SetIdleMarkerAnimations) | johnnyguitar | no row |
| [`SetIdleMarkerTraitNumeric`](https://geckwiki.com/index.php?title=SetIdleMarkerTraitNumeric) | johnnyguitar | no row |
| [`SetInternalMarker`](https://geckwiki.com/index.php?title=SetInternalMarker) | jip-ln | no row |
| [`SetIsPlayable`](https://geckwiki.com/index.php?title=SetIsPlayable) | xnvse, butcherpete-fose | no row |
| [`SetItemModFlags`](https://geckwiki.com/index.php?title=SetItemModFlags) | itr-nvse | no row |
| [`SetLocalGravityVector`](https://geckwiki.com/index.php?title=SetLocalGravityVector) | jip-ln, command-extender | no row |
| [`SetMoonTexture`](https://geckwiki.com/index.php?title=SetMoonTexture) | jip-ln | no row |
| [`SetNPCHeight`](https://geckwiki.com/index.php?title=SetNPCHeight) | xnvse | no row |
| [`SetNPCWeight`](https://geckwiki.com/index.php?title=SetNPCWeight) | xnvse | no row |
| [`SetNthDefaultForm`](https://geckwiki.com/index.php?title=SetNthDefaultForm) | xnvse | no row |
| [`SetOnControlDownEventHandler`](https://geckwiki.com/index.php?title=SetOnControlDownEventHandler) | jip-ln | no row |
| [`SetOnControlUpEventHandler`](https://geckwiki.com/index.php?title=SetOnControlUpEventHandler) | jip-ln | no row |
| [`SetOnCraftingEventHandler`](https://geckwiki.com/index.php?title=SetOnCraftingEventHandler) | jip-ln | no row |
| [`SetOnDamageCalcNumb`](https://geckwiki.com/index.php?title=SetOnDamageCalcNumb) | 1111 | no row |
| [`SetOnDialogTopicEventHandler`](https://geckwiki.com/index.php?title=SetOnDialogTopicEventHandler) | jip-ln | no row |
| [`SetOnFastTravelEventHandler`](https://geckwiki.com/index.php?title=SetOnFastTravelEventHandler) | jip-ln | no row |
| [`SetOnGeneralSubtitleEventHandler`](https://geckwiki.com/index.php?title=SetOnGeneralSubtitleEventHandler) | johnnyguitar | no row |
| [`SetOnKeyDownEventHandler`](https://geckwiki.com/index.php?title=SetOnKeyDownEventHandler) | jip-ln | no row |
| [`SetOnKeyUpEventHandler`](https://geckwiki.com/index.php?title=SetOnKeyUpEventHandler) | jip-ln | no row |
| [`SetOnLocationDiscoverEventHandler`](https://geckwiki.com/index.php?title=SetOnLocationDiscoverEventHandler) | jip-ln | no row |
| [`SetOnNoteAddedEventHandler`](https://geckwiki.com/index.php?title=SetOnNoteAddedEventHandler) | jip-ln | no row |
| [`SetOnPCTargetChangeEventHandler`](https://geckwiki.com/index.php?title=SetOnPCTargetChangeEventHandler) | jip-ln | no row |
| [`SetOnTakeBackItemEventHandler`](https://geckwiki.com/index.php?title=SetOnTakeBackItemEventHandler) | johnnyguitar | no row |
| [`SetOutputLocalMapPicturesGrids`](https://geckwiki.com/index.php?title=SetOutputLocalMapPicturesGrids) | xnvse | no row |
| [`SetPendingFastTravelMarker`](https://geckwiki.com/index.php?title=SetPendingFastTravelMarker) | ewmb | no row |
| [`SetRefActivationPromptOverride`](https://geckwiki.com/index.php?title=SetRefActivationPromptOverride) | johnnyguitar | no row |
| [`SetRepairList`](https://geckwiki.com/index.php?title=SetRepairList) | xnvse, fose | no row |
| [`SetStencilPropertyValue`](https://geckwiki.com/index.php?title=SetStencilPropertyValue) | johnnyguitar | no row |
| [`SetStringSetting`](https://geckwiki.com/index.php?title=SetStringSetting) | jip-ln | no row |
| [`SetVariableFloat`](https://geckwiki.com/index.php?title=SetVariableFloat) | jip-ln | no row |
| [`SetViewmodelClipDistance`](https://geckwiki.com/index.php?title=SetViewmodelClipDistance) | johnnyguitar, command-extender | no row |
| [`SetWorldspaceFlag`](https://geckwiki.com/index.php?title=SetWorldspaceFlag) | jip-ln, command-extender, butcherpete-fose | no row |
| [`SetWorldSpaceMapTexture`](https://geckwiki.com/index.php?title=SetWorldSpaceMapTexture) | johnnyguitar | no row |
| [`ShowBarterMenuBlacklist`](https://geckwiki.com/index.php?title=ShowBarterMenuBlacklist) | itr-nvse | no row |
| [`ShowBarterMenuWhitelist`](https://geckwiki.com/index.php?title=ShowBarterMenuWhitelist) | itr-nvse | no row |
| [`SortFormsByType`](https://geckwiki.com/index.php?title=SortFormsByType) | jip-ln | no row |
| [`StartNewGame`](https://geckwiki.com/index.php?title=StartNewGame) | itr-nvse | no row |
| [`StopSoundFile`](https://geckwiki.com/index.php?title=StopSoundFile) | johnnyguitar | no row |
| [`StopSoundLooping`](https://geckwiki.com/index.php?title=StopSoundLooping) | johnnyguitar | no row |
| [`StringToActorValue`](https://geckwiki.com/index.php?title=StringToActorValue) | jip-ln | no row |
| [`SwapConditionFormOne`](https://geckwiki.com/index.php?title=SwapConditionFormOne) | 1111 | no row |
| [`SwapConditionFormThree`](https://geckwiki.com/index.php?title=SwapConditionFormThree) | 1111 | no row |
| [`SwapConditionFormTwo`](https://geckwiki.com/index.php?title=SwapConditionFormTwo) | 1111 | no row |
| [`SwapTextureEx`](https://geckwiki.com/index.php?title=SwapTextureEx) | jip-ln | no row |
| [`TempCloneForm`](https://geckwiki.com/index.php?title=TempCloneForm) | xnvse, fose | row |
| [`ToggleAllPrimitives`](https://geckwiki.com/index.php?title=ToggleAllPrimitives) | itr-nvse | no row |
| [`ToggleCameraCollision`](https://geckwiki.com/index.php?title=ToggleCameraCollision) | jip-ln | no row |
| [`ToggleFirstPerson`](https://geckwiki.com/index.php?title=ToggleFirstPerson) | jip-ln, command-extender | no row |
| [`ToggleHardcoreTracking`](https://geckwiki.com/index.php?title=ToggleHardcoreTracking) | jip-ln | no row |
| [`ToggleImmortalMode`](https://geckwiki.com/index.php?title=ToggleImmortalMode) | jip-ln, command-extender | no row |
| [`TogglePlayerSneaking`](https://geckwiki.com/index.php?title=TogglePlayerSneaking) | jip-ln | no row |
| [`UpdateScenegraph`](https://geckwiki.com/index.php?title=UpdateScenegraph) | johnnyguitar | no row |
| [`WorldToScreen`](https://geckwiki.com/index.php?title=WorldToScreen) | johnnyguitar | no row |
