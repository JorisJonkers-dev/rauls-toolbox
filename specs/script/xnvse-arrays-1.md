---
topic: xnvse-arrays-1
system: script
status: draft
---

# xNVSE script functions: arrays, part 1: the array model, constants and construction

## Scope

How array variables of the script extender behave as its reference and tutorial pages state it (kinds, keys, values, identity, lifetime, saving), then the functions that return the array constants and the functions that build a new array. Reading, changing, sorting and printing arrays are in part 2; functions that take a function argument, the expression commands and the array-returning queries are in parts 3 and 4. Lambdas, user-defined functions, the loop commands and the expression operators are named here and need their own specs.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Array Variable | https://geckwiki.com/index.php?title=Array_Variable | 2026-11-21 |
| GECK Wiki, Introduction to NVSE arrays | https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays | 2026-11-21 |
| GECK Wiki, Tutorial: Array Variables 1 | https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_1 | 2026-11-21 |
| GECK Wiki, Tutorial: Array Variables 2 | https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_2 | 2026-11-21 |
| GECK Wiki, Tutorial: Array Variables 3 | https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_3 | 2026-11-21 |
| GECK Wiki, Tutorial: Array Variables 4 | https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_4 | 2026-11-21 |
| GECK Wiki, Ar Null | https://geckwiki.com/index.php?title=Ar_Null | 2026-11-21 |
| GECK Wiki, Ar BadNumericIndex | https://geckwiki.com/index.php?title=Ar_BadNumericIndex | 2026-11-21 |
| GECK Wiki, Ar BadStringIndex | https://geckwiki.com/index.php?title=Ar_BadStringIndex | 2026-11-21 |
| GECK Wiki, Ar Find | https://geckwiki.com/index.php?title=Ar_Find | 2026-11-21 |
| GECK Wiki, Ar Construct | https://geckwiki.com/index.php?title=Ar_Construct | 2026-11-21 |
| GECK Wiki, Ar List | https://geckwiki.com/index.php?title=Ar_List | 2026-11-21 |
| GECK Wiki, Ar Map | https://geckwiki.com/index.php?title=Ar_Map | 2026-11-21 |
| GECK Wiki, Ar Range | https://geckwiki.com/index.php?title=Ar_Range | 2026-11-21 |
| GECK Wiki, Ar Init | https://geckwiki.com/index.php?title=Ar_Init | 2026-11-21 |
| GECK Wiki, Ar Generate | https://geckwiki.com/index.php?title=Ar_Generate | 2026-11-21 |
| GECK Wiki, Ar Copy | https://geckwiki.com/index.php?title=Ar_Copy | 2026-11-21 |
| GECK Wiki, Ar DeepCopy | https://geckwiki.com/index.php?title=Ar_DeepCopy | 2026-11-21 |
| GECK Wiki, Ar Unique | https://geckwiki.com/index.php?title=Ar_Unique | 2026-11-21 |
| GECK Wiki, Ar Erase | https://geckwiki.com/index.php?title=Ar_Erase | 2026-11-21 |
| GECK Wiki, Ar DeepEquals | https://geckwiki.com/index.php?title=Ar_DeepEquals | 2026-11-21 |

## Claims

**The array model**

### C1

- claim: Array variables exist since version 4 of the script extender. A script declares one with the variable type `array_var`. The variable holds no array until one is assigned to it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Array_Variable
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that declares an `array_var` fails to compile on version 4 or later.

### C2

- claim: There are three kinds of array, set by the kind of key: Array (also called regular or list array), Map and StringMap.
- tag: documented
- source: https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A fourth kind of array can be made with the documented functions.

### C3

- claim: An array of the Array kind has whole-number keys that start at 0 and rise by 1 with no gaps. When an element is inserted or removed, the elements after it are renumbered so that this stays true.
- tag: documented
- source: https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_1 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the removal of a middle element, a later element keeps its old key.

### C4

- claim: For the Array kind, reading a key above the highest key is an error, and writing is allowed at exactly one above the highest key, which adds an element. The page gives this as a quotation from the documentation of the Oblivion script extender and says most of it still holds.
- tag: documented
- source: https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A write at one above the highest key fails, or a read above the highest key returns a value without an error.

### C5

- claim: A Map has numeric keys. Any number is allowed, negative and fractional ones too, and gaps between keys are allowed.
- tag: documented
- source: https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_1 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A Map refuses a negative or a fractional key.

### C6

- claim: A StringMap has string keys.
- tag: documented
- source: https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C7

