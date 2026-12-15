---
topic: xnvse-arrays-3
system: script
status: draft
---

# xNVSE script functions: arrays, part 3: function arguments, expression commands, and queries on variables, references and event handlers

## Scope

The array functions of the script extender that take a user-defined function or lambda, the commands Eval, Let and TypeOf as far as their pages state them, and the functions that return an array of a script variable, of plugin-local data, of the system time, of the references in cells, and of the registered event handlers. The array model is in part 1. The expression operators, lambdas and the event system itself need their own specs.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Ar All | https://geckwiki.com/index.php?title=Ar_All | 2026-11-21 |
| GECK Wiki, Ar Any | https://geckwiki.com/index.php?title=Ar_Any | 2026-11-21 |
| GECK Wiki, Ar Filter | https://geckwiki.com/index.php?title=Ar_Filter | 2026-11-21 |
| GECK Wiki, Ar FindWhere | https://geckwiki.com/index.php?title=Ar_FindWhere | 2026-11-21 |
| GECK Wiki, Ar ForEach | https://geckwiki.com/index.php?title=Ar_ForEach | 2026-11-21 |
| GECK Wiki, Ar MapTo | https://geckwiki.com/index.php?title=Ar_MapTo | 2026-11-21 |
| GECK Wiki, ForEachInList | https://geckwiki.com/index.php?title=ForEachInList | 2026-11-21 |
| GECK Wiki, Eval | https://geckwiki.com/index.php?title=Eval | 2026-11-21 |
| GECK Wiki, Let | https://geckwiki.com/index.php?title=Let | 2026-11-21 |
| GECK Wiki, TypeOf | https://geckwiki.com/index.php?title=TypeOf | 2026-11-21 |
| GECK Wiki, GetArrayVariable | https://geckwiki.com/index.php?title=GetArrayVariable | 2026-11-21 |
| GECK Wiki, GetAllModLocalData | https://geckwiki.com/index.php?title=GetAllModLocalData | 2026-11-21 |
| GECK Wiki, GetUserTime | https://geckwiki.com/index.php?title=GetUserTime | 2026-11-21 |
| GECK Wiki, GetRefs | https://geckwiki.com/index.php?title=GetRefs | 2026-11-21 |
| GECK Wiki, GetRefsInCell | https://geckwiki.com/index.php?title=GetRefsInCell | 2026-11-21 |
| GECK Wiki, GetEventHandlers | https://geckwiki.com/index.php?title=GetEventHandlers | 2026-11-21 |
| GECK Wiki, GetHigherPriorityEventHandlers | https://geckwiki.com/index.php?title=GetHigherPriorityEventHandlers | 2026-11-21 |
| GECK Wiki, GetLowerPriorityEventHandlers | https://geckwiki.com/index.php?title=GetLowerPriorityEventHandlers | 2026-11-21 |

## Claims

**Array functions that take a function**

### C1

