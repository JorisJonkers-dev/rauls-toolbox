---
topic: xnvse-strings-1
system: script
status: draft
---

# xNVSE script functions: string variables and the Sv functions that search and change them

## Scope

The string variable of the script extender as its reference page and tutorial describe it (what it holds, how it is assigned, copied, compared, joined, destroyed and saved), the assignment and condition commands Let and Eval that string variables need, and the functions with the Sv prefix that build, measure, search and change a string variable in place. Format strings are in xnvse-string-formatting. Conversions, character tests and the functions that return names, form ids and settings are in xnvse-strings-2. The Sv functions that return a new string or an array, the regular expression check, file paths and the functions that set names and paths are in xnvse-strings-3.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, String Variable | https://geckwiki.com/index.php?title=String_Variable | 2026-11-21 |
| GECK Wiki, Tutorial: String Variables 2 | https://geckwiki.com/index.php?title=Tutorial:_String_Variables_2 | 2026-11-21 |
| GECK Wiki, Tutorial: String Variables 3 | https://geckwiki.com/index.php?title=Tutorial:_String_Variables_3 | 2026-11-21 |
| GECK Wiki, Tutorial: String Variables 4 | https://geckwiki.com/index.php?title=Tutorial:_String_Variables_4 | 2026-11-21 |
| GECK Wiki, Tutorial: String Variables 5 | https://geckwiki.com/index.php?title=Tutorial:_String_Variables_5 | 2026-11-21 |
| GECK Wiki, Tutorial: String Variables 6 | https://geckwiki.com/index.php?title=Tutorial:_String_Variables_6 | 2026-11-21 |
| GECK Wiki, Tutorial: String Variables 7 | https://geckwiki.com/index.php?title=Tutorial:_String_Variables_7 | 2026-11-21 |
| GECK Wiki, Tutorial: String Variables 8 | https://geckwiki.com/index.php?title=Tutorial:_String_Variables_8 | 2026-11-21 |
| GECK Wiki, Tutorial: String Variables 9 | https://geckwiki.com/index.php?title=Tutorial:_String_Variables_9 | 2026-11-21 |
| GECK Wiki, Tutorial: String Variables 10 | https://geckwiki.com/index.php?title=Tutorial:_String_Variables_10 | 2026-11-21 |
| GECK Wiki, Let | https://geckwiki.com/index.php?title=Let | 2026-11-21 |
| GECK Wiki, Eval | https://geckwiki.com/index.php?title=Eval | 2026-11-21 |
| GECK Wiki, Sv Compare | https://geckwiki.com/index.php?title=Sv_Compare | 2026-11-21 |
| GECK Wiki, Sv Construct | https://geckwiki.com/index.php?title=Sv_Construct | 2026-11-21 |
| GECK Wiki, Sv Count | https://geckwiki.com/index.php?title=Sv_Count | 2026-11-21 |
| GECK Wiki, Sv Destruct | https://geckwiki.com/index.php?title=Sv_Destruct | 2026-11-21 |
| GECK Wiki, Sv Erase | https://geckwiki.com/index.php?title=Sv_Erase | 2026-11-21 |
| GECK Wiki, Sv Find | https://geckwiki.com/index.php?title=Sv_Find | 2026-11-21 |
| GECK Wiki, Sv GetChar | https://geckwiki.com/index.php?title=Sv_GetChar | 2026-11-21 |
| GECK Wiki, Sv Insert | https://geckwiki.com/index.php?title=Sv_Insert | 2026-11-21 |
| GECK Wiki, Sv Length | https://geckwiki.com/index.php?title=Sv_Length | 2026-11-21 |
| GECK Wiki, Sv Replace | https://geckwiki.com/index.php?title=Sv_Replace | 2026-11-21 |
| GECK Wiki, Sv Set | https://geckwiki.com/index.php?title=Sv_Set | 2026-11-21 |
| GECK Wiki, Sv SubString | https://geckwiki.com/index.php?title=Sv_SubString | 2026-11-21 |

## Claims

**The string variable**

### C1

- claim: A string variable is a script variable, declared with the keyword `string_var`, that stores text. Version 4 of the script extender added it. One string variable holds at most 16,384 characters.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Variable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script stores a text of more than 16,384 characters in one string variable and reads all of it back.

### C2

- claim: A string variable is not the text itself. It refers to a string that the extender keeps, and the extender writes those strings to its own save file that goes with the game's save file.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_2
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string variable set before a save has no value after that save is loaded.

### C3

- claim: A string variable gets a string by assignment with `Let` from a string in quotes, from another string variable, or from a function that returns a string. User-defined functions that return a string count too.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_2
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C4

- claim: A declared string variable that was never assigned a string reads as the number 0. A plain condition on the variable is therefore false until the variable has a string.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_2
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition on a never-assigned string variable is true.

### C5

- claim: Numbers and string variables do not mix otherwise. The tutorial says never to assign a number to a string variable, nor a string to a numeric variable.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_2
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Assigning a number to a string variable gives a usable string without a conversion function.