- claim: StringMap keys ignore letter case, so two keys that differ only in case name the same element, and there is no practical limit on key length. The page gives this as a quotation from the documentation of the Oblivion script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two keys that differ only in letter case hold two separate values in one StringMap.

### C8

- claim: Every key in one array is unique and all keys of one array have the same type. A form or reference cannot be a key.
- tag: documented
- source: https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One array holds both a numeric and a string key.

### C9

- claim: The elements of every kind of array are kept in ascending order of key, whatever the order of insertion: numeric order for the Array and Map kinds, alphabetical order for a StringMap.
- tag: documented
- source: https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_2 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Walking a Map or StringMap visits the elements in insertion order where that differs from key order.

### C10

- claim: A value can be a string, a number, a form or reference, or another array. One array can hold any mix of these.
- tag: documented
- source: https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Storing two values of different types in one array fails.

### C11

- claim: An array variable that was never assigned, or that was assigned the result of `Ar_Null`, counts as uninitialized and its value is zero. A script can therefore test the variable as a truth value to learn whether it holds an array.
- tag: documented
- source: https://geckwiki.com/index.php?title=Array_Variable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An uninitialized array variable tests as true.

### C12

- claim: Assigning one array variable to another does not copy. Both variables then refer to the same array, so a change made through one is seen through the other.
- tag: documented
- source: https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_1 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the assignment, a change through one variable is not seen through the other.

### C13

- claim: Each array gets a number, its id, when it is made. After an array is removed its id can be given to a later array.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_4
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two live arrays have the same id.

### C14

- claim: Arrays that exist when a game is saved are written to the extender's own companion save file, the file with the extension nvse that belongs to the save, not to the game's save file.
- tag: documented
- source: https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_1 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An array held in a quest script variable is lost after save and load with the extender present.

### C15

- claim: From version 6 the extender counts the references to each array and destroys the array when none remain, so scripts need not destroy arrays themselves unless they must run on older versions.
- tag: documented
- source: https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: On version 6 or later, an array to which no variable and no other array refers still exists.

### C16

- claim: An array held in a variable of a quest script lasts as long as the quest's variables do. An array held in an object script, a spell script or a user-defined function is removed when that script ends.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_1
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An array held only by a local variable of a user-defined function still exists after the function returns.

### C17

- claim: The page of `Ar_Null` states an older rule: as of version 4.6.2 only arrays of user-defined functions are cleaned up automatically, and arrays held in other scripts must be cleared by assigning `Ar_Null`, or the save grows. This disagrees with the two claims before it for version 6 and later.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Null
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: On version 6 or later, an array left in an ended object script without `Ar_Null` is still written to the save.

### C18

- claim: When an array variable is assigned a different array, the array it held before is destroyed if nothing else refers to it. Assigning `Ar_Null` first is not needed.
- tag: documented
- source: https://geckwiki.com/index.php?title=Introduction_to_NVSE_arrays
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The earlier array still exists after its only variable was assigned another array.

### C19

- claim: Inside the extender's own expressions, an element is read or written with the key in square brackets after the variable's name. Assignment needs the command `Let` and a test in a condition needs `eval`, because the game's own `set` and `if` do not understand arrays.
- tag: documented
- source: https://geckwiki.com/index.php?title=Array_Variable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An element assignment written with the game's own `set` command compiles and works.

### C20

- claim: A `foreach` loop over an array fills an iterator variable with a StringMap of exactly two elements: under the key "key" the key of the current element, and under "value" its value. The loop sets the iterator itself and clears it when the loop ends.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_3
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The iterator still holds an array after the loop has ended.

### C21

- claim: Erasing the element that a forward loop is currently on can break the loop. The tutorial says this always happens for a Map or StringMap and sometimes for the Array kind. The advised ways are a backward loop for the Array kind, or collecting the keys and erasing after the loop.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Erase
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_4 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A `foreach` loop over a Map that erases each element as it visits it still visits every element.

### C22

- claim: From version 6.2.1 the operators for equal and not equal, used in the extender's expressions on two arrays, compare the top-level contents. An element that is itself an array is compared by its id only, not by its contents.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_DeepEquals
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two arrays whose only difference is that they hold different sub-arrays with equal contents compare as equal with the operator.

**Constants**

### C23

- claim: `Ar_Null` takes no parameters and returns an array value that stands for no array. It is not called on a reference. Assigning it to an array variable clears the variable, which then has the value 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Null
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C24

