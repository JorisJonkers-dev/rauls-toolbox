---
topic: xnvse-scheduling
system: script
status: draft
---

# xNVSE script functions: calling a function later, repeatedly or on a condition

## Scope

The functions of the script extender that queue a user-defined function or nameless function to run after a delay, for a time, while a condition holds or once a condition becomes true, and the condition form of the function call. The function call itself and the rules of user-defined functions are in xnvse-events-3.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, CallAfterSeconds | https://geckwiki.com/index.php?title=CallAfterSeconds | 2026-11-21 |
| GECK Wiki, CallWhile | https://geckwiki.com/index.php?title=CallWhile | 2026-11-21 |
| GECK Wiki, CallAfterFrames | https://geckwiki.com/index.php?title=CallAfterFrames | 2026-11-21 |
| GECK Wiki, CallWhen | https://geckwiki.com/index.php?title=CallWhen | 2026-11-21 |
| GECK Wiki, CallForSeconds | https://geckwiki.com/index.php?title=CallForSeconds | 2026-11-21 |
| GECK Wiki, CallWhilePerSeconds | https://geckwiki.com/index.php?title=CallWhilePerSeconds | 2026-11-21 |
| GECK Wiki, CallFunctionCond | https://geckwiki.com/index.php?title=CallFunctionCond | 2026-11-21 |

## Claims

**Rules shared by the queued calls**

### C1

