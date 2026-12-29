# Files, INI, plugins, settings

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### Autosave

Not described yet: known from the calls in the scripts of the games.

- **Name:** `autosave` in every language
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=LoadGame))

### BuildRef

Returns the form or reference with an id in the plugin at a place in the load order. The id is given without its load-order part.

- **Name:** `buildRef` in Luau, `build_ref` in Python, Ruby and Rust
- **Parameters:**
  - `ModIndex` (`modIndex` in Luau, `mod_index` in Python, Ruby and Rust): `mod_index`
  - `DecimalFormID` (`decimalFormID` in Luau, `decimal_form_id` in Python, Ruby and Rust): `int`
- **Returns:** `form`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=BuildRef))

### FileExists

Returns 1 when a file exists loose under the data folder, 2 when it exists only inside an archive, and 0 when it does not exist. With isFolder it looks for a folder.

- **Name:** `fileExists` in Luau, `file_exists` in Python, Ruby and Rust
- **Parameters:**
  - `filePath` (`file_path` in Python, Ruby and Rust): `text`
  - `isFolder` (`is_folder` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it uses files, and a code mod gets none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=FileExists))

### ForceSave

Not described yet: known from the calls in the scripts of the games.

- **Name:** `forceSave` in Luau, `force_save` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=LoadGame))

### GetCurrentTime

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getCurrentTime` in Luau, `get_current_time` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetDayOfWeek

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getDayOfWeek` in Luau, `get_day_of_week` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetGameDaysPassed))

### GetDebugMode

Returns whether debug mode is on for a mod: the one at the given place in the load order, or that of the calling script.

- **Name:** `getDebugMode` in Luau, `get_debug_mode` in Python, Ruby and Rust
- **Other old names:** `GetDBMode`
- **Parameters:**
  - `modIndex` (`mod_index` in Python, Ruby and Rust): `mod_index`. It may be left out
- **Returns:** `int`
- **Permission:** `script.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetDebugMode))

### GetGameSetting

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getGameSetting` in Luau, `get_game_setting` in Python, Ruby and Rust
- **Parameters:**
  - `text`: `text`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetNumericGameSetting))

### GetGlobalValue

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getGlobalValue` in Luau, `get_global_value` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetGlobalValue))

### GetGlobalVariable

Reads a global that is passed as a form. It serves for the globals of other mods, which a script cannot name.

- **Name:** `getGlobalVariable` in Luau, `get_global_variable` in Python, Ruby and Rust
- **Parameters:**
  - `global` (`global_` in Python): `form`, a global variable (`global`)
- **Returns:** `float`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetGlobalVariable))

### GetINIFloat

Returns the value of a key of a settings file in the Config folder of the data folder, as a number.

- **Name:** `getINIFloat` in Luau, `get_ini_float` in Python, Ruby and Rust
- **Parameters:**
  - `keystring`: `text`
  - `filename`: `text`. It may be left out
- **Returns:** `float`
- **Permission:** a code mod cannot call it, because it uses files, and a code mod gets none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetINIFloat))

### GetINIString

Returns the value of a key of a settings file in the Config folder of the data folder, as text.

- **Name:** `getINIString` in Luau, `get_ini_string` in Python, Ruby and Rust
- **Parameters:**
  - `keystring`: `text`
  - `filename`: `text`. It may be left out
- **Returns:** `text`
- **Permission:** a code mod cannot call it, because it uses files, and a code mod gets none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetINIString))

### GetMaxOf

Returns the largest of two to five numbers.

- **Name:** `getMaxOf` in Luau, `get_max_of` in Python, Ruby and Rust
- **Parameters:**
  - `value1`: `float`
  - `value2`: `float`
  - `value3`: `float`. It may be left out
  - `value4`: `float`. It may be left out
  - `value5`: `float`. It may be left out
- **Returns:** `float`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetMaxOf))

### GetMinOf

Returns the smallest of two to five numbers.

- **Name:** `getMinOf` in Luau, `get_min_of` in Python, Ruby and Rust
- **Parameters:**
  - `value1`: `float`
  - `value2`: `float`
  - `value3`: `float`. It may be left out
  - `value4`: `float`. It may be left out
  - `value5`: `float`. It may be left out
- **Returns:** `float`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetMinOf))

### GetModIndex

Returns the place of a plugin in the load order, by its file name. The page gives 255 for a plugin that is not loaded.

- **Name:** `getModIndex` in Luau, `get_mod_index` in Python, Ruby and Rust
- **Parameters:**
  - `modName` (`mod_name` in Python, Ruby and Rust): `text`
- **Returns:** `mod_index`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetModIndex))

### GetNthModName

Returns the file name of the plugin at a place in the load order.

- **Name:** `getNthModName` in Luau, `get_nth_mod_name` in Python, Ruby and Rust
- **Parameters:**
  - `ModIndex` (`modIndex` in Luau, `mod_index` in Python, Ruby and Rust): `mod_index`
- **Returns:** `text`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetNthModName))

### GetNumLoadedMods

Returns how many plugins are loaded.

- **Name:** `getNumLoadedMods` in Luau, `get_num_loaded_mods` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetNumLoadedMods))

### GetNVSEBeta

Returns the beta number of the script extender, or 0 for a release that is no beta.

- **Name:** `getNVSEBeta` in Luau, `get_nvse_beta` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetNVSEBeta))

### GetNVSERevision

Returns the revision number within the version of the script extender.

- **Name:** `getNVSERevision` in Luau, `get_nvse_revision` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetNVSERevision))

### GetNVSEVersion

Returns the major version number of the script extender.

- **Name:** `getNVSEVersion` in Luau, `get_nvse_version` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetNVSEVersion))

### GetObjectType

Returns the type code of a base form: the given one, or that of the reference the function is called on.

- **Name:** `getObjectType` in Luau, `get_object_type` in Python, Ruby and Rust
- **Other old names:** `GetType`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `BaseForm` is given
- **Parameters:**
  - `BaseForm` (`baseForm` in Luau, `base_form` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetObjectType))

### GetPluginVersion

Returns the version number a plugin of the script extender registered, or -1 when no plugin of that name is loaded.

- **Name:** `getPluginVersion` in Luau, `get_plugin_version` in Python, Ruby and Rust
- **Parameters:**
  - `PluginName` (`pluginName` in Luau, `plugin_name` in Python, Ruby and Rust): `text`
- **Returns:** `float`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetPluginVersion))

### GetSecondsPassed

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getSecondsPassed` in Luau, `get_seconds_passed` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GameGetSecondsPassed))

