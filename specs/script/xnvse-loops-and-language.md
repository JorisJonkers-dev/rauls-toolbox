---
topic: xnvse-loops-and-language
system: script
status: draft
---

# xNVSE language features: loops, inline expressions and the second script language

## Scope

The loop statements the script extender adds to the game's script language, the features of version 6.1.0 that let extender expressions stand in ordinary lines (inline expressions, declarations inside expressions, the short assignment, dots on results), and the first part of the documented syntax of the extender's own second language. Operators are in xnvse-expressions; user-defined functions are in xnvse-events-3.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, ForEach | https://geckwiki.com/index.php?title=ForEach | 2026-11-21 |
| GECK Wiki, While | https://geckwiki.com/index.php?title=While | 2026-11-21 |
| GECK Wiki, Break | https://geckwiki.com/index.php?title=Break | 2026-11-21 |
| GECK Wiki, Continue | https://geckwiki.com/index.php?title=Continue | 2026-11-21 |
| GECK Wiki, Inline Expression | https://geckwiki.com/index.php?title=Inline_Expression | 2026-11-21 |
| GECK Wiki, Inline variable declaration | https://geckwiki.com/index.php?title=Inline_variable_declaration | 2026-11-21 |
| GECK Wiki, Let Macro | https://geckwiki.com/index.php?title=Let_Macro | 2026-11-21 |
| GECK Wiki, Chained dot syntax | https://geckwiki.com/index.php?title=Chained_dot_syntax | 2026-11-21 |
| GECK Wiki, NVSEScript | https://geckwiki.com/index.php?title=NVSEScript | 2026-11-21 |

## Claims

**While loops**

### C1

- claim: A while statement takes one expression. While the expression is true, the lines down to the matching loop statement run again and again; when it is false, the script goes on after the loop statement.
- tag: documented
- source: https://geckwiki.com/index.php?title=While
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A loop whose condition is false at the start runs its body once.

### C2

- claim: The condition is an extender expression and may hold an assignment, so a counter can be stepped and tested in the condition itself.
- tag: documented
- source: https://geckwiki.com/index.php?title=While
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A compound assignment inside a while condition is refused.

### C3

- claim: A condition that never turns false makes the original stop responding or crash at once; the extender sets no limit on the number of rounds.
- tag: documented
- source: https://geckwiki.com/index.php?title=While
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The original ends an endless loop by itself after a fixed number of rounds and plays on.

### C4

- claim: `Continue` is valid only inside a while or foreach loop. It skips the rest of the body and goes back to the head of the loop, which tests again or takes the next entry. It exists since version 4 of the extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=Continue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After Continue in a while loop, the condition is not tested again.

### C5

- claim: `Break` is valid only inside a while or foreach loop. It leaves the loop at once, whatever the condition or the remaining entries.
- tag: documented
- source: https://geckwiki.com/index.php?title=Break
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After Break, the body runs for one more entry.

**ForEach loops**

### C6

- claim: A foreach statement names a variable, then a left-pointing arrow made of a less-than sign and a minus sign, then a collection, and runs the lines down to the loop statement once per entry of the collection.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForEach
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The statement compiles with the word in at the place of the arrow.

### C7

- claim: The collection may be a container reference, an array, a string, or since version 6.2.5 a form list.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForEach
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: On version 6.2.5, a form list as the collection is refused.

### C8

- claim: For a container, the variable is a reference variable and each entry is a temporary reference to one stack of items in the container's inventory. It can be used as the caller of functions inside the loop and is no longer valid after the loop.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForEach
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A reference stored from the loop variable still names the item after the loop has ended.

### C9

- claim: For an array, the variable is an array variable and each entry is a string-keyed array with two elements: under the name key the entry's key, under the name value its value. For a list-type array the keys are 0, 1, 2 and so on.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForEach
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The loop variable holds the bare value of the entry.

### C10

- claim: For a string, the variable is a string variable and each entry is one character. For a form list, the variable is a reference variable and each entry is one form of the list, in list order.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForEach
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a string of three characters the body runs once.

### C11

- claim: Erasing the entry that the loop is on, from the array or string being walked, makes the loop go wrong in the original. The pages advise collecting the keys and erasing after the loop, building a new collection, or walking a list backwards with a while loop.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForEach
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Erasing the current entry inside the loop leaves every other entry visited exactly once in the original.

### C12

- claim: The page gives two accounts of cost: a foreach over an array builds a small temporary array for every entry and is far slower than a while loop, and, since version 6, it is only slightly slower.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForEach
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: On the current extender a foreach over a long list takes many times as long as the equal while loop.

**Features of version 6.1.0**

