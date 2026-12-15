---
topic: xnvse-expressions
system: script
status: draft
---

# xNVSE expressions: operators, precedence and the compiler override

## Scope

The expression language the script extender adds to the game's scripts: every operator with its precedence level and operand rules, what the logical operators return, how arrays and strings compare, and the older mode in which a whole block is compiled by the extender's compiler. Functions that take such expressions (Let, Eval, TestExpr, the loops) are in their own files.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, NVSE Expressions | https://geckwiki.com/index.php?title=NVSE_Expressions | 2026-11-21 |
| GECK Wiki, Script Compiler Override | https://geckwiki.com/index.php?title=Script_Compiler_Override | 2026-11-21 |
| GECK Wiki, XNVSE | https://geckwiki.com/index.php?title=XNVSE | 2026-11-21 |

## Claims

**Where expressions are allowed**

### C1

- claim: The extender's expressions are understood by the functions built for them (Let, Eval, TestExpr and others of that group), inside inline expressions, and in blocks compiled with the compiler override.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An extender operator compiles as the argument of a function of the unmodified game outside those three places.

### C2

- claim: The current extender is a continuation of the first New Vegas script extender and is meant to run mods made for the first one unchanged.
- tag: documented
- source: https://geckwiki.com/index.php?title=XNVSE
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script compiled for the first extender needs recompiling to run.

**Precedence**

### C3

- claim: Operators have precedence levels 0 to 16; a higher level binds tighter. Level 0: assignment. Level 1: logical or. Level 2: logical and, and all compound assignments. Level 3: the range colon and the pair double colon. Level 4: equal and not equal. Level 5: the four ordering comparisons.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An expression that mixes logical or with logical and, without brackets, groups the or first.

### C4

- claim: Level 6: bitwise or. Level 7: bitwise and. Level 8: the two shifts. Level 9: plus and minus. Level 10: multiply, divide and remainder. Level 11: power. Level 12: the unary operators minus, dollar, hash, star and ampersand. Level 13: logical not.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two plus three times four gives 20.

### C5

- claim: Level 14: round brackets. Level 15: the subscript in square brackets, the arrow, and the dot. Level 16: the braces that hold the parameter list of a function.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A subscript binds looser than a unary minus in front of the array.

### C6

- claim: Logical not sits one level above the other unary operators, and the compound assignments sit with logical and, not with plain assignment.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A compound assignment used inside a larger expression groups as plain assignment does.

**Assignment**

### C7

- claim: The assignment operator is a colon followed by an equals sign. It stores the right side in the variable or array element on the left, groups from the right, and its own value is the value stored, so several variables can be set in one chain.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A chain of three assignments leaves the first variable unchanged.

### C8

- claim: Assigning a string makes a copy of the text. Assigning an array makes the left side refer to the same array.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After assigning one string variable to another, changing the second changes the first.

### C9

- claim: A statement that is only a variable, one equals sign and an expression is accepted as a short form of a Let statement.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line of that form fails to compile on the current extender.

### C10

- claim: Compound assignments exist for plus, minus, multiply, divide, power, bitwise or, bitwise and, and remainder; each applies the operation to the left side and the right side and stores the result on the left.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The compound form with a power sign is refused.

**Logical operators**

### C11

- claim: In an assignment, logical or yields the left operand's number when that is not zero, else the right operand's number. An operand that is not a number (form, array, string) counts as 1 or 0. The game's own operator yields only 1 or 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Assigning 0 or 2 through the extender's operator stores 1.

### C12

- claim: Since version 6.2.5, logical and in an assignment yields 0 when the left operand is 0 and else the right operand's number: minus 5 and minus 5 gives minus 5, and 0 and minus 5 gives 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: On version 6.2.5, 1 and minus 5 stores 1.

### C13

- claim: Logical not turns a true value into false and a false one into true.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Not applied to 0 gives 0.

**Comparison**

### C14

- claim: Equal and not equal need operands that can be compared with each other. The four ordering comparisons need operands that have an order. Strings are ordered without regard to letter case.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A lower-case and an upper-case form of one word compare as different in an ordering comparison.

### C15

