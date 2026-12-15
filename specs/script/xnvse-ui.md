---
topic: xnvse-ui
system: script
status: draft
---

# xNVSE script functions: menu traits, messages and stacked references

## Scope

The functions of the script extender that read and write traits of menu tiles, sort a list box, fake keys in menus, show messages from a format string, and read or set the count of a stacked reference, as their reference pages give them. The trait path syntax is stated once, at the start. Format strings are in xnvse-string-formatting. The original extender's functions of the same family that came from the Fallout 3 extender are marked as such.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetUIFloat | https://geckwiki.com/index.php?title=GetUIFloat | 2026-11-21 |
| GECK Wiki, GetUIFloatAlt | https://geckwiki.com/index.php?title=GetUIFloatAlt | 2026-11-21 |
| GECK Wiki, GetUIFloatInherited | https://geckwiki.com/index.php?title=GetUIFloatInherited | 2026-11-21 |
| GECK Wiki, SetUIFloat | https://geckwiki.com/index.php?title=SetUIFloat | 2026-11-21 |
| GECK Wiki, SetUIFloatAlt | https://geckwiki.com/index.php?title=SetUIFloatAlt | 2026-11-21 |
| GECK Wiki, ModUIFloat | https://geckwiki.com/index.php?title=ModUIFloat | 2026-11-21 |
| GECK Wiki, SetUIString | https://geckwiki.com/index.php?title=SetUIString | 2026-11-21 |
| GECK Wiki, SetUIStringAlt | https://geckwiki.com/index.php?title=SetUIStringAlt | 2026-11-21 |
| GECK Wiki, SetUIStringEx | https://geckwiki.com/index.php?title=SetUIStringEx | 2026-11-21 |
| GECK Wiki, SortUIListBox | https://geckwiki.com/index.php?title=SortUIListBox | 2026-11-21 |
| GECK Wiki, MenuHoldKey | https://geckwiki.com/index.php?title=MenuHoldKey | 2026-11-21 |
| GECK Wiki, MenuReleaseKey | https://geckwiki.com/index.php?title=MenuReleaseKey | 2026-11-21 |
| GECK Wiki, MenuTapKey | https://geckwiki.com/index.php?title=MenuTapKey | 2026-11-21 |
| GECK Wiki, MessageBoxEx | https://geckwiki.com/index.php?title=MessageBoxEx | 2026-11-21 |
| GECK Wiki, MessageEx | https://geckwiki.com/index.php?title=MessageEx | 2026-11-21 |
| GECK Wiki, Con CloseAllMenus | https://geckwiki.com/index.php?title=Con_CloseAllMenus | 2026-11-21 |
| GECK Wiki, Con ToggleMenus | https://geckwiki.com/index.php?title=Con_ToggleMenus | 2026-11-21 |
| GECK Wiki, ShowLevelUpMenu | https://geckwiki.com/index.php?title=ShowLevelUpMenu | 2026-11-21 |
| GECK Wiki, GetRefCount | https://geckwiki.com/index.php?title=GetRefCount | 2026-11-21 |
| GECK Wiki, SetRefCount | https://geckwiki.com/index.php?title=SetRefCount | 2026-11-21 |

## Claims

**The trait path**

### C1

- claim: A trait is named by one string: the menu's name, then the names of the tiles on the way down as the menu's XML nests them, then the trait's name, all separated by forward slashes.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path built that way from a menu's XML finds no trait.

### C2

- claim: A path segment that is a lone asterisk matches any child tile at that level.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path with an asterisk segment finds nothing where the same path with the child's name finds the trait.

### C3

- claim: A path segment may end in a colon and a number N; it then matches the Nth child tile. This serves list boxes, whose entries have equal or unknown names.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two paths that differ only in the number after the colon reach the same entry of a list box.

### C4

- claim: The asterisk and the numbered form exist since version 1.0 beta 9 of the script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path with a numbered segment works on a version before 1.0 beta 9.

### C5

- claim: The reference examples count children both from 0 and from 1 in the numbered form, so the page does not settle where the count starts.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The original treats the number 0 and the number 1 after the colon as the same child.

