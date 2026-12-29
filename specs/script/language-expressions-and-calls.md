---
topic: language-expressions-and-calls
system: script
status: draft
---

# The script language: comments, conditions, operators and function calls

## Scope

How a line of the script language of Fallout 3 and New Vegas is read: letter case, comments, the if family, the operators, how a function is called with and without a reference, and what the script extender adds to these, as the pages of the editor's wiki state it. Kinds of script are in [language-script-types-and-blocks](language-script-types-and-blocks.md), variables in [language-variables-and-values](language-variables-and-values.md). Single functions have their own specs.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Scripting for Beginners | https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 | 2026-11-21 |
| GECK Wiki, Function syntax | https://geckwiki.com/index.php?title=Function_syntax&oldid=21547 | 2026-11-21 |
| GECK Wiki, Reference functions | https://geckwiki.com/index.php?title=Reference_functions&oldid=20613 | 2026-11-21 |
| GECK Wiki, Calling reference | https://geckwiki.com/index.php?title=Calling_reference&oldid=31460 | 2026-11-21 |
| GECK Wiki, Reference scripts | https://geckwiki.com/index.php?title=Reference_scripts&oldid=20612 | 2026-11-21 |
| GECK Wiki, Non-reference scripts | https://geckwiki.com/index.php?title=Non-reference_scripts&oldid=5324 | 2026-11-21 |
| GECK Wiki, Encapsulation | https://geckwiki.com/index.php?title=Encapsulation&oldid=13200 | 2026-11-21 |
| GECK Wiki, Using Bitmasks | https://geckwiki.com/index.php?title=Using_Bitmasks&oldid=30687 | 2026-11-21 |

## Claims

**Text of a script**

### C1

- claim: The language does not tell upper case from lower case.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that declares a variable in lower case, uses it in upper case and is refused by the editor.

### C2

- claim: A semicolon starts a comment that runs to the end of its line, and the compiler ignores it. The unextended language has no comment that spans lines.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line with a semicolon after which a function call is still compiled and run.

### C3

- claim: xNVSE from version 6.2.1 accepts block comments that open with a slash and an asterisk and close with an asterisk and a slash. Without it, or with an older version, only a line that begins with one of the two markers is dropped, as an invalid line; the page does not say what happens to the lines between.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script compiled by the unextended editor in which a line that begins with the opening marker and carries a function call after it still runs that call.

### C4

- claim: Many functions and keywords have aliases, shorter or alternative names that mean exactly the same; the page's case is scaonactor for StopCombatAlarmOnActor.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script using an alias that compiles to something different from the same script using the full name.

**Conditions**

### C5

- claim: An if statement is the keyword if followed by an expression, and it ends at the keyword endif. Its body runs when the expression gives a value other than 0. Between the two, elseif lines, each with an expression of its own, and an else may stand; the first branch whose expression is not 0 runs, an else runs when every earlier expression gave 0, and after a branch has run the script goes on behind the endif.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An if whose first expression is 1 and whose elseif expression is also 1, in which both bodies run in the original game.

### C6

- claim: Only an if needs an endif; elseif and else are closed by the endif of the if they belong to. An if may stand inside the body of another, each with its own endif.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script with an elseif followed by an endif of its own and a second endif for the if that the editor compiles.

### C7

- claim: The language has no switch or case statement.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A switch statement in a script that the unextended editor compiles.

**Operators**

### C8

- claim: The arithmetic operators are plus, minus, the asterisk for multiplication, the slash for division and the percent sign for the remainder of a division.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An expression with a percent sign that the unextended editor refuses.

### C9

- claim: The comparison operators are equal (two equal signs), not equal (an exclamation mark and an equal sign), greater, less, greater or equal and less or equal. Each gives 1 when the comparison holds and 0 when it does not, and never another value.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A set statement in the original game that stores the result of a true comparison and reads back a value other than 1.

### C10

- claim: The logical operators are and (two ampersands) and or (two vertical bars); each gives 1 or 0. There is no operator for not and none for exclusive or: comparing a value with 0 stands in for not, and the result of or minus the result of and stands in for exclusive or.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script with an exclamation mark before a variable as a not that the unextended editor compiles.

### C11

- claim: Parentheses group parts of an expression and fix the order in which its operators are worked out.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An expression in the original game whose value is the same with and without parentheses placed around a sum that is then multiplied.

### C12

- claim: In an expression the value a function returns stands in the place of the call; it can be compared, computed with or stored in a variable.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Function_syntax&oldid=21547 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A set statement in the original game that stores a function call and reads back something other than what the function returns.

**Calling a function**

### C13

- claim: A call is, in this order: optionally a reference and a period, the function name, and the arguments. Arguments are separated from the name and from each other by white space, by a comma, or by both. An optional argument may be left out and then takes its default.
- tag: documented
- source: https://geckwiki.com/index.php?title=Function_syntax&oldid=21547
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call written with commas between its arguments that the editor refuses or compiles differently from the same call written with spaces.

### C14

- claim: Most functions are reference functions: they act on one reference, which has to be known when they run. The others act on no particular reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Reference_functions&oldid=20613
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A count over the function pages of the wiki in which fewer than half of the functions are marked as taking a reference.

### C15

- claim: A reference function written without a reference acts on the reference the script itself runs on. This short form is open to reference scripts only; in a non-reference script every reference function has to name its reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Reference_functions&oldid=20613
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 (saved 2026-11-21), https://geckwiki.com/index.php?title=Reference_scripts&oldid=20612 (saved 2026-11-21), https://geckwiki.com/index.php?title=Non-reference_scripts&oldid=5324 (saved 2026-11-21), https://geckwiki.com/index.php?title=Calling_reference&oldid=31460 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quest script that calls a reference function without a reference and that the editor compiles without complaint.