- claim: Every queued call takes the function to run either as a script form of a user-defined function or as a nameless function written in place. Up to 15 further arguments may follow and are handed to the function as `Call` hands them.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallAfterSeconds
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CallWhile (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A queued call with a nameless function in place of the script fails to compile.

### C2

- claim: All queued calls are dropped when a game is loaded. They are not stored in the save: a script that needs one after a load sets it up again, for instance when it sees that a game was loaded.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallAfterSeconds
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CallAfterFrames (saved 2026-11-21), https://geckwiki.com/index.php?title=CallWhen (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A delay of 60 seconds set before saving fires after that save is loaded again.

### C3

- claim: An array passed as an argument to a queued call is kept alive until the queued call has ended, even when no variable holds it any more.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallAfterSeconds
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CallWhile (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An array created only as the argument is empty or gone when the function runs.

### C4

- claim: Each queued call may be called on a reference. The pages do not say what that reference becomes inside the function; by the rule of `Call` it would be the reference the function's commands act on.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallAfterSeconds
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CallForSeconds (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Inside the queued function the calling reference is empty although the call was made on one.

### C5

- claim: Delays counted in seconds follow game time, not the clock: the global time multiplier stretches or shortens them, and it does so in menus too.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallAfterSeconds
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CallForSeconds (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the multiplier at 0.5 a delay of 5 seconds fires after 5 seconds of real time.

**Delays**

### C6

- claim: `CallAfterSeconds`, short form `CallAfter`, was added in version 6.1. It takes seconds (float), the function, an optional integer runWhen that defaults to 0, and then the function's arguments. It runs the function once when that many seconds have passed. With 0 seconds the function runs on the next frame. Passing arguments to the function works since version 6.2.6.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallAfterSeconds
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function runs in the same frame as the call when seconds is 0.

### C7

- claim: runWhen selects when the delay counts and fires. 0: only while the game is in play, not in menus. 1: in menus as well. 2: in menus as well, but held while the main menu, the pause menu or the console is open; this value exists since version 6.3.0.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallAfterSeconds
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CallAfterFrames (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With runWhen 0 a delay runs out while the Pip-Boy is open.

### C8

- claim: `CallAfterFrames` was added in version 6.2.8. It takes frames (integer), the function, the optional runWhen (default 0) and the function's arguments, and runs the function once after that many frames.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallAfterFrames
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile on version 6.2.8.

### C9

- claim: `CallForSeconds`, short form `CallFor`, was added in version 6.1. It takes seconds (float), the function, the optional runWhen (default 0) and the function's arguments. It runs the function once every frame until that many seconds have passed. Arguments to the function work since version 6.2.6.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallForSeconds
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function runs only once during the period.

**Conditions**

### C10

- claim: `CallWhile` was added in version 6.1. It takes the function to run, a condition function, an optional integer flags that defaults to 0, and then arguments. Every frame it calls the condition function and, while that returns true, the function. The first time the condition returns false the queued call ends for good; only a new `CallWhile` starts it again.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallWhile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the condition was false once and is true again, the function runs again without a new call.

### C11

- claim: `CallWhen` was added in version 6.2.4. It takes the function to run, a condition function, the optional flags (default 0) and arguments. Every frame it calls the condition function; the first time that returns true it runs the function once and the queued call ends.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallWhen
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function runs a second time while the condition stays true.

### C12

- claim: `CallWhilePerSeconds` was added in version 6.2.8. It takes timeInterval (float), the function to run, a condition function, the optional flags (default 0) and arguments. It runs the function once per interval of that many seconds until the condition function returns false.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallWhilePerSeconds
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With an interval of 2 the function runs every frame.

### C13

- claim: The flags are a bit mask. Value 1: the extra arguments go to the function that runs. Value 2: the extra arguments go to the condition function. Value 4: do not run in menus. Value 8: do not run while the game is in play. Value 16: do not run while the main menu, the pause menu or the console is open. With flags 0 the queued call runs in play, in menus and while paused, which is the opposite default of the delay functions.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallWhile
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CallWhen (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With flags 0 a `CallWhile` condition is not evaluated while the Pip-Boy is open.

### C14

- claim: The flag values 1 and 2 exist since version 6.2.6, 4 and 8 since 6.2.8, 16 since 6.3.0.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallWhile
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CallWhen (saved 2026-11-21), https://geckwiki.com/index.php?title=CallWhilePerSeconds (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Flag 16 has an effect on version 6.2.8.

### C15

- claim: With flags 0 neither value 1 nor value 2 is set, so by the letter of the pages the extra arguments reach neither function unless a flag asks for it. The pages do not state this consequence.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallWhile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: With flags 0 and one extra argument, the function that runs receives the argument.

**The condition form of a call**

### C16

- claim: `CallFunctionCond` was added in version 6.2.3 and exists for use as a condition in the editor's condition lists. It takes UDFList (a form list of user-defined function scripts) and bBreakIfFalse (integer). It calls each function of the list in list order and returns, as an integer, what the last function called set as its result; when none set a result it returns 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallFunctionCond
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A list of two functions that set 3 and 5 as results makes the condition return 3.

### C17

- claim: The functions called by `CallFunctionCond` get no arguments, so each must declare an empty argument list. The subject the condition runs on is the calling reference inside each function. Called from a script instead of from a condition, `CallFunctionCond` returns 0 and does nothing useful.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallFunctionCond
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Inside a called function the calling reference is not the condition's subject.

### C18

- claim: The name of the second argument suggests that the walk through the list stops at the first function that returns false when it is set; the page does not say so. The page's syntax line also shows the name `Call` where the function's own name belongs, which reads as a slip.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallFunctionCond
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: With the argument 1 and a first function returning 0, the second function still runs.

### C19

- claim: The game evaluates some conditions every frame and others not, so a function called through a condition may run very often.
- tag: documented
- source: https://geckwiki.com/index.php?title=CallFunctionCond
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A counter raised by a function called through a condition on a perk entry rises once per frame for every kind of condition list.

## Open questions

- In which order queued calls of the same frame run, and where in the frame they run relative to the game's own script blocks.
- Whether a queued call made on a reference that is later unloaded still fires.
- Whether `CallWhile` runs the function in the frame of the call itself.
- Whether a second identical `CallWhile` or `CallAfterSeconds` adds a second queued call or replaces the first.
- What bBreakIfFalse of `CallFunctionCond` does exactly.
- The opcodes of these functions. The reference pages state none.