### GetSourceModIndex

Returns the place in the load order of the plugin a form comes from: the given base form, or the reference the function is called on.

- **Name:** `getSourceModIndex` in Luau, `get_source_mod_index` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `item` is given
- **Parameters:**
  - `item`: `form`. It may be left out
- **Returns:** `mod_index`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetSourceModIndex))

### IsBaseForm

Returns 1 when a variable holds a valid base form, and 0 otherwise.

- **Name:** `isBaseForm` in Luau, `is_base_form` in Python, Ruby and Rust
- **Parameters:**
  - `refVar` (`ref_var` in Python, Ruby and Rust): `form`
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** ShowOff xNVSE ([page](https://geckwiki.com/index.php?title=IsBaseForm))

### IsBSALoaded

Returns 1 when an archive, named by its path under the data folder, is loaded.

- **Name:** `isBSALoaded` in Luau, `is_bsa_loaded` in Python, Ruby and Rust
- **Parameters:**
  - `bsaName` (`bsa_name` in Python, Ruby and Rust): `text`
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it uses files, and a code mod gets none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=IsBSALoaded))

### IsFormValid

Returns 1 when a variable holds a form that exists now, a reference or a base form.

- **Name:** `isFormValid` in Luau, `is_form_valid` in Python, Ruby and Rust
- **Parameters:**
  - `refVar` (`ref_var` in Python, Ruby and Rust): `form`
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsFormValid))

### IsModLoaded

Returns 1 when the plugin with this file name is loaded. It answers for the official add-ons too.

- **Name:** `isModLoaded` in Luau, `is_mod_loaded` in Python, Ruby and Rust
- **Parameters:**
  - `modName` (`mod_name` in Python, Ruby and Rust): `text`
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsModLoaded))

### IsPersistent

Called on a reference. Returns 1 when the reference is persistent.

- **Name:** `isPersistent` in Luau, `is_persistent` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:** none
- **Returns:** `int`
- **Permission:** `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsPersistent))

### IsPluginInstalled

Returns 1 when a plugin of the script extender is loaded. The name is the one the plugin registers, not its file name.

- **Name:** `isPluginInstalled` in Luau, `is_plugin_installed` in Python, Ruby and Rust
- **Parameters:**
  - `PluginName` (`pluginName` in Luau, `plugin_name` in Python, Ruby and Rust): `text`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsPluginInstalled))

### IsPS3

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isPS3` in Luau, `is_ps3` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsReference

