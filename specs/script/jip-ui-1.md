---
topic: jip-ui-1
system: script
status: draft
---

# JIP LN NVSE script functions: interface tiles, injected components, the cursor and menu clicks

## Scope

The functions of the JIP LN plugin that add interface components to a loaded menu, read text traits, report the highlighted component, simulate clicks, move the cursor and animate a trait. The trait path and the extender's own trait functions are in xnvse-ui. Menus, item lists, messages and input boxes are in jip-ui-2.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, ClickMenuButton | https://geckwiki.com/index.php?title=ClickMenuButton | 2026-11-21 |
| GECK Wiki, SetOnMenuClickEventHandler | https://geckwiki.com/index.php?title=SetOnMenuClickEventHandler | 2026-11-21 |
| GECK Wiki, GetUIString | https://geckwiki.com/index.php?title=GetUIString | 2026-11-21 |
| GECK Wiki, SetUIFloatGradual | https://geckwiki.com/index.php?title=SetUIFloatGradual | 2026-11-21 |
| GECK Wiki, InjectUIXML | https://geckwiki.com/index.php?title=InjectUIXML | 2026-11-21 |
| GECK Wiki, InjectUIComponent | https://geckwiki.com/index.php?title=InjectUIComponent | 2026-11-21 |
| GECK Wiki, AddTileFromTemplate | https://geckwiki.com/index.php?title=AddTileFromTemplate | 2026-11-21 |
| GECK Wiki, UnloadUIComponent | https://geckwiki.com/index.php?title=UnloadUIComponent | 2026-11-21 |
| GECK Wiki, IsComponentLoaded | https://geckwiki.com/index.php?title=IsComponentLoaded | 2026-11-21 |
| GECK Wiki, GetActiveUIComponentName | https://geckwiki.com/index.php?title=GetActiveUIComponentName | 2026-11-21 |
| GECK Wiki, GetActiveUIComponentFullName | https://geckwiki.com/index.php?title=GetActiveUIComponentFullName | 2026-11-21 |
| GECK Wiki, GetActiveUIComponentID | https://geckwiki.com/index.php?title=GetActiveUIComponentID | 2026-11-21 |
| GECK Wiki, GetStringUIDimensions | https://geckwiki.com/index.php?title=GetStringUIDimensions | 2026-11-21 |
| GECK Wiki, ClickMenuTile | https://geckwiki.com/index.php?title=ClickMenuTile | 2026-11-21 |
| GECK Wiki, GetCursorPos | https://geckwiki.com/index.php?title=GetCursorPos | 2026-11-21 |
| GECK Wiki, SetCursorPos | https://geckwiki.com/index.php?title=SetCursorPos | 2026-11-21 |
| GECK Wiki, ToggleHUDCursor | https://geckwiki.com/index.php?title=ToggleHUDCursor | 2026-11-21 |

## Claims

**Paths**

### C1

- claim: A component path starts with a menu's name and continues with component names from the menu's XML tree. Functions of this plugin that take a path also accept a short form: the menu's name, a hash sign and a number, which selects the component whose id trait has that number.
- tag: documented
- source: https://geckwiki.com/index.php?title=ClickMenuButton
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOnMenuClickEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path of the form menu name, hash sign, id reaches no component although one with that id trait exists.

### C2

