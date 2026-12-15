---
topic: jip-hotkeys
system: script
status: draft
---

# JIP LN NVSE script functions: the player's hotkeys

## Scope

The functions of the JIP LN plugin filed under its hotkey category: clearing all of the player's item hotkeys, setting one by item, health and weapon mods, and the old pair that saved and restored them. The two functions that tie a hotkey to an inventory reference are in the inventory file of this folder.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, ClearAllHotkeys | https://geckwiki.com/index.php?title=ClearAllHotkeys | 2026-11-21 |
| GECK Wiki, SetHotkey | https://geckwiki.com/index.php?title=SetHotkey | 2026-11-21 |
| GECK Wiki, SaveHotkeys | https://geckwiki.com/index.php?title=SaveHotkeys | 2026-11-21 |
| GECK Wiki, RestoreHotkeys | https://geckwiki.com/index.php?title=RestoreHotkeys | 2026-11-21 |
| GECK Wiki, GetHotkeyItemRef | https://geckwiki.com/index.php?title=GetHotkeyItemRef | 2026-11-21 |
| GECK Wiki, SetHotkeyItemRef | https://geckwiki.com/index.php?title=SetHotkeyItemRef | 2026-11-21 |

## Claims

**Functions**

### C1

- claim: `ClearAllHotkeys` takes nothing and removes every item hotkey of the player. Its effect is stored in the save, since the page files it among the save-baked functions. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=ClearAllHotkeys
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call a hotkey still holds an item, or the empty hotkeys come back after a save and load.

### C2

- claim: `SetHotkey` takes index (integer), item (a form), health (float) and modflags (integer), and puts the matching item on that hotkey. It works like the plain hotkey-by-item function but can pick one item among several of the same form by health and by installed weapon mods; health of -1 makes the match use the mod flags alone. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetHotkey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With health -1 an item with the right form but other mods is assigned.

### C3

- claim: `SaveHotkeys` takes nothing. It copies the player's hotkey assignments into an array that it returns, and that array is what `RestoreHotkeys` accepts. The page lists it as deprecated: from version 56.38 the hotkeys are kept and put back without a script's help.
- tag: documented
- source: https://geckwiki.com/index.php?title=SaveHotkeys
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The array cannot be passed to the restore function, or hotkeys are not restored on a version from 56.38 on without the call.

### C4

- claim: `RestoreHotkeys` takes a hotkey array and restores the hotkeys from it, or from memory when none is given. The page marks it deprecated for the same reason as `SaveHotkeys`. When the plugin merged the older Lutana plugin in its version 40, the syntax changed: with the compiler override, the array has to be passed through its id, stored in an integer variable, and the older form that passes the array variable itself is listed as the syntax of the standalone plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=RestoreHotkeys
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SaveHotkeys (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script that passes the array variable itself, compiled with the compiler override on a later version, restores the hotkeys.

### C5

- claim: `GetHotkeyItemRef` takes hotkey, an integer from 1 to 8, and returns an inventory reference to whatever item sits on that hotkey. `SetHotkeyItemRef` is called on an inventory reference and takes hotkeyNum, which the page limits to 1 and 3 to 8; it returns 1 on success and 0 otherwise.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHotkeyItemRef
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetHotkeyItemRef (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Setting hotkey 8 on an inventory reference fails where the page says it is accepted.

**Compatibility notes**

### C6

- claim: The hotkey number runs 1 to 8 on these pages, and the setter `SetHotkeyItemRef` leaves 2 out. Design note of this project, not a statement of the pages: nothing here depends on the width of form ids.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHotkeyItemRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page of the family gives a hotkey number above 8.

## Open questions

- Whether the index of `SetHotkey` counts from 1 to 8 like the hotkey number of the inventory reference functions, and what it does for a slot the player cannot use.
- Which of the parameters of `SetHotkey` may be left out.
- What `SetHotkeyItemRef` does with the slot number 2, which its page leaves out of the accepted numbers.
- The opcodes of these functions. The reference pages state none.
