---
topic: xnvse-events-3
system: script
status: draft
---

# xNVSE user-defined functions and nameless functions

## Scope

What a user-defined function is, how it declares parameters, how it is called and returns a value, its limits, and the nameless form that can be written inside another script. Their use as event handlers is in xnvse-events-1.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, SetEventHandler | https://geckwiki.com/index.php?title=SetEventHandler | 2026-11-21 |
| GECK Wiki, User Defined Function | https://geckwiki.com/index.php?title=User_Defined_Function | 2026-11-21 |
| GECK Wiki, Call | https://geckwiki.com/index.php?title=Call | 2026-11-21 |
| GECK Wiki, SetFunctionValue | https://geckwiki.com/index.php?title=SetFunctionValue | 2026-11-21 |
| GECK Wiki, Lambda | https://geckwiki.com/index.php?title=Lambda | 2026-11-21 |

## Claims

**User-defined functions**

### C1

- claim: A user-defined function is a script of the object type that holds one block of the kind Function and nothing else. It is attached to no object; other scripts call it by its script name. The feature exists since version 4 of the extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=User_Defined_Function
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script with a Function block that is attached to an object runs that block as a function call.

### C2

- claim: The function declares up to 15 parameters of any variable type inside curly braces after the block name; each parameter is a variable of the script.
- tag: documented
- source: https://geckwiki.com/index.php?title=User_Defined_Function
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A function with 16 parameters compiles.

### C3

- claim: `Call` takes a function script and then up to 15 arguments of the types the function expects, and returns whatever the function set as its result, of any type. It may be called on a reference; commands inside the function then act on that reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Call
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C4

- claim: `SetFunctionValue` takes one value of any type, arrays included, and makes it the result of the function it is used in. It returns nothing and is valid only inside a Function block.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetFunctionValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C5

- claim: `SetFunctionValue` does not end the function: the script runs on to the end of the block, and when the function sets a result more than once the last one counts.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetFunctionValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A statement after SetFunctionValue in the same block is not executed.

### C6

- claim: In the old script syntax, the result of a call is taken with the extender's assignment statement and tested with its expression-evaluating condition; the game's own set statement and plain if do not accept it.
- tag: documented
- source: https://geckwiki.com/index.php?title=User_Defined_Function
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetFunctionValue (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The game's own set statement stores a function's array result.

### C7

- claim: A function may call itself. The extender stops at 30 nested calls.
- tag: documented
- source: https://geckwiki.com/index.php?title=User_Defined_Function
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A recursion 40 calls deep runs to the end.

### C8

- claim: All variables of a function are cleared after each call. String and array variables were not released properly before version 6.0 of xNVSE, so scripts meant for older versions destroy them by hand.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A function's integer variable keeps its value from the previous call.

### C9

- claim: Since xNVSE 6.1.0 a function can be written without a name inside another script, as a value that fits in a reference variable or directly as an argument where a script is expected. Such a nameless function reads and writes the variables of the script around it.
- tag: documented
- source: https://geckwiki.com/index.php?title=User_Defined_Function
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Lambda (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A nameless function cannot change a variable of its parent script.

### C10

- claim: A one-line form of the nameless function returns the value of its single expression as the function's result.
- tag: documented
- source: https://geckwiki.com/index.php?title=Lambda
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The one-line form returns nothing to its caller.

### C11

- claim: After a script is reloaded by the hot-reload plugin, the nameless functions in it are no longer valid, and handlers that used them have to be registered again.
- tag: documented
- source: https://geckwiki.com/index.php?title=Lambda
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler made from a nameless function still runs after its script was hot-reloaded.

### C12

- claim: In the original editor one script line is limited to 512 characters, which nameless functions reach easily; the extender's newer compiler has no such limit.
- tag: documented
- source: https://geckwiki.com/index.php?title=Lambda
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The original editor compiles a line of 600 characters.

## Open questions

- How many arguments Call accepts when the function declares fewer, and what a function returns when it never sets a result.
- Whether the limit of 30 nested calls counts handlers called from inside functions.