- claim: A path that names a trait ends with the trait's name after the last component. The pages write the separator between names both as a forward slash and as a backslash.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIString
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetUIFloatGradual (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path written with backslashes is not found while the same path with forward slashes is.

**Adding and removing components**

### C3

- claim: `InjectUIXML` takes componentPath (string) and filePath (string) and returns 1 on success, 0 otherwise. It reads an XML file and adds its content to the loaded menu tree as children of the component the path names. The file path is relative to the game's installation folder, and the file may be loose or inside an archive. Nothing on disk changes.
- tag: documented
- source: https://geckwiki.com/index.php?title=InjectUIXML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a successful call the extender's trait functions cannot read a trait of a component the file defines.

### C4

- claim: `InjectUIComponent` takes componentPath (string), then a format string, then up to 20 values for its specifiers, and returns 1 on success. It adds the XML text that the formatted string holds under the named component, as `InjectUIXML` does from a file. Quotation marks inside the XML are written with the format specifier for a quote.
- tag: documented
- source: https://geckwiki.com/index.php?title=InjectUIComponent
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call whose formatted text is well-formed XML returns 1 and no component of that name exists afterwards.

### C5

- claim: A component can be injected only into a menu that exists in memory at that moment. The game builds nearly every menu when it opens and discards it when it closes, so what was injected is lost at closing and a mod injects again at every opening. Six menus are built once and kept for the whole session, and injected components stay in them: the main HUD, the inventory menu, the map menu, the repair menu, the stats menu and the item mod menu.
- tag: documented
- source: https://geckwiki.com/index.php?title=InjectUIComponent
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=InjectUIXML (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A component injected into the main HUD is gone after another menu was opened and closed.

### C6

- claim: `AddTileFromTemplate` takes one format string and up to 20 values, and returns 1 on success. The string has two or three parts separated by vertical bars: the path of the parent component, the name of a template defined in the menu's XML, and optionally a name for the new tile. It creates a new tile from the template under the parent. Without the third part the tile is named as the template's content names it.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddTileFromTemplate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With a third part given, the new tile is found under the template's own name.

### C7

- claim: `UnloadUIComponent` takes componentPath (string) and removes that component and all its children from the loaded menu tree. It is safe only for components that a script added through injection or from a template.
- tag: documented
- source: https://geckwiki.com/index.php?title=UnloadUIComponent
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `IsComponentLoaded` returns 1 for the same path.

### C8

- claim: `IsComponentLoaded` takes componentPath (string) and returns 1 when what the path names is loaded now. The path may name a menu, a component or a trait.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsComponentLoaded
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with the name of a closed, not permanently loaded menu returns 1.

**Reading traits and the highlighted component**

### C9

- claim: `GetUIString` takes componentPath (string), ending in a trait name, and returns the trait's value as a string. It complements the extender's functions that read traits as numbers.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetUIString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a text component's string trait the call returns a number.

### C10

- claim: Three functions take nothing and describe the component the mouse cursor highlights. `GetActiveUIComponentName` returns its name as the menu's XML gives it. `GetActiveUIComponentFullName` returns the name with all parent names in front, in the form the trait functions take as a path. `GetActiveUIComponentID` returns the number of its id trait.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActiveUIComponentName
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetActiveUIComponentFullName (saved 2026-11-21), https://geckwiki.com/index.php?title=GetActiveUIComponentID (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the cursor over a button, the full name passed to a trait function with a trait name added finds no trait.

### C11

- claim: `GetStringUIDimensions` takes text (string), fontID (integer, as the font trait), wrapWidth (float, as the wrap-width trait) and three script variables. It writes into the variables the width, the height and the number of lines the text would take in a text tile with that font and wrap width. It returns nothing of use.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetStringUIDimensions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a text longer than the wrap width the line count variable holds 1.

**Clicks and the cursor**

### C12

- claim: `ClickMenuButton` takes componentPath (string) and an optional clickTimes (integer) and returns 1 on success. It acts as if the user clicked the named button once or several times. It is meant for buttons that carry out a fixed function of their menu, such as accept or cancel; the button must be clickable and have an id trait.
- tag: documented
- source: https://geckwiki.com/index.php?title=ClickMenuButton
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call on the accept button of an open menu leaves the menu as it was and returns 1.

### C13

- claim: `ClickMenuTile` takes componentPath (string) and acts as if the user clicked that tile. It works for any tile that reacts to clicks, not only for the fixed-function buttons.
- tag: documented
- source: https://geckwiki.com/index.php?title=ClickMenuTile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler set for clicks on that tile does not run after the call.

### C14

- claim: `GetCursorPos` takes axis, written X or Y, and an optional flag useXMLCoordinates, and returns the cursor's position on that axis as a float. `SetCursorPos` takes coordX and coordY (floats) and the same optional flag and moves the cursor. Both work in menus and while the HUD cursor is on. The origin is the top left corner. Without the flag positions are screen pixels; with it they are in the coordinate system of the menu XML. The flag was added by another plugin, JohnnyGuitar, in its version 5.28.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCursorPos
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCursorPos (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetCursorPos 300 550`, `GetCursorPos X` returns a number other than 300.

### C15

- claim: `ToggleHUDCursor` takes an optional flag and returns whether cursor mode is on. With 1 it shows the menu cursor over the main HUD during play: the mouse then moves the cursor and no longer turns the view, and the cursor can click, hover over, scroll and drag components of the main HUD. Opening any menu switches the mode off. Without the argument the function only reports the state.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleHUDCursor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the mode on, moving the mouse turns the camera.

**Animating a trait**

### C16

- claim: `SetUIFloatGradual` takes componentPath (string, ending in a trait), startValue, endValue and duration (floats) and an optional changeMode (integer 0 to 3). It sets the trait to the start value and then moves it step by step to the end value within the duration in seconds. The time is real time: the game's time multiplier does not change it.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetUIFloatGradual
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the time multiplier at 0.5 a duration of 4 takes 8 seconds of real time.

### C17

- claim: Change modes: 0, the default, runs once from start to end. 1 goes to the end value in a sixth of the duration, holds it for two thirds, and returns to the start value in the last sixth. 2 goes to the end value and back within the duration and repeats without end. 3 goes from start to end within the duration and repeats without end.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetUIFloatGradual
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In mode 1 with duration 6 the trait is back at the start value after 3 seconds.

### C18

- claim: A repeating animation is stopped by calling the function with the path alone. With the path and a start value it stops and also sets the trait to that value. So every argument after the path is optional.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetUIFloatGradual
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The trait keeps changing after a call with the path alone.

## Open questions

- Whether an id after a hash sign may select a component more than one level deep, and what happens when two components share the id.
- What injection does when the path names no loaded component: the pages only say the result is 0.
- The exact name a tile from a template gets when no name part is given and several are added.
- Whether `SetUIFloatGradual` keeps running while its menu is closed and loaded again.
- The opcodes of these functions. The reference pages state none.
