---
topic: bytecode
system: script
status: draft
---

# The compiled script bytecode

## Scope

How a compiled script (the SCDA subrecord of a script unit) is laid out, and how the units sit in the records of a
plugin. The crates `nvdata-script` (modules `decode`, `ir`, `table`, `unit`, `decompile`, `resolve`) and `nvdata-esm`
(module `script_units`) are written from this. What a function does is in the specs of the functions, not here. What
the function table holds is in the catalogue; this spec names the shape.

The claims began as hypotheses from one lead (the NVForever decoder). C1 to C9, C11 and C13 are now counted in the
scripts of a player who has both games (the requests that they name); the others still are hypotheses. The lane tests of `nvdev-systest` (`game_data_scripts`) decode every compiled script of the player's
plugins and count what does not read as stated; those counts are the falsifiers in practice.

## Claims

### C1

- claim: A compiled script is a stream of statements. Each statement is a 16-bit opcode, a 16-bit body length and that many body bytes, all little-endian. The stream ends at the end of the data; bytes that do not make a whole statement are a truncated tail.
- tag: observed
- source: observation:compiled-script-layout
- method: decoded every compiled script of both games by this claim; see the request
- tried: rung 1: no page that was read describes the compiled form. Rung 2: request compiled-script-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Any compiled script of the player's whose first statement header, read this way, gives a length that does not lead to a second header or to the end of the data.

### C2

- claim: The statement opcodes below 0x1000 are: begin 0x10, end 0x11, set 0x15, if 0x16, else 0x17, else-if 0x18, end-if 0x19, reference prefix 0x1C, script name 0x1D, return 0x1E. An opcode of 0x1000 or more is a call to a function of the game or of an extender.
- tag: observed
- source: observation:compiled-script-layout
- method: decoded every compiled script of both games by this claim; see the request
- tried: rung 1: no page that was read describes the compiled form. Rung 2: request compiled-script-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A compiled script of the player's with a statement of one of these opcodes whose body does not read as stated in the following claims.

### C3

