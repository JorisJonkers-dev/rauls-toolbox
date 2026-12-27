# Arrays, strings, maths, bits

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### AsciiToChar

Returns a text of the one character with this ASCII code.

- **Name:** `asciiToChar` in Luau, `ascii_to_char` in Python, Ruby and Rust
- **Parameters:**
  - `ASCIICode` (`asciiCode` in Luau, `ascii_code` in Python, Ruby and Rust): `int`
- **Returns:** `text`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=AsciiToChar))

### Ceil

Returns the smallest whole number that is not below the argument.

- **Name:** `ceil` in every language
- **Parameters:**
  - `float`: `float`
- **Returns:** `float`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=Ceil))

### CharToAscii

Returns the ASCII code of the first character of a text.

- **Name:** `charToAscii` in Luau, `char_to_ascii` in Python, Ruby and Rust
- **Parameters:**
  - `SourceCharacter` (`sourceCharacter` in Luau, `source_character` in Python, Ruby and Rust): `text`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=CharToAscii))

### Clamp

Returns a number held within a lower and an upper bound.

- **Name:** `clamp` in every language
- **Parameters:**
  - `value`: `float`
  - `min`: `float`
  - `max`: `float`
- **Returns:** `float`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=Clamp))

### ClearBit

Returns a whole number with one bit cleared.

- **Name:** `clearBit` in Luau, `clear_bit` in Python, Ruby and Rust
- **Parameters:**
  - `ValueToChange` (`valueToChange` in Luau, `value_to_change` in Python, Ruby and Rust): `int`
  - `BitToClear` (`bitToClear` in Luau, `bit_to_clear` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ClearBit))

### Exp

Returns e raised to the power of the argument.

- **Name:** `exp` in every language
- **Parameters:**
  - `float`: `float`
- **Returns:** `float`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=Exp))

### Floor

Returns the largest whole number that is not above the argument.

- **Name:** `floor` in every language
- **Other old names:** `flr`
- **Parameters:**
  - `float`: `float`
- **Returns:** `float`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=Floor))

### GetBit

Returns 1 when one bit of a mask is set and 0 when it is clear. Bits count from 0.

- **Name:** `getBit` in Luau, `get_bit` in Python, Ruby and Rust
- **Parameters:**
  - `BitMask` (`bitMask` in Luau, `bit_mask` in Python, Ruby and Rust): `int`
  - `BitIndex` (`bitIndex` in Luau, `bit_index` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetBit))

### GetKeyName

Returns the name of a key, by its scan code.

- **Name:** `getKeyName` in Luau, `get_key_name` in Python, Ruby and Rust
- **Parameters:**
  - `KeyCode` (`keyCode` in Luau, `key_code` in Python, Ruby and Rust): `int`
- **Returns:** `text`
- **Permission:** `input.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetKeyName))

### GetRandomPercent

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getRandomPercent` in Luau, `get_random_percent` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetRandomInRange))

### GetStringGameSetting

Returns the value of a game setting that holds text.

- **Name:** `getStringGameSetting` in Luau, `get_string_game_setting` in Python, Ruby and Rust
- **Parameters:**
  - `SettingName` (`settingName` in Luau, `setting_name` in Python, Ruby and Rust): `text`
- **Returns:** `text`
- **Permission:** `settings.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetStringGameSetting))

### IsDigit

Returns 1 when the character with this code is a digit.

- **Name:** `isDigit` in Luau, `is_digit` in Python, Ruby and Rust
- **Parameters:**
  - `SourceCharacter` (`sourceCharacter` in Luau, `source_character` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsDigit))

### IsLetter

Returns 1 when the character with this code is a letter.

- **Name:** `isLetter` in Luau, `is_letter` in Python, Ruby and Rust
- **Parameters:**
  - `SourceCharacter` (`sourceCharacter` in Luau, `source_character` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsLetter))

### IsPrintable

Returns 1 when the character with this code can be printed, that is, when it is no control character.

- **Name:** `isPrintable` in Luau, `is_printable` in Python, Ruby and Rust
- **Parameters:**
  - `SourceCharacter` (`sourceCharacter` in Luau, `source_character` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsPrintable))

### IsPunctuation

Returns 1 when the character with this code is a punctuation mark.

- **Name:** `isPunctuation` in Luau, `is_punctuation` in Python, Ruby and Rust
- **Parameters:**
  - `SourceCharacter` (`sourceCharacter` in Luau, `source_character` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsPunctuation))

### LeftShift

Returns a whole number of 32 bits moved left by a number of bits.

- **Name:** `leftShift` in Luau, `left_shift` in Python, Ruby and Rust
- **Parameters:**
  - `Value` (`value` in every language): `int`
  - `ShiftAmount` (`shiftAmount` in Luau, `shift_amount` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=LeftShift))

### Lerp

Returns the point between v0 and v1 at the share t, where t runs from 0 to 1.

- **Name:** `lerp` in every language
- **Parameters:**
  - `v0`: `float`
  - `v1`: `float`
  - `t`: `float`
- **Returns:** `float`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=Lerp))

### Log10

Returns the logarithm to base 10 of the argument.

- **Name:** `log10` in every language
- **Parameters:**
  - `float`: `float`
- **Returns:** `float`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=Log10))

### LogicalAnd

Returns the bitwise AND of two whole numbers of 32 bits.

- **Name:** `logicalAnd` in Luau, `logical_and` in Python, Ruby and Rust
- **Parameters:**
  - `first`: `int`
  - `second`: `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=LogicalAnd))

