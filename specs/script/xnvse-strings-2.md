---
topic: xnvse-strings-2
system: script
status: draft
---

# xNVSE script functions: string conversion, character tests, and names read as strings

## Scope

The functions of the script extender that convert between strings and numbers, work on single character codes, and return a name, a form id, a game setting or another script's string variable as a string, as their reference pages give them. The string variable itself and most Sv functions are in xnvse-strings-1. File paths, the regular expression check and the functions that set names and paths are in xnvse-strings-3. Format strings are in xnvse-string-formatting.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, ToString | https://geckwiki.com/index.php?title=ToString | 2026-11-21 |
| GECK Wiki, Tutorial: String Variables 6 | https://geckwiki.com/index.php?title=Tutorial:_String_Variables_6 | 2026-11-21 |
| GECK Wiki, Tutorial: String Variables 10 | https://geckwiki.com/index.php?title=Tutorial:_String_Variables_10 | 2026-11-21 |
| GECK Wiki, ToNumber | https://geckwiki.com/index.php?title=ToNumber | 2026-11-21 |
| GECK Wiki, NumToHex | https://geckwiki.com/index.php?title=NumToHex | 2026-11-21 |
| GECK Wiki, IntToBin | https://geckwiki.com/index.php?title=IntToBin | 2026-11-21 |
| GECK Wiki, AsciiToChar | https://geckwiki.com/index.php?title=AsciiToChar | 2026-11-21 |
| GECK Wiki, CharToAscii | https://geckwiki.com/index.php?title=CharToAscii | 2026-11-21 |
| GECK Wiki, IsDigit | https://geckwiki.com/index.php?title=IsDigit | 2026-11-21 |
| GECK Wiki, IsLetter | https://geckwiki.com/index.php?title=IsLetter | 2026-11-21 |
| GECK Wiki, IsPrintable | https://geckwiki.com/index.php?title=IsPrintable | 2026-11-21 |
| GECK Wiki, IsPunctuation | https://geckwiki.com/index.php?title=IsPunctuation | 2026-11-21 |
| GECK Wiki, IsUpperCase | https://geckwiki.com/index.php?title=IsUpperCase | 2026-11-21 |
| GECK Wiki, ToLower | https://geckwiki.com/index.php?title=ToLower | 2026-11-21 |
| GECK Wiki, ToUpper | https://geckwiki.com/index.php?title=ToUpper | 2026-11-21 |
| GECK Wiki, ActorValueToString | https://geckwiki.com/index.php?title=ActorValueToString | 2026-11-21 |
| GECK Wiki, ActorValueToStringC | https://geckwiki.com/index.php?title=ActorValueToStringC | 2026-11-21 |
| GECK Wiki, GetName | https://geckwiki.com/index.php?title=GetName | 2026-11-21 |
| GECK Wiki, GetNameOfClass | https://geckwiki.com/index.php?title=GetNameOfClass | 2026-11-21 |
| GECK Wiki, GetRaceName | https://geckwiki.com/index.php?title=GetRaceName | 2026-11-21 |
| GECK Wiki, GetKeyName | https://geckwiki.com/index.php?title=GetKeyName | 2026-11-21 |
| GECK Wiki, GetFactionRankNames | https://geckwiki.com/index.php?title=GetFactionRankNames | 2026-11-21 |
| GECK Wiki, GetFactionRankFemaleNames | https://geckwiki.com/index.php?title=GetFactionRankFemaleNames | 2026-11-21 |
| GECK Wiki, GetNthFactionRankName | https://geckwiki.com/index.php?title=GetNthFactionRankName | 2026-11-21 |
| GECK Wiki, GetNthModName | https://geckwiki.com/index.php?title=GetNthModName | 2026-11-21 |
| GECK Wiki, GetFalloutDirectory | https://geckwiki.com/index.php?title=GetFalloutDirectory | 2026-11-21 |
| GECK Wiki, GetFormIDString | https://geckwiki.com/index.php?title=GetFormIDString | 2026-11-21 |
| GECK Wiki, GetRawFormIDString | https://geckwiki.com/index.php?title=GetRawFormIDString | 2026-11-21 |
| GECK Wiki, GetStringGameSetting | https://geckwiki.com/index.php?title=GetStringGameSetting | 2026-11-21 |
| GECK Wiki, GetStringVariable | https://geckwiki.com/index.php?title=GetStringVariable | 2026-11-21 |

## Claims

**Strings and numbers**

### C1

