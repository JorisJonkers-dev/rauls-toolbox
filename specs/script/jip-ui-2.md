---
topic: jip-ui-2
system: script
status: draft
---

# JIP LN NVSE script functions: menus, item lists, barter, messages, input boxes and interface events

## Scope

The functions of the JIP LN plugin on the active menu and what it shows, the barter and recipe menus, corner messages and message forms, message boxes with a callback, the text input and quantity menus, interface colours and fonts, and the event handlers for menus. Tiles and paths are in jip-ui-1.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetActiveMenuMode | https://geckwiki.com/index.php?title=GetActiveMenuMode | 2026-11-21 |
| GECK Wiki, CloseActiveMenu | https://geckwiki.com/index.php?title=CloseActiveMenu | 2026-11-21 |
| GECK Wiki, GetMenuTargetRef | https://geckwiki.com/index.php?title=GetMenuTargetRef | 2026-11-21 |
| GECK Wiki, GetSelectedItemRef | https://geckwiki.com/index.php?title=GetSelectedItemRef | 2026-11-21 |
| GECK Wiki, GetMenuItemFilter | https://geckwiki.com/index.php?title=GetMenuItemFilter | 2026-11-21 |
| GECK Wiki, GetMenuItemListRefs | https://geckwiki.com/index.php?title=GetMenuItemListRefs | 2026-11-21 |
| GECK Wiki, RefreshItemsList | https://geckwiki.com/index.php?title=RefreshItemsList | 2026-11-21 |
| GECK Wiki, IsInCharGen | https://geckwiki.com/index.php?title=IsInCharGen | 2026-11-21 |
| GECK Wiki, GetBarterItems | https://geckwiki.com/index.php?title=GetBarterItems | 2026-11-21 |
| GECK Wiki, GetBarterPriceMult | https://geckwiki.com/index.php?title=GetBarterPriceMult | 2026-11-21 |
| GECK Wiki, SetBarterPriceMult | https://geckwiki.com/index.php?title=SetBarterPriceMult | 2026-11-21 |
| GECK Wiki, GetBarterGoldAlt | https://geckwiki.com/index.php?title=GetBarterGoldAlt | 2026-11-21 |
| GECK Wiki, GetRecipeMenuCategory | https://geckwiki.com/index.php?title=GetRecipeMenuCategory | 2026-11-21 |
| GECK Wiki, GetRecipeMenuSelection | https://geckwiki.com/index.php?title=GetRecipeMenuSelection | 2026-11-21 |
| GECK Wiki, ClearMessageQueue | https://geckwiki.com/index.php?title=ClearMessageQueue | 2026-11-21 |
| GECK Wiki, GetDefaultMessageTime | https://geckwiki.com/index.php?title=GetDefaultMessageTime | 2026-11-21 |
| GECK Wiki, SetDefaultMessageTime | https://geckwiki.com/index.php?title=SetDefaultMessageTime | 2026-11-21 |
| GECK Wiki, MessageExAlt | https://geckwiki.com/index.php?title=MessageExAlt | 2026-11-21 |
| GECK Wiki, MessageBoxExAlt | https://geckwiki.com/index.php?title=MessageBoxExAlt | 2026-11-21 |
| GECK Wiki, SetMessageDisabled | https://geckwiki.com/index.php?title=SetMessageDisabled | 2026-11-21 |
| GECK Wiki, GetMessageDisabled | https://geckwiki.com/index.php?title=GetMessageDisabled | 2026-11-21 |
| GECK Wiki, GetMessageFlags | https://geckwiki.com/index.php?title=GetMessageFlags | 2026-11-21 |
| GECK Wiki, SetMessageFlags | https://geckwiki.com/index.php?title=SetMessageFlags | 2026-11-21 |
| GECK Wiki, SetMessageDisplayTime | https://geckwiki.com/index.php?title=SetMessageDisplayTime | 2026-11-21 |
| GECK Wiki, ToggleCraftingMessages | https://geckwiki.com/index.php?title=ToggleCraftingMessages | 2026-11-21 |
| GECK Wiki, ShowTextInputMenu | https://geckwiki.com/index.php?title=ShowTextInputMenu | 2026-11-21 |
| GECK Wiki, SetTextInputExtendedProps | https://geckwiki.com/index.php?title=SetTextInputExtendedProps | 2026-11-21 |
| GECK Wiki, SetTextInputString | https://geckwiki.com/index.php?title=SetTextInputString | 2026-11-21 |
| GECK Wiki, ShowQuantityMenu | https://geckwiki.com/index.php?title=ShowQuantityMenu | 2026-11-21 |
| GECK Wiki, SetSystemColor | https://geckwiki.com/index.php?title=SetSystemColor | 2026-11-21 |
| GECK Wiki, GetFontFile | https://geckwiki.com/index.php?title=GetFontFile | 2026-11-21 |
| GECK Wiki, SetFontFile | https://geckwiki.com/index.php?title=SetFontFile | 2026-11-21 |
| GECK Wiki, SetTerminalUIModel | https://geckwiki.com/index.php?title=SetTerminalUIModel | 2026-11-21 |
| GECK Wiki, TogglePipBoyLight | https://geckwiki.com/index.php?title=TogglePipBoyLight | 2026-11-21 |
| GECK Wiki, SetOnMenuOpenEventHandler | https://geckwiki.com/index.php?title=SetOnMenuOpenEventHandler | 2026-11-21 |
| GECK Wiki, SetOnMenuCloseEventHandler | https://geckwiki.com/index.php?title=SetOnMenuCloseEventHandler | 2026-11-21 |
| GECK Wiki, SetOnMouseoverChangeEventHandler | https://geckwiki.com/index.php?title=SetOnMouseoverChangeEventHandler | 2026-11-21 |
| GECK Wiki, SetOnMenuClickEventHandler | https://geckwiki.com/index.php?title=SetOnMenuClickEventHandler | 2026-11-21 |