- claim: The function argument of `Ar_All`, `Ar_Any`, `Ar_Filter`, `Ar_FindWhere`, `Ar_ForEach` and `Ar_MapTo` is a user-defined function or a lambda with one array parameter. For each element it receives an iterator array: the element's value is under the key "value" and is also what the unbox operator gives, and the element's key is under "key", a number for the Array and Map kinds and a string for a StringMap.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_All
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Ar_Filter (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function argument receives the bare value and not an iterator array.

### C2

- claim: `Ar_All` takes source (array) and conditionFunction (function or lambda) and returns 1 when the function gives true for every element, else 0. It is not called on a reference. It exists since version 6.2.1.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_All
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C3

- claim: `Ar_Any` takes source (array) and conditionFunction (function or lambda) and returns 1 when the function gives true for at least one element, else 0. It is not called on a reference. It exists since version 6.2.1.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Any
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C4

- claim: `Ar_Filter` takes source (array) and filter (function or lambda) and returns a new array with only the elements for which the function gives true. It is not called on a reference. It exists since version 6.1.6.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Filter
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C5

- claim: `Ar_FindWhere` takes Source (array) and FindFunction (function or lambda) and returns the value, of any type, of the first element for which the function gives true. It is not called on a reference. It exists since version 6.1.6.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_FindWhere
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C6

- claim: When no element passes, `Ar_FindWhere` returns the number 0. A caller cannot tell that from a found element whose value is 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_FindWhere
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A search that matches nothing returns the null array or an empty string.

### C7

- claim: `Ar_ForEach` takes source (array) and function (function or lambda) and calls the function once per element. No result is documented. It is not called on a reference. It exists since version 6.2.1.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_ForEach
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C8

- claim: Unlike a `foreach` loop, `Ar_ForEach` and `ForEachInList` give the called function no way to leave the walk early or skip with the loop's control commands.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_ForEach
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ForEachInList (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A break command inside the called function ends the walk.

### C9

- claim: `Ar_MapTo` takes Source (array) and MapFunction (function or lambda) and returns a new array, of the same kind as Source, whose elements are the function's results for the elements of Source. It is not called on a reference. It exists since version 6.1.6.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_MapTo
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C10

- claim: `ForEachInList` takes source (form list) and function (function or lambda with one form parameter) and calls the function once per entry of the form list, passing the entry. No result is documented. It is not called on a reference. It exists since version 6.2.5.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForEachInList
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Expression commands**

### C11

- claim: `eval` takes one expression and reduces it to true or false for an `if` line. It makes the extender's expressions usable there, which is needed to test user-defined functions, arrays and strings. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Eval
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C12

- claim: From version 6 the logical operators and and or inside `eval` stop evaluating as soon as the result is known.
- tag: documented
- source: https://geckwiki.com/index.php?title=Eval
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The right side of a logical and still runs when the left side is false.

### C13

- claim: When an `eval` line fails, for example a function called on an empty reference variable, an error is printed to the console. The same line without `eval` fails without a message. A `while` line needs no `eval`.
- tag: documented
- source: https://geckwiki.com/index.php?title=Eval
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A failing `eval` line prints nothing.

### C14

- claim: `let` assigns to a variable: variable, operator, value. It supports the extender's operators, among them add-and-assign, subtract-and-assign, multiply-and-assign and divide-and-assign, and it is the way to assign arrays, strings, array elements and results of user-defined functions. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Let
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C15

- claim: When an assignment by `let` fails, the console gets an error that names the plugin and the script, and the script goes on. The game's own `set` fails without a message.
- tag: documented
- source: https://geckwiki.com/index.php?title=Let
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A failed `let` stops the rest of the script.

### C16

- claim: The plain assignment operator can be chained: one `let` line can give the same value to several variables, arrays included. A line of the form variable, equals sign, value is a shorthand for `let`.
- tag: documented
- source: https://geckwiki.com/index.php?title=Let
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A chained assignment sets only the last variable.

### C17

- claim: `TypeOf` takes one expression of any type and returns a string that names its type: one of String, Number, Form, Array, StringMap or Map. It is not called on a reference. Its main use is to learn the type of an array element at run time.
- tag: documented
- source: https://geckwiki.com/index.php?title=TypeOf
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Arrays from variables, plugin data and the clock**

### C18

- claim: `GetArrayVariable`, short form `GetArrayVar`, takes VarName (string) and an optional Parent (a scripted object or quest), and returns the array held by the array variable of that name in the script of the calling reference or of Parent. It may be called on a reference. Parent is required when the holder is a base form.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetArrayVariable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C19

- claim: The result is the same array, not a copy, so changes made through it reach the holder's variable. For that reason no setter exists.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetArrayVariable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change to the returned array is not seen by the script that holds the variable.

### C20

- claim: `GetAllModLocalData` takes no parameters and returns a StringMap with every key and value of the plugin-local data of the plugin whose script makes the call. It is not called on a reference. The result is a copy: changing it does not change the stored data.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAllModLocalData
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C21

- claim: `GetUserTime` takes no parameters and returns a StringMap with the date and time of the player's system. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUserTime
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C22

- claim: The keys are Year, Month (1 to 12), DayOfWeek (1 for Sunday to 7 for Saturday), Day (1 to 31), Hour (0 to 23), Minute (0 to 59), Second (0 to 59) and Millisecond (0 to 999). Every value is an integer. The stated range of Year is 1601 to 30827.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUserTime
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: DayOfWeek is 0 on a Sunday.

**References in cells**

### C23

- claim: `GetRefs` takes four optional parameters: FormTypeCode (integer, default 0), CellDepth (integer, default 0), IncludeTakenRefs (switch, default 0) and maxDistance (float, default 0). It returns an array of the Array kind with the references in the loaded cell or cells. It may be called on a reference, which the distance filter measures from.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRefs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C24

- claim: A type code other than 0 keeps only references of that form type. A cell depth says how many rings of neighbouring cells to scan, and -1 takes the count from the grids-to-load setting of the game's settings file. The example passes 200 as type code to get every actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRefs
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetRefsInCell (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A depth of -1 scans only the one cell.

### C25

- claim: With type code 0 the player can be in the result. With type code 42, the code for non-player characters, the player is left out although the player's base form has that type.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRefs
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetRefsInCell (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with type code 42 in the player's cell returns the player.

### C26

- claim: IncludeTakenRefs is meant to add items that were picked up. The pages call it faulty: when it is not 1, more than taken items is dropped, among them references whose scale a script changed and references that were disabled at least once.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRefs
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetRefsInCell (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the switch at 0, a reference that was disabled and enabled again is in the result.

### C27

- claim: A maxDistance above 0 drops references farther than that from the calling reference. 0 means no distance check. The check works only for references loaded in a cell next to the player.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRefs
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetRefsInCell (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With maxDistance 0, far references are dropped.

### C28

- claim: `GetRefsInCell` takes Target (cell), then the optional FormTypeCode (integer, default 0), CellDepth (integer), IncludeTakenRefs (switch, default 0) and maxDistance (float, default 0), and returns an array of the Array kind with the references in that cell, under the same rules as `GetRefs`. It may be called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRefsInCell
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Event handlers**

### C29

- claim: `GetEventHandlers` takes three optional parameters: eventNameFilter (string, default empty), handlerFilter (user-defined function, default none) and priorityFilter (integer, default 0). It returns an array of the event handlers that match. It is not called on a reference. It exists since version 6.2.9.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEventHandlers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C30

- claim: Without an event name the result is a StringMap from event name to that event's handlers. With an event name the result is that event's handlers alone.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEventHandlers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call without an event name returns an array of the Array kind.

### C31

- claim: An event's handlers are a Map from priority to an array of the Array kind that lists the handlers at that priority. With a priority filter the Map level is left out and that list is returned directly.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEventHandlers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with event name and priority returns a Map.

### C32

- claim: Each handler is an array of the Array kind with two elements. Element 0 is the handler script, or for a handler of a native plugin a StringMap with the plugin's name under Plugin and the handler's name under Handler, either of which may be empty. Element 1 is a StringMap of the filters the handler was registered with.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEventHandlers
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetHigherPriorityEventHandlers (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler entry holds the script alone, without its filters.

### C33

- claim: The three functions list only handlers that the extender itself manages, those set with `SetEventHandler` or `SetEventHandlerAlt`. Handlers of other plugins' own event systems are not listed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEventHandlers
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetHigherPriorityEventHandlers (saved 2026-11-21); also read https://geckwiki.com/index.php?title=GetLowerPriorityEventHandlers (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler registered through another plugin's own event function is in the result.

### C34

- claim: `GetHigherPriorityEventHandlers` takes eventName (string), handler (user-defined function), startPriority (integer) and three optional parameters: scriptsToIgnore (a script or a form list, default none), pluginsToIgnore (array, default the null array) and pluginHandlersToIgnore (array, default the null array). It returns a Map from priority to handler entry with the handlers of that event whose priority is higher than or equal to startPriority. It is not called on a reference. It exists since version 6.2.9.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHigherPriorityEventHandlers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C35

- claim: Both priority functions return the null array when the named handler is not registered for the event at startPriority.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHigherPriorityEventHandlers
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetLowerPriorityEventHandlers (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with a handler that is not registered returns an empty Map.

### C36

- claim: `GetLowerPriorityEventHandlers` takes the same six parameters as `GetHigherPriorityEventHandlers` and returns the same shape of Map with the handlers whose priority is lower than or equal to startPriority. It is not called on a reference. It exists since version 6.2.9.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLowerPriorityEventHandlers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

## Open questions

- What does the result of the priority functions hold when two handlers share one priority, since a Map has one value per key?
- Does a priority filter of 0 in `GetEventHandlers` mean no filter, given that 0 is also the default?
- Which form type codes besides 42 and 200 does `GetRefs` accept, and what is the default cell depth of `GetRefsInCell`?
