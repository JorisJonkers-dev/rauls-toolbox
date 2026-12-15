---
topic: xnvse-debugging
system: script
status: draft
---

# xNVSE script functions: console output, assertions, validity checks and console-command wrappers

## Scope

The functions of the script extender that print to the console, test assertions, check what a reference variable holds, dump documentation of the registered functions, and run console commands from a script. Debug mode itself and the log file are in xnvse-paths-and-logs; format strings are in xnvse-string-formatting.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, PrintToConsole | https://geckwiki.com/index.php?title=PrintToConsole | 2026-11-21 |
| GECK Wiki, DebugPrint | https://geckwiki.com/index.php?title=DebugPrint | 2026-11-21 |
| GECK Wiki, Print | https://geckwiki.com/index.php?title=Print | 2026-11-21 |
| GECK Wiki, PrintVar | https://geckwiki.com/index.php?title=PrintVar | 2026-11-21 |
| GECK Wiki, DebugPrintVar | https://geckwiki.com/index.php?title=DebugPrintVar | 2026-11-21 |
| GECK Wiki, PrintActiveTile | https://geckwiki.com/index.php?title=PrintActiveTile | 2026-11-21 |
| GECK Wiki, GetConsoleEcho | https://geckwiki.com/index.php?title=GetConsoleEcho | 2026-11-21 |
| GECK Wiki, SetConsoleEcho | https://geckwiki.com/index.php?title=SetConsoleEcho | 2026-11-21 |
| GECK Wiki, Con SCOF | https://geckwiki.com/index.php?title=Con_SCOF | 2026-11-21 |
| GECK Wiki, Con Inv | https://geckwiki.com/index.php?title=Con_Inv | 2026-11-21 |
| GECK Wiki, Debug Dumps | https://geckwiki.com/index.php?title=Debug_Dumps | 2026-11-21 |
| GECK Wiki, Con ShowVars | https://geckwiki.com/index.php?title=Con_ShowVars | 2026-11-21 |
| GECK Wiki, Con SQV | https://geckwiki.com/index.php?title=Con_SQV | 2026-11-21 |
| GECK Wiki, Con TDT | https://geckwiki.com/index.php?title=Con_TDT | 2026-11-21 |
| GECK Wiki, Assert | https://geckwiki.com/index.php?title=Assert | 2026-11-21 |
| GECK Wiki, DumpDocs | https://geckwiki.com/index.php?title=DumpDocs | 2026-11-21 |
| GECK Wiki, DumpCommandWikiDoc | https://geckwiki.com/index.php?title=DumpCommandWikiDoc | 2026-11-21 |
| GECK Wiki, GetCommandOpcode | https://geckwiki.com/index.php?title=GetCommandOpcode | 2026-11-21 |
| GECK Wiki, IsFormValid | https://geckwiki.com/index.php?title=IsFormValid | 2026-11-21 |
| GECK Wiki, IsReference | https://geckwiki.com/index.php?title=IsReference | 2026-11-21 |
| GECK Wiki, GetObjectType | https://geckwiki.com/index.php?title=GetObjectType | 2026-11-21 |
| GECK Wiki, IsPersistent | https://geckwiki.com/index.php?title=IsPersistent | 2026-11-21 |
| GECK Wiki, GetPermanent | https://geckwiki.com/index.php?title=GetPermanent | 2026-11-21 |
| GECK Wiki, SetPermanent | https://geckwiki.com/index.php?title=SetPermanent | 2026-11-21 |
| GECK Wiki, GetDebugSelection | https://geckwiki.com/index.php?title=GetDebugSelection | 2026-11-21 |
| GECK Wiki, Con SetGameSetting | https://geckwiki.com/index.php?title=Con_SetGameSetting | 2026-11-21 |
| GECK Wiki, Con Save | https://geckwiki.com/index.php?title=Con_Save | 2026-11-21 |
| GECK Wiki, Con LoadGame | https://geckwiki.com/index.php?title=Con_LoadGame | 2026-11-21 |
| GECK Wiki, Con QuitGame | https://geckwiki.com/index.php?title=Con_QuitGame | 2026-11-21 |
| GECK Wiki, Con TCL | https://geckwiki.com/index.php?title=Con_TCL | 2026-11-21 |
| GECK Wiki, Con TFC | https://geckwiki.com/index.php?title=Con_TFC | 2026-11-21 |
| GECK Wiki, GetTFC | https://geckwiki.com/index.php?title=GetTFC | 2026-11-21 |
| GECK Wiki, Con SetUFOCamSpeedMult | https://geckwiki.com/index.php?title=Con_SetUFOCamSpeedMult | 2026-11-21 |
| GECK Wiki, Con TFIK | https://geckwiki.com/index.php?title=Con_TFIK | 2026-11-21 |
| GECK Wiki, Con SetVel | https://geckwiki.com/index.php?title=Con_SetVel | 2026-11-21 |

