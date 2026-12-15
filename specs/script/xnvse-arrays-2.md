---
topic: xnvse-arrays-2
system: script
status: draft
---

# xNVSE script functions: arrays, part 2: reading, changing, sorting and printing

## Scope

The functions of the script extender that read the size and keys of an array, search it, add, insert, resize and erase elements, sort, compare, and print an array for debugging, as their reference pages give them. The array model is in part 1.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Ar Size | https://geckwiki.com/index.php?title=Ar_Size | 2026-11-21 |
| GECK Wiki, Ar HasKey | https://geckwiki.com/index.php?title=Ar_HasKey | 2026-11-21 |
| GECK Wiki, Ar Keys | https://geckwiki.com/index.php?title=Ar_Keys | 2026-11-21 |
| GECK Wiki, Ar First | https://geckwiki.com/index.php?title=Ar_First | 2026-11-21 |
| GECK Wiki, Ar Last | https://geckwiki.com/index.php?title=Ar_Last | 2026-11-21 |
| GECK Wiki, Ar Next | https://geckwiki.com/index.php?title=Ar_Next | 2026-11-21 |
| GECK Wiki, Ar Prev | https://geckwiki.com/index.php?title=Ar_Prev | 2026-11-21 |
| GECK Wiki, Ar Find | https://geckwiki.com/index.php?title=Ar_Find | 2026-11-21 |
| GECK Wiki, Ar Packed | https://geckwiki.com/index.php?title=Ar_Packed | 2026-11-21 |
| GECK Wiki, Ar Append | https://geckwiki.com/index.php?title=Ar_Append | 2026-11-21 |
| GECK Wiki, Ar Insert | https://geckwiki.com/index.php?title=Ar_Insert | 2026-11-21 |
| GECK Wiki, Ar InsertRange | https://geckwiki.com/index.php?title=Ar_InsertRange | 2026-11-21 |
| GECK Wiki, Ar Resize | https://geckwiki.com/index.php?title=Ar_Resize | 2026-11-21 |
| GECK Wiki, Ar Erase | https://geckwiki.com/index.php?title=Ar_Erase | 2026-11-21 |
| GECK Wiki, Ar Sort | https://geckwiki.com/index.php?title=Ar_Sort | 2026-11-21 |
| GECK Wiki, Ar SortAlpha | https://geckwiki.com/index.php?title=Ar_SortAlpha | 2026-11-21 |
| GECK Wiki, Ar CustomSort | https://geckwiki.com/index.php?title=Ar_CustomSort | 2026-11-21 |
| GECK Wiki, Ar DeepEquals | https://geckwiki.com/index.php?title=Ar_DeepEquals | 2026-11-21 |
| GECK Wiki, Ar Dump | https://geckwiki.com/index.php?title=Ar_Dump | 2026-11-21 |
| GECK Wiki, Ar DumpF | https://geckwiki.com/index.php?title=Ar_DumpF | 2026-11-21 |
| GECK Wiki, Ar DumpID | https://geckwiki.com/index.php?title=Ar_DumpID | 2026-11-21 |
| GECK Wiki, Tutorial: Array Variables 4 | https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_4 | 2026-11-21 |
| GECK Wiki, Tutorial: Array Variables 5 | https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_5 | 2026-11-21 |

## Claims

**Size and keys**

### C1

- claim: `Ar_Size` takes one array, ToCheck, and returns an integer: the number of elements. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Size
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C2

- claim: `Ar_Size` returns -1 for an array variable that holds no array, and 0 for an array that exists and is empty.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Size
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_4 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function returns 0 for a variable that was never assigned.

### C3

- claim: `Ar_HasKey` takes ToCheck (array) and Key (a number or a string, to fit the kind of array) and returns 1 when the array has an element under that key and 0 when not. It is not called on a reference. It works on every kind of array.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_HasKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C4

- claim: `Ar_Keys` takes one array, Source, and returns a new array of the Array kind whose values are all keys of Source, in ascending key order. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Keys
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C5

- claim: `Ar_First` takes one array, Source, and returns its first key, a number or a string by kind of array. It is not called on a reference. For a Map or StringMap that is the lowest key in sort order.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_First
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C6

