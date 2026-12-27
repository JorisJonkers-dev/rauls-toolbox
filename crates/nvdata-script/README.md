# nvdata-script

The script function catalogue as data, and the decoder of compiled script bytecode.

A script function is one row: its name, its parameters, what it returns, what its body needs, whether it reads or writes, where it comes from, and the evidence for the row. Rows live in `catalogue/<group>.toml`, one file per function group. The build embeds every file of that folder, so nobody keeps a list.

**Which functions have a row, and which have a body: [FUNCTIONS.md](FUNCTIONS.md).** That page is written from the rows.
**Every documented function, also without a row: [EVERY-FUNCTION.md](EVERY-FUNCTION.md)** ([below](#every-function-by-name)).
**For authors of mods: [the reference](../../docs/reference/README.md)**, with the name of every function in each language ([below](#the-reference)).

| Item | Purpose |
| --- | --- |
| `Catalogue` | Every row of every group; lookup by any name of a function (without regard to case) and by opcode; `problems()` lists every rule that is broken, with the file and the line where two rows want one name |
| `Function`, `On`, `Param`, `Rest`, `ValueType`, `FormKind`, `Origin` | One row and its parts |
| `Source` | The evidence for a row |
| `Capability`, `Effect` | What the body of a row asks for, and whether the function reads or writes |
| `parse_group` | Reads one group file |
| `overview`, `counts` | The page `FUNCTIONS.md`, and the numbers on it: rows, rows with a body, rows with an opcode |
| `Names`, `every_function` | The list of every documented function, and its page |
| `names::state` | How far a function is: no row, a row, a body |
| `names::progress` | `progress.toml`, the counts from which the site draws a bar for each origin |
| `surface::Surface` | What the rows offer to the author of a mod, as one description for every language |
| `surface::files` | The pages of the reference and `api.json`, written from that description |
| `surface::name` | The name of a function in each language, and the names that clash |

The body of a row, the code that runs, lives in the crate of its domain and is bound to the row by `nvsim-script`.

## A row

| Key | Required | Holds |
| --- | --- | --- |
| `name` | yes | The name scripts use. Letters, digits and `_`; case does not count |
| `alias` | no | The other names of the same function, where the documentation gives them: one name, or a list of names. No other row may have one of them |
| `origins` | no | Every origin that has the function, and the version that brought it (below). Without it, the row has the origin of its file |
| `on` | no | What the function is called on ([below](#what-a-function-is-called-on-and-which-form-it-takes)) |
| `params` | no | The parameters in order: `name`, `type` (a kind of value, below), `kind` for a form (below), and `optional = true` for one that may be left out |
| `rest` | no | The values that a call may give after the parameters: `name`, `type` and `most`, the most there may be |
| `returns` | yes | The kind of the result (below) |
| `source` | yes | The evidence for the row (below) |
| `summary` | yes | What the function does, in this project's own words. It also says when the function is called on a reference |
| `needs`, `effect` | no | What the body asks for, and whether the function reads or writes (below) |
| `opcode`, `opcode_source` | no | The number in compiled scripts, and the evidence for that number |
| `built` | no | `true` when a body is bound to the row |
| `since` | with `built` | The version of the table in which the row got its body ([below](#a-row-without-a-body)) |
| `trailer`, and `encoding` on a parameter | no | How a call is laid out in compiled bytes, where it is not the usual way: `axis`, `string`, `enum:<list>` for a word that has a number, and `in_trailer` for a value of a message ([below](#a-row-of-a-function-that-is-only-called)) |

### Kinds of values

| Word | Is | Not a result |
| --- | --- | --- |
| `int`, `float` | A whole number, and a number with a fraction | |
| `text` | Text | |
| `form` | A form: a record of the game or of a mod, a script among them | |
| `mod_index` | A place in the load order | |
| `nothing` | No value. It is only a result | |
| `list` | An array whose keys are the whole numbers from 0 on, without a gap | |
| `map` | An array with keys of its own: all of them numbers, or all of them texts | |
| `text_map` | A map whose keys are texts | |
| `array` | A list or a map: the function takes both, or its result depends on the call | |
| `key` | The key of a value in an array: a number or a text | |
| `keys` | The keys of an array from one to another, both included, as one argument. Where a page lets one key stand there too, as for `Ar_Erase`, the summary says so | write `list` |
| `pair` | A key and its value, as one argument | write `map` |
| `text_var` | A variable that holds text, and not only the text in it: the function may change it | write `text` |
| `format` | A text with places in it, and after it in the call one value for each place. The next parameter comes after the last of these values | write `text` |
| `function` | A function that a script wrote, by its name or in place | write `form` |
| `expression` | An expression that the function works out itself, so that a failure in it is not a failure of the call | write `any` |
| `any` | A value of any kind that a variable can hold | |

Where two words fit, a row takes the one that says more: `text_map` when every key is a text, and `array` only when a list and a map can both be there.

A word is in the list because a documented function needs it. The words from `list` on came with the language of xNVSE:

| Word | A function that needs it | Claim |
| --- | --- | --- |
| `list` | `Ar_Append` adds to one | [arrays 2](../../specs/script/xnvse-arrays-2.md), C15 and C16 |
| `map` | `Ar_Map` returns one, with keys of either kind | [arrays 1](../../specs/script/xnvse-arrays-1.md), C30 and C31 |
| `text_map` | `DispatchEvent` takes one | [events 1](../../specs/script/xnvse-events-1.md), C31 |
| `array` | `Ar_Size` takes one | [arrays 2](../../specs/script/xnvse-arrays-2.md), C1 |
| `key` | `Ar_First` returns one | [arrays 2](../../specs/script/xnvse-arrays-2.md), C5 |
| `keys` | `Ar_Find` looks only at them | [arrays 2](../../specs/script/xnvse-arrays-2.md), C11 |
| `pair` | `Ar_Map` takes them | [arrays 1](../../specs/script/xnvse-arrays-1.md), C30 |
| `text_var` | `Sv_Erase` changes one | [strings 1](../../specs/script/xnvse-strings-1.md), C37 |
| `format` | `Sv_Construct` writes one, and `Sv_Insert` has two more parameters after its values | [strings 1](../../specs/script/xnvse-strings-1.md), C24 and C39 |
| `function` | `Call` calls one | [events 3](../../specs/script/xnvse-events-3.md), C3 |
| `expression` | `TestExpr` says whether one failed | [identity and load order](../../specs/script/xnvse-identity-and-load-order.md), C45 |
| `any` | `Ar_FindWhere` returns one | [arrays 3](../../specs/script/xnvse-arrays-3.md), C5 |
| the key `rest` | `Ar_List` takes up to 20 values, and `Call` hands on up to 15 | [arrays 1](../../specs/script/xnvse-arrays-1.md), C29, and [events 3](../../specs/script/xnvse-events-3.md), C3 |

A row that needs nothing of this is written as before. The interpreter has no value of the kinds from `list` on yet, and does not read `rest`: it refuses a call that needs them, also when the row says `built`.

Two made-up rows:

```toml
[[function]]
name = "MadeUpWrite"
returns = "text"
source = "synthetic"
summary = "Writes a text with values in it into a variable."
params = [
    { name = "message", type = "format" },
    { name = "target", type = "text_var" },
    { name = "place", type = "int", optional = true },
]

[[function]]
name = "MadeUpEach"
returns = "any"
source = "synthetic"
summary = "Calls a function with the values it is given."
params = [{ name = "called", type = "function" }]
rest = { name = "value", type = "any", most = 15 }
```

### What a function is called on, and which form it takes

`on` is the sort of thing before the point of a call: `on = "actor"`. Many functions of the extenders answer for that thing or for a form that they are given. Such a row names the parameter too, which is a form that may be left out:

```toml
[[function]]
name = "MadeUpWeigh"
returns = "float"
source = "synthetic"
summary = "Returns the weight of a thing: of the given one, or of the reference the function is called on."
on = { kind = "reference", or = "thing" }
params = [{ name = "thing", type = "form", kind = "item", optional = true }]
```

`kind` says the same of a form in a parameter: a weather, a cell, a quest. One list of words serves both, and [the reference](../../docs/reference/README.md#kinds-of-forms) explains each. Only what can be in the world stands under `on`: a reference, an actor, the player, a container, a door, an item, a weapon or a piece of armour.

A row has the two words only when the page in its `source` says or shows them. Where the page takes any form, or leaves the question open, the row says nothing.

### Several origins

A group file starts with its `origin`: `vanilla`, or the id of an extender. That is the origin of every row in it, and the one that `source` is about. A function that more than one origin has is still one row. It names all of them, the one of its file too:

```toml
[[function]]
name = "MadeUpBoth"
alias = ["mub", "MadeUpTwo"]
origins = ["another-example", { id = "example", since = "6.1.6" }]
returns = "nothing"
source = "synthetic"
summary = "Does nothing, for the scripts of two extenders."
```

`since` is the version of that extender that brought the function, where a page names one: numbers with points between them, or `1.0 beta 9` for a version that came before. It stands between quotes, because as a number 6.10 would be 6.1. The version belongs to an origin and not to the row, so a row that states one has `origins`, also when the only one is that of its file. A row does not state in which version a parameter came; its summary can.

On the page a row with several origins counts for each of them, and once in the sum.

What needs this: xNVSE has all 207 functions that the reference labels as those of FOSE ([claim C5](../../specs/fallout3/script-functions.md)), and `Ar_Filter` is there since version 6.1.6 ([arrays 3](../../specs/script/xnvse-arrays-3.md), C4).

### A row without an opcode

The pages that document a function rarely state its opcode, so the opcode is optional and has evidence of its own: `opcode_source`, in one of the forms of `source`. The opcodes of the game are counted in the scripts of a player who has it ([game-function-numbers](../../specs/observations/game-function-numbers.md)); those of the extenders are not known yet. A row of the game or of an extender that has an opcode and no `opcode_source` breaks a rule, and so does an `opcode_source` without an opcode. An opcode is never guessed and never taken from code.

A row without an opcode is not in the decoder's table. A compiled script names a function by its opcode only, so no compiled script reaches such a row: the decoder counts its call as an opcode that is not in the table. What remains is the call by name through the table of `nvsim-script` (`FunctionTable::call`), which is how code that knows the name calls a function, once the row has a body and says `built`.

### A row of a function that is only called

The groups `vanilla_called_*` have the functions that the scripts of the two games call and that no page we have describes. A public page has the name of each. The opcode, the parameters and their layout come from the calls, so a parameter has the name of its type, and what the function does is open. `any` is the result of a function whose result the scripts use and whose kind is not certain, and `nothing` that of one whose result no script uses. Such a row lets a script be compiled and shown. Whoever writes the body looks for the page first and gives the row its real words.

A message such as `ShowMessage` has a count of values and the values behind its parameters, and a number of 32 bits behind those: the `trailer`. A parameter with the encoding `in_trailer` gives the first of these values a name.

### A row without a body

A row may be all that exists of a function. Such a row leaves `built` out. `nvsim-script` holds the two apart:

- a row that says `built = true` and has no body is a problem;
- a body for a row that does not say `built = true` is a problem too, and that body does not run (`NotBuilt`), so the word cannot stay behind when the body arrives;
- a row that says nothing and has no body is no problem. A script that calls it gets the error `NoBody`.

A row with a body also says since when it has one: `since = 1`. That number is a version of this table, and the highest one in the rows is the version of the whole. A change that gives rows a body writes the next number on them, or the highest that is there when that has not been in a release. With it `raul mod check` will tell an author that a mod calls a function which the engine of a player does not have yet.

So a row counts as built only when its word and the bodies of the engine agree, and the engine's own test (`nvengine-systest`, `no_row_counts_as_built_without_a_body_in_the_engine`) checks it for every row.

## Every function by name

`names/<origin>.toml` lists the documented functions of the game, of an extender or of a plugin, one on each line:

```text
{ name = "Ar_Size", family = "values" },
{ name = "Ragdoll", family = "unsorted", page = "Ragdoll_(Function)" },
```

| Key | Required | Holds |
| --- | --- | --- |
| `name`, `family` | yes | The name of the function, and a family of [families.toml](families.toml) |
| `page` | no | Its page, when that is not the one with its name: the title of a page of the wiki, or a whole address |
| `seen_on` | no | The page that names it, when its own page is not saved. The page of the function is then wanted |
| `also` | no | The other origins that have the function |

A file starts with its `origin`, the `title` that players know, and `pages`, which stands before the title of a page in its address. `seen_on` there holds for every line without a `page`.

**How far a function is stands in none of these files.** It is worked out from the rows. So a new row or a new body changes only the pages, and the command that writes them is that of [a new row](#state). A row whose name is not on the list is a problem, and so are a function in two files, one function under two names, a family that does not exist, and an origin that only the row names. An origin that only the list names is none: a row may name fewer.

`families.toml` has the families in the order in which their functions are built, and says which families of the wiki each one joins.

Where the names come from:

| Names | From |
| --- | --- |
| xNVSE, JIP LN, JohnnyGuitar, ShowOff | The registers under [specs/script/](../../specs/script/), with the family each name has there. A test compares them: 2,182 names, each on the list once. They are 2,179 functions, because two pages of xNVSE are there in two spellings and one function is in two registers |
| The smaller plugins, kNVSE and the Mod Configuration Menu | The saved pages of the wiki that [specs/coverage/](../../specs/coverage/README.md) counts, as far as the wiki files them as functions. The family is the first one of the page that says something, and `unsorted` when there is none; those of the Mod Configuration Menu are put with the menus. Events are no functions and are not here |
| FOSE and its two plugins | The labels of the same pages, as `also`, and [the page of the commands of FOSE](https://fose.silverlock.org/fose_command_doc.html) for the five functions that xNVSE does not have |
| The game | The functions that [a condition of New Vegas can name](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html), and those of our rows. Their family is ours, read from the name. The game has more: the page of the wiki that lists them is not saved, and neither are most of their own pages |

For this list only the titles and the families of the pages were read, not what they say about a function.

## The reference

`surface::Surface::of` makes one description from the rows and the list of names: for each function its name in Luau, Python, Ruby and Rust, what it is called on, its parameters, its result, the permission that a code mod needs, whether it works and its page. [docs/reference/](../../docs/reference/README.md) is written from it, for readers and as [api.json](../../docs/reference/api.json) for programs. So will be the library of each language ([the design](../../docs/design/making-mods.md#one-table-behind-all)): whoever writes one reads the description and never a row.

A name in a language follows from the old name by one rule, in `surface::name`. A test fails when two functions would have the same name in one of the languages, and it looks at the functions without a row too.

A page is at most about 100 KB long. A family with more goes on in a second page.

## The decoder

Ported from NVForever (ledger `nvforever-script-decode`, licence GPL-3.0-or-later for those modules, so this crate states a combined licence). It reads bytes only; no I/O.

| Module | Purpose |
| --- | --- |
| `decode` | Compiled bytes to a `Program` (blocks, if chains, sets, calls, expressions) with a `Report` of everything it could not explain. Explicit `Limits`: script length, nesting depth (128), parameters per call. Never panics; a refusal is `DecodeError::TooLong` |
| `ir` | The model: `Program`, `Block`, `Stmt`, `Expr`, `Token`, `Call`, `Arg`. Reference lists are indices (`RefIndex`, 1-based), never ids |
| `table` | `FunctionTable`: opcode to row, built from the catalogue. It decides how a call's parameters are read (value, axis, string, enum code, trailers) |
| `unit` | `ScriptUnit<F>`: header, variables, reference list and bytes of one script of a record, generic over the id type `F`. `nvdata-esm::script_units` reads them as `ScriptUnit<RawFormId>`; a caller maps ids with a master map |
| `decompile` | Canonical text of a program, with a `Names` lookup for another script's variables |
| `resolve` | `ScriptIndex`: which script a form runs, which variables another script has, as a viewer at a place in the load order sees them |

What is not here: the opcodes of the extenders (`decode` counts the call of one as an opcode that is not in the table and reads its parameters as tagged values), the numbers of the words of lists, such as the actor values, and the compiler, which is in [`nvdata-script-compile`](../nvdata-script-compile/README.md). The interpreter is in [`nvsim-script`](../nvsim-script/README.md#running-a-script).

## The `source` field

Every row must state its evidence. A row without `source` does not parse, and the build's own test fails.

| Form | Meaning |
| --- | --- |
| `https://…` | A page of public documentation that states the row |
| `observation:<id>` | An observation request under `specs/observations/` |
| `analysis:<id>` | An approved analysis request under `specs/analysis-requests/` |
| `synthetic` | A made-up row that shows the format. Never a claim about the game. |

A name, an opcode or a parameter list never comes from decompiled code, from debug symbols or from a project that translated the game (LEGAL.md, rules 2 and 6).

## The `needs` and `effect` fields

Both are optional. A group file with a word that is not listed here does not read, and the error names the line.

`needs` lists the capabilities the body asks for. A function of values only, such as a sum, needs none.

| Word | The body asks for |
| --- | --- |
| `log` | Lines for the developer in the run log |
| `ui` | Windows and messages on the player's screen |
| `sound` | Sounds the player hears |
| `actors` | The actors of the world and their values |
| `forms` | The forms of the load order and of the session, and the plugins they come from |
| `world` | References, cells and worldspaces |
| `inventory` | What a reference holds, and the items in it |
| `quests` | Quests and their objectives |
| `light` | The light of rooms, and the lamps |
| `weather` | The weather, and what weathers, climates and regions say |
| `input` | Keys, buttons and the controls bound to them |
| `settings` | Game settings and the settings files of the game |
| `files` | Files under the data folder, read or written by name |
| `mod_data` | Data that a mod keeps on a form or for itself, saved with the game |
| `time` | The clock and the calendar of the game |
| `script` | The state of the running script and of the mod it belongs to |

The list is provisional: it follows the domains of the design. [nvsim-script](../nvsim-script#capabilities) says which of them have a trait; the others get theirs with the first body that needs it. On a row that is not sorted yet, an empty `needs` says nothing.

`effect` says whether the function reads or writes.

| Word | Meaning | For a code mod |
| --- | --- | --- |
| `reads` | Changes nothing | Answered at once |
| `writes` | Changes something. It returns nothing, or only whether the change was made | Becomes a command for the next tick |
| `both` | Changes something and returns a value that a caller needs at once | Cannot be called |
| `unsorted` | Nobody sorted the row yet. A row without `effect` is this. | Cannot be called |

The design behind both is in [engine-extension.md](../../docs/design/engine-extension.md) (Capability traits) and [code-mods.md](../../docs/design/code-mods.md) (Calling the function table). The table that binds bodies refuses a body whose `needs` the program does not offer, and gives a body only what its row names. Nothing reads `effect` yet.

## State

The first rows of the game and of four script extenders are in, each from the page its `source` names; [FUNCTIONS.md](FUNCTIONS.md) has the count. None has an opcode. Functions of the game itself have a body, and of those of the extenders the ones about light. They were chosen by use, as far as the saved pages show it: the functions that other pages of the reference call in their examples and guides, the ones the compatibility lists under `specs/rebuilds/` name, and with them the rest of their kind (form lists, input, items and so on), as far as their parameters fit the types a row has. The measure is rough, since the saved pages hold few scripts.

Not in yet, and why:

- Functions whose parameters are expressions, user-defined functions, arrays, string variables or the values of a format string. The pages use these most of all. A row can state them now, and the rows are still to be written.
- Functions whose page leaves a part of the row open or states it in two ways. They are listed, each with a tagged claim, in [specs/script/function-rows.md](../../specs/script/function-rows.md).
- Most functions of the game itself. The archive of saved pages holds six of their pages. The rows of `vanilla_quests`, `vanilla_items`, `vanilla_world` and `vanilla_ui` name a page that shows the function in use, or the page of its twin in an extender, because the function's own page is not saved.

`catalogue/example.toml` holds the synthetic rows. Synthetic rows use opcodes from `SYNTHETIC_OPCODES_FROM` upward; that range is this project's own convention and says nothing about the game. The set of kinds of values is provisional and grows with the first documented function that needs another one.

How to add a row: the skill `add-script-function`, and [docs/extension-points.md](../../docs/extension-points.md). After a change to a row or to a list of names, write the pages again: `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`. The same command writes the reference.

## Fuzzing

The group file reader takes untrusted text and the decoder takes untrusted bytes. The targets `script_group` and `script_decode` of [`fuzz/nvdata`](../../fuzz/nvdata/) call them; `parser = true` in the manifest says so.