### C16

- claim: The short form also works for a scripted item that lies in an inventory and so has no reference in the world.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An object script on an item in a container whose call of a reference function without a reference does nothing in the original game.

### C17

- claim: The reference of a call is named in one of two ways: by the editor id of the reference, which only persistent references can be named by, or by a ref variable that holds the reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Reference_functions&oldid=20613 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that names a non-persistent reference by its editor id before a period and that the editor compiles.

### C18

- claim: In the unextended language a function call cannot itself be the reference of another call and cannot itself be an argument of another call; such a line does not compile. The value has to go into a variable first and the variable is then used.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line in which one function call is written directly as the argument of another and that the unextended editor compiles.

### C19

- claim: The reference a script was started on is given by GetSelf and by GetSelfAlt.
- tag: documented
- source: https://geckwiki.com/index.php?title=Calling_reference&oldid=31460
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call of GetSelf in an object script on a persistent reference in the original game that gives another reference.

### C20

- claim: The player is a reference built into the game and can always be named by the word player, whatever files are loaded. PlayerREF means the same in nearly every case.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An editor session with a single plugin that has no master, in which a script naming player does not compile.

### C21

- claim: Some functions work in the console only and cannot be written in a script. The function Console of the JIP LN plugin runs any of them from a script, and a few have script versions of their own, such as Con_SCOF.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A console-only function written by its plain name in a script that the unextended editor compiles.

**What the script extender adds**

### C22

- claim: In the expressions of the script extender three kinds of bracket have a use: parentheses make one value of a whole function call with its arguments, curly braces let a function call with its arguments stand as one argument of another call, and square brackets after an array give the element at an index or key and can follow one another for nested arrays. The page marks itself as incomplete.
- tag: documented
- source: https://geckwiki.com/index.php?title=Encapsulation&oldid=13200
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An expression under xNVSE in which a call in curly braces as an argument is refused by the compiler.

### C23

- claim: xNVSE accepts whole numbers written in binary, with the prefix 0b before the digits.
- tag: documented
- source: https://geckwiki.com/index.php?title=Using_Bitmasks&oldid=30687
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script compiled with xNVSE in which 0b101 does not give 5.

### C24

- claim: The expressions of the script extender have bitwise and (one ampersand), bitwise or (one vertical bar), shift left and shift right (two less-than or two greater-than signs), and an or that assigns back to its left side. Bits are counted from 0 at the lowest bit. A shift fills the places it frees with zeros.
- tag: documented
- source: https://geckwiki.com/index.php?title=Using_Bitmasks&oldid=30687
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An extender expression that shifts 40 left by 2 and does not give 160, or combines 40 and 90 with bitwise and and does not give 8.

### C25

- claim: An int value is usually handled as 32 bits and so carries up to 32 separate flags.
- tag: documented
- source: https://geckwiki.com/index.php?title=Using_Bitmasks&oldid=30687
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A flag at bit 31 of a value stored in an int variable under xNVSE that is lost on reading it back.

### C26

- claim: In the plain language `||` is worked out before `&&`, and operators of one rank from left to right. The language of the script extender has `&&` first.
- tag: observed
- source: observation:script-operator-order
- method: compared the expressions of the text with the postfix form in the bytes, in every script where the order matters
- tried: rung 1: no page of this group ranks the operators; xnvse-expressions C3 ranks those of the extender. Rung 2: request script-operator-order.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that the original editor compiles, with `a || b && c` and no brackets, in whose bytes the `&&` stands before the `||`.

### C27

- claim: A text of one word can stand without quotation marks, a word of a list can stand between them, a name can begin with a digit, and a result script can declare variables.
- tag: observed
- source: observation:script-words-as-they-are
- method: compiled each text that has one of the four and compared the program with the bytes
- tried: rung 1: the pages show only the usual forms. Rung 2: request script-words-as-they-are.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script of the games that has one of the four and whose bytes hold something else than the same script in the usual form.

## Open questions

- One page says an int is usually 32 bits and holds 32 flags; the page on int says an int variable is stored as a double-precision number, which holds whole numbers well beyond 32 bits. The two may both be right: the pages of the extender's bit functions give 32 bits for the numbers those functions take, whatever the variable can hold. How many bits survive in an int variable is not settled; both are kept. The request is [script-int-variable-width](../observations/script-int-variable-width.md).
- Which of two comparisons in a row comes first (`a == b == c`)? No page says it and no script of the games has it.
- Does the right side of an and or of an or run when the left side already decides the result? No page of this group says. The request is [script-arithmetic-edges](../observations/script-arithmetic-edges.md), which also asks for a division by zero and for the remainder of negative numbers and of fractions.
- In which order are the arguments of a call worked out?
- Is there a limit on the length of a line, on the length of a script, or on how deeply ifs may be nested? No page of this group gives one.
- Which further statements does the unextended language have (for instance a way to leave a block early)? The pages of this group do not list the keywords. What `return` ends is asked in [script-order-in-a-frame](../observations/script-order-in-a-frame.md).
- Does division of two whole numbers give a fraction before it is stored? The page on int rounds at storing only. The request is [script-arithmetic-edges](../observations/script-arithmetic-edges.md).
- Are commas between arguments truly the same as spaces in every position, also after the function name?