**Reading and writing traits**

### C6

- claim: `GetUIFloat` takes one string, traitName, and returns a float: the trait's numeric value. It is not called on a reference. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C7

- claim: `GetUIFloat` and `GetUIFloatAlt` return -999 when the path names no trait.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetUIFloatAlt (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A read of a path that does not exist returns 0.

### C8

- claim: `GetUIFloatAlt` takes one string, traitName, and returns a float. It exists since version 6.0.8 and replaces `GetUIFloat`.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloatAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C9

- claim: `SetUIFloat` takes traitName (string) and newValue (float) and sets the numeric value of the trait. No result is documented. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetUIFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C10

- claim: `SetUIFloatAlt` takes traitName (string) and newValue (float) and sets the numeric value of the trait. It exists since version 6.0.8. Since version 6.2.5 it returns 1 when the change was made and 0 when not; before that it returned nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetUIFloatAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C11

- claim: `ModUIFloat` takes traitName (string) and a float, and returns 1 when the change was made and 0 when not. It exists since version 6.2.5. The page says it modifies the trait's value and does not say outright that the float is added to the current value.
- tag: documented
- source: https://geckwiki.com/index.php?title=ModUIFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with the value 0 changes the trait.

### C12

- claim: `SetUIString` takes traitName (string) and newValue (string) and sets the text of a string trait. No result is documented. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetUIString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C13

- claim: `SetUIStringEx` takes traitName (string), then a format string, then that string's arguments, and sets the text of a string trait to the formatted result. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetUIStringEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C14

- claim: `SetUIStringAlt` takes traitName (string), then a format string, then that string's arguments. It exists since version 6.0.8. Since version 6.2.5 it returns 1 when the change was made and 0 when not; before that it returned nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetUIStringAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C15

- claim: `GetUIFloatInherited` takes traitName (string) and an optional switch ExcludeMenuRoot, and returns a float. It exists since version 6.4.8; the switch since 6.4.9.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloatInherited
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C16

- claim: For the traits x, y and depth, `GetUIFloatInherited` returns the value relative to the root of all menus: it adds up the values of every parent tile whose locus trait is active. For other traits, or when no parent has an active locus, it returns what `GetUIFloatAlt` returns.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloatInherited
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a tile nested in parents with active locus, the function returns the tile's own x.

### C17

- claim: With ExcludeMenuRoot set, the value is relative to the root tile of the tile's own menu instead. The page's example: a text of the HUD has depth -50 relative to the root of all menus and 0 relative to the HUD's root.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloatInherited
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The two forms of the call return the same number for a tile of a menu whose root has a non-zero depth.

### C18

- claim: For x, y, depth and systemcolor, a tile that has no explicit value gets the value it would inherit worked out by the function.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloatInherited
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A tile with no depth of its own gives -999.

**A fault of the original extender that mods depend on**

### C19

- claim: `GetUIFloat`, `SetUIFloat`, `SetUIString` and `SetUIStringEx` behave wrongly for child tiles that were made from a template. The pages mark the four as deprecated, and say they are kept exactly as they are because several mods depend on the faulty behaviour.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetUIFloat (saved 2026-11-21); also read https://geckwiki.com/index.php?title=SetUIString (saved 2026-11-21); also read https://geckwiki.com/index.php?title=SetUIStringEx (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The four old functions and their replacements reach the same tile for every path into templated children.

### C20

- claim: The Mod Configuration Menu depends on that faulty behaviour: the pages say the three replacement functions must not be used with it, and the old ones must.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloatAlt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetUIFloatAlt (saved 2026-11-21); also read https://geckwiki.com/index.php?title=SetUIStringAlt (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A menu script of the Mod Configuration Menu works unchanged when its calls are replaced by the three replacement functions.

### C21

- claim: In the original editor, compiling a script hangs or crashes when a trait path literal is longer than 54 characters. This is a fault of the editor's script compiler, not of the function.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The original editor compiles a path literal of 60 characters.

**Sorting a list box**

### C22

- claim: `SortUIListBox` takes pathName (string) and sortSpec (string). pathName names the list box tile with the trait path syntax. No result is documented.
- tag: documented
- source: https://geckwiki.com/index.php?title=SortUIListBox
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C23

- claim: sortSpec is a list of keys separated by commas, most significant first. Each key is a trait path relative to an entry, optionally preceded by any of three marks: a minus sign reverses the order for this key, a hash sign compares as numbers instead of as text, and an at sign compares item names without their count in brackets and without their mod marker.
- tag: documented
- source: https://geckwiki.com/index.php?title=SortUIListBox
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A key with a hash sign sorts 10 before 9.

### C24

- claim: After the keys, sortSpec may hold a dollar sign and the trait that the sort writes into each entry to place it, and after a second dollar sign the trait whose value is the step from one entry to the next. Without them the written trait is `_y` and the step is the entry's `height`.
- tag: documented
- source: https://geckwiki.com/index.php?title=SortUIListBox
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a sort with no dollar part, the entries' `_y` traits are unchanged.

**Keys in menus**

### C25

- claim: `MenuHoldKey` (short form `mhk`) takes scanCode (integer) and makes menus see that key as held down until it is released. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuHoldKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C26

- claim: `MenuReleaseKey` (short form `mrk`) takes scanCode (integer) and ends a hold started by `MenuHoldKey`.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuReleaseKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C27

- claim: `MenuTapKey` (short form `mtk`) takes scanCode (integer) and makes menus see that key as pressed for one frame.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuTapKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C28

- claim: The scan codes are DirectX scan codes; mouse buttons and the wheel continue the numbering from 256 (left button) to 265 (wheel down).
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuHoldKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Messages and menus**

### C29

- claim: `MessageEx` takes a format string and its arguments and shows the result as a corner message. It returns nothing. Icon and duration cannot be given and are the defaults.
- tag: documented
- source: https://geckwiki.com/index.php?title=MessageEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C30

- claim: `MessageBoxEx` takes a format string and its arguments and shows the result in a message box that waits for the player. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=MessageBoxEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C31

- claim: In the text of `MessageBoxEx`, vertical bars separate the message from up to 10 button labels. The button the player chose is read with the game's own GetButtonPressed, which counts buttons from 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=MessageBoxEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With two buttons, choosing the second makes GetButtonPressed return 2.

### C32

- claim: `Con_ToggleMenus` takes nothing, returns nothing, and does what the console command ToggleMenus does: it hides or shows all menus.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_ToggleMenus
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C33

- claim: `Con_CloseAllMenus` takes nothing and closes every open menu. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_CloseAllMenus
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C34

- claim: In the original game, calling `Con_CloseAllMenus` while the Pip-Boy is open leaves many keys dead until the game is restarted. The page advises faking the Pip-Boy key instead.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_CloseAllMenus
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call with the Pip-Boy open, all keys still respond in the original.

### C35

- claim: `ShowLevelUpMenu` takes nothing and opens the level-up menu, which leads on to the perk menu when a perk is due. It does not raise the player's level.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowLevelUpMenu
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The player's level is one higher after the call.

**Stacked references**

### C36

- claim: `GetRefCount` is called on a reference and returns an integer: how many items the reference stands for, for an inventory reference or for a stack lying in the world. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRefCount
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C37

- claim: `SetRefCount` is called on a reference and takes NewCount (integer). It sets how many items the stack holds. On a reference that is not a stack of items, such as an actor, the result is not defined.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetRefCount
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C38

- claim: Before version 6.2.6, `SetRefCount` must not be used on an inventory reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetRefCount
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: On version 6.2.5, the call on an inventory reference changes the count in the container correctly.

## Open questions

- What exactly the fault with templated child tiles is. The pages link a page named "Bug: Children Tiles" that is not in the archive (wanted list). The Mod Configuration Menu rebuild depends on it.
- Whether ModUIFloat adds its argument to the trait or replaces the value. The example passes a negative number to a position trait.
- Whether the number after the colon counts children from 0 or from 1, and in which order children are counted.
- The opcodes of these functions. The reference pages state none.