## Claims

**The active menu and its items**

### C1

- claim: `GetActiveMenuMode` takes nothing and returns the menu code of the topmost open menu, the one that receives input. The codes are those of the game's menu mode test.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActiveMenuMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the inventory open the call returns a number other than 1002.

### C2

- claim: `CloseActiveMenu` takes an optional flag closeAll. Without it, it closes the topmost open menu; with it, every open menu. The page calls it the safe choice over the extender's console wrapper for closing all menus, which it describes as partly broken.
- tag: documented
- source: https://geckwiki.com/index.php?title=CloseActiveMenu
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With two menus open and no argument both close.

### C3

- claim: In version 57.30 of the plugin, calling `CloseActiveMenu` while the Pip-Boy is open stops the Pip-Boy from opening again. Other plugins repaired this later.
- tag: documented
- source: https://geckwiki.com/index.php?title=CloseActiveMenu
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: On version 57.30 the Pip-Boy opens normally after the call.
- engine: do not reproduce: the fixed behaviour is the target

### C4

- claim: `GetMenuTargetRef` takes menuCode (integer) and returns the reference or form the open menu of that code is about. By code: 1008 the container or actor whose inventory is open; 1009 the actor spoken to; 1014 the door or container being picked; 1016 the item stack the quantity is asked for; 1023 the map marker under the cursor; 1027 and 1084 the perk under the cursor; 1035 the item being repaired; 1053 the actor bartered with; 1055 the terminal being hacked; 1056 the current target in VATS; 1057 the terminal in use; 1058 the vendor who repairs; 1061 the weapon being modded; 1075 the actor of the companion wheel; 1077 the actor whose skills serve for crafting; 1083 the opponent in a card game. The item results are inventory references.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuTargetRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With a container open the call with 1008 returns the player.

### C5

- claim: `GetSelectedItemRef` takes nothing and returns what is highlighted in the active menu. In the inventory (1002), container (1008), Pip-Boy repair (1035), barter (1053), vendor repair (1058) and item mod (1061) menus the result is a temporary inventory reference. In the Pip-Boy data menu (1023) it is the base form of a quest, note or challenge, and in the stats menu (1003) that of a perk.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSelectedItemRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the container menu the call returns a base form.

### C6

- claim: `GetMenuItemFilter` takes menuCode (integer) and an optional flag useMenuTarget and returns the item filter chosen in that menu: 0 none, 1 weapons, 2 apparel, 3 aid, 4 miscellaneous, 5 ammunition. Without the flag it is the filter on the player's side, with it the filter on the side of the other party. It works for the inventory, container and barter menus only (1002, 1008, 1053).
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuItemFilter
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the aid tab open in the inventory the call returns a number other than 3.

### C7

- claim: `GetMenuItemListRefs` takes two optional flags, inclFiltered and rightPanel, and returns a map array for the item list of the active menu. Each value is the inventory reference of a list entry; its key is the entry's place in the unfiltered list, which is also the number of the entry's tile in the list box. Without inclFiltered only entries that are shown and selectable are returned. rightPanel selects the right list in menus with two. Supported menus: inventory (1002), container (1008), repair (1035), barter (1053), repair services (1058).
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMenuItemListRefs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The keys of the result run from 0 without gaps while a filter hides entries.

### C8

- claim: `RefreshItemsList` takes nothing and makes the open menu rebuild its item list, so that items a script added, removed or changed show at once. The page notes that another plugin, lStewieAl's Tweaks, extends it to the weapon mod menu and the vendor repair menus.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefreshItemsList
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An item added by script to the open container menu appears without the call.