### LogicalNot

Returns a whole number with each of its 32 bits inverted.

- **Name:** `logicalNot` in Luau, `logical_not` in Python, Ruby and Rust
- **Parameters:**
  - `value`: `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=LogicalNot))

### LogicalOr

Returns the bitwise OR of two whole numbers of 32 bits.

- **Name:** `logicalOr` in Luau, `logical_or` in Python, Ruby and Rust
- **Parameters:**
  - `first`: `int`
  - `second`: `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=LogicalOr))

### LogicalXor

Returns the bitwise exclusive OR of two whole numbers of 32 bits.

- **Name:** `logicalXor` in Luau, `logical_xor` in Python, Ruby and Rust
- **Parameters:**
  - `first`: `int`
  - `second`: `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=LogicalXor))

### NumToHex

Returns a whole number as hexadecimal text, padded to a width (8 when none is given), with a prefix when asked for.

- **Name:** `numToHex` in Luau, `num_to_hex` in Python, Ruby and Rust
- **Other old names:** `IntToHex`
- **Parameters:**
  - `ToConvert` (`toConvert` in Luau, `to_convert` in Python, Ruby and Rust): `int`
  - `WidthToPadTo` (`widthToPadTo` in Luau, `width_to_pad_to` in Python, Ruby and Rust): `int`. It may be left out
  - `AddPrefix` (`addPrefix` in Luau, `add_prefix` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `text`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=NumToHex))

### Pow

Returns num1 raised to the power num2.

- **Name:** `pow` in every language
- **Parameters:**
  - `num1`: `float`
  - `num2`: `float`
- **Returns:** `float`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=Pow))

### Rand

Returns a random number between the two bounds. The result is not whole.

- **Name:** `rand` in every language
- **Parameters:**
  - `Minimum` (`minimum` in every language): `float`
  - `Maximum` (`maximum` in every language): `float`
- **Returns:** `float`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=Rand))

### RightShift

Returns a whole number of 32 bits moved right by a number of bits.

- **Name:** `rightShift` in Luau, `right_shift` in Python, Ruby and Rust
- **Parameters:**
  - `value`: `int`
  - `bits`: `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=RightShift))

### Sign

Returns 1 or -1 by the sign of a number. The page gives no result for 0.

- **Name:** `sign` in every language
- **Parameters:**
  - `value`: `float`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=Sign))

### ToLower

Returns the code of a character in lower case.

- **Name:** `toLower` in Luau, `to_lower` in Python, Ruby and Rust
- **Parameters:**
  - `SourceCharacter` (`sourceCharacter` in Luau, `source_character` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ToLower))

### ToUpper

Returns the code of a character in upper case.

