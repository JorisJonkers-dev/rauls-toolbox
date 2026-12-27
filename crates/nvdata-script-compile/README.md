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
- `Numbers` is one too. A program names functions and block types by a number. No row of a real function has one yet, because no page that was read states them for the rows ([script-block-codes](../../specs/observations/script-block-codes.md) asks for those of the blocks). `OwnNumbers` gives each a number of our own for one run of a program. They are never written to a file.

## Mistakes

A script that is wrong gives every mistake in the order of the text: the line, the word, what was expected, and a name that is near a misspelled one.

The functions are those of the catalogue, and `with_names` adds the [list of documented ones](../nvdata-script/EVERY-FUNCTION.md). A function without a row cannot be compiled, and the message says so. The list still lacks functions of the game whose pages are not saved, so the message about a name that is not on it says only that.

A script that uses the language of the extender gives one message that says so, and nothing else. That language comes later.

## What it accepts

Every rule comes from a public page. The specs under [`specs/script/`](../../specs/script/) have the claims with their pages, and the code names the claim or the page at each rule.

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
| Operators of one rank from left to right | **hypothesis** | a note beside the program names the line |
| `&&` before `\|\|` | **hypothesis** | the same |
| Variables are counted from 1 in the order of the text, and so is the list of forms and `ref` variables | **hypothesis** | [bytecode](../../specs/script/bytecode.md) C11 has the numbers and not their order |

The two notes come only where the order can change the value. Brackets take them away.

## What no page says

These give a mistake with the words "not known", and most say what to write instead. The type `NotKnown` has them:

- a minus sign before anything but a number, and `f -1` where `f` can take one more number
- `a == b == c`
- `5.`, and names with a digit first or with letters other than a to z
- a name that is both a variable and a function, or a function and a form
- a variable of another script through a `ref` variable
- a text without quotation marks, and an actor value between them
- the values behind a message
- a variable in a result script
- a block without the parameter that its page shows, a parameter of `OnActivate`, whose page has none while another page shows one, and a parameter of a block whose page is not saved: `GameMode`, `OnDestructionStageChange`, `OnEquip`, `OnUnequip`, `OnRelease`, `ScriptEffectStart`, `ScriptEffectUpdate`, `ScriptEffectFinish`

## Limits

A text has at most 1 MiB, and brackets and `If`s stand at most 128 inside each other, as in the decoder. The time grows with the length of the text only. No text makes it panic; the fuzz target `script_text` is in [`fuzz/`](fuzz/README.md).

## Role

`domain`, and `parser = true`. It opens no file.
