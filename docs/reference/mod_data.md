# Mod data in the save

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### AuxiliaryVariableErase

Removes one element of an auxiliary variable and returns how many elements are left. Without an index, or with -1, it removes the whole variable: here -1 does not stand for the last element, as it does in the functions that read. The variable belongs to the given form, or to the reference the function is called on.

- **Name:** `auxiliaryVariableErase` in Luau, `auxiliary_variable_erase` in Python, Ruby and Rust
- **Other old names:** `AuxVarErase`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `baseForm` is given
- **Parameters:**
  - `varName` (`var_name` in Python, Ruby and Rust): `text`
  - `index`: `int`. It may be left out
  - `baseForm` (`base_form` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=AuxiliaryVariableErase))

### AuxiliaryVariableEraseAll

Removes every auxiliary variable of one class, 0 to 3, from a form: the given one, or the reference the function is called on.

- **Name:** `auxiliaryVariableEraseAll` in Luau, `auxiliary_variable_erase_all` in Python, Ruby and Rust
- **Other old names:** `AuxVarEraseAll`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `baseForm` is given
- **Parameters:**
  - `varClass` (`var_class` in Python, Ruby and Rust): `int`
  - `baseForm` (`base_form` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `nothing`
- **Permission:** `mod_data.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=AuxiliaryVariableEraseAll))

### AuxiliaryVariableGetFloat

Returns the number in one element of an auxiliary variable. Without an index it reads element 0, and -1 stands for the last element. The variable belongs to the given form, or to the reference the function is called on.

- **Name:** `auxiliaryVariableGetFloat` in Luau, `auxiliary_variable_get_float` in Python, Ruby and Rust
- **Other old names:** `AuxVarGetFlt`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `baseForm` is given
- **Parameters:**
  - `varName` (`var_name` in Python, Ruby and Rust): `text`
  - `index`: `int`. It may be left out
  - `baseForm` (`base_form` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `float`
- **Permission:** `mod_data.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=AuxiliaryVariableGetFloat))

### AuxiliaryVariableGetRef

Returns the form in one element of an auxiliary variable. Without an index it reads element 0, and -1 stands for the last element. The variable belongs to the given form, or to the reference the function is called on.

- **Name:** `auxiliaryVariableGetRef` in Luau, `auxiliary_variable_get_ref` in Python, Ruby and Rust
- **Other old names:** `AuxVarGetRef`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `baseForm` is given
- **Parameters:**
  - `varName` (`var_name` in Python, Ruby and Rust): `text`
  - `index`: `int`. It may be left out
  - `baseForm` (`base_form` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `form`
- **Permission:** `mod_data.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=AuxiliaryVariableGetRef))

### AuxiliaryVariableGetSize

Returns the number of elements of an auxiliary variable, or 0 when the variable does not exist. The variable belongs to the given form, or to the reference the function is called on.

- **Name:** `auxiliaryVariableGetSize` in Luau, `auxiliary_variable_get_size` in Python, Ruby and Rust
- **Other old names:** `AuxVarSize`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `baseForm` is given
- **Parameters:**
  - `varName` (`var_name` in Python, Ruby and Rust): `text`
  - `baseForm` (`base_form` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `int`
- **Permission:** `mod_data.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=AuxiliaryVariableGetSize))

### AuxiliaryVariableGetString

Returns the text in one element of an auxiliary variable. Without an index it reads element 0, and -1 stands for the last element. The variable belongs to the given form, or to the reference the function is called on.

- **Name:** `auxiliaryVariableGetString` in Luau, `auxiliary_variable_get_string` in Python, Ruby and Rust
- **Other old names:** `AuxVarGetStr`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `baseForm` is given
- **Parameters:**
  - `varName` (`var_name` in Python, Ruby and Rust): `text`
  - `index`: `int`. It may be left out
  - `baseForm` (`base_form` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `text`
- **Permission:** `mod_data.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=AuxiliaryVariableGetString))

### AuxiliaryVariableGetType

Returns the kind of one element of an auxiliary variable as a number. The variable belongs to the given form, or to the reference the function is called on.

- **Name:** `auxiliaryVariableGetType` in Luau, `auxiliary_variable_get_type` in Python, Ruby and Rust
- **Other old names:** `AuxVarType`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `baseForm` is given
- **Parameters:**
  - `varName` (`var_name` in Python, Ruby and Rust): `text`
  - `index`: `int`. It may be left out
  - `baseForm` (`base_form` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `int`
- **Permission:** `mod_data.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=AuxiliaryVariableGetType))

