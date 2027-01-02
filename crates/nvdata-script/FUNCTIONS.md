# Script functions

Written from the rows of `catalogue/` by `nvdata_script::overview`. Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

A row says that a function exists, what it takes and what it returns. **Body** says whether code is bound to the row: a function without a body cannot be called yet. A parameter in square brackets may be left out, and "up to" names the values that may follow the parameters. **Needs**, **Effect** and the kinds of values are explained in the [README](README.md). The origins of a function stand behind its name when they say more than the heading of its table: another origin, or the version that brought the function. Such a row counts for each of its origins, and once under **All**. The made-up rows of the example group are not listed.

Every documented function, also without a row, is in [EVERY-FUNCTION.md](EVERY-FUNCTION.md).

| Origin | Rows | With a body | With an opcode | Sorted by effect |
| --- | ---: | ---: | ---: | ---: |
| climate-control | 1 | 1 | 0 | 1 |
| jip-ln | 72 | 47 | 0 | 72 |
| johnnyguitar | 24 | 18 | 0 | 24 |
| showoff | 4 | 1 | 0 | 4 |
| vanilla | 270 | 17 | 270 | 21 |
| xnvse | 132 | 0 | 0 | 131 |
| **All** | 503 | 84 | 270 | 253 |

## `climate_control` (climate-control, 1 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetOutgoingWeather` | none | form | Returns the weather that goes. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetOutgoingWeather) |

