---
topic: xnvse-form-lists
system: script
status: draft
---

# xNVSE script functions: form lists

## Scope

The functions of the script extender that read and change form lists while the game runs. Arrays made from a list are in xnvse-arrays-4.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, ListGetCount | https://geckwiki.com/index.php?title=ListGetCount | 2026-11-21 |
| GECK Wiki, ListGetNthForm | https://geckwiki.com/index.php?title=ListGetNthForm | 2026-11-21 |
| GECK Wiki, ListGetFormIndex | https://geckwiki.com/index.php?title=ListGetFormIndex | 2026-11-21 |
| GECK Wiki, IsRefInList | https://geckwiki.com/index.php?title=IsRefInList | 2026-11-21 |
| GECK Wiki, ListAddForm | https://geckwiki.com/index.php?title=ListAddForm | 2026-11-21 |
| GECK Wiki, ListAddReference | https://geckwiki.com/index.php?title=ListAddReference | 2026-11-21 |
| GECK Wiki, ListRemoveNthForm | https://geckwiki.com/index.php?title=ListRemoveNthForm | 2026-11-21 |
| GECK Wiki, ListRemoveForm | https://geckwiki.com/index.php?title=ListRemoveForm | 2026-11-21 |
| GECK Wiki, ListReplaceNthForm | https://geckwiki.com/index.php?title=ListReplaceNthForm | 2026-11-21 |
| GECK Wiki, ListReplaceForm | https://geckwiki.com/index.php?title=ListReplaceForm | 2026-11-21 |
| GECK Wiki, ListClear | https://geckwiki.com/index.php?title=ListClear | 2026-11-21 |

## Claims

**Reading**

### C1

- claim: `ListGetCount` takes a form list and returns the number of entries as an integer. It comes from the Fallout 3 script extender. Entries that are references without the persistent flag are not counted properly.
- tag: documented
- source: https://geckwiki.com/index.php?title=ListGetCount
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A list of three base forms gives a count other than 3.

### C2

- claim: `ListGetNthForm` takes a form list and index (integer) and returns the entry at that place, a base form or a reference. Places count from 0; the last is the count less one. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=ListGetNthForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Index 0 does not return the first entry.

### C3

- claim: `ListGetFormIndex` takes a form list and a form, which may be a reference or a base form, and returns the place of that exact form in the list, or -1 when it is not in the list. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=ListGetFormIndex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a reference whose base form is in the list, but not the reference itself, the call returns a place.

### C4

- claim: `IsRefInList` takes ToCheck (form list) and For (any form) and returns a place in the list or -1. It first looks for the exact form. Failing that, it accepts an entry that is the base form of the given reference, or the levelled form it was made from. It can be a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsRefInList
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a reference whose base form is the second entry the call returns -1.

### C5

- claim: A reference kept in a form list must be persistent; otherwise its entry is cleared.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsRefInList
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ListGetCount (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A non-persistent reference added to a list is still returned by `ListGetNthForm` after its cell was unloaded and loaded.

**Changing**

### C6

- claim: `ListAddForm` takes a form list, formToAdd, an optional index (integer, default -2) and an optional flag checkForDupes (default 0). It inserts the form at that place; with no index or with -2 it adds at the end. It returns the place where the form went, or -1 when nothing was done. With checkForDupes set, a form already in the list is not added again; that argument exists since version 6.2.5.
- tag: documented
- source: https://geckwiki.com/index.php?title=ListAddForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Adding with no index puts the form at place 0.

### C7

- claim: `ListAddReference`, short form `ListAddRef`, is called on a reference and takes a form list, the optional index (default -2) and the optional checkForDupes (default 0). It adds the calling reference to the list by the rules of `ListAddForm` and returns the place or -1.
- tag: documented
- source: https://geckwiki.com/index.php?title=ListAddReference
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call adds the reference's base form instead of the reference.

### C8

- claim: Entries added with these two functions are not stored in the save. The game's own function for adding to a form list is the one whose additions are saved.
- tag: documented
- source: https://geckwiki.com/index.php?title=ListAddForm
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ListAddReference (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An entry added with `ListAddForm` is still in the list after saving, leaving the game and loading.

### C9

- claim: The same functions in the Fallout 3 extender corrupted memory. The New Vegas extender repaired that early on.
- tag: documented
- source: https://geckwiki.com/index.php?title=ListAddForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A long session that adds to lists with these functions on a current release of the New Vegas extender shows the corruption the Fallout 3 version had.
- engine: do not reproduce: the fixed behaviour is the target

### C10

- claim: `ListRemoveNthForm`, short form `ListRemoveNth`, takes a form list and index (integer), removes the entry at that place and, by the result type on its page, returns the removed form. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=ListRemoveNthForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The count is unchanged after the call with a valid index.

### C11

- claim: `ListRemoveForm` takes a form list and a form, removes that form from the list and returns the place it had. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=ListRemoveForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The form is still found by `ListGetFormIndex` after the call.

### C12

- claim: `ListReplaceNthForm`, short form `ListReplaceNth`, takes a form list, replaceWith (form) and formIndex (integer) and puts the new form in that place. Its page gives a form as result without saying which; the replaced entry is the likely one. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=ListReplaceNthForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `ListGetNthForm` at that place returns the old form after the call.

### C13

- claim: `ListReplaceForm` takes a form list, replaceWith (form) and formToReplace (form), in that order, and puts the first in the place of the second. It returns an integer, by analogy with `ListRemoveForm` the place. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=ListReplaceForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `ListGetFormIndex` finds the replaced form.

### C14

- claim: `ListClear` takes a form list and removes every entry. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=ListClear
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `ListGetCount` returns more than 0 after the call.

### C15

- claim: A loop that removes entries while it walks a list should run from the last place down to 0, so that the places still to visit do not shift.
- tag: documented
- source: https://geckwiki.com/index.php?title=ListGetNthForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Removing the current entry in a downward loop skips an entry.

## Open questions

- Whether removals and replacements by these functions are stored in the save, and whether `ListClear` also removes the entries the plugin file defines.
- What `ListRemoveForm` and `ListReplaceForm` return when the form is not in the list.
- What `ListGetNthForm` returns for a place outside the list.
- What the warnings about using the add functions on lists that are not empty amount to; the pages point to a text that is not among the claims here.
- The opcodes of these functions. The reference pages state none.
