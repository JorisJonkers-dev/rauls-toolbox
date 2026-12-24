---
topic: xnvse-scripts-and-variables
system: script
status: draft
---

# xNVSE script functions: scripts as values and variables by name

## Scope

The functions of the script extender that treat a script as a form (get, set, remove, compare, run, compile from a text file, write back to text), that inspect a compiled script, and that read or write another object's script variables by name. `GetArrayVariable` is in the arrays files. User-defined functions and their call are in the event-handler files.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, CompareScripts | https://geckwiki.com/index.php?title=CompareScripts | 2026-11-21 |
| GECK Wiki, CompileScript | https://geckwiki.com/index.php?title=CompileScript | 2026-11-21 |
| GECK Wiki, DecompileScript | https://geckwiki.com/index.php?title=DecompileScript | 2026-11-21 |
| GECK Wiki, GetCallingScript | https://geckwiki.com/index.php?title=GetCallingScript | 2026-11-21 |
| GECK Wiki, GetCurrentScript | https://geckwiki.com/index.php?title=GetCurrentScript | 2026-11-21 |
| GECK Wiki, GetNthExplicitRef | https://geckwiki.com/index.php?title=GetNthExplicitRef | 2026-11-21 |
| GECK Wiki, GetNumExplicitRefs | https://geckwiki.com/index.php?title=GetNumExplicitRefs | 2026-11-21 |
| GECK Wiki, GetRefVariable | https://geckwiki.com/index.php?title=GetRefVariable | 2026-11-21 |
| GECK Wiki, GetScript | https://geckwiki.com/index.php?title=GetScript | 2026-11-21 |
| GECK Wiki, GetStringVariable | https://geckwiki.com/index.php?title=GetStringVariable | 2026-11-21 |
| GECK Wiki, GetVariable | https://geckwiki.com/index.php?title=GetVariable | 2026-11-21 |
| GECK Wiki, HasScriptCommand | https://geckwiki.com/index.php?title=HasScriptCommand | 2026-11-21 |
| GECK Wiki, HasVariable | https://geckwiki.com/index.php?title=HasVariable | 2026-11-21 |
| GECK Wiki, IsScripted | https://geckwiki.com/index.php?title=IsScripted | 2026-11-21 |
| GECK Wiki, RemoveScript | https://geckwiki.com/index.php?title=RemoveScript | 2026-11-21 |
| GECK Wiki, ResetAllVariables | https://geckwiki.com/index.php?title=ResetAllVariables | 2026-11-21 |
| GECK Wiki, RunScript | https://geckwiki.com/index.php?title=RunScript | 2026-11-21 |
| GECK Wiki, SetRefVariable | https://geckwiki.com/index.php?title=SetRefVariable | 2026-11-21 |
| GECK Wiki, SetScript | https://geckwiki.com/index.php?title=SetScript | 2026-11-21 |
| GECK Wiki, SetStringVariable | https://geckwiki.com/index.php?title=SetStringVariable | 2026-11-21 |
| GECK Wiki, SetVariable | https://geckwiki.com/index.php?title=SetVariable | 2026-11-21 |

## Claims

**Scripts attached to forms**

### C1

- claim: `IsScripted` takes an optional base form, or is called on a reference, whose base form is then used, and returns 1 when that form has a script attached, else 0. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsScripted
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C2

- claim: `GetScript` takes an optional base form, or is called on a reference, and returns the script form attached to the base form. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C3

- claim: `SetScript` takes NewScript (a script form) and an optional base form, or is called on a reference, and attaches the script to the base form. It returns the script that was attached before, if any.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C4

- claim: When `SetScript` is called on a reference, that reference's list of variables is rebuilt for the new script and the reference runs the new script at once. Other references of the same base form are not updated: their stored variable values no longer fit the new script.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call on one reference, a second reference of the same base form has variables that match the new script.

### C5

- claim: When the script of a base form is changed without a calling reference, references made from it keep the old script until the game is loaded again. The page advises doing the change in a block that runs in the main menu, before references are loaded.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A reference already loaded runs the new script on the next frame.

### C6

- claim: The page calls `SetScript` safe for quests, for objects that had no script, and for a reference that is the only one of its base form; for a base form with several references the outcome is not defined.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The original shows one fixed, repeatable outcome for a base form with several scripted references.

### C7

- claim: `RemoveScript` takes an optional base form, or is called on a reference, takes the script off the base form and returns it. Called on a reference it also clears that reference's script data, so the old script stops for that reference at once.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call on a reference, the reference's old script still runs on the next frame.

### C8

- claim: `ResetAllVariables` is called on a reference with a script and sets every variable of that reference's script to zero or empty. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=ResetAllVariables
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Inspecting and running scripts**

### C9

- claim: `GetCurrentScript` takes nothing and returns the script form of the script that makes the call.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C10

- claim: `GetCallingScript` takes nothing and, inside a user-defined function, returns the script that called the function.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCallingScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C11

- claim: `GetCallingScript` returns zero when the function was called from a dialogue result script or a quest stage script.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCallingScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called from a quest stage script, the function inside the user-defined function returns a script form.

### C12

- claim: `CompareScripts` takes two script forms and returns 1 when their compiled forms are identical.
- tag: documented
- source: https://geckwiki.com/index.php?title=CompareScripts
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C13

- claim: `GetNumExplicitRefs` takes an optional script form and returns how many forms that script, or the calling script, names outright in its text.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumExplicitRefs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C14

- claim: `GetNthExplicitRef` takes Index (integer) and an optional script form and returns the form at that place among the forms the script names outright.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNthExplicitRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C15