## Claims

**Printing**

### C1

- claim: `PrintToConsole`, short form `PrintC`, takes a message string and then up to 20 values that fill the format specifiers in the message, and writes one line to the console. It comes from the Fallout 3 script extender. A string variable is not printed by naming it: it must first be turned into text with the to-string operator.
- tag: documented
- source: https://geckwiki.com/index.php?title=PrintToConsole
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with a format string and 20 values fails to compile, or a string variable passed bare prints its text.

### C2

- claim: `DebugPrint`, short form `DBPrintC`, takes the same arguments as `PrintToConsole` and prints only when debug mode is switched on for the mod whose script makes the call. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=DebugPrint
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call prints while debug mode is off for the calling mod.

### C3

- claim: `Print` takes one argument, an expression of the extender's expression language that yields a string, and writes it to the console. Extender operators and nested function calls work inside it without the compiler override, as they do in `Let` and `Eval`. Text is joined with the plus operator and other values are turned into text with the to-string operator, so a format string is not needed; format specifiers still work where wanted, for example the one that ends a line.
- tag: documented
- source: https://geckwiki.com/index.php?title=Print
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A `Print` line that joins two strings with plus fails to compile outside a compiler-override block.

### C4

- claim: `PrintVar`, short form `PrintV`, was added in version 6.1. It takes a variable, not a value, and prints the variable's name and current value to the console. Since version 6.3.0 it takes up to 14 further variables and prints each as if called once per variable. An array variable prints its contents.
- tag: documented
- source: https://geckwiki.com/index.php?title=PrintVar
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with 15 variables fails to compile on version 6.3.0, or the output lacks the variable's name.

### C5

- claim: `DebugPrintVar`, short form `DPrintV`, was added in version 6.3.0. It takes one variable and prints like `PrintVar`, but only when debug mode is on for the calling mod.
- tag: documented
- source: https://geckwiki.com/index.php?title=DebugPrintVar
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call prints while debug mode is off for the calling mod.

### C6

- claim: `PrintActiveTile` takes nothing and prints the name of the interface element that is highlighted at that moment. It comes from the Fallout 3 script extender. The page does not say where the name is printed or what happens when nothing is highlighted.
- tag: documented
- source: https://geckwiki.com/index.php?title=PrintActiveTile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns the name as a string instead of printing it.

**Console echo and output file**

### C7

- claim: `GetConsoleEcho` takes nothing and returns 1 when the game echoes the output of console commands to the console, and 0 when not.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetConsoleEcho
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The value does not change after `SetConsoleEcho` changes the state.

### C8

- claim: `SetConsoleEcho` takes EchoState (flag), sets whether the game echoes to the console, and returns the state that held before the call.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetConsoleEcho
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two calls with 1 in a row return 0 both times.

### C9

