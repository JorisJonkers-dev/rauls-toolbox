---
topic: jip-auxiliary-variables
system: script
status: draft
---

# JIP LN NVSE script functions: auxiliary variables and reference-keyed arrays

## Scope

The functions of the JIP LN plugin that keep values on any form under a name (auxiliary variables), and the named arrays whose keys are forms (reference-keyed arrays, called RefMap arrays by the reference). The concept pages for both are not in the archive; the claims come from the function pages.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, AuxiliaryVariableSetFloat | https://geckwiki.com/index.php?title=AuxiliaryVariableSetFloat | 2026-11-21 |
| GECK Wiki, AuxiliaryVariableGetFloat | https://geckwiki.com/index.php?title=AuxiliaryVariableGetFloat | 2026-11-21 |
| GECK Wiki, AuxiliaryVariableGetSize | https://geckwiki.com/index.php?title=AuxiliaryVariableGetSize | 2026-11-21 |
| GECK Wiki, AuxiliaryVariableEraseAll | https://geckwiki.com/index.php?title=AuxiliaryVariableEraseAll | 2026-11-21 |
| GECK Wiki, ClearJIPSavedData | https://geckwiki.com/index.php?title=ClearJIPSavedData | 2026-11-21 |
| GECK Wiki, AuxiliaryVariableGetType | https://geckwiki.com/index.php?title=AuxiliaryVariableGetType | 2026-11-21 |
| GECK Wiki, AuxiliaryVariableSetRef | https://geckwiki.com/index.php?title=AuxiliaryVariableSetRef | 2026-11-21 |
| GECK Wiki, AuxiliaryVariableSetString | https://geckwiki.com/index.php?title=AuxiliaryVariableSetString | 2026-11-21 |
| GECK Wiki, AuxiliaryVariableGetRef | https://geckwiki.com/index.php?title=AuxiliaryVariableGetRef | 2026-11-21 |
| GECK Wiki, AuxiliaryVariableGetString | https://geckwiki.com/index.php?title=AuxiliaryVariableGetString | 2026-11-21 |
| GECK Wiki, AuxiliaryVariableErase | https://geckwiki.com/index.php?title=AuxiliaryVariableErase | 2026-11-21 |
| GECK Wiki, AuxiliaryVariableGetAsArray | https://geckwiki.com/index.php?title=AuxiliaryVariableGetAsArray | 2026-11-21 |
| GECK Wiki, AuxiliaryVariableSetFromArray | https://geckwiki.com/index.php?title=AuxiliaryVariableSetFromArray | 2026-11-21 |
| GECK Wiki, AuxiliaryVariableGetAll | https://geckwiki.com/index.php?title=AuxiliaryVariableGetAll | 2026-11-21 |
| GECK Wiki, AuxVarGetFltCond | https://geckwiki.com/index.php?title=AuxVarGetFltCond | 2026-11-21 |
| GECK Wiki, RefMapArraySetFloat | https://geckwiki.com/index.php?title=RefMapArraySetFloat | 2026-11-21 |
| GECK Wiki, RefMapArrayGetAll | https://geckwiki.com/index.php?title=RefMapArrayGetAll | 2026-11-21 |
| GECK Wiki, RefMapArraySetRef | https://geckwiki.com/index.php?title=RefMapArraySetRef | 2026-11-21 |
| GECK Wiki, RefMapArraySetString | https://geckwiki.com/index.php?title=RefMapArraySetString | 2026-11-21 |
| GECK Wiki, RefMapArrayGetFloat | https://geckwiki.com/index.php?title=RefMapArrayGetFloat | 2026-11-21 |
| GECK Wiki, RefMapArrayGetRef | https://geckwiki.com/index.php?title=RefMapArrayGetRef | 2026-11-21 |
| GECK Wiki, RefMapArrayGetString | https://geckwiki.com/index.php?title=RefMapArrayGetString | 2026-11-21 |
| GECK Wiki, RefMapArrayGetType | https://geckwiki.com/index.php?title=RefMapArrayGetType | 2026-11-21 |
| GECK Wiki, RefMapArrayGetSize | https://geckwiki.com/index.php?title=RefMapArrayGetSize | 2026-11-21 |
| GECK Wiki, RefMapArrayGetKeys | https://geckwiki.com/index.php?title=RefMapArrayGetKeys | 2026-11-21 |
| GECK Wiki, RefMapArrayGetFirst | https://geckwiki.com/index.php?title=RefMapArrayGetFirst | 2026-11-21 |
| GECK Wiki, RefMapArrayGetNext | https://geckwiki.com/index.php?title=RefMapArrayGetNext | 2026-11-21 |
| GECK Wiki, RefMapArrayErase | https://geckwiki.com/index.php?title=RefMapArrayErase | 2026-11-21 |
| GECK Wiki, RefMapArrayValidate | https://geckwiki.com/index.php?title=RefMapArrayValidate | 2026-11-21 |
| GECK Wiki, RefMapArrayDestroy | https://geckwiki.com/index.php?title=RefMapArrayDestroy | 2026-11-21 |