- claim: A form counts as named outright when the script text mentions it by its name: as the argument of a block type or as the object a command is called on, for instance.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumExplicitRefs
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNthExplicitRef (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script whose only mention of the player is as the object of one command has no named form.

### C16

- claim: `HasScriptCommand` takes CommandOpcode (integer), an optional script or scripted form, and an optional EventID (integer) that limits the search to one block type, and returns 1 when the script calls that command anywhere. It exists since version 6.1.6.
- tag: documented
- source: https://geckwiki.com/index.php?title=HasScriptCommand
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C17

- claim: The page's example gives 4109 as the opcode of the game's Activate command, and block type 2 as the activation block.
- tag: documented
- source: https://geckwiki.com/index.php?title=HasScriptCommand
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls Activate holds another opcode than 4109 for it.

### C18

- claim: `RunScript` takes a script form, or a form that has a script, and runs it without a reference. Since version 6.2.9 it returns whether the script reported success; before that it returned nothing and printed its result to the console.
- tag: documented
- source: https://geckwiki.com/index.php?title=RunScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C19

- claim: The page reports, as of version 4.6.3, that `RunScript` seems to run only the first block of the script, once, and only when that block's type fits the moment.
- tag: documented
- source: https://geckwiki.com/index.php?title=RunScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script with two blocks has both run by one call.

**Scripts from and to text files**

### C20

- claim: `CompileScript` (other name `GetUDFFromFile`) takes path (string) and an optional switch forceRecompile (default 0) and returns a script form compiled from a text file. It exists since version 6.3.3.
- tag: documented
- source: https://geckwiki.com/index.php?title=CompileScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C21

- claim: The path is relative to the folder nvse/user_defined_functions under Data and may include sub-folders.
- tag: documented
- source: https://geckwiki.com/index.php?title=CompileScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file directly under Data is found by its bare name.

### C22

- claim: When the text has the form of a user-defined function, the result can be called like one. The result is kept, so a second call with the same path does not compile again unless forceRecompile is 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=CompileScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the file is edited in a running game, a plain second call returns the new behaviour.

### C23

- claim: Such a file must not begin with a script-name line. With one, the original prints an error that the function block was not found, although the script may still compile.
- tag: documented
- source: https://geckwiki.com/index.php?title=CompileScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file with a script-name line compiles without any message.

### C24

- claim: `DecompileScript` takes a script form and an optional FileExtension (string) and writes the script as text to a file. It exists since version 6.1.6 and is meant for the console. Its syntax line gives an array as the result, with no meaning stated.
- tag: documented
- source: https://geckwiki.com/index.php?title=DecompileScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C25

- claim: The file goes to the folder DecompiledScripts in the game's root folder, in a sub-folder named after the plugin file, and is named after the script, with the extension gek unless another is given.
- tag: documented
- source: https://geckwiki.com/index.php?title=DecompileScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The file appears under the Data folder.

### C26

- claim: `DecompileScript` also accepts a package form and writes its three scripts; since version 6.3.3 it writes result scripts of every kind of form that has them.
- tag: documented
- source: https://geckwiki.com/index.php?title=DecompileScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: On version 6.3.3 a dialogue response with a result script yields no file.

**Variables by name**

### C27

- claim: `GetVariable` takes VarName (string) and an optional scripted object or quest, or is called on a reference, and returns a float: the value of that numeric variable of the object's script.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetVariable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C28

- claim: Passing the owner as an argument is required when it is a base form such as a quest. This lets a script read a quest variable of a plugin it does not name as a master.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetVariable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with a quest as the second argument fails where a call on a reference works.

### C29

- claim: `SetVariable` takes VarName (string), NewValue (float) and an optional owner, or is called on a reference, and sets that numeric variable. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetVariable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C30

- claim: `GetRefVariable` takes VarName (string) and an optional owner, or is called on a reference, and returns the form held by that reference variable.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRefVariable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C31

- claim: `SetRefVariable` takes VarName (string), NewValue (form) and an optional owner, or is called on a reference, and sets that reference variable. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetRefVariable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C32

- claim: `GetStringVariable` takes VarName (string) and an optional owner, or is called on a reference, and returns a string: the text of that string variable. It exists since version 6.4.6. The page's description and its example, which stores the result in a string variable, both say so; the label of a form in its syntax line is taken for a slip.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetStringVariable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result cannot be assigned to a string variable.

### C33

- claim: `SetStringVariable` takes VarName (string), NewValue (string) and an optional owner, or is called on a reference, and sets that string variable. It exists since version 6.4.6.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetStringVariable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C34

- claim: `HasVariable` takes VarName (string) and an optional owner, or is called on a reference, and returns 1 when the owner's script has a variable of that name, of any type.
- tag: documented
- source: https://geckwiki.com/index.php?title=HasVariable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a string variable of the script the function returns 0.

**Compatibility notes**

### C35

- claim: These functions expose the compiled form of scripts: the list of named forms, the opcodes, and text rebuilt from them. A rebuild whose compiled form differs from the original's still has to answer them as the original would for the same script text, since mods use them to find what other mods' scripts do.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNthExplicitRef
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=DecompileScript (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mod that searches scripts for a command by opcode finds other scripts here than in the original for the same load order.

## Open questions

- What GetVariable returns for a name the script lacks, and whether names are matched without regard to case.
- What the array result of DecompileScript holds.
- Whether CompareScripts compares the compiled bytes only or also the variable and reference lists.
- Whether a script compiled by CompileScript survives a load, and what form id it has (it is made at run time, so its id lies outside any plugin's range).
- The numbering of block types that EventID uses in HasScriptCommand; only 2 for the activation block is on the page.
- The opcodes of these functions. The reference pages state none.
