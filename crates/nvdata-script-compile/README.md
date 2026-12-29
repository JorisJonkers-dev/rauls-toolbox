# nvdata-script-compile

The text of a script of Fallout 3 or New Vegas becomes a program: the plain language, without what the script extender adds to it.

Part of the `nvdata` family (file formats). GPL-3.0-only. The result is the `Program` of [`nvdata-script`](../nvdata-script/), the same that its decoder gives for a compiled script, so what runs or shows one takes the other without a change. What a program does not hold stands beside it: the name of the script, its variables, and its list of forms and `ref` variables.

## Use

```rust
let catalogue = Catalogue::builtin()?;
let numbers = OwnNumbers::new(&catalogue);
let compiler = Compiler::new(&catalogue, &forms, &numbers).with_names(&names);
let compiled = compiler.compile(&text, Shape::Script(ScriptKind::Quest))?;
```

- The text comes from `nvdata_text::decode`, which reads any code page of the games.
- The type of a script is not in its text, so the caller says it (`Shape`). The lines of a result script have a shape of their own.
- `Forms` is a trait of the caller: which form has a name, which variables its script has, and which number a word such as an actor value has.
- `Numbers` is one too. A program names functions and block types by a number. Those that the scripts of the games use have theirs in the catalogue ([game-function-numbers](../../specs/observations/game-function-numbers.md), [script-block-codes](../../specs/observations/script-block-codes.md)), and the compiler takes them from there. `OwnNumbers` gives each of the others a number of our own for one run of a program. They are never written to a file.

## Mistakes

A script that is wrong gives every mistake in the order of the text: the line, the word, what was expected, and a name that is near a misspelled one.

The functions are those of the catalogue, and `with_names` adds the [list of documented ones](../nvdata-script/EVERY-FUNCTION.md). A function without a row cannot be compiled, and the message says so. The list still lacks functions of the game whose pages are not saved, so the message about a name that is not on it says only that.

A script that uses the language of the extender gives one message that says so, and nothing else. That language comes later.

## What it accepts

Every rule comes from a public page, or from a count of what the compiled scripts of the games have. The specs under [`specs/script/`](../../specs/script/) have the claims with their pages, and the code names the claim, the page or the count at each rule.

| Rule | Tag | From |
| --- | --- | --- |
| Capitals mean nothing; a comment runs from a semicolon to the end of its line | documented | [language-expressions-and-calls](../../specs/script/language-expressions-and-calls.md) C1, C2 |
| A line has at most 512 characters | documented | [xnvse-loops-and-language](../../specs/script/xnvse-loops-and-language.md) C15 |
| The name of the script first, then the variables, then the blocks | documented | [language-script-types-and-blocks](../../specs/script/language-script-types-and-blocks.md) C2, C4; [language-variables-and-values](../../specs/script/language-variables-and-values.md) C2 |
| Two variables, or a variable and a form, cannot have one name | documented | language-variables-and-values C3 |
| Which scripts can have which block types | documented | language-script-types-and-blocks C6, C15, C19 |
| What stands behind a block type | documented | the page of each; `src/blocks.rs` |
| `If`, `ElseIf`, `Else` and `EndIf` | documented | language-expressions-and-calls C5, C6 |
| A call, its commas, and what can stand before its point | documented | language-expressions-and-calls C13, C17, C18 |
| A product before a sum, a sum before a comparison, a comparison before `&&` and `\|\|` | documented | examples on four pages; `rank` in `src/value.rs` |
| Operators of one rank from left to right, and `\|\|` before `&&` | observed | language-expressions-and-calls C26 |
| A text of one word without quotation marks, a word of a list between them, a name with a digit first, and variables in a result script | observed | language-expressions-and-calls C27 |
| The list of forms and `ref` variables begins with what a statement calls something on; the rest follows in the order of the text | observed | [bytecode](../../specs/script/bytecode.md) C13 |
| The variables behind a message, and the number at the end of the call, which is 0 | observed | bytecode C9; [script-message-values](../../specs/observations/script-message-values.md) |
| Variables are counted from 1 in the order of the text | observed | bytecode C11. A script from which a variable was deleted has gaps in its numbers, which the text does not show |

**`||` before `&&` is not what most authors expect**, and the language of the script extender has it the other way round. A note beside the program names each line where the order of two operators can change the value. Brackets take it away.

## What no page says

These give a mistake with the words "not known", and most say what to write instead. The type `NotKnown` has them:

- a minus sign before anything but a number, and `f -1` where `f` can take one more number
- `a == b == c`
- `5.`, and names with letters other than a to z
- a name that is both a variable and a function, or a function and a form
- a variable of another script through a `ref` variable
- a value behind a message that is no variable with a number
- a parameter of `GetPlayerControlsDisabled` and `RemoveMe`, which can take one that no script of the games gives
- a block without the parameter that its page shows, and a parameter of `OnCombatEnd`, which its page has and no compiled script

## How it is measured

The scripts of a player have their text and their bytes, so each text can be compiled and compared with what the original compiler made of it. With the rows of the catalogue alone, and without the numbers of the words of lists:

| | New Vegas | Fallout 3 |
| --- | ---: | ---: |
| scripts with a text and bytes | 14,511 | 11,840 |
| compile | 10,741 | 8,783 |
| the same program | 10,390 | 8,559 |
| the same but for the numbers of variables that follow a deleted one | 244 | 169 |
| the same but for the order of the list of forms | 99 | 55 |
| another program | 8 | 0 |

Most of the others call a function that has no row, or name a word of a list (an actor value, a group of animations) whose number nobody gave.

## Limits

A text has at most 1 MiB, and brackets and `If`s stand at most 128 inside each other, as in the decoder. The time grows with the length of the text only. No text makes it panic; the fuzz target `script_text` is in [`fuzz/`](fuzz/README.md).

## Role

`domain`, and `parser = true`. It opens no file.