- claim: Before version 6.2.1, two arrays were equal only when they were the same array. From 6.2.1, two arrays are equal when their top-level contents are equal; arrays nested inside them are still compared by identity.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: On version 6.2.1, two separately built lists with the same numbers compare as not equal.

**Arithmetic and bits**

### C16

- claim: Plus adds numbers and joins strings. Minus, multiply, divide and power act on numbers. The remainder operator gives the remainder of whole-number division.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Plus applied to two strings is an error.

### C17

- claim: The bitwise operators and the two shifts turn both operands into whole numbers first.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A shift of 2.9 by 1 gives another result than a shift of 2 by 1.

### C18

- claim: Unary minus negates. A dollar sign turns a value into its text form, as the function ToString does. A hash sign turns a text into a number, as ToNumber does.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The dollar sign applied to a number yields a number.

**Arrays, strings and members**

### C19

- claim: A subscript in square brackets after an array yields the element with that key; after a string it yields the one character at that position. What stands inside the brackets is evaluated as if bracketed.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A subscript on a string yields a number.

### C20

- claim: A colon between two positions inside a subscript names a range that includes both ends. On a string it yields that part of the text; on an array it yields a copy of those elements. On a string, a negative position counts back from the end.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A range from 0 to 3 on a string yields three characters.

### C21

- claim: The double colon builds a pair of a key (number or string) and a value of any type, as array-building functions take them.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A form is accepted as the key of a pair.

### C22

- claim: A unary star takes a value out of an array: for a string-keyed array with the key named value it yields that element, otherwise the first element. A unary ampersand wraps any value into an array that holds only it.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Star applied to the result of ampersand on a form yields something other than that form.

### C23

- claim: The arrow after a string-keyed array, followed by a name, yields the element whose key is that name, the same as a subscript with that name as a string.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The arrow form and the subscript form yield different elements.

### C24

- claim: The dot calls the function on its right with the reference on its left as the caller, or reads the variable on its right from the script of the quest on its left; several dots can be chained.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Expressions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A function result cannot be followed by a dot and another function.

**The compiler override (deprecated)**

### C25

- claim: A block whose type name begins with an underscore is compiled by the extender's compiler. In such a block, array elements, string variables and nested function calls may be passed directly as arguments to functions of the game and of older extender versions, which the game's compiler refuses.
- tag: documented
- source: https://geckwiki.com/index.php?title=Script_Compiler_Override
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block with an underscore prefix is rejected as an unknown block type.

### C26

- claim: The prefix works on every block type, the function block of a user-defined function included.
- tag: documented
- source: https://geckwiki.com/index.php?title=Script_Compiler_Override
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The prefix is refused on an activation block.

### C27

- claim: In such a block a string variable may stand where a function expects a named constant such as an actor value, and the constant may also be given as its code number, also from a variable.
- tag: documented
- source: https://geckwiki.com/index.php?title=Script_Compiler_Override
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor value passed as a number from a variable reads another actor value than its code names.

### C28

- claim: In such a block, what follows a function name is read as far as it can go as that function's arguments: a comparison written after a one-argument function becomes part of the argument unless the call is bracketed.
- tag: documented
- source: https://geckwiki.com/index.php?title=Script_Compiler_Override
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In an override block, a sine of 14 compared with 1, without brackets, compares the sine with 1.

### C29

- claim: Since version 6.1 the override is deprecated in favour of inline expressions, which give the same freedom in ordinary blocks. Scripts compiled with the override still have to run.
- tag: documented
- source: https://geckwiki.com/index.php?title=Script_Compiler_Override
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin whose scripts were compiled with the override fails on the current extender.

### C30

- claim: The page warns that a long line of nested calls in an override block, though valid, sometimes crashes the original.
- tag: documented
- source: https://geckwiki.com/index.php?title=Script_Compiler_Override
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Every valid nested call runs in the original without fault.

## Open questions

- Whether the binary operators of one level group from the left, and how power groups; the page states grouping only for assignment.
- Whether logical or and logical and skip their right side when the left side decides. The page of BuildRef says that an expression evaluated by the extender stops early since version 6.0; the operator table does not say it.
- What the division of whole numbers yields, and what the remainder operator yields for negative or fractional operands.
- The saved copy of the Inline Expressions page and the Let Macro page were not read in this session; inline expressions are only named here.