### C6

- claim: Assignment of one string variable to another with `Let` gives the target its own copy of the text. A later change to either variable leaves the other unchanged.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_3
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After such an assignment, a change made through one variable shows in the other.

### C7

- claim: Assignment of one string variable to another with the game's own Set command makes both variables refer to one string. A change made through one of them changes what the other reads. The same holds for Set from a function that returns a string.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_3
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a Set assignment, a change made through one variable leaves the other unchanged.

### C8

- claim: The string of a string variable stays in the extender's save file after the script that owned it has stopped running. The extender removes all strings of a mod when the mod is no longer loaded. Until then only `Sv_Destruct` removes them.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_4
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Sv_Destruct (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The strings of a script that no longer runs are gone from the next save without a call to `Sv_Destruct`.

### C9

- claim: In the current extender (xNVSE), the string variables local to a user-defined function are cleaned up when the function stops running. In older versions they were not, and they were the only local variables of such a function that needed destroying by hand.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_4
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string variable local to a user-defined function still holds storage after the function returns on xNVSE.

### C10

- claim: Under `Eval`, the operators == and != compare a string variable with a string or with another string variable. The comparison ignores letter case.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_5
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two strings that differ only in letter case compare as unequal with ==.

### C11

- claim: The operator + joins strings, and += appends to a string variable. A format specifier with its arguments cannot stand inside such a sum; the script then does not compile.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Variable
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_String_Variables_7 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sum of strings that contains a format string with arguments compiles and gives the formatted text.

### C12

- claim: The game's own functions and older extender functions that take a format string do not accept a string variable directly. The variable is passed through `ToString` or its short form, the dollar sign. Newer extender functions accept the variable itself.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Variable
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_String_Variables_6 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An older function that takes a format string compiles with a bare string variable in that place.

### C13

- claim: Some functions still refuse a string variable passed through the dollar sign, among them functions injected by plugins. The tutorial's remedy is the script compiler override.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_6
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Every function that takes a format string accepts the dollar-sign form without the compiler override.

### C14

- claim: Character positions in a string count from 0. The last character is at position length minus 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Length
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_String_Variables_8 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A function that takes a position treats 1 as the first character.

### C15

- claim: A position in square brackets after a string variable gives the single character there. Two positions with a colon between them give the part from the first position to the second, both included; the reference example reads four characters with the positions 0 and 3. A negative position counts back from the end, and -1 is the last character.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_GetChar
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Sv_SubString (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The part taken with the positions 0 and 3 has three characters.

### C16

- claim: A foreach loop over a string or a string variable runs once per character, from position 0 to the end. The loop variable is a string variable that holds that one character. Break and Continue work in it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_10
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The loop variable holds the whole string, or the loop skips a character.

**Assignment and conditions**

### C17

- claim: `Let` assigns a value to a variable. Its parts are the variable, an operator and a value, each of any type. It accepts the operators := for assignment and compound forms such as +=, -=, *= and /=. It works with array variables, string variables and user-defined functions, which the game's Set command does not.
- tag: documented
- source: https://geckwiki.com/index.php?title=Let
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C18

- claim: When an assignment with `Let` fails, the extender prints a runtime error to the console that names the mod and the script, and the script goes on. A failed Set stops the script without a message.
- tag: documented
- source: https://geckwiki.com/index.php?title=Let
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A failed `Let` assignment stops the script, or prints nothing.

### C19

- claim: Several := operators may be chained in one statement; every variable in the chain gets the final value. This holds for every variable type, arrays included.
- tag: documented
- source: https://geckwiki.com/index.php?title=Let
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In a chain of two := operators only the last variable receives the value.

### C20

- claim: A plain equals sign between a variable and a value, with no command word, is a shorthand that the extender treats as `Let` with :=.
- tag: documented
- source: https://geckwiki.com/index.php?title=Let
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line of the form variable, equals sign, value does not compile or does not assign.

### C21

- claim: `Eval` takes one expression and reduces it to true or false for an if statement. It is needed to test user-defined functions and array or string expressions in an if statement, because the game's compiler does not understand them. Loops of the extender such as While do not need it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Eval
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C22

- claim: Since version 6 of xNVSE, `Eval` stops evaluating a chain of logical "and" or "or" operators as soon as the result is known.
- tag: documented
- source: https://geckwiki.com/index.php?title=Eval
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Both sides of a logical "or" run when the first side is already true, on version 6 or later.

### C23

- claim: When an expression under `Eval` fails, for example a function called on an empty reference variable, an error is printed to the console. The same failure in a plain if statement gives no message.
- tag: documented
- source: https://geckwiki.com/index.php?title=Eval
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A failing expression under `Eval` prints nothing to the console.

**Building and destroying**

### C24

- claim: `Sv_Construct` takes a format string and up to 20 format arguments, and returns the formatted text as a string for assignment to a string variable. It is not called on a reference. Without format arguments, plain assignment with `Let` does the same.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Construct
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C25

- claim: `Sv_Set` takes a format string, its format arguments, then Target (string variable), and sets the target to the formatted text. No result is documented. The page calls it deprecated in favour of `Let`.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Set
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C26

- claim: `Sv_Destruct` takes one string variable and up to nine more, all optional, and destroys the contents of each. No result is documented. A destroyed variable reads as 0 again, like one that was never assigned.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Destruct
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string variable passed to `Sv_Destruct` still reads as its old text.

**Measuring, comparing and searching**

### C27

- claim: `Sv_Length` takes ToMeasure (string variable) and returns an integer: the number of characters in it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Length
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C28

- claim: `Sv_Length` returns -1 when the string is not valid.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Length
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `Sv_Length` on a never-assigned string variable returns 0.

### C29

- claim: `Sv_Compare` takes a format string, its format arguments, ToCompareWith (string variable) and an optional switch CaseSensitive, and returns an integer. The result is 0 when the two texts are equal, 1 when the variable's text sorts before the formatted text, -1 when it sorts after, and -2 when the comparison fails.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Compare
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With a variable whose text sorts before the formatted text, the function returns -1.

### C30

- claim: `Sv_Compare` ignores letter case unless CaseSensitive is set.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Compare
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_String_Variables_5 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two texts that differ only in letter case give a non-zero result without the switch.

### C31

- claim: `Sv_Find` takes toFind (format string), its format arguments, within (string variable), and three optional integers: startPos, numChars and caseSensitiveFlag. It returns an integer: the position of the first occurrence of the text in the variable.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Find
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C32

- claim: `Sv_Find` returns -1 when the text does not occur. A match at the start returns 0, so the result cannot be used directly as true or false.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Find
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A search for a text that is absent returns 0.

### C33

- claim: `Sv_Find` ignores letter case unless caseSensitiveFlag is set.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Find
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A search without the flag fails to find a text that differs from the variable's text only in letter case.

### C34

- claim: `Sv_Count` takes toFind (format string), its format arguments, within (string variable), and three optional integers: startPos, numChars and caseSensitiveFlag. It returns an integer: how many times the text occurs in the variable. It ignores letter case unless the flag is set, and it counts occurrences inside longer words.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Count
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A text that occurs only as part of a longer word is counted as 0.

### C35

- claim: For `Sv_Find` and `Sv_Count`, the prose of the pages calls the second optional integer an end position, while the syntax line names it numChars and the tutorial calls it a search length counted from the start position. The pages do not settle which one it is.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Find
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Sv_Count (saved 2026-11-21); also read https://geckwiki.com/index.php?title=Tutorial:_String_Variables_8 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The original treats the second optional integer as an absolute end position.

### C36

- claim: `Sv_GetChar` takes Source (string variable) and Position (integer), and returns an integer: the ASCII code, 0 to 127, of the character at that position. The page says the square-bracket form replaces it. The tutorial also passes a string in quotes as the source.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_GetChar
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Changing in place**

### C37

- claim: `Sv_Erase` takes Source (string variable), StartPos (integer) and an optional HowMany (integer). It removes that many characters from the variable, starting at StartPos. Without HowMany it removes everything from StartPos to the end. It changes the variable itself and returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Erase
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C38

- claim: The tutorial says StartPos of `Sv_Erase` may also be left out and then counts as 0. The reference page does not mark it optional.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_9
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A call to `Sv_Erase` with only the string variable fails to compile.

### C39

- claim: `Sv_Insert` takes Insertion (format string), its format arguments, Target (string variable) and Position (integer). It puts the formatted text into the target before the character at that position. It changes the target itself and returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Insert
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C40

- claim: The tutorial says Position of `Sv_Insert` may be left out and then counts as 0. The reference page does not mark it optional.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_String_Variables_7
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A call to `Sv_Insert` without a position fails to compile.

### C41

- claim: `Sv_Replace` takes one format string that holds the old text, a pipe character and the new text, then its format arguments, Source (string variable), and four optional parameters: StartPos (integer), SearchLen (integer), CaseSensitive (switch) and MaxReplacements (integer). It replaces occurrences of the old text in the variable and returns an integer: the number of replacements made. It changes the variable itself.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Replace
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C42

- claim: By default `Sv_Replace` replaces every occurrence in the whole string and ignores letter case.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Replace
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call without optional parameters replaces only the first occurrence.

### C43

- claim: When `Sv_Replace` is typed in the console, an at sign stands in place of the pipe character.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_Replace
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A console call with a pipe character between old and new text replaces the text.

## Open questions

- No page of this family states an opcode.
- The pages do not say what the search and change functions do with a string variable that was never assigned, apart from `Sv_Length` returning -1 for an invalid string.
- The pages do not say what `Sv_Erase`, `Sv_Insert` and `Sv_SubString` do with a position beyond the end of the string.
- The page on the square-bracket slice form that `Sv_SubString` links to was not among the pages read; the claim on slices rests on the examples of `Sv_SubString` alone.