Returns 1 when a variable holds a valid placed reference, and 0 for a base form or for nothing.

- **Name:** `isReference` in Luau, `is_reference` in Python, Ruby and Rust
- **Parameters:**
  - `reference`: `form`
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsReference))

### IsWin32

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isWin32` in Luau, `is_win32` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsXBox

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isXBox` in Luau, `is_x_box` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### SetDebugMode

Switches debug output on or off for every script of one mod: the mod of the calling script, or in the console the mod at the given place in the load order.

- **Name:** `setDebugMode` in Luau, `set_debug_mode` in Python, Ruby and Rust
- **Other old names:** `DBMode`
- **Parameters:**
  - `bEnableDebugMessages` (`b_enable_debug_messages` in Python, Ruby and Rust): `int`
  - `modIndex` (`mod_index` in Python, Ruby and Rust): `mod_index`. It may be left out
- **Returns:** `nothing`
- **Permission:** `script.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetDebugMode))

### SetGlobalTimeMultiplier

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setGlobalTimeMultiplier` in Luau, `set_global_time_multiplier` in Python, Ruby and Rust
- **Other old names:** `SGTM`
- **Parameters:**
  - `number_1` (`number1` in Luau): `float`
  - `number_2` (`number2` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetGlobalTimeMultiplier))

### SetINIFloat

Writes a number under a key of a settings file in the Config folder of the data folder, and adds the section and the key when they are missing.

- **Name:** `setINIFloat` in Luau, `set_ini_float` in Python, Ruby and Rust
- **Parameters:**
  - `keystring`: `text`
  - `value`: `float`
  - `filename`: `text`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because it uses files, and a code mod gets none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetINIFloat))

### SetINIString

Writes a text under a key of a settings file in the Config folder of the data folder, and adds the section and the key when they are missing.

- **Name:** `setINIString` in Luau, `set_ini_string` in Python, Ruby and Rust
- **Parameters:**
  - `keystring`: `text`
  - `value`: `text`
  - `filename`: `text`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because it uses files, and a code mod gets none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetINIString))

### SetNumericGameSetting

Sets a numeric game setting and returns 1 when it was changed, and 0 when not, for instance when no setting has that name. The change is not kept in the save.

- **Name:** `setNumericGameSetting` in Luau, `set_numeric_game_setting` in Python, Ruby and Rust
- **Parameters:**
  - `settingName` (`setting_name` in Python, Ruby and Rust): `text`
  - `float`: `float`
- **Returns:** `int`
- **Permission:** `settings.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetNumericGameSetting))

### SetNumericIniSetting

Sets a numeric setting of the settings files of the game, named by setting and category, and returns 1 when it was changed and 0 when not.

- **Name:** `setNumericIniSetting` in Luau, `set_numeric_ini_setting` in Python, Ruby and Rust
- **Parameters:**
  - `settingName` (`setting_name` in Python, Ruby and Rust): `text`
  - `newValue` (`new_value` in Python, Ruby and Rust): `float`
- **Returns:** `int`
- **Permission:** `settings.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetNumericINISetting))

### SystemSave

Not described yet: known from the calls in the scripts of the games.