## Claims

**The model of auxiliary variables**

### C1

- claim: An auxiliary variable belongs to one form, its owner, and has a name. The owner is the reference the function is called on, or the form given as the last argument, which is optional and, when given, takes the place of the calling reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableSetFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AuxiliaryVariableGetFloat (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A value set with a form as last argument is read back from the calling reference instead of from that form.

### C2

- claim: An auxiliary variable holds a row of elements numbered from 0. Each element is a float, a form or a string, and the elements of one variable may differ in kind.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableGetFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AuxiliaryVariableGetSize (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A variable whose element 0 is a float refuses a string at element 1.

### C3

- claim: There are four classes of auxiliary variable, numbered 0 permanent and private, 1 temporary and private, 2 permanent and public, 3 temporary and public. Private variables are tied to the mod whose script made them; public ones are shared by all mods.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableEraseAll
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A private variable set by one mod is read by a script of another mod under the same name and owner.

### C4

- claim: Permanent variables are stored with the save; the page on clearing the plugin's saved data lists them among what the save holds. Temporary ones are, by their name, not kept.
- tag: documented
- source: https://geckwiki.com/index.php?title=ClearJIPSavedData
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AuxiliaryVariableEraseAll (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A permanent variable is gone after saving and loading.

### C5

- claim: The function pages do not say how a variable's class is chosen when it is made; the functions that set a value take no class argument, so the class has to follow from the name. The concept page that would say is not in the archive.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableEraseAll
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The concept page states the rule.

### C6

- claim: Privacy goes by the plugin of the calling script. The pages warn: when a patch plugin overrides a script that uses private variables, the overriding script counts as the patch plugin's, and the other scripts of the original plugin no longer see the variables it writes.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableEraseAll
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AuxiliaryVariableGetType (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script overridden by a patch plugin still shares private variables with the scripts of the original plugin.

**Reading and writing**

### C7

- claim: `AuxiliaryVariableSetFloat` (short form `AuxVarSetFlt`), `AuxiliaryVariableSetRef` (`AuxVarSetRef`) and `AuxiliaryVariableSetString` (`AuxVarSetStr`) each take varName (string), value (a float, a form or a string), an optional index (integer, default 0) and the optional owner form, and return 1 on success. They write the value into the element at that index, creating the variable when needed. Index -1 adds the value as a new last element.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableSetFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AuxiliaryVariableSetRef (saved 2026-11-21), https://geckwiki.com/index.php?title=AuxiliaryVariableSetString (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Three calls with index -1 leave a variable of size 1.

### C8

- claim: `AuxiliaryVariableGetFloat` (short form `AuxVarGetFlt`), `AuxiliaryVariableGetRef` (`AuxVarGetRef`) and `AuxiliaryVariableGetString` (`AuxVarGetStr`) each take varName, an optional index (default 0) and the optional owner form, and return the element at that index as a float, a form or a string. Index -1 means the last element.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableGetFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AuxiliaryVariableGetRef (saved 2026-11-21), https://geckwiki.com/index.php?title=AuxiliaryVariableGetString (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With index -1 the first element is returned for a variable of three elements.

### C9

- claim: A getter returns the empty value of its kind, 0 or an empty string, when the variable does not exist, has no element at the index, or holds an element of another kind there. The page of the float getter marks this as presumed; the two others state it.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableGetFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AuxiliaryVariableGetRef (saved 2026-11-21), https://geckwiki.com/index.php?title=AuxiliaryVariableGetString (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The float getter returns the number 5 for an element that holds the string "5".

### C10

- claim: `AuxiliaryVariableGetType`, short form `AuxVarType`, takes varName, an optional index (default 0; -1 the last) and the optional owner form. It returns the kind of that element: 0 none (no such variable or index), 1 float, 2 form, 4 string.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableGetType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a string element the call returns 3.

### C11

- claim: `AuxiliaryVariableGetSize`, short form `AuxVarSize`, takes varName and the optional owner form and returns the number of elements, or 0 when the variable does not exist.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableGetSize
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After two appends to a new variable the call returns another number than 2.

### C12

- claim: `AuxiliaryVariableErase`, short form `AuxVarErase`, takes varName, an optional index and the optional owner form. It removes the element at the index; without an index, or with -1, it removes the whole variable. It returns the number of elements left, not the number removed.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableErase
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Erasing one element of a variable of three returns 1.

### C13

- claim: `AuxiliaryVariableEraseAll`, short form `AuxVarEraseAll`, takes varClass (integer 0 to 3) and the optional owner form and removes every variable of that class on the owner. For a private class only the calling mod's variables go; for a public class all of them.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableEraseAll
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call for class 0 removes a private variable of another mod.

### C14

- claim: `AuxiliaryVariableGetAsArray`, short form `AuxVarGetAsArr`, takes varName and the optional owner form and returns an array with all elements of the variable.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableGetAsArray
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The array of a variable of three elements has another size.

### C15

- claim: `AuxiliaryVariableSetFromArray`, short form `AuxVarSetFromArr`, takes varName, an array and the optional owner form. It makes the variable hold the array's values, discarding what the variable held, and returns the new number of elements. Only values are taken: keys of keyed arrays are dropped. The variable keeps its own copy, with no tie to the array. Arrays that hold arrays are not supported.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableSetFromArray
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call a change to the source array shows in the variable.

### C16

- claim: `AuxiliaryVariableGetAll`, short form `AuxVarGetAll`, takes varClass (integer 0 to 3) and the optional owner form and returns a string-keyed array: one entry per variable of that class on the owner, keyed by its name, each holding an array of the variable's elements.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxiliaryVariableGetAll
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result is a flat array of values.

### C17

- claim: `AuxVarGetFltCond` is the condition form of the float getter: it returns the float at element 0 of a variable on the condition's subject, or 0 when the variable, the element or the kind does not fit. A condition cannot take a string, so the name is given indirectly: the first parameter selects a quest whose script holds a string variable, and the second, an integer, is that variable's index in the script. The text of that string variable is the name. The index is the variable's stored index, not its line in the script.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxVarGetFltCond
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The condition reads a variable named by the quest's editor id.

**Reference-keyed arrays**

### C18

- claim: A reference-keyed array has a name and maps forms to values; each value is a float, a form or a string. It is not owned by a form: the name alone identifies it, within the same four classes as auxiliary variables (0 permanent private, 1 temporary private, 2 permanent public, 3 temporary public).
- tag: documented
- source: https://geckwiki.com/index.php?title=RefMapArraySetFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RefMapArrayGetAll (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two arrays with the same name exist on two different owners.

### C19

- claim: `RefMapArraySetFloat` (short form `RefMapSetFlt`), `RefMapArraySetRef` (`RefMapSetRef`) and `RefMapArraySetString` (`RefMapSetStr`) each take arrName (string), value and an optional form. The key is the reference the function is called on, or the form given last, which then takes its place. The element under that key is set, and created when missing. Note the order with a form argument: value first, key second.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefMapArraySetFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RefMapArraySetRef (saved 2026-11-21), https://geckwiki.com/index.php?title=RefMapArraySetString (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with two forms stores the first as key and the second as value.

### C20

- claim: `RefMapArrayGetFloat` (short form `RefMapGetFlt`), `RefMapArrayGetRef` (`RefMapGetRef`) and `RefMapArrayGetString` (`RefMapGetStr`) each take arrName and the optional key form, and return the value under the key as a float, a form or a string. They return 0 or an empty string when the array does not exist, has no such key, or holds a value of another kind there.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefMapArrayGetFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RefMapArrayGetRef (saved 2026-11-21), https://geckwiki.com/index.php?title=RefMapArrayGetString (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The float getter returns a number for a key that was never set.

### C21

- claim: `RefMapArrayGetType`, short form `RefMapGetType`, takes arrName and the optional key form and returns the kind of the value under the key: 0 none, 1 float, 2 form, 4 string.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefMapArrayGetType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a form value the call returns 1.

### C22

- claim: `RefMapArrayGetSize`, short form `RefMapSize`, takes arrName and returns the number of elements, 0 when the array does not exist. `RefMapArrayGetKeys`, short form `RefMapKeys`, takes arrName and returns an array of all its keys.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefMapArrayGetSize
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RefMapArrayGetKeys (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The key array's size differs from the size the first function returns.

### C23

- claim: `RefMapArrayGetFirst`, short form `RefMapFirst`, takes arrName and returns an array of two elements: the first key and its value. `RefMapArrayGetNext`, short form `RefMapNext`, takes arrName and returns the pair after the one last returned by either function, or the null array when none follows. Together they walk the array.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefMapArrayGetFirst
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RefMapArrayGetNext (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the last pair the next call returns the first pair again.

### C24

- claim: `RefMapArrayErase`, short form `RefMapErase`, takes arrName and the optional key form, removes the element under the key and returns the array's new size.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefMapArrayErase
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The size returned equals the size before the call.

### C25

- claim: `RefMapArrayValidate`, short form `RefMapValidate`, takes arrName, removes every element whose key is a reference that no longer exists, and returns the size after cleaning.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefMapArrayValidate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A key of a deleted reference is still listed after the call.

### C26

- claim: `RefMapArrayDestroy`, short form `RefMapDestroy`, takes arrName and deletes the whole array.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefMapArrayDestroy
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `RefMapArrayGetSize` returns more than 0 after the call.

### C27

- claim: `RefMapArrayGetAll`, short form `RefMapGetAll`, takes refMapClass (integer 0 to 3) and returns a string-keyed array with one entry per reference-keyed array of that class, keyed by name, each holding that array's keys.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefMapArrayGetAll
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The entries hold values instead of keys.

## Open questions

- How the class of an auxiliary variable or a reference-keyed array follows from its name.
- Whether names are matched without regard to case.
- What a setter does with an index beyond the last element.
- In which order a reference-keyed array is walked.
- What happens to variables whose owner is a reference that is deleted, and to those owned by run-time forms after a load.
- The opcodes of these functions. The reference pages state none.