- claim: `ToString` takes one expression of any type and returns a string. A number gives its text form. A form or reference gives its name when it has one, and otherwise its form id in hexadecimal. The short form is a dollar sign written before the expression.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C2

- claim: For a form without a name, `ToString` returns the form id in hexadecimal; the tutorial's example shows eight digits in upper case.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToString
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_String_Variables_6 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `ToString` on a form that has no name returns an empty string.

### C3

- claim: `ToNumber` takes ToConvert (string), an optional switch for hexadecimal, and an optional switch reportError that is 0 by default. It returns a float: the number written in the string. The short form is a hash sign written before the expression. The reportError parameter exists since version 6.2.9 of xNVSE.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToNumber
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C4

- claim: With the hexadecimal switch set, `ToNumber` reads the string as a hexadecimal number. A string that starts with 0x is read as hexadecimal without the switch.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToNumber
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_String_Variables_10 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string of hexadecimal digits that starts with 0x converts to 0 when the switch is not set.

### C5

- claim: With reportError set, a string that cannot be converted raises an extender error that the script can catch with TestExpr.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToNumber
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A failed conversion with reportError set raises no error.

### C6

- claim: `NumToHex` takes ToConvert (integer), an optional WidthToPadTo (integer, 8 by default) and an optional switch AddPrefix (0 by default). It returns a string: the number in hexadecimal, padded to the width. The alias is `IntToHex`. The alias and AddPrefix exist since version 6.2.9 of xNVSE.
- tag: documented
- source: https://geckwiki.com/index.php?title=NumToHex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C7

- claim: A width smaller than the number needs is raised to what the number needs. The largest width is 8 characters. With AddPrefix set, the result starts with 0x.
- tag: documented
- source: https://geckwiki.com/index.php?title=NumToHex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A width of 1 cuts a number that needs two hexadecimal digits down to one digit.

### C8

- claim: `IntToBin` takes ToConvert (integer), an optional WidthToPadTo (integer, 32 by default) and an optional switch AddPrefix (0 by default). It returns a string: the number in binary. A width that is too small is raised to what the number needs. The largest width is 32. With AddPrefix set, the result starts with 0b. It exists since version 6.2.9.
- tag: documented
- source: https://geckwiki.com/index.php?title=IntToBin
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C9

- claim: The example of `IntToBin` passes the number 42 and a second argument of 1 and shows a result of six binary digits with the 0b prefix. That result fits the syntax line only if the second argument were AddPrefix, not the width. The page does not resolve this.
- tag: documented
- source: https://geckwiki.com/index.php?title=IntToBin
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A call with a number and a second argument of 1 returns the binary digits without a prefix.

**Single characters**

### C10

- claim: `AsciiToChar` takes one integer, an ASCII code in decimal, and returns a string that holds the one character with that code.
- tag: documented
- source: https://geckwiki.com/index.php?title=AsciiToChar
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C11

- claim: `CharToAscii` takes one string and returns an integer: the ASCII code of its first character. Further characters in the string are ignored.
- tag: documented
- source: https://geckwiki.com/index.php?title=CharToAscii
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string of two characters gives a result that differs from the code of its first character.

### C12

- claim: `IsDigit` takes one integer, a character's ASCII code, and returns 1 when the character is a digit.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsDigit
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C13

- claim: `IsLetter` takes one integer, a character's code, and returns 1 when the character is a letter.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsLetter
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C14

- claim: `IsPrintable` takes one integer, a character's code, and returns 1 when the character can be printed, that is, when it is not a control character.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsPrintable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C15

- claim: `IsPunctuation` takes one integer, a character's code, and returns 1 when the character is a punctuation mark.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsPunctuation
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C16

- claim: `IsUpperCase` takes one integer, a character's code, and returns 1 when the character is an upper-case letter.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsUpperCase
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C17

- claim: `ToLower` takes one integer, a character's code, and returns an integer: the code of the same character in lower case.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToLower
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C18

- claim: `ToUpper` takes one integer, a character's code, and returns an integer: the code of the same character in upper case.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToUpper
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C19

- claim: The tutorial's example gives 141 as the result of `ToLower` for the code 65, and then turns that result into a lower-case letter a. The decimal ASCII code of that letter is 97; 141 is the same code in octal. The reference page does not explain this.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_10
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: `ToLower` with the argument 65 returns 141.

**Names**

### C20

- claim: `ActorValueToString` takes ActorValue (string), the name of an actor value, and returns a string: that actor value's name in the game's language. The alias is `AVString`. It cannot be used as a condition, only in a script.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActorValueToString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C21

