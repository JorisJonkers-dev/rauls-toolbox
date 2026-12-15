---
topic: xnvse-strings-3
system: script
status: draft
---

# xNVSE script functions: derived strings, regular expressions, and setting names

## Scope

The functions of the script extender that return a changed copy of a string or split it into an array, check a regular expression, and those that take a string and store it as a form's name, editor id or rank name, as their reference pages give them. The string variable itself is in xnvse-strings-1. Conversions and the functions that read names are in xnvse-strings-2. The functions of the same reference category that read and set model, icon and texture paths and that print in debug mode are in xnvse-paths-and-logs; those that read and set another script's string variable are in xnvse-scripts-and-variables; those that set a menu trait's text are in xnvse-ui.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, SetName | https://geckwiki.com/index.php?title=SetName | 2026-11-21 |
| GECK Wiki, SetNameEx | https://geckwiki.com/index.php?title=SetNameEx | 2026-11-21 |
| GECK Wiki, Tutorial: String Variables 7 | https://geckwiki.com/index.php?title=Tutorial:_String_Variables_7 | 2026-11-21 |
| GECK Wiki, SetEditorID | https://geckwiki.com/index.php?title=SetEditorID | 2026-11-21 |
| GECK Wiki, SetNthFactionRankNameEx | https://geckwiki.com/index.php?title=SetNthFactionRankNameEx | 2026-11-21 |
| GECK Wiki, SetUIStringAlt | https://geckwiki.com/index.php?title=SetUIStringAlt | 2026-11-21 |
| GECK Wiki, Sv Percentify | https://geckwiki.com/index.php?title=Sv_Percentify | 2026-11-21 |
| GECK Wiki, Sv Split | https://geckwiki.com/index.php?title=Sv_Split | 2026-11-21 |
| GECK Wiki, Sv ToLower | https://geckwiki.com/index.php?title=Sv_ToLower | 2026-11-21 |
| GECK Wiki, Sv ToNumeric | https://geckwiki.com/index.php?title=Sv_ToNumeric | 2026-11-21 |
| GECK Wiki, Sv ToUpper | https://geckwiki.com/index.php?title=Sv_ToUpper | 2026-11-21 |
| GECK Wiki, Sv SubString | https://geckwiki.com/index.php?title=Sv_SubString | 2026-11-21 |
| GECK Wiki, ValidateRegex | https://geckwiki.com/index.php?title=ValidateRegex | 2026-11-21 |

## Claims

**Results as new strings or arrays**

### C1

- claim: `Sv_SubString` takes Source (string variable), StartPos (integer) and HowMany (integer), and returns a string: that many characters from that position. The page calls it deprecated in favour of the square-bracket form. The page does not mark which parameters are optional.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_SubString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C2

- claim: `Sv_Split` takes ToSplit (string), Delimiters (string) and an optional switch JoinDelimiters, and returns an array of the list kind that holds the parts as strings. Each character of Delimiters is a separator on its own.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Split
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C3

- claim: With JoinDelimiters set, `Sv_Split` treats the whole Delimiters text as one separator.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Split
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the switch set and a separator of several characters, the string is still split at each single character.

### C4

- claim: `Sv_Percentify` takes Source (any expression that gives a string) and returns a string in which every percent sign is doubled.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Percentify
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C5

- claim: `Sv_ToLower` takes Source (string) and returns a string with every letter in lower case.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_ToLower
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C6

- claim: `Sv_ToUpper` takes Source (string) and returns a string with every letter in upper case.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_ToUpper
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C7

- claim: `Sv_ToNumeric` takes ToConvert (string variable) and returns a float. It reads digits, a sign at the start and the letter e for scientific notation, and stops at the first character that fits none of these.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_ToNumeric
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Regular expressions**

### C8

- claim: `ValidateRegex` takes regEx (string) and an optional outErrorStrVar (string variable), and returns an integer that says whether the pattern is a valid regular expression. It exists since version 6.2.9.
- tag: documented
- source: https://geckwiki.com/index.php?title=ValidateRegex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C9

- claim: The result of `ValidateRegex` is 0 for a valid pattern and -1 when the arguments could not be read. The error codes are: 1 collation, 2 character class, 3 escape, 4 back reference, 5 square brackets, 6 parentheses, 7 braces, 8 bad content in braces, 9 range, 10 memory, 11 bad repeat, 12 complexity, 13 stack, 14 unknown.
- tag: documented
- source: https://geckwiki.com/index.php?title=ValidateRegex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A pattern with an unclosed square bracket returns a code other than 5.

### C10

- claim: On an error, when outErrorStrVar is a valid string variable, `ValidateRegex` writes a text that explains the error into it.
- tag: documented
- source: https://geckwiki.com/index.php?title=ValidateRegex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a failed check the string variable passed as second argument is unchanged.

### C11

- claim: The syntax line of `ValidateRegex` labels the result as a match of 0 or 1, while the list of return values and the example give 0 for valid and a positive error code otherwise. The list and example are taken as right here.
- tag: documented
- source: https://geckwiki.com/index.php?title=ValidateRegex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A valid pattern returns 1.

**Names and editor ids**

### C12

- claim: `SetName` takes name (string) and an optional base form, and sets the name of that base form. Without the form, on a calling reference, it sets the name of the reference's base form. No result is documented. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetName
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C13

- claim: A name set through a reference lands on the base form, so every reference of that base form shows it.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetName
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_String_Variables_7 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetName` on one reference, another reference of the same base form keeps the old name.

### C14

- claim: `SetNameEx` takes NewName (string) and ToRename (a reference variable that holds a base form), and sets that base form's name. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetNameEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C15

- claim: `SetNameEx` does not accept a string variable directly; the variable goes through `ToString` or the dollar sign. The form to rename must be held in a reference variable.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetNameEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with a bare string variable as the first parameter compiles and sets the name.

### C16

- claim: `SetNameEx` works on any base form that has a full-name field, not only on inventory items. The page names dialogue topics as an example; their topic text is the name.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetNameEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetNameEx` on a topic leaves the topic text unchanged.

### C17

- claim: `SetEditorID` takes a form and a string, and sets the form's editor id to the string. No result is documented. It exists since version 6.2.6.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEditorID
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C18

- claim: The page says `SetEditorID` is meant for forms made at run time, such as cloned forms and anonymous script functions, so that other mods can refer to them. It says not to use it on forms that the game's files define.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEditorID
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A form made at run time cannot be found under the editor id set with `SetEditorID`.

### C19

- claim: `SetNthFactionRankNameEx` takes NewName (format string), its format arguments, Target (faction), WhichRank (integer) and an optional switch Female. It sets the name of that rank. It sets the male name unless Female is set. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetNthFactionRankNameEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Menu text**

### C20

- claim: `SetUIString`, `SetUIStringEx` and `SetUIStringAlt` are in this function category as well. Their parameters, results and the fault of the two older forms with templated child tiles are stated in xnvse-ui and are not repeated here.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetUIStringAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

## Open questions

- No page of this family states an opcode.
- The pages on SetBipedIconPathAlt and SetBipedModelPathAlt, which replace the two broken biped setters, are not part of this family's page list and were not read.
- The pages do not say whether a name, editor id, icon or texture path set by these functions is kept in the save. Only the model path pages say it is not.
- The pages do not say what exactly is broken in `SetBipedIconPathEx` and `SetBipedModelPathEx`.