- **Name:** `toUpper` in Luau, `to_upper` in Python, Ruby and Rust
- **Parameters:**
  - `SourceCharacter` (`sourceCharacter` in Luau, `source_character` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ToUpper))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`ActorValueToString`](https://geckwiki.com/index.php?title=ActorValueToString): xNVSE
- [`ActorValueToStringC`](https://geckwiki.com/index.php?title=ActorValueToStringC): xNVSE
- [`AdvanceSeed`](https://geckwiki.com/index.php?title=AdvanceSeed): ShowOff xNVSE
- [`ApplyEasing`](https://geckwiki.com/index.php?title=ApplyEasing): ShowOff xNVSE
- [`ApplyEasingAlt`](https://geckwiki.com/index.php?title=ApplyEasingAlt): ShowOff xNVSE
- [`Ar_All`](https://geckwiki.com/index.php?title=Ar_All): xNVSE
- [`Ar_Any`](https://geckwiki.com/index.php?title=Ar_Any): xNVSE
- [`Ar_Append`](https://geckwiki.com/index.php?title=Ar_Append): xNVSE
- [`Ar_BadNumericIndex`](https://geckwiki.com/index.php?title=Ar_BadNumericIndex): xNVSE
- [`Ar_BadStringIndex`](https://geckwiki.com/index.php?title=Ar_BadStringIndex): xNVSE
- [`Ar_Construct`](https://geckwiki.com/index.php?title=Ar_Construct): xNVSE
- [`Ar_Copy`](https://geckwiki.com/index.php?title=Ar_Copy): xNVSE
- [`Ar_CustomSort`](https://geckwiki.com/index.php?title=Ar_CustomSort): xNVSE
- [`Ar_DeepCopy`](https://geckwiki.com/index.php?title=Ar_DeepCopy): xNVSE
- [`Ar_DeepEquals`](https://geckwiki.com/index.php?title=Ar_DeepEquals): xNVSE
- [`Ar_Dump`](https://geckwiki.com/index.php?title=Ar_Dump): xNVSE
- [`Ar_DumpF`](https://geckwiki.com/index.php?title=Ar_DumpF): xNVSE
- [`Ar_DumpID`](https://geckwiki.com/index.php?title=Ar_DumpID): xNVSE
- [`Ar_Erase`](https://geckwiki.com/index.php?title=Ar_Erase): xNVSE
- [`Ar_Filter`](https://geckwiki.com/index.php?title=Ar_Filter): xNVSE
- [`Ar_Find`](https://geckwiki.com/index.php?title=Ar_Find): xNVSE
- [`Ar_FindWhere`](https://geckwiki.com/index.php?title=Ar_FindWhere): xNVSE
- [`Ar_First`](https://geckwiki.com/index.php?title=Ar_First): xNVSE
- [`Ar_ForEach`](https://geckwiki.com/index.php?title=Ar_ForEach): xNVSE
- [`Ar_Generate`](https://geckwiki.com/index.php?title=Ar_Generate): xNVSE
- [`Ar_GetRandomKey`](https://geckwiki.com/index.php?title=Ar_GetRandomKey): SUP NVSE
- [`Ar_GetRandomKeyMap`](https://geckwiki.com/index.php?title=Ar_GetRandomKeyMap): SUP NVSE
- [`Ar_HasInvalidRefs`](https://geckwiki.com/index.php?title=Ar_HasInvalidRefs): SUP NVSE
- [`Ar_HasKey`](https://geckwiki.com/index.php?title=Ar_HasKey): xNVSE
- [`Ar_Init`](https://geckwiki.com/index.php?title=Ar_Init): xNVSE
- [`Ar_Insert`](https://geckwiki.com/index.php?title=Ar_Insert): xNVSE
- [`Ar_InsertRange`](https://geckwiki.com/index.php?title=Ar_InsertRange): xNVSE
- [`Ar_Keys`](https://geckwiki.com/index.php?title=Ar_Keys): xNVSE
- [`Ar_Last`](https://geckwiki.com/index.php?title=Ar_Last): xNVSE
- [`Ar_List`](https://geckwiki.com/index.php?title=Ar_List): xNVSE
- [`Ar_Map`](https://geckwiki.com/index.php?title=Ar_Map): xNVSE
- [`Ar_MapTo`](https://geckwiki.com/index.php?title=Ar_MapTo): xNVSE
- [`Ar_Max`](https://geckwiki.com/index.php?title=Ar_Max): AnhNVSE
- [`Ar_Min`](https://geckwiki.com/index.php?title=Ar_Min): AnhNVSE
- [`Ar_Next`](https://geckwiki.com/index.php?title=Ar_Next): xNVSE
- [`Ar_Null`](https://geckwiki.com/index.php?title=Ar_Null): xNVSE
- [`Ar_Packed`](https://geckwiki.com/index.php?title=Ar_Packed): xNVSE
- [`Ar_Prev`](https://geckwiki.com/index.php?title=Ar_Prev): xNVSE
- [`Ar_Range`](https://geckwiki.com/index.php?title=Ar_Range): xNVSE
- [`Ar_RangeMath`](https://geckwiki.com/index.php?title=Ar_RangeMath): AnhNVSE
- [`Ar_Resize`](https://geckwiki.com/index.php?title=Ar_Resize): xNVSE
- [`Ar_SetFloatsFrom`](https://geckwiki.com/index.php?title=Ar_SetFloatsFrom): SUP NVSE
- [`Ar_Shuffle`](https://geckwiki.com/index.php?title=Ar_Shuffle): JohnnyGuitar NVSE
- [`Ar_Size`](https://geckwiki.com/index.php?title=Ar_Size): xNVSE
- [`Ar_Sort`](https://geckwiki.com/index.php?title=Ar_Sort): xNVSE
- [`Ar_SortAlpha`](https://geckwiki.com/index.php?title=Ar_SortAlpha): xNVSE
- [`Ar_SortEditor`](https://geckwiki.com/index.php?title=Ar_SortEditor): JohnnyGuitar NVSE
- [`Ar_Unique`](https://geckwiki.com/index.php?title=Ar_Unique): xNVSE
- [`ArrayToString`](https://geckwiki.com/index.php?title=ArrayToString): AnhNVSE
- [`CenterOnCellAlt`](https://geckwiki.com/index.php?title=CenterOnCellAlt): itr-nvse
- [`ClipboardToString`](https://geckwiki.com/index.php?title=ClipboardToString): SUP NVSE
- [`Cosh`](https://geckwiki.com/index.php?title=Cosh): AnhNVSE
- [`DegToRad`](https://geckwiki.com/index.php?title=DegToRad): AnhNVSE
- [`Facos`](https://geckwiki.com/index.php?title=Facos): JIP LN NVSE, ButcherPete FOSE
- [`Fasin`](https://geckwiki.com/index.php?title=Fasin): JIP LN NVSE
- [`Fatan`](https://geckwiki.com/index.php?title=Fatan): JIP LN NVSE
- [`Fatan2`](https://geckwiki.com/index.php?title=Fatan2): JIP LN NVSE, ButcherPete FOSE
- [`Fcos`](https://geckwiki.com/index.php?title=Fcos): JIP LN NVSE
- [`Fmod`](https://geckwiki.com/index.php?title=Fmod): xNVSE, FOSE
- [`ForEachInList`](https://geckwiki.com/index.php?title=ForEachInList): xNVSE
- [`Fsin`](https://geckwiki.com/index.php?title=Fsin): JIP LN NVSE
- [`Fsqrt`](https://geckwiki.com/index.php?title=Fsqrt): JIP LN NVSE
- [`Ftan`](https://geckwiki.com/index.php?title=Ftan): JIP LN NVSE
- [`GenerateBezierPoint`](https://geckwiki.com/index.php?title=GenerateBezierPoint): AnhNVSE
- [`GetActorBaseFlagsHigh`](https://geckwiki.com/index.php?title=GetActorBaseFlagsHigh): xNVSE
- [`GetActorBaseFlagsLow`](https://geckwiki.com/index.php?title=GetActorBaseFlagsLow): xNVSE
- [`GetAllModLocalData`](https://geckwiki.com/index.php?title=GetAllModLocalData): xNVSE
- [`GetAngleQuadrant`](https://geckwiki.com/index.php?title=GetAngleQuadrant): AnhNVSE
- [`GetBasePackages`](https://geckwiki.com/index.php?title=GetBasePackages): xNVSE
- [`GetBaseSpellListLevSpells`](https://geckwiki.com/index.php?title=GetBaseSpellListLevSpells): xNVSE
- [`GetBaseSpellListSpells`](https://geckwiki.com/index.php?title=GetBaseSpellListSpells): xNVSE
- [`GetBipedIconPath`](https://geckwiki.com/index.php?title=GetBipedIconPath): xNVSE
- [`GetBufferedCellsAlt`](https://geckwiki.com/index.php?title=GetBufferedCellsAlt): JohnnyGuitar NVSE
- [`GetCompassHostiles`](https://geckwiki.com/index.php?title=GetCompassHostiles): JohnnyGuitar NVSE
- [`GetCurrentQuestObjectiveTeleportLinks`](https://geckwiki.com/index.php?title=GetCurrentQuestObjectiveTeleportLinks): xNVSE
- [`GetCurrentQuestObjectiveTeleportLinksAlt`](https://geckwiki.com/index.php?title=GetCurrentQuestObjectiveTeleportLinksAlt): SUP NVSE
- [`GetCustomMapMarkerIcon`](https://geckwiki.com/index.php?title=GetCustomMapMarkerIcon): JohnnyGuitar NVSE
- [`GetDefaultForms`](https://geckwiki.com/index.php?title=GetDefaultForms): xNVSE
- [`GetDistance2D`](https://geckwiki.com/index.php?title=GetDistance2D): JIP LN NVSE
- [`GetDistance3D`](https://geckwiki.com/index.php?title=GetDistance3D): JIP LN NVSE
- [`GetDistanceBetweenPoints`](https://geckwiki.com/index.php?title=GetDistanceBetweenPoints): SUP NVSE
- [`GetEquipmentBipedMask`](https://geckwiki.com/index.php?title=GetEquipmentBipedMask): xNVSE
- [`GetEquipmentSlotsMask`](https://geckwiki.com/index.php?title=GetEquipmentSlotsMask): xNVSE
- [`GetEquippedItemRefs`](https://geckwiki.com/index.php?title=GetEquippedItemRefs): ShowOff xNVSE
- [`GetEquippedItems`](https://geckwiki.com/index.php?title=GetEquippedItems): ShowOff xNVSE
- [`GetEventHandlers`](https://geckwiki.com/index.php?title=GetEventHandlers): xNVSE
- [`GetEyesFlags`](https://geckwiki.com/index.php?title=GetEyesFlags): xNVSE
- [`GetFactionRankNames`](https://geckwiki.com/index.php?title=GetFactionRankNames): xNVSE
- [`GetFalloutDirectory`](https://geckwiki.com/index.php?title=GetFalloutDirectory): xNVSE
- [`GetFlagsHigh`](https://geckwiki.com/index.php?title=GetFlagsHigh): xNVSE, Command Extender
- [`GetFlagsLow`](https://geckwiki.com/index.php?title=GetFlagsLow): xNVSE, Command Extender
- [`GetFormRecipesAlt`](https://geckwiki.com/index.php?title=GetFormRecipesAlt): JohnnyGuitar NVSE
- [`GetHairFlags`](https://geckwiki.com/index.php?title=GetHairFlags): xNVSE
- [`GetHeadParts`](https://geckwiki.com/index.php?title=GetHeadParts): xNVSE
- [`GetHigherPriorityEventHandlers`](https://geckwiki.com/index.php?title=GetHigherPriorityEventHandlers): xNVSE
- [`GetIconPath`](https://geckwiki.com/index.php?title=GetIconPath): xNVSE
- [`GetInvRefsForItem`](https://geckwiki.com/index.php?title=GetInvRefsForItem): xNVSE
- [`GetLevCharacterRefs`](https://geckwiki.com/index.php?title=GetLevCharacterRefs): xNVSE
- [`GetLevCreatureRefs`](https://geckwiki.com/index.php?title=GetLevCreatureRefs): xNVSE
- [`GetLowerPriorityEventHandlers`](https://geckwiki.com/index.php?title=GetLowerPriorityEventHandlers): xNVSE
- [`GetModelPath`](https://geckwiki.com/index.php?title=GetModelPath): xNVSE
- [`GetName`](https://geckwiki.com/index.php?title=GetName): xNVSE
- [`GetNearCells`](https://geckwiki.com/index.php?title=GetNearCells): SUP NVSE
- [`GetNearMapMarkers`](https://geckwiki.com/index.php?title=GetNearMapMarkers): SUP NVSE
- [`GetNthDefaultForm`](https://geckwiki.com/index.php?title=GetNthDefaultForm): xNVSE
- [`GetNthFactionRankName`](https://geckwiki.com/index.php?title=GetNthFactionRankName): xNVSE
- [`GetNthPathNode`](https://geckwiki.com/index.php?title=GetNthPathNode): itr-nvse
- [`GetPathToRef`](https://geckwiki.com/index.php?title=GetPathToRef): itr-nvse
- [`GetPosArray`](https://geckwiki.com/index.php?title=GetPosArray): ShowOff xNVSE
- [`GetRaceEyes`](https://geckwiki.com/index.php?title=GetRaceEyes): xNVSE
- [`GetRaceHairs`](https://geckwiki.com/index.php?title=GetRaceHairs): xNVSE
- [`GetRaceName`](https://geckwiki.com/index.php?title=GetRaceName): xNVSE
- [`GetRandomizerSeed`](https://geckwiki.com/index.php?title=GetRandomizerSeed): ShowOff xNVSE
- [`GetRandomPercentSeeded`](https://geckwiki.com/index.php?title=GetRandomPercentSeeded): ShowOff xNVSE
- [`GetRefs`](https://geckwiki.com/index.php?title=GetRefs): xNVSE
- [`GetRefsInCell`](https://geckwiki.com/index.php?title=GetRefsInCell): xNVSE
- [`GetStringVariable`](https://geckwiki.com/index.php?title=GetStringVariable): xNVSE
- [`GetTexturePath`](https://geckwiki.com/index.php?title=GetTexturePath): xNVSE
- [`GetVector3DDistance`](https://geckwiki.com/index.php?title=GetVector3DDistance): JohnnyGuitar NVSE
- [`GetWeaponsForMod`](https://geckwiki.com/index.php?title=GetWeaponsForMod): JohnnyGuitar NVSE
- [`GetWindowsFonts`](https://geckwiki.com/index.php?title=GetWindowsFonts): SUP NVSE
- [`IntToBin`](https://geckwiki.com/index.php?title=IntToBin): xNVSE
- [`IsNumberNAN`](https://geckwiki.com/index.php?title=IsNumberNAN): SUP NVSE
- [`IsRigidBodyAtRest`](https://geckwiki.com/index.php?title=IsRigidBodyAtRest): itr-nvse
- [`IsUpperCase`](https://geckwiki.com/index.php?title=IsUpperCase): xNVSE
- [`JSONGetValue`](https://geckwiki.com/index.php?title=JSONGetValue): SUP NVSE
- [`JSONIsFileValid`](https://geckwiki.com/index.php?title=JSONIsFileValid): SUP NVSE
- [`Matrix3x3_GetQuaternion`](https://geckwiki.com/index.php?title=Matrix3x3_GetQuaternion): ShowOff xNVSE
- [`Matrix_ApplyOperationWithMatrix`](https://geckwiki.com/index.php?title=Matrix_ApplyOperationWithMatrix): ShowOff xNVSE
- [`Matrix_ApplyOperationWithScalar`](https://geckwiki.com/index.php?title=Matrix_ApplyOperationWithScalar): ShowOff xNVSE
- [`Matrix_Dump`](https://geckwiki.com/index.php?title=Matrix_Dump): ShowOff xNVSE
- [`Matrix_IsMatrix`](https://geckwiki.com/index.php?title=Matrix_IsMatrix): ShowOff xNVSE
- [`Matrix_Transpose`](https://geckwiki.com/index.php?title=Matrix_Transpose): ShowOff xNVSE
- [`QFromAxisAngle`](https://geckwiki.com/index.php?title=QFromAxisAngle): xNVSE
- [`QFromAxisAngleAlt`](https://geckwiki.com/index.php?title=QFromAxisAngleAlt): AnhNVSE
- [`QFromAxisAngleEx`](https://geckwiki.com/index.php?title=QFromAxisAngleEx): xNVSE
- [`QFromEuler`](https://geckwiki.com/index.php?title=QFromEuler): xNVSE
- [`QFromEulerEx`](https://geckwiki.com/index.php?title=QFromEulerEx): xNVSE
- [`QInterpolate`](https://geckwiki.com/index.php?title=QInterpolate): xNVSE
- [`QInterpolateAlt`](https://geckwiki.com/index.php?title=QInterpolateAlt): AnhNVSE
- [`QInterpolateEx`](https://geckwiki.com/index.php?title=QInterpolateEx): xNVSE
- [`QMultQuatQuat`](https://geckwiki.com/index.php?title=QMultQuatQuat): xNVSE
- [`QMultQuatQuatAlt`](https://geckwiki.com/index.php?title=QMultQuatQuatAlt): AnhNVSE
- [`QMultQuatQuatEx`](https://geckwiki.com/index.php?title=QMultQuatQuatEx): xNVSE
- [`QMultQuatVector3`](https://geckwiki.com/index.php?title=QMultQuatVector3): xNVSE
- [`QMultQuatVector3Alt`](https://geckwiki.com/index.php?title=QMultQuatVector3Alt): AnhNVSE
- [`QMultQuatVector3Ex`](https://geckwiki.com/index.php?title=QMultQuatVector3Ex): xNVSE
- [`QNormalize`](https://geckwiki.com/index.php?title=QNormalize): xNVSE
- [`QNormalizeAlt`](https://geckwiki.com/index.php?title=QNormalizeAlt): AnhNVSE
- [`QNormalizeEx`](https://geckwiki.com/index.php?title=QNormalizeEx): xNVSE
- [`QToEuler`](https://geckwiki.com/index.php?title=QToEuler): xNVSE
- [`QToEulerEx`](https://geckwiki.com/index.php?title=QToEulerEx): xNVSE
- [`Quaternion_GetMatrix`](https://geckwiki.com/index.php?title=Quaternion_GetMatrix): ShowOff xNVSE
- [`RadToDeg`](https://geckwiki.com/index.php?title=RadToDeg): AnhNVSE
- [`RandSeeded`](https://geckwiki.com/index.php?title=RandSeeded): ShowOff xNVSE
- [`RefMapArrayDestroy`](https://geckwiki.com/index.php?title=RefMapArrayDestroy): JIP LN NVSE
- [`RefMapArrayErase`](https://geckwiki.com/index.php?title=RefMapArrayErase): JIP LN NVSE
- [`RefMapArrayGetAll`](https://geckwiki.com/index.php?title=RefMapArrayGetAll): JIP LN NVSE
- [`RefMapArrayGetFirst`](https://geckwiki.com/index.php?title=RefMapArrayGetFirst): JIP LN NVSE
- [`RefMapArrayGetFloat`](https://geckwiki.com/index.php?title=RefMapArrayGetFloat): JIP LN NVSE
- [`RefMapArrayGetKeys`](https://geckwiki.com/index.php?title=RefMapArrayGetKeys): JIP LN NVSE
- [`RefMapArrayGetNext`](https://geckwiki.com/index.php?title=RefMapArrayGetNext): JIP LN NVSE
- [`RefMapArrayGetRef`](https://geckwiki.com/index.php?title=RefMapArrayGetRef): JIP LN NVSE
- [`RefMapArrayGetSize`](https://geckwiki.com/index.php?title=RefMapArrayGetSize): JIP LN NVSE
- [`RefMapArrayGetString`](https://geckwiki.com/index.php?title=RefMapArrayGetString): JIP LN NVSE
- [`RefMapArrayGetType`](https://geckwiki.com/index.php?title=RefMapArrayGetType): JIP LN NVSE
- [`RefMapArraySetFloat`](https://geckwiki.com/index.php?title=RefMapArraySetFloat): JIP LN NVSE
- [`RefMapArraySetRef`](https://geckwiki.com/index.php?title=RefMapArraySetRef): JIP LN NVSE
- [`RefMapArraySetString`](https://geckwiki.com/index.php?title=RefMapArraySetString): JIP LN NVSE
- [`RefMapArrayValidate`](https://geckwiki.com/index.php?title=RefMapArrayValidate): JIP LN NVSE
- [`Remap`](https://geckwiki.com/index.php?title=Remap): JohnnyGuitar NVSE, ButcherPete FOSE
- [`Round`](https://geckwiki.com/index.php?title=Round): SUP NVSE
- [`RoundAlt`](https://geckwiki.com/index.php?title=RoundAlt): SUP NVSE
- [`ScancodeToChar`](https://geckwiki.com/index.php?title=ScancodeToChar): AnhNVSE
- [`SetActorBaseFlagsHigh`](https://geckwiki.com/index.php?title=SetActorBaseFlagsHigh): xNVSE
- [`SetActorBaseFlagsLow`](https://geckwiki.com/index.php?title=SetActorBaseFlagsLow): xNVSE
- [`SetBipedIconPathEx`](https://geckwiki.com/index.php?title=SetBipedIconPathEx): xNVSE, Command Extender
- [`SetBipedModelPathEx`](https://geckwiki.com/index.php?title=SetBipedModelPathEx): xNVSE
- [`SetBit`](https://geckwiki.com/index.php?title=SetBit): xNVSE
- [`SetDisablePlayerControlsHUDVisibilityFlags`](https://geckwiki.com/index.php?title=SetDisablePlayerControlsHUDVisibilityFlags): JohnnyGuitar NVSE
- [`SetEquipmentBipedMask`](https://geckwiki.com/index.php?title=SetEquipmentBipedMask): xNVSE
- [`SetEquipmentSlotsMask`](https://geckwiki.com/index.php?title=SetEquipmentSlotsMask): xNVSE
- [`SetEyesFlags`](https://geckwiki.com/index.php?title=SetEyesFlags): xNVSE
- [`SetFlagsHigh`](https://geckwiki.com/index.php?title=SetFlagsHigh): xNVSE, Command Extender
- [`SetFlagsLow`](https://geckwiki.com/index.php?title=SetFlagsLow): xNVSE, Command Extender
- [`SetHairFlags`](https://geckwiki.com/index.php?title=SetHairFlags): xNVSE
- [`SetIconPath`](https://geckwiki.com/index.php?title=SetIconPath): xNVSE
- [`SetIconPathEx`](https://geckwiki.com/index.php?title=SetIconPathEx): xNVSE
- [`SetModelPath`](https://geckwiki.com/index.php?title=SetModelPath): xNVSE, ButcherPete FOSE
- [`SetModelPathEx`](https://geckwiki.com/index.php?title=SetModelPathEx): xNVSE
- [`SetNameEx`](https://geckwiki.com/index.php?title=SetNameEx): xNVSE
- [`SetNthFactionRankNameEx`](https://geckwiki.com/index.php?title=SetNthFactionRankNameEx): xNVSE
- [`SetRandomizerSeed`](https://geckwiki.com/index.php?title=SetRandomizerSeed): ShowOff xNVSE
- [`SetSeedUsingForm`](https://geckwiki.com/index.php?title=SetSeedUsingForm): ShowOff xNVSE
- [`SetStringVariable`](https://geckwiki.com/index.php?title=SetStringVariable): xNVSE
- [`SetTexturePath`](https://geckwiki.com/index.php?title=SetTexturePath): xNVSE, ButcherPete FOSE
- [`Sinh`](https://geckwiki.com/index.php?title=Sinh): AnhNVSE
- [`SplitStringToRef`](https://geckwiki.com/index.php?title=SplitStringToRef): CacheUI
- [`StringContainsCyrillic`](https://geckwiki.com/index.php?title=StringContainsCyrillic): SUP NVSE
- [`StringToClipboard`](https://geckwiki.com/index.php?title=StringToClipboard): SUP NVSE
- [`Sv_Capitalize`](https://geckwiki.com/index.php?title=Sv_Capitalize): AnhNVSE
- [`Sv_Compare`](https://geckwiki.com/index.php?title=Sv_Compare): xNVSE
- [`Sv_Construct`](https://geckwiki.com/index.php?title=Sv_Construct): xNVSE
- [`Sv_Count`](https://geckwiki.com/index.php?title=Sv_Count): xNVSE
- [`Sv_Destruct`](https://geckwiki.com/index.php?title=Sv_Destruct): xNVSE
- [`Sv_Erase`](https://geckwiki.com/index.php?title=Sv_Erase): xNVSE
- [`Sv_Find`](https://geckwiki.com/index.php?title=Sv_Find): xNVSE
- [`Sv_GetChar`](https://geckwiki.com/index.php?title=Sv_GetChar): xNVSE
- [`Sv_Insert`](https://geckwiki.com/index.php?title=Sv_Insert): xNVSE
- [`Sv_Join`](https://geckwiki.com/index.php?title=Sv_Join): itr-nvse
- [`Sv_Length`](https://geckwiki.com/index.php?title=Sv_Length): xNVSE
- [`Sv_PadEnd`](https://geckwiki.com/index.php?title=Sv_PadEnd): AnhNVSE
- [`Sv_PadStart`](https://geckwiki.com/index.php?title=Sv_PadStart): AnhNVSE
- [`Sv_Percentify`](https://geckwiki.com/index.php?title=Sv_Percentify): xNVSE
- [`Sv_RegexMatch`](https://geckwiki.com/index.php?title=Sv_RegexMatch): JIP LN NVSE
- [`Sv_RegexReplace`](https://geckwiki.com/index.php?title=Sv_RegexReplace): JIP LN NVSE
- [`Sv_RegexSearch`](https://geckwiki.com/index.php?title=Sv_RegexSearch): JIP LN NVSE
- [`Sv_Replace`](https://geckwiki.com/index.php?title=Sv_Replace): xNVSE
- [`Sv_Reverse`](https://geckwiki.com/index.php?title=Sv_Reverse): itr-nvse
- [`Sv_Set`](https://geckwiki.com/index.php?title=Sv_Set): xNVSE
- [`Sv_Split`](https://geckwiki.com/index.php?title=Sv_Split): xNVSE
- [`Sv_SubString`](https://geckwiki.com/index.php?title=Sv_SubString): xNVSE
- [`Sv_ToLower`](https://geckwiki.com/index.php?title=Sv_ToLower): xNVSE
- [`Sv_ToNumeric`](https://geckwiki.com/index.php?title=Sv_ToNumeric): xNVSE
- [`Sv_ToUpper`](https://geckwiki.com/index.php?title=Sv_ToUpper): xNVSE
- [`Sv_TrimStr`](https://geckwiki.com/index.php?title=Sv_TrimStr): itr-nvse
- [`Tanh`](https://geckwiki.com/index.php?title=Tanh): AnhNVSE
- [`TextToQRCode`](https://geckwiki.com/index.php?title=TextToQRCode): SUP NVSE
- [`ToANSIChar`](https://geckwiki.com/index.php?title=ToANSIChar): ShowOff xNVSE
- [`ToNumber`](https://geckwiki.com/index.php?title=ToNumber): xNVSE
- [`ToString`](https://geckwiki.com/index.php?title=ToString): xNVSE
- [`TranslitText`](https://geckwiki.com/index.php?title=TranslitText): SUP NVSE
- [`UpdateTubeMesh`](https://geckwiki.com/index.php?title=UpdateTubeMesh): AnhNVSE
- [`V3Crossproduct`](https://geckwiki.com/index.php?title=V3Crossproduct): xNVSE
- [`V3CrossproductAlt`](https://geckwiki.com/index.php?title=V3CrossproductAlt): AnhNVSE
- [`V3CrossproductEx`](https://geckwiki.com/index.php?title=V3CrossproductEx): xNVSE
- [`V3Dotproduct`](https://geckwiki.com/index.php?title=V3Dotproduct): AnhNVSE
- [`V3Length`](https://geckwiki.com/index.php?title=V3Length): xNVSE
- [`V3Lerp`](https://geckwiki.com/index.php?title=V3Lerp): AnhNVSE
- [`V3Mult`](https://geckwiki.com/index.php?title=V3Mult): AnhNVSE
- [`V3MultByScalar`](https://geckwiki.com/index.php?title=V3MultByScalar): AnhNVSE
- [`V3Normalize`](https://geckwiki.com/index.php?title=V3Normalize): xNVSE
- [`V3NormalizeAlt`](https://geckwiki.com/index.php?title=V3NormalizeAlt): AnhNVSE
- [`V3NormalizeEx`](https://geckwiki.com/index.php?title=V3NormalizeEx): xNVSE