- claim: The page says that for the Array kind the result equals reading element 0, which would be the first value, not the first key. The function's stated result is a key, so the key 0 is the reading taken here.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_First
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: For an array of the Array kind whose first value is not 0, the function returns that value.

### C7

- claim: `Ar_Last` takes one array, Source, and returns its last key, a number or a string by kind of array. It is not called on a reference. For the Array kind that is the size minus 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Last
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C8

- claim: `Ar_Next` takes Source (array) and Key (a number or a string) and returns the key that follows Key in the array's order. It is not called on a reference. For the Array kind that is Key plus 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Next
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C9

- claim: `Ar_Next` and `Ar_Prev` return the invalid numeric key, or the invalid string key for a StringMap, when there is no key in that direction.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Next
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Ar_Prev (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call of `Ar_Next` with the last key of a Map returns 0 or the same key.

### C10

- claim: `Ar_Prev` takes Source (array) and a key (a number or a string) and returns the key that comes before it in the array's order. It is not called on a reference. For the Array kind that is the key minus 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Prev
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C11

- claim: `Ar_Find` takes Value (any), ToSearch (array) and an optional Subrange (a range of keys, written as first key, colon, last key), and returns the key of the first element whose value equals Value. It is not called on a reference. With Subrange only the keys in that range are searched.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Find
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C12

- claim: When the value is not found, `Ar_Find` returns the invalid numeric key for the Array and Map kinds and the invalid string key for a StringMap.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Find
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A search for an absent value in a StringMap returns a number.

### C13

- claim: `Ar_Packed` takes one array, Target, and returns 1 when the array is of the Array kind and 0 when it is a map. It is not called on a reference. It exists since version 5.0.1.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Packed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C14

- claim: The page names only the map for the result 0. A StringMap presumably gives 0 as well.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Packed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The function returns 1 for a StringMap.

**Changing an array in place**

### C15

- claim: `Ar_Append` takes list (array) and element (any) and adds the element at the end of the array. It returns nothing. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Append
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C16

- claim: `Ar_Append` needs an existing array of the Array kind. It does not add to a Map or StringMap, and the variable must hold an array first.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Append
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call on a Map adds an element.

### C17

- claim: `Ar_Insert` takes Array (array), Index (integer) and Element (any), puts the element at that index of an array of the Array kind, and moves the elements at and above the index up by one. It returns 1 on success and 0 on failure. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Insert
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_5 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C18

- claim: The index may be at most the current size. An index equal to the size appends. A higher index fails, and so does a Map or StringMap as target.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Insert
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_5 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An insert at an index two above the last key succeeds and leaves a gap.

### C19

- claim: `Ar_InsertRange` takes Array (array), Index (integer) and ToInsert (array), and inserts every element of ToInsert, in order, at that index of an array of the Array kind. Later elements move up by the number inserted. It returns 1 on success and 0 on failure, under the same index rule and kind rule as `Ar_Insert`. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_InsertRange
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_5 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C20

- claim: `Ar_Resize` takes List (array), NewSize (integer) and an optional PadValue (any), and changes the size of an array of the Array kind in place. It returns 1 on success and 0 on failure. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Resize
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C21

- claim: Shrinking removes elements from the end. Growing appends elements that hold PadValue, or 0 when PadValue is left out.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Resize
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Growing without a pad value adds elements that are not the number 0.

### C22

- claim: `Ar_Erase` takes Parent (array) and an optional ToErase (one key, or a range of keys written as first key, colon, last key), removes the matching elements, and returns an integer: the count removed. It is not called on a reference. It works on every kind of array, with a key of the type that fits the kind.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Erase
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C23

- claim: A range removes every element whose key lies between the two ends, both ends included. Leaving ToErase out removes all elements.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Erase
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call without a key leaves the array unchanged.

### C24

- claim: After an erase in an array of the Array kind, the elements above the removed ones move down so that keys stay consecutive.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Erase
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_4 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After erasing key 1 of a four-element array, the array has keys 0, 2 and 3.

### C25

- claim: A key that is not in the array is not an error: nothing is removed. The invalid key that `Ar_Find` returns for a miss can therefore be passed on without a check.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Erase
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with a key that is absent stops the script or prints an error.

**Sorting and comparing**

### C26

- claim: `Ar_Sort` takes Source (array of any kind) and an optional switch SortDescending, and returns a new array of the Array kind with the values of Source in sorted order. The keys of a Map or StringMap are not kept. Order is ascending unless the switch is 1. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Sort
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C27

- claim: All values must be of one type: all strings, all numbers or all forms. Strings sort alphabetically without regard to letter case, numbers by value, forms by form id. With mixed types the result is an empty array.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Sort
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_5 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A source that holds a number and a string returns a non-empty array.

### C28

- claim: `Ar_SortAlpha` takes Source (array of any kind) and an optional switch SortDescending, and returns a new array with the values sorted alphabetically, without regard to letter case, ascending unless the switch is 1. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_SortAlpha
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_5 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C29

- claim: Values need not share a type. A number is compared as its text form, a form as its name when it has one and otherwise as the text of its form id.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_SortAlpha
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_5 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A source with a number, a string and a named form returns an empty array.

### C30

- claim: `Ar_CustomSort` takes Source (array), ComparisonUDF (a user-defined function or lambda) and an optional switch ReverseSort, and returns a new array of the Array kind sorted by that function. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_CustomSort
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C31

- claim: The comparison function is called many times with two parameters. Each is an array with one element, at key 0, that holds one value of Source. The function returns true when its first value belongs before the second.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_CustomSort
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_5 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The comparison function receives the two values directly and not wrapped in arrays.

### C32

- claim: With ReverseSort set, the order that the comparison function defines is reversed.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_CustomSort
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C33

- claim: The comparison must be consistent. The page warns that an inconsistent one can loop without end and crash the game.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_CustomSort
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A comparison that always returns true ends normally on every input.

### C34

- claim: `Ar_DeepEquals`, also named `Ar_DeepCompare`, takes two arrays, array1 and array2, and returns 1 when both hold the same keys and values in the same order, nested arrays compared by content to any depth, and 0 when not. It is not called on a reference. It exists since version 6.2.1.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_DeepEquals
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C35

- claim: `Ar_DeepEquals` returns 1 when both arguments are the null array.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_DeepEquals
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two uninitialized array variables compare as 0.

### C36

- claim: A difference in a key alone, with equal values, makes the result 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_DeepEquals
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two Maps with the same values under different keys compare as 1.

**Printing for debugging**

### C37

- claim: `Ar_Dump` takes one array, ToDump, and prints its contents to the console in readable form. It returns nothing. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Dump
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C38

- claim: As the examples show it, the printout starts with the array's id, then the number of references to the array and the owning plugin with its load order index, then one line per element with the key in square brackets and the value. A numeric key prints with six decimals. A form prints as its name, or a placeholder when it has none, and its form id as eight hexadecimal digits. The print does not depend on debug mode.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Dump
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Array_Variables_4 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The printout omits the keys, or prints nothing unless debug mode is on.

### C39

- claim: `Ar_DumpF` takes ToDump (array), fileName (string) and an optional switch bAppend, and writes the same printout to that file in the game's folder. It returns nothing. It is not called on a reference. It exists since version 6.1.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_DumpF
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C40

- claim: With bAppend left out or 1 the text is added after what the file holds. With 0 the file's earlier content is erased first.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_DumpF
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A second call without bAppend leaves only the second printout in the file.

### C41

- claim: `Ar_DumpID` takes one integer, ArrayID, and prints the array with that id to the console as `Ar_Dump` does. It returns nothing. It is not called on a reference. It serves the console, where no variable name is at hand. The console command that shows a quest's variables shows the ids.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_DumpID
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

## Open questions

- What does `Ar_Insert`, `Ar_Append` or `Ar_Resize` do when the variable holds no array: fail quietly, or print an error?
- Does `Ar_Find` compare a form value by form id and a string value with or without regard to letter case?
- What do `Ar_First` and `Ar_Last` return for an empty array?
- Is the sort of `Ar_Sort` and `Ar_CustomSort` stable for equal values?
- Compat for ADR 0049: `Ar_Sort` orders forms by form id, so with 64-bit form ids the order inside one plugin and the order between plugins by load order must stay what a script on the original sees. Which scripts depend on that order?