### AuxiliaryVariableSetFloat

Stores a number in one element of an auxiliary variable, element 0 without an index. Index -1 adds an element at the end. The page gives a flag of success as the result. The variable belongs to the given form, or to the reference the function is called on.

- **Name:** `auxiliaryVariableSetFloat` in Luau, `auxiliary_variable_set_float` in Python, Ruby and Rust
- **Other old names:** `AuxVarSetFlt`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `baseForm` is given
- **Parameters:**
  - `varName` (`var_name` in Python, Ruby and Rust): `text`
  - `value`: `float`
  - `index`: `int`. It may be left out
  - `baseForm` (`base_form` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `int`
- **Permission:** `mod_data.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=AuxiliaryVariableSetFloat))

### AuxiliaryVariableSetRef

Stores a form in one element of an auxiliary variable, element 0 without an index. Index -1 adds an element at the end. The page gives a flag of success as the result. The variable belongs to the given form, or to the reference the function is called on.

- **Name:** `auxiliaryVariableSetRef` in Luau, `auxiliary_variable_set_ref` in Python, Ruby and Rust
- **Other old names:** `AuxVarSetRef`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `baseForm` is given
- **Parameters:**
  - `varName` (`var_name` in Python, Ruby and Rust): `text`
  - `value`: `form`
  - `index`: `int`. It may be left out
  - `baseForm` (`base_form` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `int`
- **Permission:** `mod_data.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=AuxiliaryVariableSetRef))

### AuxiliaryVariableSetString

Stores a text in one element of an auxiliary variable, element 0 without an index. Index -1 adds an element at the end. The page gives a flag of success as the result. The variable belongs to the given form, or to the reference the function is called on.

- **Name:** `auxiliaryVariableSetString` in Luau, `auxiliary_variable_set_string` in Python, Ruby and Rust
- **Other old names:** `AuxVarSetStr`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `baseForm` is given
- **Parameters:**
  - `varName` (`var_name` in Python, Ruby and Rust): `text`
  - `value`: `text`
  - `index`: `int`. It may be left out
  - `baseForm` (`base_form` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `int`
- **Permission:** `mod_data.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=AuxiliaryVariableSetString))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`AuxiliaryVariableGetAll`](https://geckwiki.com/index.php?title=AuxiliaryVariableGetAll): JIP LN NVSE
- [`AuxiliaryVariableGetAsArray`](https://geckwiki.com/index.php?title=AuxiliaryVariableGetAsArray): JIP LN NVSE
- [`AuxiliaryVariableSetFromArray`](https://geckwiki.com/index.php?title=AuxiliaryVariableSetFromArray): JIP LN NVSE
- [`AuxTimerPaused`](https://geckwiki.com/index.php?title=AuxTimerPaused): ShowOff xNVSE
- [`AuxTimerStart`](https://geckwiki.com/index.php?title=AuxTimerStart): ShowOff xNVSE
- [`AuxTimerStop`](https://geckwiki.com/index.php?title=AuxTimerStop): ShowOff xNVSE
- [`AuxTimerTimeElapsed`](https://geckwiki.com/index.php?title=AuxTimerTimeElapsed): ShowOff xNVSE
- [`AuxTimerTimeLeft`](https://geckwiki.com/index.php?title=AuxTimerTimeLeft): ShowOff xNVSE
- [`AuxTimerTimeToCountdown`](https://geckwiki.com/index.php?title=AuxTimerTimeToCountdown): ShowOff xNVSE
- [`AuxVarGetFltCond`](https://geckwiki.com/index.php?title=AuxVarGetFltCond): JIP LN NVSE
- [`AX_Set`](https://geckwiki.com/index.php?title=AX_Set): ppNVSE
- [`AX_Size`](https://geckwiki.com/index.php?title=AX_Size): ppNVSE
- [`GetFormTrait`](https://geckwiki.com/index.php?title=GetFormTrait): ppNVSE
- [`SetOnAuxTimerStartHandler`](https://geckwiki.com/index.php?title=SetOnAuxTimerStartHandler): ShowOff xNVSE
- [`SetOnAuxTimerStopHandler`](https://geckwiki.com/index.php?title=SetOnAuxTimerStopHandler): ShowOff xNVSE
- [`SetOnAuxTimerUpdateHandler`](https://geckwiki.com/index.php?title=SetOnAuxTimerUpdateHandler): ShowOff xNVSE