- claim: `ActorValueToStringC` takes AVCode (integer), an actor value code, and returns a string: that actor value's name in the game's language. The alias is `AVStringC`. It cannot be used as a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActorValueToStringC
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C22

- claim: With the JIP LN plugin loaded, `ActorValueToStringC` takes a second integer, typeFilter: 0 gives the default name, 1 the full localized name, 2 the localized abbreviation.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActorValueToStringC
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the plugin loaded, the values 1 and 2 of typeFilter return the same text.

### C23

- claim: `GetName` takes one form or reference and returns its name as a string. The page marks it deprecated in favour of `LNGetName` of the JIP LN plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetName
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C24

- claim: `GetName` returns the text "<no name>" when it finds no name for the form.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetName
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetName` on a form without a name returns an empty string.

### C25

- claim: `GetName` does not return a name that was given to a single reference with SetRefName.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetName
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After SetRefName on a reference, `GetName` on that reference returns the new name.

### C26

- claim: `GetNameOfClass` returns a string: the name of the class of an actor. The actor is the calling reference, or a base form or reference passed as the one parameter.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNameOfClass
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C27

- claim: `GetRaceName` takes one actor base form and returns a string: the name of the actor's race.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRaceName
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C28

- claim: `GetKeyName` takes KeyCode (integer), a DirectInput scan code, and returns a string: the name of that key. The tutorial gives `GetKey` as another name for it; the reference page does not.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetKeyName
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C29

- claim: `GetFactionRankNames` takes one faction and returns an array that holds the male name of every rank as a string. The example shows an array with integer keys that start at 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFactionRankNames
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C30

- claim: `GetFactionRankFemaleNames` takes one faction and returns an array that holds the female name of every rank as a string. Its syntax line labels the parameter as an actor, while the description and the sister page say faction.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFactionRankFemaleNames
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C31

- claim: `GetNthFactionRankName` takes Target (faction), WhichRank (integer) and an optional switch Female, and returns a string: the name of that rank. It returns the male name unless Female is set.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNthFactionRankName
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C32

- claim: `GetNthModName` takes ModIndex (integer) and returns a string: the file name of the active mod loaded at that index. The index is a plain integer, not a hexadecimal string.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNthModName
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C33

- claim: `GetFalloutDirectory` takes no parameters and returns a string: the path of the game's main folder on the user's machine. The example shows a trailing backslash.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFalloutDirectory
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Form ids, settings and variables**

### C34

- claim: `GetFormIDString` takes one form or reference and returns its form id as a hexadecimal string. The page's example turns the string back into a number with `ToNumber` and the hexadecimal switch.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFormIDString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C35

- claim: `GetFormIDString` does not compile when the parameter is a form or reference written by name. It needs a reference variable.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFormIDString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with an editor id as parameter compiles.

### C36

- claim: `GetRawFormIDString` takes one reference variable or array element and returns the form id it holds as a hexadecimal string, whether or not that id is a valid form.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRawFormIDString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C37

- claim: `GetRawFormIDString` with a form or reference written by name compiles but returns 00000000 in the game.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRawFormIDString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with an editor id as parameter returns that form's id.

### C38

- claim: The pages warn that a form id read this way can differ after the next game load, because it depends on the load order.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFormIDString
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetRawFormIDString (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A form id string taken from a form of a plugin stays valid when that plugin moves in the load order.

### C39

- claim: `GetStringGameSetting` takes SettingName (string) and returns a string: the value of that string game setting.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetStringGameSetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C40

- claim: `GetStringVariable` takes VarName (string) and an optional Parent (a scripted object or quest), and returns the text of the string variable with that name in the script of the calling reference or of Parent. It exists since version 6.4.6. The result is a string: the description and the example, which stores it in a string variable, both say so; the label of a form in the syntax line is taken for a slip.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetStringVariable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C41

- claim: When the object is held as a base form, such as a quest, `GetStringVariable` needs the Parent parameter; the calling-reference form does not work for it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetStringVariable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call on a variable that holds a base form, written as a calling reference, returns the variable's text.

## Open questions

- No page of this family states an opcode.
- The pages do not say how many digits `GetFormIDString` returns. The documented interface treats a form id as a 32-bit number of eight hexadecimal digits whose leading two digits are the load order index; this engine's form ids are wider, so the string form for a wider id is not covered by any page.
- The pages do not say what the name functions return for an object that has no such name, except for `GetName`.
- The pages do not say what `GetNthModName` returns for an index with no mod, nor what `GetNthFactionRankName` returns for a rank that does not exist.
