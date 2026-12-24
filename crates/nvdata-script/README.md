# nvdata-script

The script function catalogue as data, and the decoder of compiled script bytecode.

A script function is one row: its name, its opcode, its parameters, what it returns, what its body needs, whether it reads or writes, where it comes from, and the evidence for the row. Rows live in `catalogue/<group>.toml`, one file per function group. The build embeds every file of that folder, so nobody keeps a list.

| Item | Purpose |
| --- | --- |
| `Catalogue` | Every row of every group; lookup by name (without regard to case) and by opcode; `problems()` lists every rule that is broken |
| `Function`, `Param`, `ValueType` | One row and its parts |
| `Source` | The evidence for a row |
| `Capability`, `Effect` | What the body of a row asks for, and whether the function reads or writes |
| `parse_group` | Reads one group file |

The body of a row, the code that runs, lives in the crate of its domain and is bound to the row by `nvsim-script`.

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

What is not here: the function rows of the game (no row has a public origin yet, so `decode` with a real script counts every call as an opcode not in the table and reads its parameters as tagged values), the compiler (port 7) and the VM (port 8).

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

The list is provisional. A capability is added together with the first row that needs it.

`effect` says whether the function reads or writes.

| Word | Meaning | For a code mod |
| --- | --- | --- |
| `reads` | Changes nothing | Answered at once |
| `writes` | Changes something; its result says nothing about the state before | Becomes a command for the next tick |
| `both` | Changes something and returns what it read | Cannot be called |
| `unsorted` | Nobody sorted the row yet. A row without `effect` is this. | Cannot be called |

The design behind both is in [engine-extension.md](../../docs/design/engine-extension.md) (Capability traits) and [code-mods.md](../../docs/design/code-mods.md) (Calling the function table). Nothing reads the two fields yet: the table that binds bodies checks `needs` against its host when the capability traits exist.

## State

The only group today is `catalogue/example.toml`, and its rows are synthetic. Synthetic rows use opcodes from `SYNTHETIC_OPCODES_FROM` upward; that range is this project's own convention and says nothing about the game. The set of value types is provisional and grows with the first documented row that needs another type.

How to add a row: [docs/extension-points.md](../../docs/extension-points.md).

## Fuzzing

The group file reader takes untrusted text and the decoder takes untrusted bytes. The targets `script_group` and `script_decode` of [`fuzz/nvdata`](../../fuzz/nvdata/) call them; `parser = true` in the manifest says so.