### C9

- claim: `IsInCharGen` takes nothing and returns 1 while one of four character creation menus is open: the main creation menu, the attribute book, the attribute machine or the trait menu.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsInCharGen
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 1 during ordinary play.

**Barter and recipes**

### C10

- claim: `GetBarterItems` takes an optional flag getSoldItems and returns an array of temporary inventory references to the distinct items in the running barter deal: the ones the player is buying, or with the flag the ones the player is selling. With nothing on that side the result is 0, not an empty array.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBarterItems
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With nothing selected for purchase the call returns an array of size 0.

### C11

- claim: `GetBarterPriceMult` takes buyOrSell (0 bought items, 1 sold items) and returns the factor applied to base prices on that side of the running deal. `SetBarterPriceMult` takes buyOrSell and priceMult (float) and sets it. The factor for bought items must be at least 1.0 and that for sold items at most 1.0: nothing is bought below or sold above its base value, whatever is set.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBarterPriceMult
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBarterPriceMult (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting the bought-items factor to 0.5 an item costs half its base value.

### C12

- claim: `GetBarterGoldAlt` takes nothing and returns how much money the merchant of the running deal has for trading, the figure the barter menu shows at the top right. The page says the game's own function for this is broken and always returns 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBarterGoldAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In an open barter menu the call returns 0 while the menu shows a positive figure.

### C13

- claim: `GetRecipeMenuCategory` takes nothing and returns the recipe category form of the open recipe menu, which tells the kind of crafting station. `GetRecipeMenuSelection` returns the recipe form that is highlighted in it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRecipeMenuCategory
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetRecipeMenuSelection (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With a recipe highlighted the second call returns a category form.

**Messages**

### C14

- claim: `ClearMessageQueue` takes nothing and discards every corner message that waits to be shown.
- tag: documented
- source: https://geckwiki.com/index.php?title=ClearMessageQueue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A message queued before the call still appears.

### C15

- claim: `GetDefaultMessageTime`, short form `GetDMT`, returns the default time in seconds that a corner message stays on screen; `SetDefaultMessageTime`, short form `SetDMT`, takes displayTime (float) and sets it. The default is 2.0. It governs the game's own messages, such as those for items added or removed. The reference credits both to the Lutana plugin, whose functions JIP LN carries.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDefaultMessageTime
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetDefaultMessageTime (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A fresh session returns a default other than 2.0.

### C16

- claim: `MessageExAlt` takes displayTime (float), a format string and up to 20 values. It shows a corner message for that time. Before the message text the string may hold two optional parts, each ended by a vertical bar: first the path of an icon image relative to the textures folder, then the editor id of a sound form with a dollar sign in front. Instead of a path the icon part may be a hash sign and a digit 0 to 6 for one of seven built-in icons.
- tag: documented
- source: https://geckwiki.com/index.php?title=MessageExAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string with icon part and message shows the icon path as text.

### C17

- claim: `MessageBoxExAlt` takes callbackScript (a user-defined function), a format string and up to 20 values. The string holds, separated by vertical bars, the message text and then one label per button; a title may stand at the very start between two circumflex signs. Up to 255 buttons are allowed. When the player presses a button the callback is called with the button's number, counted from 0. No polling for the pressed button is needed.
- tag: documented
- source: https://geckwiki.com/index.php?title=MessageBoxExAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Pressing the second button passes 2 to the callback.

### C18

- claim: `SetMessageDisabled` takes a message form or a form list of them, and disable (flag). A disabled message is never shown by the game. `GetMessageDisabled` takes a message form and returns 1 when it was disabled this way.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMessageDisabled
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetMessageDisabled (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A disabled message still appears when a script shows it.

### C19

- claim: `GetMessageFlags` takes a message form and returns its flags as a mask: 1 it is a message box, 2 it displays automatically. `SetMessageFlags` takes the form and newState (integer) and replaces the mask.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMessageFlags
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetMessageFlags (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetMessageFlags` with 2 the getter returns 3.

### C20

- claim: `SetMessageDisplayTime` takes a message form and displayTime (integer, seconds) and sets how long that message shows.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMessageDisplayTime
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The message shows for its old time after the call.

### C21

- claim: `ToggleCraftingMessages` takes one flag and switches the corner messages of crafting on or off.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleCraftingMessages
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With 0 set, crafting an item still shows its message.

**Input boxes**

### C22

- claim: `ShowTextInputMenu` takes callbackScript (a user-defined function), msgBoxWidth and msgBoxHeight (floats, pixels), a format string for the title and up to 20 values, and returns 1 on success. It opens a box in which the player types text. When the player confirms, the box closes and the callback is called with one argument, a string with the typed text.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowTextInputMenu
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The callback runs when the box is cancelled.

### C23

- claim: `SetTextInputExtendedProps` acts on the open text input box. It takes offsetX and offsetY (floats; 0 keeps the default place at the centre of the screen), and three optional integers: minLength (default 1), the fewest characters before confirming is allowed; maxLength (default, also for 0: 32767); and switches (default 0), a mask where 1 allows digits and the decimal point only and 2 makes the Enter key confirm instead of starting a new line.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetTextInputExtendedProps
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With switches 1 a letter typed appears in the box.

### C24

- claim: `SetTextInputString` takes a format string and up to 20 values and replaces the text of the open text input box by the formatted string.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetTextInputString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Text typed before the call remains in front of the new text.

### C25

- claim: `ShowQuantityMenu` takes callbackScript (a user-defined function), maxQuantity (integer) and initQuantity (integer) and opens the game's quantity slider with that maximum and starting value. When it closes the callback is called with the chosen number, or with -1 when the player cancelled. The slider's prompt is the game setting sHowMany.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowQuantityMenu
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Cancelling passes 0 to the callback.

**Colours, fonts and models**

### C26

- claim: `SetSystemColor` takes interfaceID (integer 1 to 5) and red, green and blue (floats) and sets the colour of one part of the interface: 1 the main HUD colour, 2 the alternative HUD colour, 3 terminals, 4 the Pip-Boy, 5 the main and pause menu. The page does not give the range of the colour values.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetSystemColor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with 4 changes the HUD colour.

### C27

- claim: `GetFontFile` takes fontType (integer 1 to 8 or 10 to 89) and returns the path of that font's definition file as a string. `SetFontFile` takes fontType and filePath (string, relative to the Data folder), swaps the font's file while the game runs and returns 1 on success, 0 otherwise. Number 9 is not a valid font.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFontFile
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetFontFile (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetFontFile 9` with an existing file returns 1.

### C28

- claim: `SetTerminalUIModel` takes a terminal form or a form list of terminals and an optional modelPath (string, relative to the meshes folder). It sets the model the terminal menu shows for those terminals; without the path the default model is restored.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetTerminalUIModel
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a call without a path the custom model is still used.

### C29

- claim: `TogglePipBoyLight` takes an optional flag switchON and switches the Pip-Boy light on or off. Without the argument it changes nothing and returns whether the light is on.
- tag: documented
- source: https://geckwiki.com/index.php?title=TogglePipBoyLight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call without an argument changes the light.

**Event handlers for menus**

### C30

- claim: `SetOnMenuOpenEventHandler` and `SetOnMenuCloseEventHandler` each take handlerScript (a user-defined function), setORremove (1 adds, 0 removes) and an optional menuID (integer). The handler is called with one argument, the menu's code, when that menu opens or closes. Without a menu id it is called for every menu.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnMenuOpenEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOnMenuCloseEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler set for the inventory menu runs when the container menu opens.

### C31

- claim: The menu id must be the code of one specific menu. A code for a group of menus, such as the one for the four main Pip-Boy pages, leads to errors or a crash in the original.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnMenuOpenEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOnMenuCloseEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler set with a group code runs without error when a Pip-Boy page opens.
- engine: do not reproduce: the fixed behaviour is the target

### C32

- claim: `SetOnMouseoverChangeEventHandler` takes handlerScript, setORremove and an optional menuID. The handler is called with the menu's code whenever the highlighted component in that menu changes; without a menu id, in any menu. The handler learns what is highlighted from the functions on the active component and the selected item.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnMouseoverChangeEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler runs every frame while the cursor rests on one component.

### C33

- claim: `SetOnMenuClickEventHandler` takes handlerScript, setORremove and tilePath (string). The handler is called when a matching tile is clicked. The path may be the menu name with a hash sign and an id, a full tile path, or the beginning of a path: then every tile whose path starts with it matches. It must start with a valid menu name.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnMenuClickEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler set with only a menu name does not run for a click on a tile deep in that menu.

### C34

- claim: A click handler is called with three arguments: the menu's code (integer), the clicked tile's id trait (integer, -1 when it has none) and the tile's name (string). The name comes without its path and in lower case; for a list box entry made from a template it ends with a colon and the entry's number in the list.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnMenuClickEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name passed for a tile whose XML name has capital letters keeps the capitals.

## Open questions

- Whether a handler set twice with the same arguments runs twice.
- Whether these handlers survive loading a save, and whether they are stored in it.
- The range of the colour values of `SetSystemColor`.
- Which reference a temporary inventory reference from these functions stays valid for; see xnvse-inventory-refs for the extender's rule.
- What `MessageBoxExAlt` passes when the box is closed without a button.
- The opcodes of these functions. The reference pages state none.
