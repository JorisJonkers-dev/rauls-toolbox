---
topic: xnvse-string-formatting
system: script
status: draft
---

# Format strings of the game and of the script extender

## Scope

How a format string and its arguments become a text in commands that take one: the specifiers of the game itself and those the script extenders add. The functions that take format strings are in their own family files.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, String Formatting | https://geckwiki.com/index.php?title=String_Formatting | 2026-11-21 |

## Claims

**The model**

### C1

- claim: A format string is followed by zero to 20 arguments. Percent signs in the string mark places where an argument is inserted or a special character is produced.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A command accepts a format string with 21 arguments.

### C2

- claim: The number of specifiers that take an argument has to equal the number of arguments given.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string with two specifiers and one argument formats without fault.

**Specifiers of the game itself**

### C3

- claim: A percent sign, an optional least width, a point, a count of decimals and the letter f formats a number with that many decimals, padded on the left to the width. With a point and 2 the value 3.1415926535 becomes 3.14.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The specifier with a point and 0 shows a fraction.

### C4

- claim: The letter g formats a number as a whole number. From 1,000,000 upward the original shows it in scientific notation instead.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The value 1000000 formats as seven digits with g in the original.

### C5

- claim: A point, a count and the letter e formats a number in scientific notation with that many decimals.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The value 123000 with three decimals formats without an exponent.

### C6

- claim: Two percent signs give one percent sign.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two percent signs give two.

### C7

- claim: Four switches may follow the percent sign in any order: a plus sign shows a sign on positive numbers, a space leaves a blank in front of positive numbers, a minus sign aligns to the left within the width, and a zero pads with zeros instead of blanks.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The zero switch pads with blanks.

### C8

- claim: The game also knows codes for traits of the player character (name, race, sex, pronouns) and codes that stand for the key bound to a control. They are documented on pages of their own.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A format string cannot name the key bound to a control.

**Specifiers added by the script extenders**

### C9

- claim: The letter a inserts the character with the given ASCII code. The code of a percent sign is likely to crash the original, because a lone percent sign is not valid.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The code 65 inserts something other than a capital A.

### C10

- claim: A capital B switches blue text on and a small b switches it off, for console output only.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Text between the two shows in the normal colour in the console.

### C11

- claim: The letter c takes two arguments, a form and an index. For a faction it inserts the male title of rank number index. For ammunition it inserts the full name for index 0, the short name for 1 and the abbreviation for 2.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Index 1 for an ammunition form inserts its full name.

### C12

- claim: The letter e inserts nothing. It exists because the script compiler refuses an empty string literal as an argument.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string that is only this specifier gives a text of one or more characters.

### C13

- claim: The letter i inserts the form id of the given form or reference. When a reference variable points to a reference that is not loaded, the original inserts eight zeros although the variable is not empty.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For an unloaded reference the original inserts its real id.

### C14

- claim: The letter k inserts the name of the key with the given DirectInput scan code.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The code 57 inserts something other than the space bar's name.

### C15

- claim: The letter n inserts the name of the given form or reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It inserts the editor id.

### C16

- claim: The letter p followed by o, p or s inserts a pronoun for the given actor by sex: object form, possessive form, or subject form.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The three second letters give the same word.

### C17

- claim: The letter q inserts a double quote; the letter r ends the line.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The letter q inserts nothing.

### C18

- claim: The letter v inserts the name of the actor value with the given code.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It inserts the code as a number.

### C19

- claim: The letter x inserts a whole number in hexadecimal. One digit from 0 to 9 right after it is the least width, filled with zeros: width 4 and the value 255 give 00FF.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Width 4 and the value 255 give FF.

### C20

- claim: The letter z inserts the content of a string variable. It exists only in the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The specifier inserts the variable's id number.

### C21

- claim: A percent sign and an opening brace takes one argument. When that argument is zero, everything up to the matching percent sign and closing brace is left out, and the arguments of specifiers inside the left-out part are skipped.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With a zero argument, a specifier after the closing brace receives the argument that belonged to a skipped specifier.

### C22

- claim: The specifiers e, q and r also work inside any ordinary string literal, where they give nothing, a double quote and a line end.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plain string argument shows the two characters of the q specifier as they are.

### C23

- claim: As another way to build text, functions of the New Vegas extender accept strings joined with a plus sign and values turned into text with the dollar-sign operator.
- tag: documented
- source: https://geckwiki.com/index.php?title=String_Formatting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The extender's print function refuses a joined string.

## Open questions

- The hexadecimal form of a form id wider than eight digits. The page describes eight zeros for an unloaded reference; this engine's ids can be wider (ADR 0049), and a function that prints an id prints as many digits as it has.
- Whether an upper-case and a lower-case specifier letter are the same, apart from the blue-text pair.