- claim: `Con_SCOF` takes FileName (string). It is the script form of the console command that names a console output file. After the call, and until the session ends, each line printed to the console is copied into a text file with the given name, placed in the game's installation folder. The file is made when missing; when present, new lines go after the old ones.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_SCOF
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call and one printed line, the file is missing, or an older file of that name lost its previous content.

### C10

- claim: `Con_Inv` is called on a container or actor, takes nothing, and runs the console command that lists that inventory in the console. It prints nothing unless console echo is on.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_Inv
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Debug_Dumps (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The inventory is listed while console echo is off.

### C11

- claim: `Con_ShowVars` is called on a reference, takes nothing, and prints name and value of every variable of the script attached to that reference; the tutorial on dumps adds that scripts on the reference's inventory items are included. It needs console echo on. String and array variables show their id number, not their content.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_ShowVars
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Debug_Dumps (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string variable's text appears in the output.

### C12

- claim: `Con_SQV` takes a quest, ToShowVarsOf, and prints the quest script's variables by name and value, followed by the quest's state: whether it runs, its current stage and its priority. It needs console echo on, was added in version 4 of the extender, and shows string and array variables as id numbers.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_SQV
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The output for a running quest lacks the stage or the priority.

### C13

- claim: `Con_TDT` takes nothing and runs the console command that switches the debug text display on or off.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_TDT
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two calls in a row leave the display in a different state than before.

**Assertions and documentation dumps**

### C14

- claim: `Assert` was added in version 6.2.7. It takes one argument, an expression read as true or false, and returns nothing. It is meant for tests: a script states what must hold after an operation, so that a regression shows up. The page does not say what happens when the assertion is false.
- tag: documented
- source: https://geckwiki.com/index.php?title=Assert
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile on version 6.2.7.

### C15

- claim: `DumpDocs` was added in version 6.3.6 and writes a description of registered script functions to the extender's log file. It takes four optional arguments: showQuickList (flag, default 0: when 1 the short format), startingOpcode (integer, default 5120, so only functions of the extender and its plugins are listed; 0 adds the game's own), showIfConditionOnly (flag, default 0) and showIfDeprecated (flag, default 0). It works in scripts only, not as a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=DumpDocs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with no arguments lists a function of the base game.

### C16

- claim: `DumpCommandWikiDoc`, short form `DumpWikiDoc`, was added in version 6.3.6. It takes commandName (string) and writes a skeleton of a reference-wiki entry for that command to the extender's log file: origin plugin, name, short form, return type, whether it can be a condition, and one entry per argument with its type. It works in scripts and from the console, not as a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=DumpCommandWikiDoc
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Nothing is added to the log after a call with the name of an existing command.

### C17

- claim: `GetCommandOpcode` was added in version 6.1.6. It takes CommandName (string) and returns the opcode of that command as an integer. The page's example gives 4109 for the game's own Activate.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCommandOpcode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with the name Activate returns a number other than 4109.

**What a reference variable holds**

### C18

- claim: `IsFormValid` takes a reference variable and returns 1 when it holds a form that exists now, either a reference or a base form. It returns 0 when the variable holds nothing or holds something that is not loaded at the moment, such as a reference that is not persistent and whose cell is not loaded. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsFormValid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 1 for a variable that was never assigned.

### C19

- claim: `IsReference` takes a reference variable and returns 1 when it holds a valid placed reference, 0 for a base form or nothing. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsReference
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 1 for a variable that holds a base form, in a script without the compiler override.

### C20

- claim: `IsReference` returns 1 for every argument when the call stands in a script block compiled with the compiler override. This is a fault of the original extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsReference
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In a compiler-override block the call returns 0 for a variable that holds a base form.
- engine: open: scripts written around the fault avoid the call in such blocks, so the correct answer is the likely target; decide when a mod is found that depends on the faulty answer

### C21

- claim: `GetObjectType`, short form `GetType`, takes an optional base form and may be called on a reference, whose base form is then used. It returns the type code of the form as an integer. It comes from the Fallout 3 script extender and can be used as a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetObjectType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called on a reference to a weapon and with the weapon's base form as argument, the two calls return different numbers.

### C22

- claim: `IsPersistent` is called on a reference, takes nothing, and returns 1 when that reference is persistent. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsPersistent
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 0 on a reference whose record is marked persistent.

### C23

- claim: `GetPermanent` answers two different questions by how it is called. Called on a reference with no argument, it returns 1 when that reference is persistent. Given a reference as argument, ItemOrActor, it returns 1 when that reference is flagged as a quest item. It takes references only, never base forms, and works for actors too, which `IsQuestItem` does not.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPermanent
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called with an actor reference that is flagged as quest item, it returns 0.

### C24

- claim: `SetPermanent` takes flag (integer) and an optional reference, and may be called on a reference instead. It sets or clears the flag that `GetPermanent` reads. The change is stored in the save. It works in scripts only, not as a condition; its page gives a float as return type without saying what it holds.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetPermanent
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The flag set in one session reads 0 after saving and loading.

### C25

- claim: The page of `SetPermanent` says it sets the flag on a base form, while its argument is written as a reference. Which of the two carries the flag is not settled by the page.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetPermanent
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An observation shows whether a second reference of the same base form reads the flag after the call.

### C26

- claim: `GetDebugSelection` takes nothing and returns the reference that was last selected in the console.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDebugSelection
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After clicking a reference in the open console the call returns a different reference.

**Console commands as functions**

### C27

- claim: `Con_SetGameSetting` takes settingName (string) and newValue (string) and sets a game setting as the console command does. Both arguments must be literals: variables are not accepted. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_SetGameSetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that passes a variable as the value compiles and sets the variable's value.

### C28

- claim: `Con_Save` takes saveName (string) and an optional integer, and saves the game under that name. A non-zero second argument also writes a text file that describes the saved data. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_Save
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: No save of that name exists after the call.

### C29

- claim: `Con_LoadGame` takes filename (string) and an optional integer, and loads the save of that name when it exists. With 1 as second argument it writes debugging information about the save to a text file. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_LoadGame
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with the name of an existing save does not load it.

### C30

- claim: `Con_QuitGame` takes nothing and ends the game at once, without passing through the menus. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_QuitGame
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The game shows a menu before it ends.

### C31

- claim: `Con_TCL` takes nothing and runs the console command that switches collision on or off.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_TCL
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two calls in a row leave collision in a different state than before.

### C32

- claim: `Con_TFC` takes nothing and runs the console command that switches the free flying camera on or off. `GetTFC` takes nothing and returns whether that camera is active; it can be used as a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_TFC
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetTFC (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After one `Con_TFC` from the normal view `GetTFC` returns 0.

### C33

- claim: `Con_SetUFOCamSpeedMult` takes SpeedMult (float) and sets the speed multiplier of the free flying camera as the console command does.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_SetUFOCamSpeedMult
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The camera's speed is unchanged after the call.

### C34

- claim: `Con_TFIK` takes nothing and runs the console command that switches foot inverse kinematics on or off.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_TFIK
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile.

### C35

- claim: `Con_SetVel` is called on a reference and takes an axis, written as one of the letters X, Y or Z, and a float. It sets the reference's velocity along that axis. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_SetVel
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call compiles with a number in place of the axis letter.

## Open questions

- What `Assert` does when its expression is false: a console line, a log line, a pop-up, or an end to the script.
- Where `PrintActiveTile` prints, and what it prints when nothing is highlighted.
- Whether `Con_SCOF` with an empty name stops the output file, and whether the file is flushed after each line.
- The exact text layout of `PrintVar` for each kind of variable. The layout is output of the extender, not of the game.
- What `GetCommandOpcode` returns for a name that is not a command.
- The opcodes of these functions. The reference pages state none.
