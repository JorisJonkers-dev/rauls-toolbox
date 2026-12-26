# nvdata-script

The script function catalogue as data, and the decoder of compiled script bytecode.

A script function is one row: its name, its parameters, what it returns, what its body needs, whether it reads or writes, where it comes from, and the evidence for the row. Rows live in `catalogue/<group>.toml`, one file per function group. The build embeds every file of that folder, so nobody keeps a list.

**Which functions exist, and which have a body: [FUNCTIONS.md](FUNCTIONS.md).** That page is written from the rows.

| Item | Purpose |
| --- | --- |
| `Catalogue` | Every row of every group; lookup by name or alias (without regard to case) and by opcode; `problems()` lists every rule that is broken |
| `Function`, `Param`, `ValueType` | One row and its parts |
| `Source` | The evidence for a row |
| `Capability`, `Effect` | What the body of a row asks for, and whether the function reads or writes |
| `parse_group` | Reads one group file |
| `overview`, `counts` | The page `FUNCTIONS.md`, and the numbers on it: rows, rows with a body, rows with an opcode |

The body of a row, the code that runs, lives in the crate of its domain and is bound to the row by `nvsim-script`.

## A row

| Key | Required | Holds |
| --- | --- | --- |
| `name` | yes | The name scripts use. Letters, digits and `_`; case does not count |
| `alias` | no | A second name for the same function, where the documentation gives one |
| `params` | no | The parameters in order: `name`, `type`, and `optional = true` for one that may be left out |
| `returns` | yes | The type of the result: `int`, `float`, `text`, `form`, `mod_index` or `nothing` |
| `source` | yes | The evidence for the row (below) |
| `summary` | yes | What the function does, in this project's own words. It also says when the function is called on a reference |
| `needs`, `effect` | no | What the body asks for, and whether the function reads or writes (below) |
| `opcode`, `opcode_source` | no | The number in compiled scripts, and the evidence for that number |
| `built` | no | `true` when a body is bound to the row |
| `trailer`, and `encoding` on a parameter | no | How a call is laid out in compiled bytes, where it is not the usual way |

### A row without an opcode

The pages that document a function rarely state its opcode, so the opcode is optional and has evidence of its own: `opcode_source`, in one of the forms of `source`. A row of the game or of an extender that has an opcode and no `opcode_source` breaks a rule, and so does an `opcode_source` without an opcode. An opcode is never guessed and never taken from code.

A row without an opcode is not in the decoder's table. A compiled script names a function by its opcode only, so no compiled script reaches such a row: the decoder counts its call as an opcode that is not in the table. What remains is the call by name through the table of `nvsim-script` (`FunctionTable::call`), which is how code that knows the name calls a function, once the row has a body and says `built`.

### A row without a body

A row may be all that exists of a function. Such a row leaves `built` out. `nvsim-script` holds the two apart:

- a row that says `built = true` and has no body is a problem;
- a body for a row that does not say `built = true` is a problem too, and that body does not run (`NotBuilt`), so the word cannot stay behind when the body arrives;
- a row that says nothing and has no body is no problem. A script that calls it gets the error `NoBody`.

So a row counts as built only when its word and the bodies of the engine agree, and the engine's own test (`nvengine-systest`, `no_row_counts_as_built_without_a_body_in_the_engine`) checks it for every row.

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

What is not here: the opcodes of the function rows (no page states one, so `decode` with a real script still counts every call as an opcode not in the table and reads its parameters as tagged values) and the compiler (port 7). The interpreter is in [`nvsim-script`](../nvsim-script/README.md#running-a-script).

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

- Functions whose parameters are expressions, user-defined functions, arrays, string variables or the values of a format string. The pages use these most of all, and a row cannot state them yet.
- Functions whose page leaves a part of the row open or states it in two ways. They are listed, each with a tagged claim, in [specs/script/function-rows.md](../../specs/script/function-rows.md).
- Most functions of the game itself. The archive of saved pages holds six of their pages. The rows of `vanilla_quests`, `vanilla_items`, `vanilla_world` and `vanilla_ui` name a page that shows the function in use, or the page of its twin in an extender, because the function's own page is not saved.

`catalogue/example.toml` holds the synthetic rows. Synthetic rows use opcodes from `SYNTHETIC_OPCODES_FROM` upward; that range is this project's own convention and says nothing about the game. The set of value types is provisional and grows with the first documented row that needs another type.

How to add a row: the skill `add-script-function`, and [docs/extension-points.md](../../docs/extension-points.md). After a change to a row, write the page again: `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

## Fuzzing

The group file reader takes untrusted text and the decoder takes untrusted bytes. The targets `script_group` and `script_decode` of [`fuzz/nvdata`](../../fuzz/nvdata/) call them; `parser = true` in the manifest says so.