- claim: A reference prefix (0x1C, a 16-bit body that is a 1-based index into the script's reference list) comes before the statement it applies to: a call runs on that reference, a set targets a variable of that reference's script.
- tag: observed
- source: observation:compiled-script-layout
- method: decoded every compiled script of both games by this claim; see the request
- tried: rung 1: no page that was read describes the compiled form. Rung 2: request compiled-script-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A prefix in the player's scripts that is followed by a statement other than a call or a set, or whose index is 0.

### C4

- claim: A begin statement has a body of a 16-bit event code and a 32-bit length of the block, then a parameter block when the block type can take a parameter, with a count of 0 when the script gives none. A block type that takes none has no parameter block. The block runs to the matching end statement; the stored length is the byte count from the end of the begin statement to the end of the end statement. The codes are in [script-block-codes](../observations/script-block-codes.md).
- tag: observed
- source: observation:compiled-script-layout
- method: decoded every compiled script of both games by this claim; see the request
- tried: rung 1: no page that was read describes the compiled form. Rung 2: request compiled-script-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block of the player's whose stored length differs from the distance to its end statement (this claim counts those blocks by lane).

### C5

- claim: An if or else-if body is a 16-bit count of the statements that make up the arm (the skip count, which a reader may check against the distance to the next else, else-if or end-if), a 16-bit length of the condition expression and the expression. An else body is a 16-bit skip count. An end-if has no body.
- tag: observed
- source: observation:compiled-script-layout
- method: decoded every compiled script of both games by this claim; see the request
- tried: rung 1: no page that was read describes the compiled form. Rung 2: request compiled-script-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An if of the player's whose stored skip count does not equal the number of statements before the next marker of the same chain.

### C6

- claim: A tagged value is one letter and its data: n then a 32-bit signed integer; z then a 64-bit float; r then a 16-bit index into the reference list; G then a 16-bit index of a global variable in the reference list; s or f then a 16-bit index of a local short or float variable. A reference value may be followed by s or f and a 16-bit index: a variable of the script of that reference. The function decides whether a number is written after n or after z, not the text: a parameter has the same letter in every call.
- tag: observed
- source: observation:game-function-numbers
- method: read each parameter of every call under every layout and kept what fits its count
- tried: rung 1: no page that was read describes the compiled form. Rung 2: request game-function-numbers.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A tagged value in the player's scripts that starts with another letter in a place the function row says takes a value.

### C7

- claim: A set body is a target (a local variable, a global, or a reference and a variable), a 16-bit length of the expression and the expression.
- tag: observed
- source: observation:compiled-script-layout
- method: decoded every compiled script of both games by this claim; see the request
- tried: rung 1: no page that was read describes the compiled form. Rung 2: request compiled-script-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A set of the player's whose body does not end exactly at the end of its expression.

### C8

- claim: An expression is a list of postfix tokens, each token written as one space (0x20) and then a number as text, an operator as text (== != < <= > >= && || + - * / % and ~ for negation), a variable or reference tagged value, or a call (the letter X, a 16-bit opcode, a 16-bit length and parameters).
- tag: observed
- source: observation:compiled-script-layout
- method: decoded every compiled script of both games by this claim; see the request
- tried: rung 1: no page that was read describes the compiled form. Rung 2: request compiled-script-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An expression of the player's whose tokens do not each start with the byte 0x20.

### C9

- claim: The parameters of a call are a 16-bit count and that many parameters, each a tagged value unless the function's row gives another encoding: an axis (one letter X, Y or Z), a 16-bit enum code, a 16-bit length and a string in the 8-bit Windows code page. Optional parameters may be absent from the count. A function that can take a parameter always has the block, with a count of 0 when the script gives none; one that takes none never has it. Some calls hold a trailer after the parameters: a 16-bit count of format variables (each a tagged value) and, for a message, a 32-bit integer.
- tag: observed
- source: observation:game-function-numbers
- method: the same; the trailer in request script-message-values, and the empty blocks in request script-empty-parameter-list
- tried: rung 1: no page that was read describes the compiled form. Rung 2: request game-function-numbers.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call of the player's whose parameter block, read with the row of its function, does not end where its statement ends, for a function whose row follows this claim.

### C10

- claim: A reference value and a variable letter that follow each other in a parameter block are ambiguous: they are one variable of another script, or a reference and a local variable. The reader picks the reading with which the declared count and the statement length both agree, and falls back to the raw bytes when no reading agrees.
- tag: hypothesis
- source: lead:nvforever@ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836:crates/fnv-script/src/decode.rs
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts the scripts that do not read as stated, by error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A call of the player's whose count and length agree with only one reading that differs from the one this claim's reader gives, found by the lane (the raw-parameter counts).

### C11

- claim: A script unit in a record is one header subrecord SCHR (20 bytes: 4 unused, a reference count, the compiled size, a variable count, a 16-bit type and 16-bit flags), then the compiled bytes SCDA, the source text SCTX, and per variable a record SLSD (a 32-bit index, 12 unused bytes, a type byte, 7 unused bytes) with its name SCVR; the reference list is SCRO (a form id) and SCRV (a 32-bit index of a local variable) in order. A record can hold more than one unit.
- tag: observed
- source: observation:script-reference-list-order
- method: compiled the text of every script and compared its list and its variables with those of the record
- tried: rung 1: no page that was read describes the compiled form. Rung 2: request script-reference-list-order.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script record of the player's whose SCHR is shorter than 20 bytes, or whose reference count differs from the number of SCRO and SCRV that follow.

### C12

- claim: The script of a form is its own script subrecord (SCRI), else, for a placed reference, the script of its base form (NAME); an actor whose base data has the template-script flag (bit 0x0200 of the 16-bit template flags at offset 22 of ACBS) takes the script of its template (TPLT), through a chain of templates.
- tag: hypothesis
- source: lead:nvforever@ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836:crates/fnv-script/src/resolve.rs
- method: read the lead; no player's file was opened for this spec
- tried: rung 1 and 2: not tried yet. Rung 3: the lane counts the scripts that do not read as stated, by error kind.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A placed reference or actor of the player's that runs a script other than the one this order gives, found by a test of the engine against the original game.

### C13

- claim: The reference list begins with the forms and the reference variables that stand before the point of a statement, in the order of the text. All others follow, in the order in which the text names them first.
- tag: observed
- source: observation:script-reference-list-order
- method: compiled the text of every script and compared its list with that of the record
- tried: rung 1: no page that was read says it. Rung 2: request script-reference-list-order.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that the original editor compiles anew and whose list begins with a form that only a condition names, though a statement calls something on another one.