- claim: `Ar_BadNumericIndex` takes no parameters and returns the integer -99999, the value that stands for an invalid numeric key. It is not called on a reference. Other array functions return it when they find no key.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_BadNumericIndex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C25

- claim: `Ar_BadStringIndex` takes no parameters and returns an empty string, the value that stands for an invalid string key. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_BadStringIndex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C26

- claim: The page of `Ar_Find` and the tutorial write the invalid numeric key as the float -99999.0, where the page of `Ar_BadNumericIndex` calls it an integer. The pages agree on the number.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Find
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Ar_BadNumericIndex (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A comparison of the not-found result of `Ar_Find` with `Ar_BadNumericIndex` is false.

**Building a new array**

### C27

- claim: `Ar_Construct` takes one string, type, and returns a new empty array. The string is one of array, map or stringmap and sets the kind. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Construct
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C28

- claim: An array made from a script that the script runner executes must be cleared with `Ar_Null` when the script is done with it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Construct
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Ar_Null (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An array made in a script-runner script and never cleared is removed by the extender on its own.

### C29

- claim: `Ar_List` takes up to 20 values of any type, entry0 to entry19, all optional, and returns a new array of the Array kind that holds them in the order given. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_List
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C30

- claim: `Ar_Map` takes up to 20 pairs, each a key and a value joined by two colons, and returns a new array that holds those pairs. Keys are numbers or strings, values are of any type. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Map
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C31

- claim: The keys given to `Ar_Map` must all be numbers or all be strings. Integers and floats may be mixed. Numeric keys give a Map and string keys give a StringMap. A form as key, or a mix of string and number keys, makes the call fail.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Map
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with one string key and one numeric key returns a usable array.

### C32

- claim: `Ar_Range` takes Start (integer), End (integer) and an optional step (integer, default 1), and returns a new array of the Array kind with the integers from Start to End, both included, at that step. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Range
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C33

- claim: A negative step with Start above End gives the numbers in descending order.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Range
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with Start 10, End 5 and step -1 returns an empty array.

### C34

- claim: `Ar_Init` takes numElems (integer) and initElem (any) and returns a new array of the Array kind with numElems elements, each set to initElem. It is not called on a reference. It exists since version 6.1.7.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Init
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C35

- claim: The value expression is worked out once, before the array is filled, so a random number given as initElem appears identically in every element.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Init
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call whose value is a random-number call gives elements that differ.

### C36

- claim: `Ar_Generate` takes numElems (integer), valueGenerator (a user-defined function or lambda) and an optional keyGenerator (a user-defined function or lambda), and returns a new array of numElems elements. It is not called on a reference. It exists since version 6.1.7, and the third parameter since version 6.2.1.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Generate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C37

- claim: Without keyGenerator the result is of the Array kind and each result of valueGenerator is appended in turn. With keyGenerator each value is stored under the key that keyGenerator returns, and the result is a StringMap or a Map according to the type of the first key returned.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Generate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With a keyGenerator that returns strings, the result is of the Array kind.

### C38

- claim: For each element valueGenerator is called before keyGenerator.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Generate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A counter raised in valueGenerator and read in keyGenerator shows that keyGenerator ran first.

### C39

- claim: `Ar_Generate` returns the null array when keyGenerator returns a value that is neither a string nor a number.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Generate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A keyGenerator that returns a form still yields an array with elements.

### C40

- claim: `Ar_Copy` takes one array, Source, and returns a new array with the same keys and values. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Copy
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C41

- claim: The copy is shallow: an element that is an array is not duplicated, so the original and the copy refer to the same sub-array and a change to it shows in both.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Copy
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change to a sub-array reached through the copy is not seen through the original.

### C42

- claim: `Ar_DeepCopy` takes one array, Source, and returns a new array in which every nested array is duplicated too, to any depth. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_DeepCopy
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C43

- claim: `Ar_Unique` takes one array, source, and returns a shallow copy without duplicate values: the first occurrence of each value stays and later ones are dropped. It is not called on a reference. It exists since version 6.2.3.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Unique
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C44

- claim: `Ar_Unique` works only in a script, not as a condition function.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Unique
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function can be chosen and evaluated as a condition on a dialogue topic or package.

## Open questions

- Which of the two cleanup rules holds for an object script on version 6 or later: reference counting alone, or the need to assign `Ar_Null`?
- Do the quoted Oblivion rules (error on reading past the end, case-blind string keys) hold unchanged in this extender?
- How large can an array id become, and is it stored as a number in the variable so that arithmetic on it is possible?