## `jip_auxiliary_variables` (jip-ln, 10 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `AuxiliaryVariableGetFloat`, also `AuxVarGetFlt` | `varName: text`, `[index: int]`, `[baseForm: form]` | float | Returns the number in one element of an auxiliary variable. Without an index it reads element 0, and -1 stands for the last element. The variable belongs to the given form, or to the reference the function is called on. | mod_data | reads | no | [page](https://geckwiki.com/index.php?title=AuxiliaryVariableGetFloat) |
| `AuxiliaryVariableSetFloat`, also `AuxVarSetFlt` | `varName: text`, `value: float`, `[index: int]`, `[baseForm: form]` | int | Stores a number in one element of an auxiliary variable, element 0 without an index. Index -1 adds an element at the end. The page gives a flag of success as the result. The variable belongs to the given form, or to the reference the function is called on. | mod_data | writes | no | [page](https://geckwiki.com/index.php?title=AuxiliaryVariableSetFloat) |
| `AuxiliaryVariableGetRef`, also `AuxVarGetRef` | `varName: text`, `[index: int]`, `[baseForm: form]` | form | Returns the form in one element of an auxiliary variable. Without an index it reads element 0, and -1 stands for the last element. The variable belongs to the given form, or to the reference the function is called on. | mod_data | reads | no | [page](https://geckwiki.com/index.php?title=AuxiliaryVariableGetRef) |
| `AuxiliaryVariableSetRef`, also `AuxVarSetRef` | `varName: text`, `value: form`, `[index: int]`, `[baseForm: form]` | int | Stores a form in one element of an auxiliary variable, element 0 without an index. Index -1 adds an element at the end. The page gives a flag of success as the result. The variable belongs to the given form, or to the reference the function is called on. | mod_data | writes | no | [page](https://geckwiki.com/index.php?title=AuxiliaryVariableSetRef) |
| `AuxiliaryVariableGetString`, also `AuxVarGetStr` | `varName: text`, `[index: int]`, `[baseForm: form]` | text | Returns the text in one element of an auxiliary variable. Without an index it reads element 0, and -1 stands for the last element. The variable belongs to the given form, or to the reference the function is called on. | mod_data | reads | no | [page](https://geckwiki.com/index.php?title=AuxiliaryVariableGetString) |
| `AuxiliaryVariableSetString`, also `AuxVarSetStr` | `varName: text`, `value: text`, `[index: int]`, `[baseForm: form]` | int | Stores a text in one element of an auxiliary variable, element 0 without an index. Index -1 adds an element at the end. The page gives a flag of success as the result. The variable belongs to the given form, or to the reference the function is called on. | mod_data | writes | no | [page](https://geckwiki.com/index.php?title=AuxiliaryVariableSetString) |
| `AuxiliaryVariableGetSize`, also `AuxVarSize` | `varName: text`, `[baseForm: form]` | int | Returns the number of elements of an auxiliary variable, or 0 when the variable does not exist. The variable belongs to the given form, or to the reference the function is called on. | mod_data | reads | no | [page](https://geckwiki.com/index.php?title=AuxiliaryVariableGetSize) |
| `AuxiliaryVariableGetType`, also `AuxVarType` | `varName: text`, `[index: int]`, `[baseForm: form]` | int | Returns the kind of one element of an auxiliary variable as a number. The variable belongs to the given form, or to the reference the function is called on. | mod_data | reads | no | [page](https://geckwiki.com/index.php?title=AuxiliaryVariableGetType) |
| `AuxiliaryVariableErase`, also `AuxVarErase` | `varName: text`, `[index: int]`, `[baseForm: form]` | int | Removes one element of an auxiliary variable and returns how many elements are left. Without an index, or with -1, it removes the whole variable: here -1 does not stand for the last element, as it does in the functions that read. The variable belongs to the given form, or to the reference the function is called on. | mod_data | both | no | [page](https://geckwiki.com/index.php?title=AuxiliaryVariableErase) |
| `AuxiliaryVariableEraseAll`, also `AuxVarEraseAll` | `varClass: int`, `[baseForm: form]` | nothing | Removes every auxiliary variable of one class, 0 to 3, from a form: the given one, or the reference the function is called on. | mod_data | writes | no | [page](https://geckwiki.com/index.php?title=AuxiliaryVariableEraseAll) |

## `jip_light` (jip-ln, 10 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetLightFlag` | `light: form`, `flagID: int` | int | Returns 1 when a lamp has a mark, and else 0. The marks have numbers from 0 to 31. | light | reads | yes | [page](https://geckwiki.com/index.php?title=GetLightFlag) |
| `SetLightFlag` | `light: form`, `flagID: int`, `newValue: int` | int | Sets a mark of a lamp with 1 and takes it away with 0. Returns the value of the mark. | light | both | yes | [page](https://geckwiki.com/index.php?title=SetLightFlag) |
| `GetLightTraitNumeric` | `light: form`, `traitID: int` | float | Returns a number of a lamp: 0 the radius, 1 to 3 the colour, 4 the exponent of its falloff, 5 the angle of view, 6 the fade. | light | reads | yes | [page](https://geckwiki.com/index.php?title=GetLightTraitNumeric) |
| `SetLightTraitNumeric` | `light: form`, `traitID: int`, `newValue: float` | float | Sets a number of a lamp, with the numbers of GetLightTraitNumeric, and returns it. | light | both | yes | [page](https://geckwiki.com/index.php?title=SetLightTraitNumeric) |
| `GetRadius` | `[light: form]` | float | Returns the radius of a lamp: of the given one, or of the reference the function is called on. | light | reads | yes | [page](https://geckwiki.com/index.php?title=GetRadius) |
| `SetRadius` | `radius: float`, `[light: form]` | nothing | Sets the radius of a lamp: of the given one, or of the reference the function is called on, which then has one of its own. | light | writes | yes | [page](https://geckwiki.com/index.php?title=SetRadius) |
| `GetCellFlag` | `cell: form`, `flagID: int` | int | Returns 1 when a cell has a mark, and else 0. The marks from 0 to 7 are those of the cell itself, and those from 8 to 16 say what of its light comes from its template. | light | reads | yes | [page](https://geckwiki.com/index.php?title=GetCellFlag) |
| `SetCellFlag` | `cell: form`, `flagID: int`, `doSet: int` | nothing | Sets a mark of a cell with 1 and takes it away with 0, with the numbers of GetCellFlag. | light | writes | yes | [page](https://geckwiki.com/index.php?title=SetCellFlag) |
| `GetCellLightingTemplate` | `cell: form` | form | Returns the template from which a cell takes values of its light. | light | reads | yes | [page](https://geckwiki.com/index.php?title=GetCellLightingTemplate) |
| `SetCellLightingTemplate` | `cell: form`, `lightingTemplate: form` | nothing | Gives a cell the template from which it takes values of its light. | light | writes | yes | [page](https://geckwiki.com/index.php?title=SetCellLightingTemplate) |

## `jip_misc` (jip-ln, 15 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetINIFloat` | `keystring: text`, `[filename: text]` | float | Returns the value of a key of a settings file in the Config folder of the data folder, as a number. | files | reads | no | [page](https://geckwiki.com/index.php?title=GetINIFloat) |
| `SetINIFloat` | `keystring: text`, `value: float`, `[filename: text]` | nothing | Writes a number under a key of a settings file in the Config folder of the data folder, and adds the section and the key when they are missing. | files | writes | no | [page](https://geckwiki.com/index.php?title=SetINIFloat) |
| `GetINIString` | `keystring: text`, `[filename: text]` | text | Returns the value of a key of a settings file in the Config folder of the data folder, as text. | files | reads | no | [page](https://geckwiki.com/index.php?title=GetINIString) |
| `SetINIString` | `keystring: text`, `value: text`, `[filename: text]` | nothing | Writes a text under a key of a settings file in the Config folder of the data folder, and adds the section and the key when they are missing. | files | writes | no | [page](https://geckwiki.com/index.php?title=SetINIString) |
| `FileExists` | `filePath: text`, `[isFolder: int]` | int | Returns 1 when a file exists loose under the data folder, 2 when it exists only inside an archive, and 0 when it does not exist. With isFolder it looks for a folder. | files | reads | no | [page](https://geckwiki.com/index.php?title=FileExists) |
| `GetGlobalVariable` | `global: form` | float | Reads a global that is passed as a form. It serves for the globals of other mods, which a script cannot name. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetGlobalVariable) |
| `GetGameDaysPassed` | `[year: int]`, `[month: int]`, `[day: int]` | float | Counts how many days of the game went by after a date of the calendar, or after the first day of the game when no date is given. | time | reads | no | [page](https://geckwiki.com/index.php?title=GetGameDaysPassed) |
| `SetGameHour` | `gameHour: float` | nothing | Sets the hour of the day. A number above 24 also moves the time forward by whole days. | time | writes | no | [page](https://geckwiki.com/index.php?title=SetGameHour) |
| `GetMinOf` | `value1: float`, `value2: float`, `[value3: float]`, `[value4: float]`, `[value5: float]` | float | Returns the smallest of two to five numbers. | - | reads | no | [page](https://geckwiki.com/index.php?title=GetMinOf) |
| `GetMaxOf` | `value1: float`, `value2: float`, `[value3: float]`, `[value4: float]`, `[value5: float]` | float | Returns the largest of two to five numbers. | - | reads | no | [page](https://geckwiki.com/index.php?title=GetMaxOf) |
| `GetActiveMenuMode` | none | int | Returns the menu code of the topmost open menu, the one that receives the input. | ui | reads | no | [page](https://geckwiki.com/index.php?title=GetActiveMenuMode) |
| `GetUIString` | `componentPath: text` | text | Returns the text of a trait of a menu, named by a path of menu, elements and trait. | ui | reads | no | [page](https://geckwiki.com/index.php?title=GetUIString) |
| `GetEquippedItemRef` | `equipSlotID: int` | form | Called on an actor. Returns the inventory reference of the item worn in an equipment slot, 0 to 19. | actors, inventory | reads | no | [page](https://geckwiki.com/index.php?title=GetEquippedItemRef) |
| `GetKiller` | none | form | Called on an actor. Returns the actor that killed it, when there is one. | actors | reads | no | [page](https://geckwiki.com/index.php?title=GetKiller) |
| `ClearActiveQuest` | none | nothing | Clears the active quest of the player, and with it the quest targets on the map and the compass. | quests | writes | no | [page](https://geckwiki.com/index.php?title=ClearActiveQuest) |

## `jip_weather` (jip-ln, 37 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetCurrentWeather` | none | form | Returns the weather that is on. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetCurrentWeather) |
| `GetWindDirection` | none | float | Returns where the wind blows to, in degrees: 0 is north, 90 east, -90 west, and both 180 and -180 are south. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetWindDirection) |
| `SetWindDirection` | `windAngle: float` | nothing | Lets the wind blow to there, in the degrees of `GetWindDirection`. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=SetWindDirection) |
| `SetWeatherTransitionTimeOverride` | `[transTime: int]` | nothing | Sets how many real seconds a change from one weather to another takes, for every weather. With 0 or without a number each weather says it itself again. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=SetWeatherTransitionTimeOverride) |
| `TriggerLightningFX` | none | nothing | Makes one flash of lightning with its thunder. It works only while the player is outside and it rains. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=TriggerLightningFX) |
| `GetWeatherTraitNumeric` | `weather: form`, `traitID: int` | float | Returns a number of a weather. The page lists the numbers of the traits: the speeds of the four layers of clouds, the wind, the change, the sun, what falls, the lightning, the class and the fog. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetWeatherTraitNumeric) |
| `SetWeatherTraitNumeric` | `weather: form`, `traitID: int`, `newValue: float` | float | Changes a number of a weather, by the traits of `GetWeatherTraitNumeric`, and returns the value. | weather | both | yes | [page](https://geckwiki.com/index.php?title=SetWeatherTraitNumeric) |
| `GetWeatherRGBColor` | `weather: form`, `typeID: int`, `timeID: int`, `[cloudLayer: int]` | int | Returns a colour of a weather for one of ten things at one of six times of the day. The colour is one number: red times a million, green times a thousand, and blue. The layer of clouds is for the colours of clouds, and the examples leave it out. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetWeatherRGBColor) |
| `SetWeatherRGBColor` | `weather: form`, `typeID: int`, `timeID: int`, `newColor: int`, `[cloudLayer: int]` | int | Changes a colour of a weather, by the numbers of `GetWeatherRGBColor`, and returns the colour. | weather | both | yes | [page](https://geckwiki.com/index.php?title=SetWeatherRGBColor) |
| `GetWeatherImageSpaceMod` | `weather: form`, `timeID: int` | form | Returns the modifier of the image space that a weather has at a time of the day. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetWeatherImageSpaceMod) |
| `SetWeatherImageSpaceMod` | `weather: form`, `timeID: int`, `[newImageSpaceMod: form]` | form | Gives a weather another modifier of the image space at a time of the day, or none, and returns it. | weather | both | yes | [page](https://geckwiki.com/index.php?title=SetWeatherImageSpaceMod) |
| `GetWeatherTexture` | `weather: form`, `layerIndex: int` | text | Returns the path of the picture of a layer of clouds of a weather. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetWeatherTexture) |
| `SetWeatherTexture` | `weather: form`, `layerIndex: int`, `texturePath: text` | nothing | Gives a layer of clouds of a weather another picture. While that weather is on, it shows only after the weather was loaded again. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=SetWeatherTexture) |
| `GetWeatherPrecipitationModel` | `weather: form` | text | Returns the path of the model of what falls in a weather. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetWeatherPrecipitationModel) |
| `SetWeatherPrecipitationModel` | `weather: form`, `modelPath: text` | nothing | Gives a weather another model of what falls. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=SetWeatherPrecipitationModel) |
| `GetCurrentClimate` | none | form | Returns the climate that counts now. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetCurrentClimate) |
| `SetCurrentClimate` | `newClimate: form` | form | Makes this climate the one that counts, and returns a climate. It shows at once only after `RefreshCurrentClimate`. The page lists as a fault that the climate of before is back after some seven seconds. | weather | both | yes | [page](https://geckwiki.com/index.php?title=SetCurrentClimate) |
| `ForceClimate` | `[climate: form]` | nothing | Makes this climate count until the function is called without one. It shows at once only after `RefreshCurrentClimate`. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=ForceClimate) |
| `RefreshCurrentClimate` | none | nothing | Lets what was changed of the climate count now. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=RefreshCurrentClimate) |
| `GetClimateNumWeatherTypes` | `climate: form` | int | Returns how many weathers a climate lists. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetClimateNumWeatherTypes) |
| `GetClimateNthWeatherType` | `climate: form`, `weatherIndex: int` | form | Returns the weather at a place in the list of a climate. The first place is 0. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetClimateNthWeatherType) |
| `GetClimateNthWeatherChance` | `climate: form`, `weatherIndex: int` | int | Returns the chance of the weather at a place in the list of a climate. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetClimateNthWeatherChance) |
| `GetClimateNthWeatherGlobal` | `climate: form`, `weatherIndex: int` | form | Returns the global of the weather at a place in the list of a climate, if it has one. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetClimateNthWeatherGlobal) |
| `ClimateAddWeatherType` | `climate: form`, `weather: form`, `chance: int`, `[globalVar: form]` | int | Adds a weather to a climate with a chance from 0 to 100 and perhaps a global, and returns whether it did. A weather that is in the list gets this chance and this global. | weather | both | yes | [page](https://geckwiki.com/index.php?title=ClimateAddWeatherType) |
| `ClimateRemoveWeatherType` | `climate: form`, `weather: form` | int | Takes a weather out of the list of a climate, and returns whether it did. | weather | both | yes | [page](https://geckwiki.com/index.php?title=ClimateRemoveWeatherType) |
| `GetClimateTraitNumeric` | `climate: form`, `traitID: int` | int | Returns a number of a climate: 0 to 3 are the begin and the end of the sunrise and of the sunset in minutes, 4 is the volatility, 5 says which moons there are and 6 how many days a phase lasts. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetClimateTraitNumeric) |
| `SetClimateTraitNumeric` | `climate: form`, `traitID: int`, `newValue: int` | int | Changes a number of a climate, by the traits of `GetClimateTraitNumeric`, and returns the value. | weather | both | yes | [page](https://geckwiki.com/index.php?title=SetClimateTraitNumeric) |
| `GetClimateNightSkyModel` | `climate: form` | text | Returns the path of the model of the night sky of a climate. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetClimateNightSkyModel) |
| `SetClimateNightSkyModel` | `climate: form`, `modelPath: text` | nothing | Gives a climate another model of the night sky. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=SetClimateNightSkyModel) |
| `GetClimateSunTexture` | `climate: form` | text | Returns the path of the picture of the sun of a climate. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetClimateSunTexture) |
| `SetClimateSunTexture` | `climate: form`, `texturePath: text` | nothing | Gives a climate another picture of the sun. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=SetClimateSunTexture) |
| `GetClimateSunGlareTexture` | `climate: form` | text | Returns the path of the picture of the glare of the sun of a climate. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetClimateSunGlareTexture) |
| `SetClimateSunGlareTexture` | `climate: form`, `texturePath: text` | nothing | Gives a climate another picture of the glare of the sun. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=SetClimateSunGlareTexture) |
| `GetWorldspaceClimate` | `worldSpace: form` | form | Returns the climate of a worldspace. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetWorldspaceClimate) |
| `SetWorldspaceClimate` | `worldSpace: form`, `newClimate: form` | form | Gives a worldspace another climate, and returns a climate. | weather | both | yes | [page](https://geckwiki.com/index.php?title=SetWorldspaceClimate) |
| `GetCellClimate` | `cell: form` | form | Returns the climate of a cell. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetCellClimate) |
| `SetCellClimate` | `cell: form`, `climate: form` | nothing | Gives a cell another climate. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=SetCellClimate) |

## `johnnyguitar_light` (johnnyguitar, 6 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetInteriorLightingTraitNumeric` | `interiorCell: form`, `traitID: int` | float | Returns a number of the light of an inner cell: 0 to 2 the light around, 3 to 5 the directed light, 6 and 7 its direction, 8 its fade, 9 to 11 the fog, 12 and 13 where it begins and ends, 14 its power, 15 where drawing ends. | light | reads | yes | [page](https://geckwiki.com/index.php?title=GetInteriorLightingTraitNumeric) |
| `SetInteriorLightingTraitNumeric` | `interiorCell: form`, `traitID: int`, `newValue: float` | nothing | Sets a number of the light of an inner cell, with the numbers of GetInteriorLightingTraitNumeric. | light | writes | yes | [page](https://geckwiki.com/index.php?title=SetInteriorLightingTraitNumeric) |
| `GetLightingTemplateTraitNumeric` | `lightTemplate: form`, `traitID: int` | float | Returns a number of a template of light: 1 to 3 the light around, 4 to 6 the directed light, 7 to 9 the fog, 10 and 11 where it begins and ends, 12 and 13 the direction of the directed light, 14 its fade, 15 where drawing ends, 16 the power of the fog. | light | reads | yes | [page](https://geckwiki.com/index.php?title=GetLightingTemplateTraitNumeric) |
| `SetLightingTemplateTraitNumeric` | `lightTemplate: form`, `traitID: int`, `newValue: float` | nothing | Sets a number of a template of light, with the numbers of GetLightingTemplateTraitNumeric. | light | writes | yes | [page](https://geckwiki.com/index.php?title=SetLightingTemplateTraitNumeric) |
| `GetLightingTemplateCell` | `lightTemplate: form` | form | Returns the cell whose values a template of light copies. | light | reads | yes | [page](https://geckwiki.com/index.php?title=GetLightingTemplateCell) |
| `SetLightingTemplateCell` | `lightTemplate: form`, `cell: form` | nothing | Sets the cell whose values a template of light copies. | light | writes | yes | [page](https://geckwiki.com/index.php?title=SetLightingTemplateCell) |

## `johnnyguitar_misc` (johnnyguitar, 6 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `Clamp` | `value: float`, `min: float`, `max: float` | float | Returns a number held within a lower and an upper bound. | - | reads | no | [page](https://geckwiki.com/index.php?title=Clamp) |
| `Lerp` | `v0: float`, `v1: float`, `t: float` | float | Returns the point between v0 and v1 at the share t, where t runs from 0 to 1. | - | reads | no | [page](https://geckwiki.com/index.php?title=Lerp) |
| `Sign` | `value: float` | int | Returns 1 or -1 by the sign of a number. The page gives no result for 0. | - | reads | no | [page](https://geckwiki.com/index.php?title=Sign) |
| `GetEditorID` | `formID: form` | text | Returns the editor id of a form as text. For a reference it is the editor id of that reference. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetEditorID) |
| `GetLifeState` | none | int | Called on an actor. Returns its life state as a number: 0 alive, 1 dying, 2 dead, 3 unconscious, 4 reanimated, 5 restrained, 6 unconscious and essential. | actors | reads | no | [page](https://geckwiki.com/index.php?title=GetLifeState) |
| `IsBSALoaded` | `bsaName: text` | int | Returns 1 when an archive, named by its path under the data folder, is loaded. | files | reads | no | [page](https://geckwiki.com/index.php?title=IsBSALoaded) |

## `johnnyguitar_weather` (johnnyguitar, 12 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetMoonPhase` | none | int | Returns the phase of the moon, from 0 to 7. The first is the full moon. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetMoonPhase) |
| `IsWeatherInRegion` | `region: form`, `weather: form` | int | Returns whether a region lists a weather. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=IsWeatherInRegion) |
| `AddRegionWeather` | `region: form`, `weather: form`, `chance: int`, `[global: form]` | nothing | Adds a weather to a region with a chance from 0 to 100 and perhaps a global. The example leaves the global out. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=AddRegionWeather) |
| `RemoveRegionWeather` | `region: form`, `weather: form` | nothing | Takes a weather out of the list of a region. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=RemoveRegionWeather) |
| `ClearRegionWeathers` | `region: form` | nothing | Takes every weather out of the list of a region. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=ClearRegionWeathers) |
| `GetNthRegionWeatherType` | `region: form`, `index: int` | form | Returns the weather at a place in the list of a region. The first place is 0. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetNthRegionWeatherType) |
| `GetNthRegionWeatherChance` | `region: form`, `index: int` | int | Returns the chance of the weather at a place in the list of a region. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetNthRegionWeatherChance) |
| `GetNthRegionWeatherGlobal` | `region: form`, `index: int` | form | Returns the global of the weather at a place in the list of a region. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetNthRegionWeatherGlobal) |
| `GetRegionWeatherOverride` | `region: form` | int | Returns whether the weathers of a region have the mark that they override. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetRegionWeatherOverride) |
| `SetRegionWeatherOverride` | `region: form`, `flag: int` | nothing | Gives the weathers of a region the mark that they override, or takes it away with 0. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=SetRegionWeatherOverride) |
| `GetRegionWeatherPriority` | `region: form` | int | Returns the priority of the weathers of a region. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=GetRegionWeatherPriority) |
| `SetRegionWeatherPriority` | `region: form`, `priority: int` | nothing | Changes the priority of the weathers of a region. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=SetRegionWeatherPriority) |

## `showoff_misc` (showoff, 3 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetEquippedWeapon` | none | form | Called on an actor. Returns the base form of its equipped weapon, and the form of the bare fists when no weapon is equipped. Added in version 1.50. | actors, inventory | reads | no | [page](https://geckwiki.com/index.php?title=GetEquippedWeapon) |
| `GetEquippedWeaponRef` | none | form | Called on an actor. Returns its equipped weapon as an inventory reference, or 0 when no weapon is equipped. Added in version 1.50. | actors, inventory | reads | no | [page](https://geckwiki.com/index.php?title=GetEquippedWeaponRef) |
| `IsBaseForm` | `refVar: form` | int | Returns 1 when a variable holds a valid base form, and 0 otherwise. | forms | reads | no | [page](https://geckwiki.com/index.php?title=IsBaseForm) |

## `showoff_weather` (showoff, 1 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `IsNight`, also `BloodyTears` | `[climate: form]` | int | Returns whether it is night by the times of a climate, or without one by those of the climate that counts now. | weather | reads | yes | [page](https://geckwiki.com/index.php?title=IsNight) |

## `vanilla_called_actors` (vanilla, 114 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetActorValue`, also `GetAV` | `actor_value: text` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ActorValueToString) |
| `SetActorValue`, also `SetAV` | `actor_value: text`, `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetBaseActorValue) |
| `ModActorValue`, also `ModAV` | `actor_value: text`, `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ModBaseActorValue) |
| `PlayGroup` | `animation_group: text`, `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=PlayAnimSequence) |
| `StopCombat` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetCombatDisabled) |
| `AddSpell` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=AddSpellNS) |
| `RemoveSpell` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=Useful_Scripts) |
| `GetDetected` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetDetectionValue) |
| `GetDead` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetDetectionValue) |
| `GetSleeping` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetAlarmed` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetIsCreature` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=IsActorAlt) |
| `GetShouldAttack` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetIsSex` | `sex: text` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetConditionFormOneFloat) |
| `GetInFaction` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetFactions) |
| `GetLevel` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetArmorRating` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetDeadCount` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetIsAlerted` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `EvaluatePackage` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=RemoveAllPackages) |
| `SendAssaultAlarm` | `[form_1: form]`, `[form_2: form]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SendStealingAlarm) |
| `GetPlayerControlsDisabled` | `[unknown: any]` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ToggleVanityWheel) |
| `IsWeaponOut` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetWeaponOut) |
| `CreateDetectionEvent` | `form: form`, `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetDetectionValue) |
| `GetKnockedState` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetCurrentAIPackage` | none | form | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetInterruptPackage) |
| `SetEnemy` | `form_1: form`, `form_2: form`, `[number_1: int]`, `[number_2: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetEnemyTemp) |
| `SetAlly` | `form_1: form`, `form_2: form`, `[number_1: int]`, `[number_2: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetEnemyTemp) |
| `HasBeenEaten` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=DonnerReedKuruParty) |
| `GetPCIsRace` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetPCIsSex` | `sex: text` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `KillActor`, also `Kill` | `[form: form]`, `[number_1: int]`, `[number_2: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=KillAllHostiles) |
| `ResurrectActor`, also `Resurrect` | `[number: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=KillAllHostiles) |
| `IsTalking` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetCurrentAIProcedure` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `AddScriptPackage` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=AddPackageAt) |
| `RemoveScriptPackage` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=RemovePackageAt) |
| `GetSitting` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetIsCurrentPackage` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetInterruptPackage) |
| `IsPCSleeping` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `SetCombatStyle` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetCombatStyle) |
| `GetIgnoreCrime` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetPCEnemyofFaction` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetDestroyed` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetVATSMode` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=IsInKillCam) |
| `GetCombatTarget` | none | form | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetCombatTargets) |
| `GetIsGhost` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=CastImmediate) |
| `GetUnconscious` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `SetRestrained` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetCombatDisabled) |
| `GetRestrained` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `ForceFlee` | `[form_1: form]`, `[form_2: form]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=IsFleeing) |
| `StopCombatAlarmOnActor` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=Scripting_for_Beginners) |
| `ForceActorValue`, also `ForceAV` | `actor_value: text`, `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=UnforceAV) |
| `GetBaseActorValue` | `actor_value: text` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetBaseActorValue) |
| `SetActorFullName` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetName) |
| `IsSneaking` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetFriendHit` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `IsInCombat` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=IsInCombatWith) |
| `IsAnimPlaying` | `[animation_group: text]` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=IsAnimPlayingAlt) |
| `SetActorAlpha` | `number: float` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetActorAlpha) |
| `SetLevel` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://www.nexusmods.com/newvegas/mods/58277) |
| `ModPCMiscStat` | `misc_stat: text`, `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ShowOff:OnPCMiscStatChange) |
| `TriggerHitShader` | `[number: float]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetCameraShake) |
| `ResetHealth` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetCurrentHealth) |
| `SendTrespassAlarm` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SendTrespassAlarmAlt) |
| `IsActor` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=IsActorAlt) |
| `IsEssential` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `IsChild` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetLastPlayerAction` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `IsPlayerActionActive` | `number: int` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `AddPerk` | `form: form`, `[number: int]` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetAltPerkRank) |
| `RewardXP` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=RewardXPExact) |
| `AddToFaction` | `form: form`, `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=Adding_items_to_vendors) |
| `DamageActorValue`, also `DamageAV` | `actor_value: text`, `number: float` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetActorValueDamage) |
| `RestoreActorValue`, also `RestoreAV` | `actor_value: text`, `number: float` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=UnforceAV) |
| `GetHitLocation` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetHitLocationLingering) |
| `IsPC1stPerson` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ToggleFirstPerson) |
| `GetCauseofDeath` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `IsLimbGone` | `number_1: int`, `[number_2: int]` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetNumCrippledLimbs) |
| `IsWeaponInList` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=RemoveFormFromFormList) |
| `PlayIdle` | `text: text` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=StopIdle) |
| `IsKiller` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetKiller) |
| `UseWeapon` | `form_1: form`, `form_2: form`, `form_3: form`, `number_1: int`, `[number_2: int]`, `[number_3: int]`, `[number_4: int]`, `[number_5: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=FireWeaponEx) |
| `RemovePerk` | `form: form`, `[number: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=DecompileScript) |
| `GetHealthPercentage` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetIsCreatureType` | `number: int` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetCreatureTurningSpeed) |
| `HasPerk` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetAltPerkRank) |
| `GetFactionRelation` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `SetPlayerTeammate` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ToggleTeammateKillable) |
| `GetPlayerTeammate` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ToggleTeammateKillable) |
| `GetActorFactionPlayerEnemy` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `IsPlayerTagSkill` | `actor_value: text` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetDestructionStage` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetDestructionDataNumStages) |
| `FireWeapon` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ForceFireWeapon) |
| `SetVatsTarget` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetVATSTargets) |
| `GetPermanentActorValue` | `actor_value: text` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=UnforceAV) |
| `GetKillingBlowLimb` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetWeaponHealthPerc` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `ResetAI` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=RemoveAllPackages) |
| `IsCombatTarget` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `RewardKarma` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=RewardKarmaAlt) |
| `AttachAshPile` | `[number: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=AttachAshPileEx) |
| `SetCriticalStage` | `critical_stage: text` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=AttachAshPileEx) |
| `IsInCriticalStage` | `critical_stage: text` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=AttachAshPileEx) |
| `GetXPForNextLevel` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=RewardXPExact) |
| `SetSPECIALPoints` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://www.nexusmods.com/newvegas/mods/66347) |
| `IsGoreDisabled` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `SetPCCanUsePowerArmor` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetPCCanUsePowerArmor) |
| `GetReputation` | `form: form`, `number: int` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetReputationThreshold` | `form: form`, `number: int` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `IsHardcore` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetChallengeCompleted` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetChallengeProgress) |
| `ResetXP` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=RewardXPExact) |
| `SetActorRefEssential` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://www.nexusmods.com/newvegas/mods/58277) |

## `vanilla_called_quests` (vanilla, 37 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetButtonPressed` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=MessageBoxEx) |
| `PlaySound` | `form: form`, `[number: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=StopSound) |
| `GetTalkedToPC` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `Say` | `form_1: form`, `[number_1: int]`, `[form_2: form]`, `[number_2: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SayToDone) |
| `SayTo` | `form_1: form`, `form_2: form`, `[number_1: int]`, `[number_2: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=OnDeath) |
| `GetQuestRunning` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetQuestFailed) |
| `GetStageDone` | `form: form`, `number: int` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `ShowMap` | `form: form`, `[number: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetMapMarkerTravel) |
| `StartConversation` | `form_1: form`, `[form_2: form]`, `[form_3: form]`, `[form_4: form]`, `[number_1: int]`, `[number_2: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=How_to_script_conversation_between_two_or_more_NPCs) |
| `AddTopic` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial) |
| `EnablePlayerControls` | `[number_1: int]`, `[number_2: int]`, `[number_3: int]`, `[number_4: int]`, `[number_5: int]`, `[number_6: int]`, `[number_7: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ToggleVanityWheel) |
| `DisablePlayerControls` | `[number_1: int]`, `[number_2: int]`, `[number_3: int]`, `[number_4: int]`, `[number_5: int]`, `[number_6: int]`, `[number_7: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=IsPlayerLookingAround) |
| `CompleteQuest` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=FailQuest) |
| `PlaySound3D` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=StopSound) |
| `HasMagicEffect` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ActorHasEffect) |
| `ShowRaceMenu` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=MenuMode_(Function)) |
| `IsSpellTarget` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=IsSpellTargetAlt) |
| `SetQuestObject` | `form: form`, `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetQuestItem) |
| `PlayMagicShaderVisuals` | `form: form`, `[number: float]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ToggleObjectCollision) |
| `StopMagicShaderVisuals` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetPlayingEffectShaders) |
| `Dispel` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=CastImmediate) |
| `AddAchievement` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=Toggling_Objects_Tutorial) |
| `SetTalkingActivatorActor` | `[form: form]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)) |
| `SetNPCRadio` | `number: int`, `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=IsRadioRef) |
| `CastImmediateOnSelf`, also `CIOS` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=CastImmediate) |
| `ResetQuest` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ResetAllVariables) |
| `ForceActiveQuest` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetCurrentQuest) |
| `ShowBarberMenu` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ShowBarberMenuEx) |
| `ShowPlasticSurgeonMenu` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ShowBarberMenuEx) |
| `ShowAllMapMarkers` | `number_1: int`, `number_2: int`, `number_3: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetMapMarkerTravel) |
| `SetLocationSpecificLoadScreensOnly` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetLocationSpecificLoadScreensOnly) |
| `GetQuestCompleted` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=FailQuest) |
| `ForceTerminalBack` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://www.nexusmods.com/newvegas/mods/66347) |
| `IsImageSpaceActive` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetActiveIMODs) |
| `TriggerScreenSplatter` | `number_1: int`, `number_2: float`, `number_3: float`, `number_4: float` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=TriggerScreenSplatterEx) |
| `IncrementScriptedChallenge` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=CrippleLimb) |
| `ShowSleepWaitMenu` | `number_1: int`, `[number_2: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://www.nexusmods.com/newvegas/mods/72541) |

## `vanilla_called_values` (vanilla, 42 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetLocked` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetTerminalLock) |
| `GetSecondsPassed` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GameGetSecondsPassed) |
| `GetCurrentTime` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetLockLevel` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetTerminalLock) |
| `GetGlobalValue` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetGlobalValue) |
| `GetRandomPercent` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetRandomInRange) |
| `Drop` | `form: form`, `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=DropAlt) |
| `IsActionRef` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=OnTrigger) |
| `GetOpenState` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetOpenKey) |
| `RemoveMe` | `[unknown: any]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=UnequipMe) |
| `DropMe` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=DropMeAlt) |
| `GetDayOfWeek` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetGameDaysPassed) |
| `RemoveAllItems` | `[form: form]`, `[number_1: int]`, `[number_2: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetInvRefsForItem) |
| `GetEquipped` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetEquippedItemRefForItem) |
| `GetActionRef` | none | form | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=OnTrigger) |
| `GetSelf`, also `This` | none | form | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=Calling_reference) |
| `GetContainer` | none | form | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=OnDrop) |
| `EquipItem` | `form: form`, `[number_1: int]`, `[number_2: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=Force_an_actor_to_equip_new_stuff) |
| `UnequipItem` | `form: form`, `[number_1: int]`, `[number_2: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetEquippedObject) |
| `GetGameSetting` | `text: text` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetNumericGameSetting) |
| `IsOwner` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=HasOwnership) |
| `IsXBox` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `SetItemValue` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetBaseItemValue) |
| `Autosave` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=LoadGame) |
| `IsInList` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=PickOneOf) |
| `AddNote` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=AddNoteNS) |
| `RemoveNote` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=AddNoteNS) |
| `GetHasNote` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetNoteRead) |
| `SetGlobalTimeMultiplier`, also `SGTM` | `number_1: float`, `[number_2: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetGlobalTimeMultiplier) |
| `SetMerchantContainer` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetMerchantContainer) |
| `AddItemHealthPercent` | `form: form`, `number_1: int`, `number_2: float`, `[number_3: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=AddItemHealthPercentOwner) |
| `OpenTeammateContainer` | `[number: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetTeammates) |
| `GetIsLockBroken` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetLockedOut) |
| `IsPS3` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `IsWin32` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `ForceSave` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=LoadGame) |
| `AddFormToFormList` | `form_1: form`, `form_2: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ListAddForm) |
| `AddItemToLeveledList` | `form_1: form`, `form_2: form`, `number_1: int`, `number_2: int`, `number_3: float` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=RemoveFormFromLeveledList) |
| `RemoveAllTypedItems` | `form_1: form`, `[number_1: int]`, `[number_2: int]`, `[number_3: int]`, `[form_2: form]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetInvRefsForItem) |
| `GetCasinoWinningsLevel` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetCasinoBan) |
| `GetContainerInventoryCount` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetInventoryWeight) |
| `SystemSave` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ToggleDisableSaves) |

## `vanilla_called_world` (vanilla, 55 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetPos` | `axis: text` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetPosEx) |
| `SetPos` | `axis: text`, `number: float` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetPosEx) |
| `GetAngle` | `axis: text` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetAngleEx) |
| `SetAngle` | `axis: text`, `number: float` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=FaceObject) |
| `Activate` | `[form: form]`, `[number: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetMineArmed) |
| `GetScale` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetNPCHeight) |
| `GetLineOfSight`, also `GetLOS` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetInSameCell` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetInGrid) |
| `GetDisabled` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetVATSTargetable) |
| `PlaceAtMe` | `form: form`, `[number_1: int]`, `[number_2: int]`, `[number_3: int]` | form | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=PlaceAtCell) |
| `IsRaining` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=TriggerLightningFX) |
| `GetInCell` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetParentCell) |
| `GetIsID` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetEditorID) |
| `GetHeadingAngle` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetHeadingAngleAlt) |
| `IsIdlePlaying` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=IsIdlePlayingEx) |
| `Unlock` | `[number: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=Useful_Scripts) |
| `GetIsReference` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=Using_Complex_Conditions) |
| `GetIsCurrentWeather` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `MoveTo` | `form: form`, `[number_1: float]`, `[number_2: float]`, `[number_3: float]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=MoveToContainer) |
| `GetFurnitureMarkerID` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `IsCurrentFurnitureRef` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `IsCurrentFurnitureObj` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `SetDestroyed` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetInteractionDisabled) |
| `GetAnimAction` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=IsBlockingOrAiming) |
| `SetOpenState` | `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetOpenKey) |
| `GetInCellParam` | `form_1: form`, `form_2: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `EnableFastTravel` | `number_1: int`, `[number_2: int]`, `[number_3: int]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetPCHasScriptedFastTravelOverride) |
| `GetParentRef` | none | form | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetEnableParent) |
| `SetOwnership` | `[form: form]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetOwner) |
| `SetCellOwnership` | `form_1: form`, `[form_2: form]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetOwnerOfCell) |
| `SetCellFullName` | `form_1: form`, `form_2: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=LNSetName) |
| `ResetInterior` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=OnReset) |
| `IsInInterior` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetInWorldspace` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `SetScale` | `number: float` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=SetNPCHeight) |
| `IsPlayerMovingIntoNewSpace` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `GetLinkedRef` | none | form | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetLinkedChildren) |
| `PushActorAway` | `form: form`, `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetIsRagdolled) |
| `SetCellImageSpace` | `form_1: form`, `form_2: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetCellImageSpace) |
| `EnterTrigger` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=OnTriggerEnter) |
| `MarkForDelete` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=DisableAlt) |
| `GetInZone` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `DisableNavmesh` | `text: text` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=DisableNavMeshAlt) |
| `EnableNavmesh` | `text: text` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=EnableNavMeshAlt) |
| `IsPlayerGrabbedRef` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) |
| `ClearDestruction` | none | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=RemoveDestructionStage) |
| `SetZoneRespawns` | `form: form`, `number: int` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetZoneRespawns) |
| `GetMapMarkerVisible` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetMapMarkerHidden) |
| `HasLoaded3D` | none | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=CallPerRef) |
| `SetLastExtDoorActivated` | `form: form` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetPCLastExteriorDoor) |
| `GetOwnerLastTarget` | none | form | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=OnHit) |
| `MoveToMarkerWithFade`, also `MoveToFade` | `form: form`, `[number_1: float]`, `[number_2: float]` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=MoveToCell) |
| `IsPlayerInRegion` | `form: form` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=GetPlayerRegions) |
| `PlaceAtReticle` | `form: form`, `number_1: int`, `number_2: float`, `number_3: float` | any | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=PlaceAtReticleAlt) |
| `SwapTexture` | `form: form`, `text_1: text`, `text_2: text` | nothing | Not described yet: known from the calls in the scripts of the games. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=DrawGraphicsToDDSTextureAndSave) |

## `vanilla_items` (vanilla, 3 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetItemCount` | `item: form` | int | Called on a container or on somebody. Returns how many of a thing are held. | inventory | both | yes | [page](https://geckwiki.com/index.php?title=Adding_an_Options_Menu) |
| `AddItem` | `item: form`, `count: int`, `[hideMessage: int]` | nothing | Called on a container or on somebody. Gives so many of a thing, or what a levelled list gives. With 1 at the end the player sees no message. | inventory | writes | yes | [page](https://geckwiki.com/index.php?title=How_to_give_an_NPC_random_but_persistent_clothing) |
| `RemoveItem` | `item: form`, `count: int`, `[hideMessage: int]` | nothing | Called on a container or on somebody. Destroys so many of a thing that are held. With 1 at the end the player sees no message. | inventory | writes | yes | [page](https://geckwiki.com/index.php?title=RemoveItemTarget) |

## `vanilla_misc` (vanilla, 6 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetPCMiscStat` | `miscStat: text` | int | Returns one of the statistics the game counts for the player, chosen by its name. | actors | reads | no | [page](https://geckwiki.com/index.php?title=GetPCMiscStat) |
| `SetQuestDelay` | `quest: form`, `questDelay: float` | nothing | Sets how many seconds pass between two runs of the script of a quest; 0 stands for the default. The change is kept in the save. | quests | writes | yes | [page](https://geckwiki.com/index.php?title=SetQuestDelay) |
| `GetWeaponAnimType` | none | int | Called on an actor. Returns the number of the animation type of the weapon the actor holds. | actors | reads | no | [page](https://geckwiki.com/index.php?title=GetWeaponAnimType) |
| `PlayMusic` | `musicName: form` | nothing | Plays a music type. | sound | writes | no | [page](https://geckwiki.com/index.php?title=PlayMusic) |
| `MenuMode` | `[MenuType: int]` | int | Returns 1 while a menu is open, or with a menu code while that menu is open. | ui | reads | no | [page](https://geckwiki.com/index.php?title=MenuMode_(Function)) |
| `ExitGame` | none | nothing | Plays the credits and goes back to the main menu. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=ExitGame) |

## `vanilla_quests` (vanilla, 8 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetStage` | `quest: form` | int | Returns the highest stage of a quest that was ever set. | quests | reads | yes | [page](https://geckwiki.com/index.php?title=SetStageAlt) |
| `SetStage` | `quest: form`, `stage: int` | nothing | Sets a stage of a quest, which starts the quest and does what the stage holds. | quests | writes | yes | [page](https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Basic_Quest) |
| `StartQuest` | `quest: form` | nothing | Starts a quest. | quests | writes | yes | [page](https://geckwiki.com/index.php?title=Quest_scripts) |
| `StopQuest` | `quest: form` | nothing | Stops a quest. Its script runs no more. | quests | writes | yes | [page](https://geckwiki.com/index.php?title=Quest_scripts) |
| `GetObjectiveDisplayed` | `quest: form`, `objective: int` | int | Returns 1 when an objective of a quest is shown to the player, and 0 when it is not. | quests | reads | yes | [page](https://geckwiki.com/index.php?title=DecompileScript) |
| `GetObjectiveCompleted` | `quest: form`, `objective: int` | int | Returns 1 when an objective of a quest is completed, and 0 when it is not. | quests | reads | yes | [page](https://geckwiki.com/index.php?title=DecompileScript) |
| `SetObjectiveDisplayed` | `quest: form`, `objective: int`, `displayed: int` | nothing | Shows an objective of a quest to the player with 1, which starts the quest, and hides it with 0. | quests | writes | yes | [page](https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial) |
| `SetObjectiveCompleted` | `quest: form`, `objective: int`, `completed: int` | nothing | Marks an objective of a quest as completed with 1, and takes that back with 0. | quests | writes | yes | [page](https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial) |

## `vanilla_ui` (vanilla, 1 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `ShowMessage` | `message: form`, `[value: float]` | nothing | Shows a message of a plugin to the player. A value can stand in its text. | ui | writes | yes | [page](https://geckwiki.com/index.php?title=Adding_an_Options_Menu) |

## `vanilla_weather` (vanilla, 1 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `SetWeather` | `weather: form` | nothing | Lets this weather come where the script asks. | weather | writes | yes | [page](https://geckwiki.com/index.php?title=RefreshCurrentClimate) |

## `vanilla_world` (vanilla, 3 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetDistance` | `reference: form` | float | Called on a reference. Returns how far it is from another one, in the units of the game. | world | reads | yes | [page](https://geckwiki.com/index.php?title=GetDistance3D) |
| `Enable` | `[fadeIn: int]` | nothing | Called on a reference that is disabled. It is in the world again, and an actor acts again. With 0 it appears at once. One with an enable parent cannot be enabled. | world | writes | yes | [page](https://geckwiki.com/index.php?title=EnableAlt) |
| `Disable` | `[fadeOut: int]` | nothing | Called on a reference. It is not drawn any more, and an actor does nothing; its script runs on. With 1 it fades away. One with an enable parent cannot be disabled. | world | writes | yes | [page](https://geckwiki.com/index.php?title=DisableAlt) |

## `xnvse_actors_and_quests` (xnvse, 9 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetRace` | `[Actor: form]` | form | Returns the race of a character: of the given form, or of the actor the function is called on. | actors | reads | no | [page](https://geckwiki.com/index.php?title=GetRace) |
| `GetPerkRank` | `Target: form` | int | Called on the player only. Returns the rank of a perk, counted from 1, or 0 without the perk. It returns -1 when the perk or the calling reference is empty. | actors | reads | no | [page](https://geckwiki.com/index.php?title=GetPerkRank) |
| `GetAltPerkRank` | `Target: form` | int | Called on the player only. Returns the rank of a perk among the perks that the companions of the player get. It returns -1 when the perk or the calling reference is empty. | actors | reads | no | [page](https://geckwiki.com/index.php?title=GetAltPerkRank) |
| `GetQuestObjectiveCount`, also `GetObjectiveCount` | `Quest: form` | int | Returns how many objectives a quest has. | quests | reads | no | [page](https://geckwiki.com/index.php?title=GetQuestObjectiveCount) |
| `GetCurrentObjective`, also `GetCurObjID` | none | int | Returns the id of the current objective. | quests | reads | no | [page](https://geckwiki.com/index.php?title=GetCurrentObjective) |
| `SetCurrentQuest` | `quest: form` | nothing | Makes a quest the active quest. | quests | writes | no | [page](https://geckwiki.com/index.php?title=SetCurrentQuest) |
| `DisablePlayerControlsAlt` | `[MovementFlag: int]`, `[PipboyFlag: int]`, `[FightingFlag: int]`, `[POVFlag: int]`, `[LookingFlag: int]`, `[RolloverTextFlag: int]`, `[SneakingFlag: int]` | nothing | Disables controls of the player for the calling mod, chosen by seven flags. The request is not kept in the save and ends when a save is loaded. Added in version 6.3.2. | input | writes | no | [page](https://geckwiki.com/index.php?title=DisablePlayerControlsAlt) |
| `EnablePlayerControlsAlt` | `[MovementFlag: int]`, `[PipboyFlag: int]`, `[FightingFlag: int]`, `[POVFlag: int]`, `[LookingFlag: int]`, `[RolloverTextFlag: int]`, `[SneakingFlag: int]` | nothing | Takes back the request of the calling mod to disable the named controls; without arguments it names all of them. Added in version 6.3.2. | input | writes | no | [page](https://geckwiki.com/index.php?title=EnablePlayerControlsAlt) |
| `GetPlayerControlsDisabledAlt` | `[disabledHow: int]`, `[MovementFlag: int]`, `[PipboyFlag: int]`, `[FightingFlag: int]`, `[POVFlag: int]`, `[LookingFlag: int]`, `[RolloverTextFlag: int]`, `[SneakingFlag: int]` | int | Returns 1 when at least one of the named controls of the player is disabled. Added in version 6.3.2. | input | reads | no | [page](https://geckwiki.com/index.php?title=GetPlayerControlsDisabledAlt) |

## `xnvse_extender_and_plugins` (xnvse, 15 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetNVSEVersion` | none | int | Returns the major version number of the script extender. | - | reads | no | [page](https://geckwiki.com/index.php?title=GetNVSEVersion) |
| `GetNVSERevision` | none | int | Returns the revision number within the version of the script extender. | - | reads | no | [page](https://geckwiki.com/index.php?title=GetNVSERevision) |
| `GetNVSEBeta` | none | int | Returns the beta number of the script extender, or 0 for a release that is no beta. | - | reads | no | [page](https://geckwiki.com/index.php?title=GetNVSEBeta) |
| `IsPluginInstalled` | `PluginName: text` | int | Returns 1 when a plugin of the script extender is loaded. The name is the one the plugin registers, not its file name. | - | reads | no | [page](https://geckwiki.com/index.php?title=IsPluginInstalled) |
| `GetPluginVersion` | `PluginName: text` | float | Returns the version number a plugin of the script extender registered, or -1 when no plugin of that name is loaded. | - | reads | no | [page](https://geckwiki.com/index.php?title=GetPluginVersion) |
| `GetModIndex` | `modName: text` | mod_index | Returns the place of a plugin in the load order, by its file name. The page gives 255 for a plugin that is not loaded. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetModIndex) |
| `GetNthModName` | `ModIndex: mod_index` | text | Returns the file name of the plugin at a place in the load order. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetNthModName) |
| `GetNumLoadedMods` | none | int | Returns how many plugins are loaded. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetNumLoadedMods) |
| `IsModLoaded` | `modName: text` | int | Returns 1 when the plugin with this file name is loaded. It answers for the official add-ons too. | forms | reads | no | [page](https://geckwiki.com/index.php?title=IsModLoaded) |
| `GetSourceModIndex` | `[item: form]` | mod_index | Returns the place in the load order of the plugin a form comes from: the given base form, or the reference the function is called on. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetSourceModIndex) |
| `BuildRef` | `ModIndex: mod_index`, `DecimalFormID: int` | form | Returns the form or reference with an id in the plugin at a place in the load order. The id is given without its load-order part. | forms | reads | no | [page](https://geckwiki.com/index.php?title=BuildRef) |
| `GetGameLoaded` | none | int | Returns 1 once in each script after every load of a save, and 0 after that. | script | both | no | [page](https://geckwiki.com/index.php?title=GetGameLoaded) |
| `GetGameRestarted` | none | int | Returns 1 once in each script in every run of the game program, and 0 after that. | script | both | no | [page](https://geckwiki.com/index.php?title=GetGameRestarted) |
| `GetFormIDString` | `ToGet: form` | text | Returns the id of a form or reference as hexadecimal text. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetFormIDString) |
| `GetLocalRefIndex` | `[Target: form]` | int | Returns the part of an id that is local to its plugin, without the load-order place: of the given form, or of the reference the function is called on. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetLocalRefIndex) |

## `xnvse_form_lists` (xnvse, 11 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `ListGetCount` | `formlist: form` | int | Returns the number of entries of a form list. | forms | reads | no | [page](https://geckwiki.com/index.php?title=ListGetCount) |
| `ListGetNthForm` | `formlist: form`, `index: int` | form | Returns the entry at a place of a form list. Places count from 0. | forms | reads | no | [page](https://geckwiki.com/index.php?title=ListGetNthForm) |
| `ListGetFormIndex` | `formlist: form`, `form: form` | int | Returns the place of exactly this form in a form list, or -1 when the list does not hold it. | forms | reads | no | [page](https://geckwiki.com/index.php?title=ListGetFormIndex) |
| `ListAddForm` | `formlist: form`, `formToAdd: form`, `[index: int]`, `[checkForDupes: int]` | int | Adds a form to a form list at a place, or at the end without a place or with -2, and returns where it went, or -1 when nothing was done. With checkForDupes a form that is in the list is not added again. | forms | both | no | [page](https://geckwiki.com/index.php?title=ListAddForm) |
| `ListAddReference`, also `ListAddRef` | `formlist: form`, `[index: int]`, `[checkForDupes: int]` | int | Called on a reference. Adds that reference to a form list by the rules of ListAddForm and returns the place, or -1. | forms | both | no | [page](https://geckwiki.com/index.php?title=ListAddReference) |
| `ListRemoveForm` | `formlist: form`, `form: form` | int | Removes a form from a form list and returns the place it had. | forms | both | no | [page](https://geckwiki.com/index.php?title=ListRemoveForm) |
| `ListRemoveNthForm`, also `ListRemoveNth` | `formlist: form`, `index: int` | form | Removes the entry at a place of a form list. The page gives a form as the result. | forms | both | no | [page](https://geckwiki.com/index.php?title=ListRemoveNthForm) |
| `ListReplaceForm` | `formlist: form`, `replaceWith: form`, `formToReplace: form` | int | Puts one form in the place of another in a form list. The page gives a whole number as the result and does not say what it means. | forms | both | no | [page](https://geckwiki.com/index.php?title=ListReplaceForm) |
| `ListReplaceNthForm`, also `ListReplaceNth` | `formlist: form`, `replaceWith: form`, `formIndex: int` | form | Puts a form in a place of a form list. The page gives a form as the result and does not say which one. | forms | both | no | [page](https://geckwiki.com/index.php?title=ListReplaceNthForm) |
| `ListClear` | `ToClear: form` | nothing | Removes every entry of a form list. | forms | writes | no | [page](https://geckwiki.com/index.php?title=ListClear) |
| `IsRefInList` | `ToCheck: form`, `For: form` | int | Returns the place of a form in a form list, or -1. It looks for the exact form first, and then for an entry that is the base form of the given reference or the levelled form it was made from. | forms | reads | no | [page](https://geckwiki.com/index.php?title=IsRefInList) |

## `xnvse_input` (xnvse, 21 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `IsKeyPressed` | `scanCode: int`, `[IgnoreKeyStatus: int]` | int | Returns 1 while a key or mouse button is down. | input | reads | no | [page](https://geckwiki.com/index.php?title=IsKeyPressed) |
| `DisableKey`, also `dk` | `scanCode: int` | nothing | Stops the presses of a key from reaching the game. | input | writes | no | [page](https://geckwiki.com/index.php?title=DisableKey) |
| `EnableKey`, also `ek` | `scanCode: int` | nothing | Lets a key through again after DisableKey. | input | writes | no | [page](https://geckwiki.com/index.php?title=EnableKey) |
| `IsKeyDisabled` | `scanCode: int` | int | Returns 1 when a key is blocked, by DisableKey or through DisableControl. | input | reads | no | [page](https://geckwiki.com/index.php?title=IsKeyDisabled) |
| `GetControl` | `controlCode: int`, `[controlType: int]` | int | Returns the key or button code bound to a control. The optional controlType, added in version 6.4.6, chooses the device. | input | reads | no | [page](https://geckwiki.com/index.php?title=GetControl) |
| `GetAltControl` | `controlCode: int` | int | Returns the mouse button bound to a control. | input | reads | no | [page](https://geckwiki.com/index.php?title=GetAltControl) |
| `IsControl` | `scanCode: int` | int | Returns 1 when a key is bound to a control of the game, and 2 when a mod marked it as a control. | input | reads | no | [page](https://geckwiki.com/index.php?title=IsControl) |
| `IsControlPressed` | `controlCode: int`, `[IgnoreControlStatus: int]` | int | Returns 1 while the key or mouse button bound to a control is down. | input | reads | no | [page](https://geckwiki.com/index.php?title=IsControlPressed) |
| `DisableControl`, also `dc` | `controlCode: int` | nothing | Blocks the key and the mouse button bound to a control. | input | writes | no | [page](https://geckwiki.com/index.php?title=DisableControl) |
| `EnableControl`, also `ec` | `controlCode: int` | nothing | Lets a control through again after DisableControl. | input | writes | no | [page](https://geckwiki.com/index.php?title=EnableControl) |
| `IsControlDisabled` | `controlCode: int` | int | Returns 1 when a script blocked a control with DisableControl. | input | reads | no | [page](https://geckwiki.com/index.php?title=IsControlDisabled) |
| `TapKey`, also `tk` | `scanCode: int` | nothing | Makes the game see a key as pressed for one frame. | input | writes | no | [page](https://geckwiki.com/index.php?title=TapKey) |
| `HoldKey`, also `hk` | `scanCode: int` | nothing | Makes the game see a key as held down until ReleaseKey is called for it. | input | writes | no | [page](https://geckwiki.com/index.php?title=HoldKey) |
| `ReleaseKey`, also `rk` | `scanCode: int` | nothing | Ends the hold that HoldKey began for a key. | input | writes | no | [page](https://geckwiki.com/index.php?title=ReleaseKey) |
| `TapControl`, also `tc` | `controlCode: int` | nothing | Taps the key or mouse button bound to a control. | input | writes | no | [page](https://geckwiki.com/index.php?title=TapControl) |
| `GetKeyPress`, also `gkp` | `index: int`, `[IgnoreKeyStatus: int]` | int | Returns the scan code of one of the keys held down now, chosen by its number among them. | input | reads | no | [page](https://geckwiki.com/index.php?title=GetKeyPress) |
| `GetNumKeysPressed`, also `gnkp` | `[IgnoreKeyStatus: int]` | int | Returns how many keys of the keyboard are held down now. | input | reads | no | [page](https://geckwiki.com/index.php?title=GetNumKeysPressed) |
| `GetNumMouseButtonsPressed`, also `gnmbp` | none | int | Returns how many mouse buttons are held down now. | input | reads | no | [page](https://geckwiki.com/index.php?title=GetNumMouseButtonsPressed) |
| `SetControl` | `controlCode: int`, `scanCode: int`, `[controlType: int]` | nothing | Binds a key or button code to a control. The binding goes to the settings file of the game when the player leaves the game. | input, settings | writes | no | [page](https://geckwiki.com/index.php?title=SetControl) |
| `SetAltControl` | `controlCode: int`, `scanCode: int` | nothing | Binds a mouse button code to a control. The binding goes to the settings file of the game when the player leaves the game. | input, settings | writes | no | [page](https://geckwiki.com/index.php?title=SetAltControl) |
| `GetKeyName` | `KeyCode: int` | text | Returns the name of a key, by its scan code. | input | reads | no | [page](https://geckwiki.com/index.php?title=GetKeyName) |

## `xnvse_items` (xnvse, 22 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetEquippedObject`, also `GetEqObj` | `SlotID: int` | form | Called on an actor. Returns the base form of the item worn in an equipment slot, or 0 when the slot is empty. | actors, inventory | reads | no | [page](https://geckwiki.com/index.php?title=GetEquippedObject) |
| `GetNumItems`, also `GetNumObjects` | none | int | Called on a container. Returns how many different items it holds. | inventory | reads | no | [page](https://geckwiki.com/index.php?title=GetNumItems) |
| `GetInventoryObject`, also `GetNthObject` | `index: int` | form | Called on a container. Returns the base form of the item at a position, counted from 0. | inventory | reads | no | [page](https://geckwiki.com/index.php?title=GetInventoryObject) |
| `GetRefCount` | none | int | Called on a reference. Returns how many items it stands for, for an inventory reference or for a stack that lies in the world. | inventory, world | reads | no | [page](https://geckwiki.com/index.php?title=GetRefCount) |
| `SetRefCount` | `NewCount: int` | nothing | Called on a reference. Sets how many items the stack holds. | inventory, world | writes | no | [page](https://geckwiki.com/index.php?title=SetRefCount) |
| `GetWeight` | `[item: form]` | float | Returns the base weight of a base form: the given one, or that of the reference the function is called on. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetWeight) |
| `SetWeight` | `float: float`, `[item: form]` | nothing | Sets the base weight of a base form: the given one, or that of the reference the function is called on. | forms | writes | no | [page](https://geckwiki.com/index.php?title=SetWeight) |
| `SetBaseItemValue`, also `SetValue` | `form: form`, `newValue: int` | nothing | Sets the value of a base form. | forms | writes | no | [page](https://geckwiki.com/index.php?title=SetBaseItemValue) |
| `GetCurrentHealth` | none | float | Called on a reference. Returns its current condition. It is meant for items and for objects that can be destroyed, not for actors. | world | reads | no | [page](https://geckwiki.com/index.php?title=GetCurrentHealth) |
| `SetCurrentHealth` | `NewHealth: float` | nothing | Called on a reference. Sets its current condition. It is not meant for actors. | world | writes | no | [page](https://geckwiki.com/index.php?title=SetCurrentHealth) |
| `IsQuestItem` | `Item: form` | int | Returns 1 when an item is marked as a quest item. | forms | reads | no | [page](https://geckwiki.com/index.php?title=IsQuestItem) |
| `SetQuestItem` | `QuestFlag: int`, `[Item: form]` | nothing | Sets or clears the quest item mark of a base form: the given one, or that of the reference the function is called on. The change is kept in the save. | forms | writes | no | [page](https://geckwiki.com/index.php?title=SetQuestItem) |
| `GetEquipType` | `[item: form]` | int | Returns the equip type of an item as a number: of the given base form, or of the reference the function is called on. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetEquipType) |
| `GetWeaponType`, also `GetWeapType` | `[weapon: form]` | int | Returns the type of a weapon as a number: of the given base form, or of the reference the function is called on. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetWeaponType) |
| `GetWeaponAmmo`, also `GetAmmo` | `[weapon: form]` | form | Returns what a weapon is loaded with, an ammunition form or a form list of them: for the given base form, or for the reference the function is called on. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetWeaponAmmo) |
| `GetWeaponClipRounds`, also `GetClipSize` | `[weapon: form]` | int | Returns the clip size of a weapon: of the given base form, or of the reference the function is called on. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetWeaponClipRounds) |
| `SetWeaponClipRounds`, also `SetClipSize` | `clipRounds: int`, `[weapon: form]` | nothing | Sets the clip size of a weapon: of the given base form, or of the reference the function is called on. | forms | writes | no | [page](https://geckwiki.com/index.php?title=SetWeaponClipRounds) |
| `GetAttackDamage`, also `GetDamage` | `[BaseForm: form]` | int | Returns the attack damage of a weapon, a creature or a water type: of the given base form, or of the reference the function is called on. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetAttackDamage) |
| `SetAttackDamage`, also `SetDamage` | `damage: int`, `[BaseForm: form]` | nothing | Sets the attack damage of a weapon, a creature or a water type: of the given base form, or of the reference the function is called on. | forms | writes | no | [page](https://geckwiki.com/index.php?title=SetAttackDamage) |
| `GetWeaponSkill` | `[weapon: form]` | int | Returns the skill a weapon uses, as the code of an actor value: for the given base form, or for the reference the function is called on. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetWeaponSkill) |
| `GetArmorDT` | `[Armor: form]` | int | Returns the damage threshold of an armour: of the given base form, or of the reference the function is called on. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetArmorDT) |
| `IsPlayable` | `[ToCheck: form]` | int | Returns 1 when a form has the playable flag: the given form, or the reference the function is called on. | forms | reads | no | [page](https://geckwiki.com/index.php?title=IsPlayable) |

## `xnvse_math_and_bits` (xnvse, 14 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `Floor`, also `flr` | `float: float` | float | Returns the largest whole number that is not above the argument. | - | reads | no | [page](https://geckwiki.com/index.php?title=Floor) |
| `Ceil` | `float: float` | float | Returns the smallest whole number that is not below the argument. | - | reads | no | [page](https://geckwiki.com/index.php?title=Ceil) |
| `Exp` | `float: float` | float | Returns e raised to the power of the argument. | - | reads | no | [page](https://geckwiki.com/index.php?title=Exp) |
| `Log10` | `float: float` | float | Returns the logarithm to base 10 of the argument. | - | reads | no | [page](https://geckwiki.com/index.php?title=Log10) |
| `Pow` | `num1: float`, `num2: float` | float | Returns num1 raised to the power num2. | - | reads | no | [page](https://geckwiki.com/index.php?title=Pow) |
| `Rand` | `Minimum: float`, `Maximum: float` | float | Returns a random number between the two bounds. The result is not whole. | - | unsorted | no | [page](https://geckwiki.com/index.php?title=Rand) |
| `LogicalAnd` | `first: int`, `second: int` | int | Returns the bitwise AND of two whole numbers of 32 bits. | - | reads | no | [page](https://geckwiki.com/index.php?title=LogicalAnd) |
| `LogicalOr` | `first: int`, `second: int` | int | Returns the bitwise OR of two whole numbers of 32 bits. | - | reads | no | [page](https://geckwiki.com/index.php?title=LogicalOr) |
| `LogicalXor` | `first: int`, `second: int` | int | Returns the bitwise exclusive OR of two whole numbers of 32 bits. | - | reads | no | [page](https://geckwiki.com/index.php?title=LogicalXor) |
| `LogicalNot` | `value: int` | int | Returns a whole number with each of its 32 bits inverted. | - | reads | no | [page](https://geckwiki.com/index.php?title=LogicalNot) |
| `LeftShift` | `Value: int`, `ShiftAmount: int` | int | Returns a whole number of 32 bits moved left by a number of bits. | - | reads | no | [page](https://geckwiki.com/index.php?title=LeftShift) |
| `RightShift` | `value: int`, `bits: int` | int | Returns a whole number of 32 bits moved right by a number of bits. | - | reads | no | [page](https://geckwiki.com/index.php?title=RightShift) |
| `GetBit` | `BitMask: int`, `BitIndex: int` | int | Returns 1 when one bit of a mask is set and 0 when it is clear. Bits count from 0. | - | reads | no | [page](https://geckwiki.com/index.php?title=GetBit) |
| `ClearBit` | `ValueToChange: int`, `BitToClear: int` | int | Returns a whole number with one bit cleared. | - | reads | no | [page](https://geckwiki.com/index.php?title=ClearBit) |

## `xnvse_references` (xnvse, 21 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetFirstRef` | `[FormTypeID: int]`, `[CellDepth: int]`, `[IncludeTakenRefs: int]` | form | Starts a scan of the references in the cell of the player and returns the first one, or 0 when there is none. The optional arguments keep one type of form, widen the scan to the cells around, and include items that were taken. | world, script | both | no | [page](https://geckwiki.com/index.php?title=GetFirstRef) |
| `GetNextRef` | none | form | Returns the next reference of the scan that GetFirstRef or GetFirstRefInCell began, or 0 when none is left. | world, script | both | no | [page](https://geckwiki.com/index.php?title=GetNextRef) |
| `GetNumRefs` | `[formType: int]`, `[cellDepth: int]`, `[includeTakenRefs: int]` | int | Returns how many references such a scan would visit in the loaded cells around the player. | world | reads | no | [page](https://geckwiki.com/index.php?title=GetNumRefs) |
| `GetFirstRefInCell` | `Cell: form`, `[FormTypeID: int]`, `[CellDepth: int]`, `[IncludeTakenRefs: int]` | form | Starts a scan as GetFirstRef does, in the named cell and not in the cell of the player. | world, script | both | no | [page](https://geckwiki.com/index.php?title=GetFirstRefInCell) |
| `GetNumRefsInCell` | `cell: form`, `[formtype: int]`, `[cellDepth: int]`, `[includeTakenRefs: int]` | int | Returns how many references a scan of the named cell would visit. | world | reads | no | [page](https://geckwiki.com/index.php?title=GetNumRefsInCell) |
| `GetCrosshairRef` | none | form | Returns the reference under the crosshair, the one the activate control would act on, or 0 when nothing is in reach. | world | reads | no | [page](https://geckwiki.com/index.php?title=GetCrosshairRef) |
| `GetParentCell`, also `gpc` | none | form | Called on a reference. Returns the cell it is in. | world | reads | no | [page](https://geckwiki.com/index.php?title=GetParentCell) |
| `GetParentWorldspace`, also `gpw` | none | form | Called on a reference. Returns the worldspace it is in. | world | reads | no | [page](https://geckwiki.com/index.php?title=GetParentWorldspace) |
| `GetOwner` | none | form | Called on a reference. Returns its owner, which is a character or a faction. | world | reads | no | [page](https://geckwiki.com/index.php?title=GetOwner) |
| `GetBaseObject`, also `gbo` | none | form | Called on a reference. Returns its base form. For an actor made from a base form that takes its data from a levelled list, that is a form made at run time. | world | reads | no | [page](https://geckwiki.com/index.php?title=GetBaseObject) |
| `GetBaseForm`, also `gbf` | none | form | Called on a reference. For an actor made through a levelled list it returns the base form that was placed in the cell. | world | reads | no | [page](https://geckwiki.com/index.php?title=GetBaseForm) |
| `IsReference` | `reference: form` | int | Returns 1 when a variable holds a valid placed reference, and 0 for a base form or for nothing. | forms | reads | no | [page](https://geckwiki.com/index.php?title=IsReference) |
| `IsFormValid` | `refVar: form` | int | Returns 1 when a variable holds a form that exists now, a reference or a base form. | forms | reads | no | [page](https://geckwiki.com/index.php?title=IsFormValid) |
| `GetSelfAlt`, also `ThisAlt` | none | form | Returns the reference the script runs on, or an empty form when there is none. Added in version 6.2.8. | script | reads | no | [page](https://geckwiki.com/index.php?title=GetSelfAlt) |
| `TempCloneForm` | `[ToClone: form]`, `[indexToCallingScript: int]` | form | Makes a new base form that copies a base form, the given one or that of the reference the function is called on, and returns it. | forms | both | no | [page](https://geckwiki.com/index.php?title=TempCloneForm) |
| `SetName` | `name: text`, `[form: form]` | nothing | Sets the name of a base form: the given one, or that of the reference the function is called on. | forms | writes | no | [page](https://geckwiki.com/index.php?title=SetName) |
| `GetObjectType`, also `GetType` | `[BaseForm: form]` | int | Returns the type code of a base form: the given one, or that of the reference the function is called on. | forms | reads | no | [page](https://geckwiki.com/index.php?title=GetObjectType) |
| `IsPersistent` | none | int | Called on a reference. Returns 1 when the reference is persistent. | world | reads | no | [page](https://geckwiki.com/index.php?title=IsPersistent) |
| `GetTeleportCell` | none | form | Called on a door. Returns the cell the door leads to. | world | reads | no | [page](https://geckwiki.com/index.php?title=GetTeleportCell) |
| `GetLinkedDoor` | none | form | Called on a door. Returns the door it is paired with for travel in both directions. | world | reads | no | [page](https://geckwiki.com/index.php?title=GetLinkedDoor) |
| `GetOpenKey`, also `GetKey` | none | form | Called on a reference that can be locked. Returns the key that opens it. | world | reads | no | [page](https://geckwiki.com/index.php?title=GetOpenKey) |

## `xnvse_settings_and_debug` (xnvse, 5 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `SetNumericGameSetting` | `settingName: text`, `float: float` | int | Sets a numeric game setting and returns 1 when it was changed, and 0 when not, for instance when no setting has that name. The change is not kept in the save. | settings | writes | no | [page](https://geckwiki.com/index.php?title=SetNumericGameSetting) |
| `SetNumericIniSetting` | `settingName: text`, `newValue: float` | int | Sets a numeric setting of the settings files of the game, named by setting and category, and returns 1 when it was changed and 0 when not. | settings | writes | no | [page](https://geckwiki.com/index.php?title=SetNumericINISetting) |
| `GetStringGameSetting` | `SettingName: text` | text | Returns the value of a game setting that holds text. | settings | reads | no | [page](https://geckwiki.com/index.php?title=GetStringGameSetting) |
| `SetDebugMode`, also `DBMode` | `bEnableDebugMessages: int`, `[modIndex: mod_index]` | nothing | Switches debug output on or off for every script of one mod: the mod of the calling script, or in the console the mod at the given place in the load order. | script | writes | no | [page](https://geckwiki.com/index.php?title=SetDebugMode) |
| `GetDebugMode`, also `GetDBMode` | `[modIndex: mod_index]` | int | Returns whether debug mode is on for a mod: the one at the given place in the load order, or that of the calling script. | script | reads | no | [page](https://geckwiki.com/index.php?title=GetDebugMode) |

## `xnvse_text` (xnvse, 9 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `ToUpper` | `SourceCharacter: int` | int | Returns the code of a character in upper case. | - | reads | no | [page](https://geckwiki.com/index.php?title=ToUpper) |
| `ToLower` | `SourceCharacter: int` | int | Returns the code of a character in lower case. | - | reads | no | [page](https://geckwiki.com/index.php?title=ToLower) |
| `IsLetter` | `SourceCharacter: int` | int | Returns 1 when the character with this code is a letter. | - | reads | no | [page](https://geckwiki.com/index.php?title=IsLetter) |
| `IsDigit` | `SourceCharacter: int` | int | Returns 1 when the character with this code is a digit. | - | reads | no | [page](https://geckwiki.com/index.php?title=IsDigit) |
| `IsPunctuation` | `SourceCharacter: int` | int | Returns 1 when the character with this code is a punctuation mark. | - | reads | no | [page](https://geckwiki.com/index.php?title=IsPunctuation) |
| `IsPrintable` | `SourceCharacter: int` | int | Returns 1 when the character with this code can be printed, that is, when it is no control character. | - | reads | no | [page](https://geckwiki.com/index.php?title=IsPrintable) |
| `CharToAscii` | `SourceCharacter: text` | int | Returns the ASCII code of the first character of a text. | - | reads | no | [page](https://geckwiki.com/index.php?title=CharToAscii) |
| `AsciiToChar` | `ASCIICode: int` | text | Returns a text of the one character with this ASCII code. | - | reads | no | [page](https://geckwiki.com/index.php?title=AsciiToChar) |
| `NumToHex`, also `IntToHex` | `ToConvert: int`, `[WidthToPadTo: int]`, `[AddPrefix: int]` | text | Returns a whole number as hexadecimal text, padded to a width (8 when none is given), with a prefix when asked for. | - | reads | no | [page](https://geckwiki.com/index.php?title=NumToHex) |

## `xnvse_ui` (xnvse, 5 rows)

| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GetUIFloat` | `traitName: text` | float | Returns the numeric value of a trait of a menu, or -999 when the path names no trait. | ui | reads | no | [page](https://geckwiki.com/index.php?title=GetUIFloat) |
| `SetUIFloat` | `traitName: text`, `newValue: float` | nothing | Sets the numeric value of a trait of a menu. | ui | writes | no | [page](https://geckwiki.com/index.php?title=SetUIFloat) |
| `SetUIString` | `traitName: text`, `newValue: text` | nothing | Sets the text of a trait of a menu. | ui | writes | no | [page](https://geckwiki.com/index.php?title=SetUIString) |
| `GetUIFloatAlt` | `traitName: text` | float | Returns the numeric value of a trait of a menu, or -999 when the path names no trait. It replaces GetUIFloat since version 6.0.8. | ui | reads | no | [page](https://geckwiki.com/index.php?title=GetUIFloatAlt) |
| `SetUIFloatAlt` | `traitName: text`, `newValue: float` | int | Sets the numeric value of a trait of a menu. Since version 6.2.5 it returns 1 when the change was made and 0 when not. | ui | writes | no | [page](https://geckwiki.com/index.php?title=SetUIFloatAlt) |
