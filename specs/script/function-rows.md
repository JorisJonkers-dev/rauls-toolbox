---
topic: function-rows
system: script
status: draft
---

# Script function rows: what the pages leave open or state in two ways

## Scope

The questions that came up when the first rows of the script function table were written from the reference pages (`crates/nvdata-script/catalogue/`): places where one page states a thing in two ways, or leaves open something a row must state. Each such function has no row yet, or has a row that does not state the open part. What the functions do is in the family specs of this folder; this file holds only what stands between a page and a row.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetMouseButtonPress | https://geckwiki.com/index.php?title=GetMouseButtonPress | 2026-11-21 |
| GECK Wiki, Fmod | https://geckwiki.com/index.php?title=Fmod | 2026-11-21 |
| GECK Wiki, SetBit | https://geckwiki.com/index.php?title=SetBit | 2026-11-21 |
| GECK Wiki, SetGlobalVariable | https://geckwiki.com/index.php?title=SetGlobalVariable | 2026-11-21 |
| GECK Wiki, GetNumericGameSetting | https://geckwiki.com/index.php?title=GetNumericGameSetting | 2026-11-21 |
| GECK Wiki, GetNumericIniSetting | https://geckwiki.com/index.php?title=GetNumericIniSetting | 2026-11-21 |
| GECK Wiki, GetCurrentObjective | https://geckwiki.com/index.php?title=GetCurrentObjective | 2026-11-21 |
| GECK Wiki, ListReplaceForm | https://geckwiki.com/index.php?title=ListReplaceForm | 2026-11-21 |
| GECK Wiki, ListReplaceNthForm | https://geckwiki.com/index.php?title=ListReplaceNthForm | 2026-11-21 |

## Claims

**Functions without a row until the claim is settled**

### C1

- claim: `GetMouseButtonPress` returns a whole number, the code of the mouse button.
- tag: hypothesis
- source: none
- method: The description on the page says that the function returns the code of a button. The place for the type of the result on its syntax line holds a note that the type is still to be filled in.
- tried: rung 1: the page of GetMouseButtonPress and the family spec xnvse-input; neither states the type of the result.
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script that stores the result in a float variable and prints it shows a fraction, or the result is no number.

### C2

- claim: The third argument of `Fmod`, offset, may be left out.
- tag: hypothesis
- source: none
- method: The syntax line of the page lists three floats and marks none of them as optional; the description speaks of a value and a modulus only.
- tried: rung 1: the page of Fmod and the family spec xnvse-math, which lists the meaning of the third argument as an open question.
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script line that calls `Fmod` with two arguments does not compile with the original extender.

### C3

- claim: The third argument of `SetBit`, NewBitValue, may be left out, and the bit is then set.
- tag: hypothesis
- source: none
- method: The description on the page calls clearing the bit an option; the syntax line writes the argument without the mark of an optional one.
- tried: rung 1: the page of SetBit and the family spec xnvse-bits, which records the same contradiction.
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script line that calls `SetBit` with two arguments does not compile with the original extender, or returns the number with the bit cleared.

### C4

- claim: `SetGlobalVariable` returns nothing.
- tag: hypothesis
- source: none
- method: The syntax line of the page shows a float as the result; the description says only that the function sets the value, and the family spec jip-globals-grass-imagespace-impact names no result.
- tried: rung 1: the page of SetGlobalVariable and that family spec.
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script that stores the result of `SetGlobalVariable` gets the old or the new value of the global.

### C5

- claim: `GetNumericGameSetting` and `GetNumericIniSetting` return a float for every setting, also for one that holds a whole number.
- tag: hypothesis
- source: none
- method: Both pages give the type of the result as whole or fractional by the setting. A row states one type, so the two have no row until it is known what a script receives.
- tried: rung 1: the pages of the two functions and the family specs xnvse-factions-perks-quests and xnvse-ini.
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The compiled call of one of the two, read from a plugin of the player's mod list, is used where only a whole number may stand and behaves differently from the same call with a float setting.

**Functions that have a row which leaves the open part out**

### C6

- claim: `GetCurrentObjective` needs no calling reference.
- tag: hypothesis
- source: none
- method: The syntax line of the page shows a calling reference; the description does not use one, and the family spec xnvse-factions-perks-quests notes the same. The summary of the row therefore does not say "Called on", unlike the rows whose page is clear about it.
- tried: rung 1: the page of GetCurrentObjective and that family spec.
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A call of `GetCurrentObjective` without a reference fails or returns another id than a call on the player.

### C7

- claim: `ListReplaceForm` returns the place of the entry it replaced, and `ListReplaceNthForm` returns the form that was in the place before.
- tag: hypothesis
- source: none
- method: The pages give a whole number and a form as the results and do not say what they hold. The rows state the two types and say that the meaning is not documented.
- tried: rung 1: the pages of ListReplaceForm and ListReplaceNthForm and the family spec xnvse-form-lists, which reads the results by analogy with the functions that remove an entry.
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script that replaces the second entry of a made-up list of three gets another number than 1 from `ListReplaceForm`, or another form than the old second entry from `ListReplaceNthForm`.

## Open questions

- The opcode of every function of an extender that has a row. No reference page states one; the request [xnvse-function-opcodes](../observations/xnvse-function-opcodes.md) asks for those of the script extender. Those of the game are counted ([game-function-numbers](../observations/game-function-numbers.md)).
- What the functions in the groups `vanilla_called_*` do, what their parameters mean, and whether a parameter that every call gives can be left out. Only their calls are known. That a function whose result no script uses returns nothing is a guess too.
- What the whole number behind the weather in `SetWeather` does. 6 of its 14 calls in the games have it. The row has only the weather, so a script with the number does not compile and its call stops the script.
- What `GetPlayerControlsDisabled` and `RemoveMe` can take. Their calls have a list of parameters, and it is empty in all of them ([script-empty-parameter-list](../observations/script-empty-parameter-list.md)).
- The names of the functions that only the scripts of the games have: 113 numbers that are called have no public page with a name.
- Whether a function is called on a reference, may be, or never is. The pages show it on the syntax line, and not always in agreement with the description (C6). A row has no field for it yet. Where the page is clear, the summary of the row says "Called on"; where it is not, the summary leaves it out and a claim here says why (C6).
- Which capability holds the random number generator. `Rand` has a row without an effect until that is decided, because a random number changes what the next call returns on every machine of a session.
- What `ExitGame` needs. It ends the running game, which no capability of the table covers yet; its row has no effect either.
- The rows of the functions that take an expression, a user-defined function, an array, a string variable or the values of a format string. A row has words for all of these ([README](../../crates/nvdata-script/README.md#kinds-of-values)). The functions the saved pages use most are of this kind (`Let`, `SetEventHandler`, `Eval`, `Call`, `Print`, the array and string variable functions, `MessageEx`), and none of them has a row yet.
- How a row states a parameter that is a variable of any kind, as in `Let` and `PrintVar`. There is a word for a variable that holds text only.
- What most functions of the game itself do. The archive holds the pages of six of them; the pages of the others are asked for by the procedure of [docs/source-archive.md](../../docs/source-archive.md).