### C13

- claim: Since version 6.1.0, an argument of any function may be an extender expression when it is written in round brackets. Inside the brackets everything of the expression language is available: array elements, string joining, nested calls.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inline_Expression
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: On version 6.1.0, a bracketed sum as the argument of a function of the unmodified game is refused in an ordinary block.

### C14

- claim: Before version 6.1.0 the same line did not compile: the value had to be put in a variable first.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inline_Expression
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script with a bracketed expression as an argument compiles on version 6.0.

### C15

- claim: One line of script text is limited to 512 characters in the original editor. Long inline expressions and nameless functions reach that limit; the advice is a user-defined function, or a function compiled from a text file.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inline_Expression
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The original editor compiles a line of 600 characters.

### C16

- claim: Since version 6.1.0, a variable can be declared where it is first used inside an extender expression, by writing its type in front of its name: in a Let statement, in the short assignment, as the loop variable of a foreach, and inside the condition of an if that is evaluated by the extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inline_variable_declaration
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A type word in front of the loop variable of a foreach is refused on version 6.1.0.

### C17

- claim: Since version 6.1.0, a line that starts with a variable followed by an equals sign, or by the compound forms for plus, minus and multiply, is compiled as the Let statement with the matching operator, with extender expressions allowed on the right.
- tag: documented
- source: https://geckwiki.com/index.php?title=Let_Macro
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The line with a plain equals sign is refused, or assigns nothing.

### C18

- claim: Since version 6.1.0, inside extender expressions, a dot may follow the result of a function, a reference variable of another quest or reference, and an array element, to call a function on that value. Before, a dot was only valid after a local reference variable or a named reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Chained_dot_syntax
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: On version 6.1.0, calling a function on an array element with a dot is refused.

**The second script language**

### C19

- claim: Since version 6.3.6 the extender has a second script language with a compiler of its own. Scripts in the two languages work together: each can read the other's variables and call the other's user-defined functions. The reference page is marked as unfinished.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSEScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A function written in the second language cannot be called from a script in the game's language.

### C20

- claim: A script in the second language starts with the word name, the script's name and a semicolon; this first word is what selects the second compiler. Statements end in semicolons. A comment starts with two slashes and runs to the end of the line; comments over several lines do not exist.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSEScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that starts with the game's own script-name line is compiled by the second compiler.

### C21

- claim: In the second language every expression is an extender expression. A function call is the name, then round brackets with the arguments separated by commas, and a call on a reference puts the reference and a dot in front.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSEScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call written without brackets, in the game's style, is accepted in the second language.

### C22

- claim: An event block is the block type's name followed by braces. It can only stand at the top level of a script. A block type that takes a filter gets it after two colons, as in the equip block for one actor or the menu block for one menu number.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSEScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An event block nested inside another block is accepted.

### C23

- claim: Variable types are array, string, ref, float, int, and double as another name for float. Several variables of one type may be declared in one statement, each with or without a starting value.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSEScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A declaration of two variables in one statement is refused.

### C24

- claim: There is a counting loop with a start statement, a condition and a step in round brackets, and a while loop with a condition in round brackets; both take a body in braces. Nameless functions have no length limit of 512 characters.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSEScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The counting loop runs its body once more after the condition turned false.

### C25

- claim: A loop over an array names an array variable, the word in and the array; the variable holds the current entry as an array. With square brackets around one typed variable the loop puts the entry's value there for a list, or its key for a map; with two it gives key and value, and an underscore in place of the first skips the key.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSEScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With one bracketed variable over a map, the variable receives the value.

### C26

- claim: Since version 6.4.5 there is a match statement: an expression in round brackets, then cases of an expression, an arrow and a body in braces. A case runs when its expression equals the matched one; at most one case with an underscore runs when no other did.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSEScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two underscore cases in one match statement are accepted.

### C27

- claim: Square brackets around values separated by commas make a list-type array in place.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSEScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A bracketed list of three numbers yields a map.

**Compatibility notes**

### C28

- claim: The two languages compile to the same kind of script, so a plugin gives no sign of which language a script was written in beyond its stored text. A rebuild that loads compiled scripts needs no second compiler for existing plugins; it needs one only where scripts are compiled at run time from text files or the console.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSEScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin whose scripts were written in the second language holds compiled data that an engine able to run the first language's compiled scripts cannot run.

## Open questions

- The rest of the second language's page, from map literals onward, was not read in this session.
- Whether a loop variable declared inside a foreach keeps its value after the loop.
- What happens to a while loop that runs past the end of a frame: whether the extender ever yields.
- The compiled form of the loop statements: the opcodes of while, foreach, loop, break and continue. The pages state none.