- **Name:** `systemSave` in Luau, `system_save` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ToggleDisableSaves))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`AsmBreak`](https://geckwiki.com/index.php?title=AsmBreak): JohnnyGuitar NVSE
- [`Assert`](https://geckwiki.com/index.php?title=Assert): xNVSE
- [`AX_Dump`](https://geckwiki.com/index.php?title=AX_Dump): ppNVSE
- [`AX_Erase`](https://geckwiki.com/index.php?title=AX_Erase): ppNVSE
- [`AX_Exists`](https://geckwiki.com/index.php?title=AX_Exists): ppNVSE
- [`AX_Find`](https://geckwiki.com/index.php?title=AX_Find): ppNVSE
- [`AX_Get`](https://geckwiki.com/index.php?title=AX_Get): ppNVSE
- [`AX_GetType`](https://geckwiki.com/index.php?title=AX_GetType): ppNVSE
- [`AX_Null`](https://geckwiki.com/index.php?title=AX_Null): ppNVSE
- [`Clear`](https://geckwiki.com/index.php?title=Clear): Clear Command NVSE
- [`ClearFileCacheShowOff`](https://geckwiki.com/index.php?title=ClearFileCacheShowOff): ShowOff xNVSE
- [`Con_GetINISetting`](https://geckwiki.com/index.php?title=Con_GetINISetting): xNVSE, FOSE
- [`Con_Inv`](https://geckwiki.com/index.php?title=Con_Inv): xNVSE
- [`Con_RefreshINI`](https://geckwiki.com/index.php?title=Con_RefreshINI): xNVSE, FOSE
- [`Con_SaveINI`](https://geckwiki.com/index.php?title=Con_SaveINI): xNVSE, FOSE
- [`Con_SCOF`](https://geckwiki.com/index.php?title=Con_SCOF): xNVSE
- [`Con_SetGameSetting`](https://geckwiki.com/index.php?title=Con_SetGameSetting): xNVSE, FOSE
- [`Con_SetINISetting`](https://geckwiki.com/index.php?title=Con_SetINISetting): xNVSE, FOSE
- [`Con_ShowVars`](https://geckwiki.com/index.php?title=Con_ShowVars): xNVSE
- [`Con_SQV`](https://geckwiki.com/index.php?title=Con_SQV): xNVSE
- [`Con_TDT`](https://geckwiki.com/index.php?title=Con_TDT): xNVSE
- [`CreateFolder`](https://geckwiki.com/index.php?title=CreateFolder): ShowOff xNVSE
- [`DebugPrint`](https://geckwiki.com/index.php?title=DebugPrint): xNVSE, FOSE
- [`DebugPrintVar`](https://geckwiki.com/index.php?title=DebugPrintVar): xNVSE
- [`DrawGraphicsToDDSTextureAndSave`](https://geckwiki.com/index.php?title=DrawGraphicsToDDSTextureAndSave): SUP NVSE
- [`DumpDocs`](https://geckwiki.com/index.php?title=DumpDocs): xNVSE
- [`ExcelArrayFromFile`](https://geckwiki.com/index.php?title=ExcelArrayFromFile): SUP NVSE
- [`ExcelArrayToFile`](https://geckwiki.com/index.php?title=ExcelArrayToFile): SUP NVSE
- [`ExcelEraseCell`](https://geckwiki.com/index.php?title=ExcelEraseCell): SUP NVSE
- [`ExcelEraseSheet`](https://geckwiki.com/index.php?title=ExcelEraseSheet): SUP NVSE
- [`ExcelGetCellValueType`](https://geckwiki.com/index.php?title=ExcelGetCellValueType): SUP NVSE
- [`ExcelGetColCount`](https://geckwiki.com/index.php?title=ExcelGetColCount): SUP NVSE
- [`ExcelGetRowCount`](https://geckwiki.com/index.php?title=ExcelGetRowCount): SUP NVSE
- [`ExcelGetWorkSheetCount`](https://geckwiki.com/index.php?title=ExcelGetWorkSheetCount): SUP NVSE
- [`ExcelReadFloat`](https://geckwiki.com/index.php?title=ExcelReadFloat): SUP NVSE
- [`ExcelReadString`](https://geckwiki.com/index.php?title=ExcelReadString): SUP NVSE
- [`ExcelSetSheetName`](https://geckwiki.com/index.php?title=ExcelSetSheetName): SUP NVSE
- [`ExcelWriteFloat`](https://geckwiki.com/index.php?title=ExcelWriteFloat): SUP NVSE
- [`ExcelWriteString`](https://geckwiki.com/index.php?title=ExcelWriteString): SUP NVSE
- [`FreezeAmmoRegen`](https://geckwiki.com/index.php?title=FreezeAmmoRegen): ShowOff xNVSE
- [`GameGetSecondsPassed`](https://geckwiki.com/index.php?title=GameGetSecondsPassed): JohnnyGuitar NVSE
- [`GetCallingScript`](https://geckwiki.com/index.php?title=GetCallingScript): xNVSE
- [`GetConsoleOutputFileName`](https://geckwiki.com/index.php?title=GetConsoleOutputFileName): xNVSE
- [`GetDebugModeState`](https://geckwiki.com/index.php?title=GetDebugModeState): JIP LN NVSE, Command Extender
- [`GetDebugSelection`](https://geckwiki.com/index.php?title=GetDebugSelection): xNVSE
- [`GetDefaultHeapSize`](https://geckwiki.com/index.php?title=GetDefaultHeapSize): JohnnyGuitar NVSE
- [`GetFacegenModelFlag`](https://geckwiki.com/index.php?title=GetFacegenModelFlag): JohnnyGuitar NVSE
- [`GetFilesInFolder`](https://geckwiki.com/index.php?title=GetFilesInFolder): JIP LN NVSE
- [`GetFileSize`](https://geckwiki.com/index.php?title=GetFileSize): SUP NVSE
- [`GetFileTime`](https://geckwiki.com/index.php?title=GetFileTime): SUP NVSE
- [`GetFileTimeSTR`](https://geckwiki.com/index.php?title=GetFileTimeSTR): SUP NVSE
- [`GetFoldersInFolder`](https://geckwiki.com/index.php?title=GetFoldersInFolder): JIP LN NVSE
- [`GetFormFromMod`](https://geckwiki.com/index.php?title=GetFormFromMod): JIP LN NVSE
- [`GetFormMods`](https://geckwiki.com/index.php?title=GetFormMods): JIP LN NVSE
- [`GetFormOverrideIndex`](https://geckwiki.com/index.php?title=GetFormOverrideIndex): JohnnyGuitar NVSE
- [`GetFormTraitSize`](https://geckwiki.com/index.php?title=GetFormTraitSize): ppNVSE
- [`GetFormTraitType`](https://geckwiki.com/index.php?title=GetFormTraitType): ppNVSE
- [`GetFOSEBeta`](https://fose.silverlock.org/fose_command_doc.html): FOSE
- [`GetFOSERevision`](https://fose.silverlock.org/fose_command_doc.html): FOSE
- [`GetFOSEVersion`](https://fose.silverlock.org/fose_command_doc.html): FOSE
- [`GetGameSettings`](https://geckwiki.com/index.php?title=GetGameSettings): JIP LN NVSE
- [`GetGlobalRef`](https://geckwiki.com/index.php?title=GetGlobalRef): JIP LN NVSE, Command Extender
- [`GetINIFloatOrCreate_Cached`](https://geckwiki.com/index.php?title=GetINIFloatOrCreate_Cached): ShowOff xNVSE
- [`GetINIFloatOrDefault_Cached`](https://geckwiki.com/index.php?title=GetINIFloatOrDefault_Cached): ShowOff xNVSE
- [`GetINISection`](https://geckwiki.com/index.php?title=GetINISection): JIP LN NVSE
- [`GetINISectionNames`](https://geckwiki.com/index.php?title=GetINISectionNames): JIP LN NVSE
- [`GetINIStringOrCreate_Cached`](https://geckwiki.com/index.php?title=GetINIStringOrCreate_Cached): ShowOff xNVSE
- [`GetINIStringOrDefault_Cached`](https://geckwiki.com/index.php?title=GetINIStringOrDefault_Cached): ShowOff xNVSE
- [`GetIsLAA`](https://geckwiki.com/index.php?title=GetIsLAA): JIP LN NVSE, Command Extender
- [`GetLoadedSaveSize`](https://geckwiki.com/index.php?title=GetLoadedSaveSize): SUP NVSE
- [`GetLoadOrderChanged`](https://geckwiki.com/index.php?title=GetLoadOrderChanged): JIP LN NVSE
- [`GetModName`](https://geckwiki.com/index.php?title=GetModName): JIP LN NVSE
- [`GetNumericGameSetting`](https://geckwiki.com/index.php?title=GetNumericGameSetting): xNVSE, FOSE
- [`GetNumericINISetting`](https://geckwiki.com/index.php?title=GetNumericINISetting): xNVSE, FOSE
- [`GetOptionalPatch`](https://geckwiki.com/index.php?title=GetOptionalPatch): JIP LN NVSE
- [`GetPermanent`](https://geckwiki.com/index.php?title=GetPermanent): xNVSE
- [`GetPluginHeaderVersion`](https://geckwiki.com/index.php?title=GetPluginHeaderVersion): JIP LN NVSE
- [`GetRaceBodyModelPath`](https://geckwiki.com/index.php?title=GetRaceBodyModelPath): JohnnyGuitar NVSE
- [`GetRaceHeadModelPath`](https://geckwiki.com/index.php?title=GetRaceHeadModelPath): JohnnyGuitar NVSE
- [`GetRandomInRange`](https://geckwiki.com/index.php?title=GetRandomInRange): JIP LN NVSE
- [`GetSavedSaveSize`](https://geckwiki.com/index.php?title=GetSavedSaveSize): SUP NVSE
- [`GetSelfModIndex`](https://geckwiki.com/index.php?title=GetSelfModIndex): JIP LN NVSE
- [`GetSessionTime`](https://geckwiki.com/index.php?title=GetSessionTime): JIP LN NVSE
- [`GetShowOffDebugMode`](https://geckwiki.com/index.php?title=GetShowOffDebugMode): ShowOff xNVSE
- [`GetStringINISetting`](https://geckwiki.com/index.php?title=GetStringINISetting): xNVSE
- [`GetTimePlayed`](https://geckwiki.com/index.php?title=GetTimePlayed): JohnnyGuitar NVSE
- [`GetUserTime`](https://geckwiki.com/index.php?title=GetUserTime): xNVSE
- [`HasConsoleOutputFileName`](https://geckwiki.com/index.php?title=HasConsoleOutputFileName): xNVSE
- [`HasFormTrait`](https://geckwiki.com/index.php?title=HasFormTrait): ppNVSE
- [`HasINISetting_Cached`](https://geckwiki.com/index.php?title=HasINISetting_Cached): ShowOff xNVSE
- [`IsDLLLoaded`](https://geckwiki.com/index.php?title=IsDLLLoaded): JohnnyGuitar NVSE, ButcherPete FOSE
- [`IsFormOverridden`](https://geckwiki.com/index.php?title=IsFormOverridden): JIP LN NVSE
- [`IsOutsideMainThread`](https://geckwiki.com/index.php?title=IsOutsideMainThread): ShowOff xNVSE
- [`IsProgramRunning`](https://geckwiki.com/index.php?title=IsProgramRunning): SUP NVSE
- `IsTimePassing`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`MD5File`](https://geckwiki.com/index.php?title=MD5File): JohnnyGuitar NVSE
- [`MessageBoxEx`](https://geckwiki.com/index.php?title=MessageBoxEx): xNVSE, ButcherPete FOSE
- [`MessageEx`](https://geckwiki.com/index.php?title=MessageEx): xNVSE
- [`ModNumericGameSetting`](https://geckwiki.com/index.php?title=ModNumericGameSetting): ShowOff xNVSE
- [`ModNumericINISetting`](https://geckwiki.com/index.php?title=ModNumericINISetting): ShowOff xNVSE
- [`OpenFileDialogBox`](https://geckwiki.com/index.php?title=OpenFileDialogBox): SUP NVSE
- [`OpenFolder`](https://geckwiki.com/index.php?title=OpenFolder): SUP NVSE
- [`OpenFolderDialogBox`](https://geckwiki.com/index.php?title=OpenFolderDialogBox): SUP NVSE
- [`PReadFile`](https://geckwiki.com/index.php?title=PReadFile): ppNVSE
- [`Print`](https://geckwiki.com/index.php?title=Print): xNVSE
- [`PrintActiveTile`](https://geckwiki.com/index.php?title=PrintActiveTile): xNVSE, FOSE
- [`PrintDebug`](https://geckwiki.com/index.php?title=PrintDebug): xNVSE
- [`PrintDebugF`](https://geckwiki.com/index.php?title=PrintDebugF): xNVSE
- [`PrintF`](https://geckwiki.com/index.php?title=PrintF): xNVSE
- [`PrintToConsole`](https://geckwiki.com/index.php?title=PrintToConsole): xNVSE, FOSE
- [`PrintVar`](https://geckwiki.com/index.php?title=PrintVar): xNVSE
- [`PWriteFile`](https://geckwiki.com/index.php?title=PWriteFile): ppNVSE
- [`PWriteFileAlt`](https://geckwiki.com/index.php?title=PWriteFileAlt): ppNVSE
- [`ReadArrayFromFile`](https://geckwiki.com/index.php?title=ReadArrayFromFile): JIP LN NVSE
- [`ReadFromJSON`](https://geckwiki.com/index.php?title=ReadFromJSON): ShowOff xNVSE
- [`ReadINIFloatFromFile`](https://geckwiki.com/index.php?title=ReadINIFloatFromFile): SUP NVSE
- [`ReadINIFloatFromFileAlt`](https://geckwiki.com/index.php?title=ReadINIFloatFromFileAlt): SUP NVSE
- [`ReadINISectionKeysFromFile`](https://geckwiki.com/index.php?title=ReadINISectionKeysFromFile): SUP NVSE
- [`ReadINISectionsFromFile`](https://geckwiki.com/index.php?title=ReadINISectionsFromFile): SUP NVSE
- [`ReadINIStringFromFile`](https://geckwiki.com/index.php?title=ReadINIStringFromFile): SUP NVSE
- [`ReadStringFromFile`](https://geckwiki.com/index.php?title=ReadStringFromFile): JIP LN NVSE
- [`RefAddr`](https://geckwiki.com/index.php?title=RefAddr): JohnnyGuitar NVSE
- [`RefToString`](https://geckwiki.com/index.php?title=RefToString): JIP LN NVSE
- [`ReloadIniCache`](https://geckwiki.com/index.php?title=ReloadIniCache): ShowOff xNVSE
- [`RemoveINIKey`](https://geckwiki.com/index.php?title=RemoveINIKey): JIP LN NVSE
- [`RemoveINISection`](https://geckwiki.com/index.php?title=RemoveINISection): JIP LN NVSE
- [`SaveCachedIniFile`](https://geckwiki.com/index.php?title=SaveCachedIniFile): ShowOff xNVSE
- [`Search`](https://geckwiki.com/index.php?title=Search): JIP LN NVSE, Command Extender
- [`SetBipedIconPathAlt`](https://geckwiki.com/index.php?title=SetBipedIconPathAlt): JohnnyGuitar NVSE, ButcherPete FOSE
- [`SetGlobalRef`](https://geckwiki.com/index.php?title=SetGlobalRef): JIP LN NVSE, Command Extender
- [`SetGlobalValue`](https://geckwiki.com/index.php?title=SetGlobalValue): JIP LN NVSE
- [`SetGlobalVariable`](https://geckwiki.com/index.php?title=SetGlobalVariable): JIP LN NVSE, Command Extender
- [`SetINIInteger_Cached`](https://geckwiki.com/index.php?title=SetINIInteger_Cached): ShowOff xNVSE
- [`SetINISection`](https://geckwiki.com/index.php?title=SetINISection): JIP LN NVSE
- [`SetINIValue_Cached`](https://geckwiki.com/index.php?title=SetINIValue_Cached): ShowOff xNVSE
- [`SetOptionalPatch`](https://geckwiki.com/index.php?title=SetOptionalPatch): JIP LN NVSE
- [`SetShowOffDebugMode`](https://geckwiki.com/index.php?title=SetShowOffDebugMode): ShowOff xNVSE
- [`SetStringGameSettingEx`](https://geckwiki.com/index.php?title=SetStringGameSettingEx): xNVSE
- [`SetStringINISetting`](https://geckwiki.com/index.php?title=SetStringINISetting): xNVSE
- [`SHA1File`](https://geckwiki.com/index.php?title=SHA1File): JohnnyGuitar NVSE
- [`SortUIListBox`](https://geckwiki.com/index.php?title=SortUIListBox): xNVSE
- [`StewieGetValue`](https://geckwiki.com/index.php?title=StewieGetValue): lStewieAl's Tweaks
- [`StringToRef`](https://geckwiki.com/index.php?title=StringToRef): JIP LN NVSE
- [`TestExpr`](https://geckwiki.com/index.php?title=TestExpr): xNVSE
- [`ToggleDisableSaves`](https://geckwiki.com/index.php?title=ToggleDisableSaves): JohnnyGuitar NVSE
- [`TypeOf`](https://geckwiki.com/index.php?title=TypeOf): xNVSE
- [`ValidateModIndex`](https://geckwiki.com/index.php?title=ValidateModIndex): JIP LN NVSE, Command Extender
- [`WriteArrayToFile`](https://geckwiki.com/index.php?title=WriteArrayToFile): JIP LN NVSE
- [`WriteStringToFile`](https://geckwiki.com/index.php?title=WriteStringToFile): JIP LN NVSE
- [`WriteToJSON`](https://geckwiki.com/index.php?title=WriteToJSON): ShowOff xNVSE
- [`WriteToXML`](https://geckwiki.com/index.php?title=WriteToXML): CacheUI
