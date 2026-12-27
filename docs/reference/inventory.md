# Inventory, items, lists, recipes

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### AddFormToFormList

Not described yet: known from the calls in the scripts of the games.

- **Name:** `addFormToFormList` in Luau, `add_form_to_form_list` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`
  - `form_2` (`form2` in Luau): `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ListAddForm))

### AddItem

Called on a container or on somebody. Gives so many of a thing, or what a levelled list gives. With 1 at the end the player sees no message.

- **Name:** `addItem` in Luau, `add_item` in Python, Ruby and Rust
- **Called on:** something in the world that holds things: a container, or somebody (`container`)
- **Parameters:**
  - `item`: `form`
  - `count`: `int`
  - `hideMessage` (`hide_message` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** `inventory.write`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=How_to_give_an_NPC_random_but_persistent_clothing))

### AddItemHealthPercent

Not described yet: known from the calls in the scripts of the games.

- **Name:** `addItemHealthPercent` in Luau, `add_item_health_percent` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number_1` (`number1` in Luau): `int`
  - `number_2` (`number2` in Luau): `float`
  - `number_3` (`number3` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=AddItemHealthPercentOwner))

### AddItemToLeveledList

Not described yet: known from the calls in the scripts of the games.

- **Name:** `addItemToLeveledList` in Luau, `add_item_to_leveled_list` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`
  - `form_2` (`form2` in Luau): `form`
  - `number_1` (`number1` in Luau): `int`
  - `number_2` (`number2` in Luau): `int`
  - `number_3` (`number3` in Luau): `float`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=RemoveFormFromLeveledList))

### AddNote

Not described yet: known from the calls in the scripts of the games.

- **Name:** `addNote` in Luau, `add_note` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=AddNoteNS))

### Drop

Not described yet: known from the calls in the scripts of the games.

- **Name:** `drop` in every language
- **Parameters:**
  - `form`: `form`
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=DropAlt))

### DropMe

Not described yet: known from the calls in the scripts of the games.

- **Name:** `dropMe` in Luau, `drop_me` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=DropMeAlt))

### EquipItem

Not described yet: known from the calls in the scripts of the games.

- **Name:** `equipItem` in Luau, `equip_item` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number_1` (`number1` in Luau): `int`. It may be left out
  - `number_2` (`number2` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=Force_an_actor_to_equip_new_stuff))

### GetBaseForm

Called on a reference. For an actor made through a levelled list it returns the base form that was placed in the cell.

- **Name:** `getBaseForm` in Luau, `get_base_form` in Python, Ruby and Rust
- **Other old names:** `gbf`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetBaseForm))

### GetCasinoWinningsLevel

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getCasinoWinningsLevel` in Luau, `get_casino_winnings_level` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetCasinoBan))

### GetContainer

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getContainer` in Luau, `get_container` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=OnDrop))

### GetContainerInventoryCount

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getContainerInventoryCount` in Luau, `get_container_inventory_count` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetInventoryWeight))

### GetEquipped

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getEquipped` in Luau, `get_equipped` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetEquippedItemRefForItem))

### GetHasNote

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getHasNote` in Luau, `get_has_note` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetNoteRead))

### GetInventoryObject

Called on a container. Returns the base form of the item at a position, counted from 0.

- **Name:** `getInventoryObject` in Luau, `get_inventory_object` in Python, Ruby and Rust
- **Other old names:** `GetNthObject`
- **Called on:** something in the world that holds things: a container, or somebody (`container`)
- **Parameters:**
  - `index`: `int`
- **Returns:** `form`
- **Permission:** `inventory.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetInventoryObject))

### GetIsLockBroken

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getIsLockBroken` in Luau, `get_is_lock_broken` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetLockedOut))

### GetItemCount

Called on a container or on somebody. Returns how many of a thing are held.

- **Name:** `getItemCount` in Luau, `get_item_count` in Python, Ruby and Rust
- **Called on:** something in the world that holds things: a container, or somebody (`container`)
- **Parameters:**
  - `item`: `form`
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=Adding_an_Options_Menu))

### GetLinkedDoor

Called on a door. Returns the door it is paired with for travel in both directions.

- **Name:** `getLinkedDoor` in Luau, `get_linked_door` in Python, Ruby and Rust
- **Called on:** a door (`door`)
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetLinkedDoor))

### GetLocked

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getLocked` in Luau, `get_locked` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetTerminalLock))

### GetLockLevel

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getLockLevel` in Luau, `get_lock_level` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetTerminalLock))

### GetNumItems

Called on a container. Returns how many different items it holds.

- **Name:** `getNumItems` in Luau, `get_num_items` in Python, Ruby and Rust
- **Other old names:** `GetNumObjects`
- **Called on:** something in the world that holds things: a container, or somebody (`container`)
- **Parameters:** none
- **Returns:** `int`
- **Permission:** `inventory.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetNumItems))

### GetOpenKey

Called on a reference that can be locked. Returns the key that opens it.

- **Name:** `getOpenKey` in Luau, `get_open_key` in Python, Ruby and Rust
- **Other old names:** `GetKey`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetOpenKey))

### GetOpenState

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getOpenState` in Luau, `get_open_state` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetOpenKey))

### GetOwner

Called on a reference. Returns its owner, which is a character or a faction.

- **Name:** `getOwner` in Luau, `get_owner` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetOwner))

### GetWeight

Returns the base weight of a base form: the given one, or that of the reference the function is called on.

- **Name:** `getWeight` in Luau, `get_weight` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `item` is given
- **Parameters:**
  - `item`: `form`. It may be left out
- **Returns:** `float`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetWeight))

### IsInList

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isInList` in Luau, `is_in_list` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=PickOneOf))

### IsOwner

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isOwner` in Luau, `is_owner` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=HasOwnership))

### IsRefInList

Returns the place of a form in a form list, or -1. It looks for the exact form first, and then for an entry that is the base form of the given reference or the levelled form it was made from.

- **Name:** `isRefInList` in Luau, `is_ref_in_list` in Python, Ruby and Rust
- **Parameters:**
  - `ToCheck` (`toCheck` in Luau, `to_check` in Python, Ruby and Rust): `form`, a list of forms (`form_list`)
  - `For` (`for_` in every language): `form`
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsRefInList))

### ListAddForm

Adds a form to a form list at a place, or at the end without a place or with -2, and returns where it went, or -1 when nothing was done. With checkForDupes a form that is in the list is not added again.

- **Name:** `listAddForm` in Luau, `list_add_form` in Python, Ruby and Rust
- **Parameters:**
  - `formlist`: `form`, a list of forms (`form_list`)
  - `formToAdd` (`form_to_add` in Python, Ruby and Rust): `form`
  - `index`: `int`. It may be left out
  - `checkForDupes` (`check_for_dupes` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ListAddForm))

### ListAddReference

Called on a reference. Adds that reference to a form list by the rules of ListAddForm and returns the place, or -1.

- **Name:** `listAddReference` in Luau, `list_add_reference` in Python, Ruby and Rust
- **Other old names:** `ListAddRef`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:**
  - `formlist`: `form`, a list of forms (`form_list`)
  - `index`: `int`. It may be left out
  - `checkForDupes` (`check_for_dupes` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ListAddReference))

### ListClear

Removes every entry of a form list.

- **Name:** `listClear` in Luau, `list_clear` in Python, Ruby and Rust
- **Parameters:**
  - `ToClear` (`toClear` in Luau, `to_clear` in Python, Ruby and Rust): `form`, a list of forms (`form_list`)
- **Returns:** `nothing`
- **Permission:** `forms.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ListClear))

### ListGetCount

Returns the number of entries of a form list.

- **Name:** `listGetCount` in Luau, `list_get_count` in Python, Ruby and Rust
- **Parameters:**
  - `formlist`: `form`, a list of forms (`form_list`)
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ListGetCount))

### ListGetFormIndex

Returns the place of exactly this form in a form list, or -1 when the list does not hold it.

- **Name:** `listGetFormIndex` in Luau, `list_get_form_index` in Python, Ruby and Rust
- **Parameters:**
  - `formlist`: `form`, a list of forms (`form_list`)
  - `form`: `form`
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ListGetFormIndex))

### ListGetNthForm

Returns the entry at a place of a form list. Places count from 0.

- **Name:** `listGetNthForm` in Luau, `list_get_nth_form` in Python, Ruby and Rust
- **Parameters:**
  - `formlist`: `form`, a list of forms (`form_list`)
  - `index`: `int`
- **Returns:** `form`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ListGetNthForm))

### ListRemoveForm

Removes a form from a form list and returns the place it had.

- **Name:** `listRemoveForm` in Luau, `list_remove_form` in Python, Ruby and Rust
- **Parameters:**
  - `formlist`: `form`, a list of forms (`form_list`)
  - `form`: `form`
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ListRemoveForm))

### ListRemoveNthForm

Removes the entry at a place of a form list. The page gives a form as the result.

- **Name:** `listRemoveNthForm` in Luau, `list_remove_nth_form` in Python, Ruby and Rust
- **Other old names:** `ListRemoveNth`
- **Parameters:**
  - `formlist`: `form`, a list of forms (`form_list`)
  - `index`: `int`
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ListRemoveNthForm))

### ListReplaceForm

Puts one form in the place of another in a form list. The page gives a whole number as the result and does not say what it means.

- **Name:** `listReplaceForm` in Luau, `list_replace_form` in Python, Ruby and Rust
- **Parameters:**
  - `formlist`: `form`, a list of forms (`form_list`)
  - `replaceWith` (`replace_with` in Python, Ruby and Rust): `form`
  - `formToReplace` (`form_to_replace` in Python, Ruby and Rust): `form`
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ListReplaceForm))

### ListReplaceNthForm

Puts a form in a place of a form list. The page gives a form as the result and does not say which one.

- **Name:** `listReplaceNthForm` in Luau, `list_replace_nth_form` in Python, Ruby and Rust
- **Other old names:** `ListReplaceNth`
- **Parameters:**
  - `formlist`: `form`, a list of forms (`form_list`)
  - `replaceWith` (`replace_with` in Python, Ruby and Rust): `form`
  - `formIndex` (`form_index` in Python, Ruby and Rust): `int`
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ListReplaceNthForm))

### OpenTeammateContainer

Not described yet: known from the calls in the scripts of the games.

- **Name:** `openTeammateContainer` in Luau, `open_teammate_container` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetTeammates))

### RemoveAllItems

Not described yet: known from the calls in the scripts of the games.

- **Name:** `removeAllItems` in Luau, `remove_all_items` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`. It may be left out
  - `number_1` (`number1` in Luau): `int`. It may be left out
  - `number_2` (`number2` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetInvRefsForItem))

### RemoveAllTypedItems

Not described yet: known from the calls in the scripts of the games.

- **Name:** `removeAllTypedItems` in Luau, `remove_all_typed_items` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`
  - `number_1` (`number1` in Luau): `int`. It may be left out
  - `number_2` (`number2` in Luau): `int`. It may be left out
  - `number_3` (`number3` in Luau): `int`. It may be left out
  - `form_2` (`form2` in Luau): `form`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetInvRefsForItem))

### RemoveItem

Called on a container or on somebody. Destroys so many of a thing that are held. With 1 at the end the player sees no message.

- **Name:** `removeItem` in Luau, `remove_item` in Python, Ruby and Rust
- **Called on:** something in the world that holds things: a container, or somebody (`container`)
- **Parameters:**
  - `item`: `form`
  - `count`: `int`
  - `hideMessage` (`hide_message` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** `inventory.write`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=RemoveItemTarget))

### RemoveMe

Not described yet: known from the calls in the scripts of the games.

- **Name:** `removeMe` in Luau, `remove_me` in Python, Ruby and Rust
- **Parameters:**
  - `unknown`: `any`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=UnequipMe))

### RemoveNote

Not described yet: known from the calls in the scripts of the games.

- **Name:** `removeNote` in Luau, `remove_note` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=AddNoteNS))

### SetBaseItemValue

Sets the value of a base form.

- **Name:** `setBaseItemValue` in Luau, `set_base_item_value` in Python, Ruby and Rust
- **Other old names:** `SetValue`
- **Parameters:**
  - `form`: `form`
  - `newValue` (`new_value` in Python, Ruby and Rust): `int`
- **Returns:** `nothing`
- **Permission:** `forms.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetBaseItemValue))

### SetCurrentHealth

Called on a reference. Sets its current condition. It is not meant for actors.

- **Name:** `setCurrentHealth` in Luau, `set_current_health` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:**
  - `NewHealth` (`newHealth` in Luau, `new_health` in Python, Ruby and Rust): `float`
- **Returns:** `nothing`
- **Permission:** `world.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetCurrentHealth))

### SetItemValue

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setItemValue` in Luau, `set_item_value` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetBaseItemValue))

### SetMerchantContainer

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setMerchantContainer` in Luau, `set_merchant_container` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetMerchantContainer))

### SetWeight

Sets the base weight of a base form: the given one, or that of the reference the function is called on.

- **Name:** `setWeight` in Luau, `set_weight` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `item` is given
- **Parameters:**
  - `float`: `float`
  - `item`: `form`. It may be left out
- **Returns:** `nothing`
- **Permission:** `forms.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetWeight))

### UnequipItem

Not described yet: known from the calls in the scripts of the games.

- **Name:** `unequipItem` in Luau, `unequip_item` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number_1` (`number1` in Luau): `int`. It may be left out
  - `number_2` (`number2` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetEquippedObject))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`AddItemAlt`](https://geckwiki.com/index.php?title=AddItemAlt): JIP LN NVSE
- [`AddItemHealthPercentOwner`](https://geckwiki.com/index.php?title=AddItemHealthPercentOwner): xNVSE
- [`AddItemOwnership`](https://geckwiki.com/index.php?title=AddItemOwnership): xNVSE, ButcherPete FOSE
- [`AddNoteQuest`](https://geckwiki.com/index.php?title=AddNoteQuest): JohnnyGuitar NVSE
- [`AddRecipeCondition`](https://geckwiki.com/index.php?title=AddRecipeCondition): JIP LN NVSE
- [`AddRecipeInputForm`](https://geckwiki.com/index.php?title=AddRecipeInputForm): JIP LN NVSE
- [`AddRecipeOutputForm`](https://geckwiki.com/index.php?title=AddRecipeOutputForm): JIP LN NVSE
- [`AssignKeyword`](https://geckwiki.com/index.php?title=AssignKeyword): JIP LN NVSE
- [`BaseAddItem`](https://geckwiki.com/index.php?title=BaseAddItem): JIP LN NVSE
- [`BaseAddItemHealth`](https://geckwiki.com/index.php?title=BaseAddItemHealth): JIP LN NVSE
- [`BaseGetItemCount`](https://geckwiki.com/index.php?title=BaseGetItemCount): JIP LN NVSE
- [`BaseRemoveItem`](https://geckwiki.com/index.php?title=BaseRemoveItem): JIP LN NVSE
- [`CopyIR`](https://geckwiki.com/index.php?title=CopyIR): xNVSE
- [`CopyIRAlt`](https://geckwiki.com/index.php?title=CopyIRAlt): xNVSE
- [`CreateTempRef`](https://geckwiki.com/index.php?title=CreateTempRef): xNVSE
- [`DropAlt`](https://geckwiki.com/index.php?title=DropAlt): JIP LN NVSE
- [`DropMeAlt`](https://geckwiki.com/index.php?title=DropMeAlt): JIP LN NVSE
- [`DumpFormList`](https://geckwiki.com/index.php?title=DumpFormList): ShowOff xNVSE
- [`DumpLevList`](https://geckwiki.com/index.php?title=DumpLevList): JIP LN NVSE
- [`EquipItem2`](https://geckwiki.com/index.php?title=EquipItem2): xNVSE
- [`EquipItemAlt`](https://geckwiki.com/index.php?title=EquipItemAlt): JIP LN NVSE, Command Extender
- [`EquipItemData`](https://geckwiki.com/index.php?title=EquipItemData): JIP LN NVSE
- [`EquipMe`](https://geckwiki.com/index.php?title=EquipMe): xNVSE
- [`GetActivatorPrompt`](https://geckwiki.com/index.php?title=GetActivatorPrompt): JIP LN NVSE
- [`GetActivatorRadioStation`](https://geckwiki.com/index.php?title=GetActivatorRadioStation): JIP LN NVSE
- [`GetActivatorSoundActivate`](https://geckwiki.com/index.php?title=GetActivatorSoundActivate): JIP LN NVSE
- [`GetActivatorSoundLooping`](https://geckwiki.com/index.php?title=GetActivatorSoundLooping): JIP LN NVSE
- [`GetActivatorWaterType`](https://geckwiki.com/index.php?title=GetActivatorWaterType): JIP LN NVSE
- [`GetAllItemRefs`](https://geckwiki.com/index.php?title=GetAllItemRefs): JIP LN NVSE
- [`GetAllItems`](https://geckwiki.com/index.php?title=GetAllItems): JIP LN NVSE
- [`GetAmmoName`](https://geckwiki.com/index.php?title=GetAmmoName): ShowOff xNVSE
- [`GetArmorEffectiveDR`](https://geckwiki.com/index.php?title=GetArmorEffectiveDR): JIP LN NVSE
- [`GetArmorEffectiveDT`](https://geckwiki.com/index.php?title=GetArmorEffectiveDT): JIP LN NVSE
- [`GetAvailableRecipes`](https://geckwiki.com/index.php?title=GetAvailableRecipes): itr-nvse
- `GetBarterGold`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetBaseItems`](https://geckwiki.com/index.php?title=GetBaseItems): JIP LN NVSE
- [`GetBookFlags`](https://geckwiki.com/index.php?title=GetBookFlags): JohnnyGuitar NVSE
- [`GetBookSkill`](https://geckwiki.com/index.php?title=GetBookSkill): JohnnyGuitar NVSE
- [`GetCalculatedItemValue`](https://geckwiki.com/index.php?title=GetCalculatedItemValue): ShowOff xNVSE
- [`GetCasinoBJ17Stand`](https://geckwiki.com/index.php?title=GetCasinoBJ17Stand): JIP LN NVSE
- [`GetCasinoBJPayout`](https://geckwiki.com/index.php?title=GetCasinoBJPayout): JIP LN NVSE
- [`GetCasinoChip`](https://geckwiki.com/index.php?title=GetCasinoChip): JohnnyGuitar NVSE
- [`GetCasinoMaxWinnings`](https://geckwiki.com/index.php?title=GetCasinoMaxWinnings): JIP LN NVSE
- [`GetCasinoNumDecks`](https://geckwiki.com/index.php?title=GetCasinoNumDecks): JIP LN NVSE
- [`GetCasinoReelStops`](https://geckwiki.com/index.php?title=GetCasinoReelStops): JIP LN NVSE
- [`GetCasinoShufflePercent`](https://geckwiki.com/index.php?title=GetCasinoShufflePercent): JIP LN NVSE
- [`GetCasinoWinnings`](https://geckwiki.com/index.php?title=GetCasinoWinnings): JohnnyGuitar NVSE
- `GetCasinoWinningStage`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetChanceNone`](https://geckwiki.com/index.php?title=GetChanceNone): JIP LN NVSE, Command Extender
- [`GetChanceNoneGlobal`](https://geckwiki.com/index.php?title=GetChanceNoneGlobal): JIP LN NVSE, Command Extender
- `GetDefaultOpen`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetDoorTeleportRot`](https://geckwiki.com/index.php?title=GetDoorTeleportX/Y/Z/Rot): xNVSE
- [`GetDoorTeleportX`](https://geckwiki.com/index.php?title=GetDoorTeleportX/Y/Z/Rot): xNVSE
- [`GetDoorTeleportY`](https://geckwiki.com/index.php?title=GetDoorTeleportX/Y/Z/Rot): xNVSE
- [`GetDoorTeleportZ`](https://geckwiki.com/index.php?title=GetDoorTeleportX/Y/Z/Rot): xNVSE
- [`GetEquippedCurrentHealth`](https://geckwiki.com/index.php?title=GetEquippedCurrentHealth): xNVSE, FOSE
- [`GetEquippedItemRefForItem`](https://geckwiki.com/index.php?title=GetEquippedItemRefForItem): ShowOff xNVSE
- [`GetFirstRefForItem`](https://geckwiki.com/index.php?title=GetFirstRefForItem): xNVSE
- [`GetFormRecipeOutputs`](https://geckwiki.com/index.php?title=GetFormRecipeOutputs): JIP LN NVSE
- [`GetFormRecipes`](https://geckwiki.com/index.php?title=GetFormRecipes): JIP LN NVSE
- `GetGold`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetHotkeyItemRef`](https://geckwiki.com/index.php?title=GetHotkeyItemRef): JIP LN NVSE
- [`GetInventoryWeight`](https://geckwiki.com/index.php?title=GetInventoryWeight): JIP LN NVSE, ButcherPete FOSE
- `GetIsObjectType`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetIsUsedItem`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetIsUsedItemEquipType`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetIsUsedItemType`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetItemCanHaveHealth`](https://geckwiki.com/index.php?title=GetItemCanHaveHealth): ShowOff xNVSE
- [`GetItemEffectString`](https://geckwiki.com/index.php?title=GetItemEffectString): JohnnyGuitar NVSE
- [`GetItemHotkeyIconPath`](https://geckwiki.com/index.php?title=GetItemHotkeyIconPath): ShowOff xNVSE
- [`GetItemRefCurrentHealth`](https://geckwiki.com/index.php?title=GetItemRefCurrentHealth): JIP LN NVSE
- [`GetKeywordForms`](https://geckwiki.com/index.php?title=GetKeywordForms): JIP LN NVSE
- [`GetLeveledListFlags`](https://geckwiki.com/index.php?title=GetLeveledListFlags): JIP LN NVSE, Command Extender
- [`GetLevItemIndexByForm`](https://geckwiki.com/index.php?title=GetLevItemIndexByForm): JIP LN NVSE, Command Extender
- [`GetLevItemIndexByLevel`](https://geckwiki.com/index.php?title=GetLevItemIndexByLevel): JIP LN NVSE, Command Extender
- [`GetListForms`](https://geckwiki.com/index.php?title=GetListForms): xNVSE
- [`GetLockedOut`](https://geckwiki.com/index.php?title=GetLockedOut): JIP LN NVSE
- [`GetNextRefForItem`](https://geckwiki.com/index.php?title=GetNextRefForItem): xNVSE
- [`GetNoteImage`](https://geckwiki.com/index.php?title=GetNoteImage): JohnnyGuitar NVSE
- [`GetNoteQuestList`](https://geckwiki.com/index.php?title=GetNoteQuestList): JohnnyGuitar NVSE
- [`GetNoteSound`](https://geckwiki.com/index.php?title=GetNoteSound): JohnnyGuitar NVSE
- [`GetNoteSpeaker`](https://geckwiki.com/index.php?title=GetNoteSpeaker): JohnnyGuitar NVSE
- [`GetNoteTopic`](https://geckwiki.com/index.php?title=GetNoteTopic): JohnnyGuitar NVSE
- [`GetNoteType`](https://geckwiki.com/index.php?title=GetNoteType): JohnnyGuitar NVSE
- [`GetNoUnequip`](https://geckwiki.com/index.php?title=GetNoUnequip): JIP LN NVSE
- [`GetNthLevItem`](https://geckwiki.com/index.php?title=GetNthLevItem): JIP LN NVSE, Command Extender
- [`GetNthLevItemCount`](https://geckwiki.com/index.php?title=GetNthLevItemCount): JIP LN NVSE, Command Extender
- [`GetNthLevItemLevel`](https://geckwiki.com/index.php?title=GetNthLevItemLevel): JIP LN NVSE, Command Extender
- [`GetNumLevItems`](https://geckwiki.com/index.php?title=GetNumLevItems): JIP LN NVSE, Command Extender
- [`GetPaired`](https://geckwiki.com/index.php?title=GetPaired): xNVSE
- [`GetPasswordNote`](https://geckwiki.com/index.php?title=GetPasswordNote): JIP LN NVSE
- [`GetRecipeCategory`](https://geckwiki.com/index.php?title=GetRecipeCategory): JIP LN NVSE
- [`GetRecipeCategoryFlags`](https://geckwiki.com/index.php?title=GetRecipeCategoryFlags): JohnnyGuitar NVSE
- [`GetRecipeInputCount`](https://geckwiki.com/index.php?title=GetRecipeInputCount): JIP LN NVSE
- [`GetRecipeInputForms`](https://geckwiki.com/index.php?title=GetRecipeInputForms): JIP LN NVSE
- [`GetRecipeOutputCount`](https://geckwiki.com/index.php?title=GetRecipeOutputCount): JIP LN NVSE
- [`GetRecipeOutputForms`](https://geckwiki.com/index.php?title=GetRecipeOutputForms): JIP LN NVSE
- [`GetRecipeRequiredSkill`](https://geckwiki.com/index.php?title=GetRecipeRequiredSkill): JIP LN NVSE
- [`GetRecipeRequiredSkillLevel`](https://geckwiki.com/index.php?title=GetRecipeRequiredSkillLevel): JIP LN NVSE
- [`GetRecipeSubcategory`](https://geckwiki.com/index.php?title=GetRecipeSubcategory): JIP LN NVSE
- [`GetSelfAsInventoryRef`](https://geckwiki.com/index.php?title=GetSelfAsInventoryRef): JIP LN NVSE
- [`GetSoldItemInvRef`](https://geckwiki.com/index.php?title=GetSoldItemInvRef): xNVSE
- [`GetTerminalLock`](https://geckwiki.com/index.php?title=GetTerminalLock): JIP LN NVSE
- [`GetTokenRef`](https://geckwiki.com/index.php?title=GetTokenRef): xNVSE
- [`GetTokenValue`](https://geckwiki.com/index.php?title=GetTokenValue): xNVSE
- `GetUsedItemActivate`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetUsedItemLevel`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetValueAlt`](https://geckwiki.com/index.php?title=GetValueAlt): JIP LN NVSE
- [`GetWeaponRefModFlags`](https://geckwiki.com/index.php?title=GetWeaponRefModFlags): JIP LN NVSE
- [`HasKeyword`](https://geckwiki.com/index.php?title=HasKeyword): JIP LN NVSE
- [`HasOwnership`](https://geckwiki.com/index.php?title=HasOwnership): xNVSE
- `IsCellOwner`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`IsEquipped`](https://geckwiki.com/index.php?title=IsEquipped): xNVSE
- [`IsInventoryRef`](https://geckwiki.com/index.php?title=IsInventoryRef): xNVSE
- [`IsItemUnique`](https://geckwiki.com/index.php?title=IsItemUnique): JIP LN NVSE
- [`IsLoadDoor`](https://geckwiki.com/index.php?title=IsLoadDoor): xNVSE, ButcherPete FOSE
- [`IsOwned`](https://geckwiki.com/index.php?title=IsOwned): xNVSE, ButcherPete FOSE
- [`LeveledListAddForm`](https://geckwiki.com/index.php?title=LeveledListAddForm): JIP LN NVSE, Command Extender
- [`LeveledListClear`](https://geckwiki.com/index.php?title=LeveledListClear): JIP LN NVSE, Command Extender
- [`LeveledListHasFormDeep`](https://geckwiki.com/index.php?title=LeveledListHasFormDeep): JIP LN NVSE
- [`LeveledListRemoveForm`](https://geckwiki.com/index.php?title=LeveledListRemoveForm): JIP LN NVSE, Command Extender
- [`LeveledListReplaceForm`](https://geckwiki.com/index.php?title=LeveledListReplaceForm): JIP LN NVSE, Command Extender
- [`ListAddArray`](https://geckwiki.com/index.php?title=ListAddArray): ShowOff xNVSE
- [`ListAddList`](https://geckwiki.com/index.php?title=ListAddList): ShowOff xNVSE
- [`MarkActivatorAshPile`](https://geckwiki.com/index.php?title=MarkActivatorAshPile): JIP LN NVSE
- [`PlayerHasKey`](https://geckwiki.com/index.php?title=PlayerHasKey): JIP LN NVSE
- [`PlayHolotape`](https://geckwiki.com/index.php?title=PlayHolotape): JohnnyGuitar NVSE
- [`RefreshInventoryWeight`](https://geckwiki.com/index.php?title=RefreshInventoryWeight): JIP PP LN NVSE
- [`RemoveAllItemsShowOff`](https://geckwiki.com/index.php?title=RemoveAllItemsShowOff): ShowOff xNVSE
- [`RemoveFormFromFormList`](https://geckwiki.com/index.php?title=RemoveFormFromFormList): ShowOff xNVSE
- [`RemoveFormFromLeveledList`](https://geckwiki.com/index.php?title=RemoveFormFromLeveledList): ShowOff xNVSE
- [`RemoveItemTarget`](https://geckwiki.com/index.php?title=RemoveItemTarget): JIP LN NVSE
- [`RemoveMeIR`](https://geckwiki.com/index.php?title=RemoveMeIR): xNVSE
- [`RemoveMeIRAlt`](https://geckwiki.com/index.php?title=RemoveMeIRAlt): JIP LN NVSE
- [`RemoveNoteQuest`](https://geckwiki.com/index.php?title=RemoveNoteQuest): JohnnyGuitar NVSE
- [`RemoveNthLevItem`](https://geckwiki.com/index.php?title=RemoveNthLevItem): JIP LN NVSE, Command Extender
- [`RemoveRecipeInputForm`](https://geckwiki.com/index.php?title=RemoveRecipeInputForm): JIP LN NVSE
- [`RemoveRecipeOutputForm`](https://geckwiki.com/index.php?title=RemoveRecipeOutputForm): JIP LN NVSE
- [`ReplaceRecipeInputForm`](https://geckwiki.com/index.php?title=ReplaceRecipeInputForm): JIP LN NVSE
- [`ReplaceRecipeOutputForm`](https://geckwiki.com/index.php?title=ReplaceRecipeOutputForm): JIP LN NVSE
- [`SetActivatorPrompt`](https://geckwiki.com/index.php?title=SetActivatorPrompt): JIP LN NVSE
- [`SetActivatorRadioStation`](https://geckwiki.com/index.php?title=SetActivatorRadioStation): JIP LN NVSE
- [`SetActivatorSoundActivate`](https://geckwiki.com/index.php?title=SetActivatorSoundActivate): JIP LN NVSE
- [`SetActivatorSoundLooping`](https://geckwiki.com/index.php?title=SetActivatorSoundLooping): JIP LN NVSE
- [`SetActivatorWaterType`](https://geckwiki.com/index.php?title=SetActivatorWaterType): JIP LN NVSE
- [`SetAmmoName`](https://geckwiki.com/index.php?title=SetAmmoName): ShowOff xNVSE
- [`SetBookFlags`](https://geckwiki.com/index.php?title=SetBookFlags): JohnnyGuitar NVSE
- [`SetBookSkill`](https://geckwiki.com/index.php?title=SetBookSkill): JohnnyGuitar NVSE
- [`SetCasinoBJ17Stand`](https://geckwiki.com/index.php?title=SetCasinoBJ17Stand): JIP LN NVSE
- [`SetCasinoBJPayout`](https://geckwiki.com/index.php?title=SetCasinoBJPayout): JIP LN NVSE
- [`SetCasinoChip`](https://geckwiki.com/index.php?title=SetCasinoChip): JohnnyGuitar NVSE
- [`SetCasinoMaxWinnings`](https://geckwiki.com/index.php?title=SetCasinoMaxWinnings): JIP LN NVSE
- [`SetCasinoNumDecks`](https://geckwiki.com/index.php?title=SetCasinoNumDecks): JIP LN NVSE
- [`SetCasinoReelStops`](https://geckwiki.com/index.php?title=SetCasinoReelStops): JIP LN NVSE
- [`SetCasinoShufflePercent`](https://geckwiki.com/index.php?title=SetCasinoShufflePercent): JIP LN NVSE
- [`SetCasinoWinnings`](https://geckwiki.com/index.php?title=SetCasinoWinnings): JohnnyGuitar NVSE
- [`SetChanceNone`](https://geckwiki.com/index.php?title=SetChanceNone): JIP LN NVSE, Command Extender
- [`SetChanceNoneGlobal`](https://geckwiki.com/index.php?title=SetChanceNoneGlobal): JIP LN NVSE, Command Extender
- [`SetDoorTeleport`](https://geckwiki.com/index.php?title=SetDoorTeleport): xNVSE
- [`SetHotkeyItemRef`](https://geckwiki.com/index.php?title=SetHotkeyItemRef): JIP LN NVSE
- [`SetItemHotkeyIconPath`](https://geckwiki.com/index.php?title=SetItemHotkeyIconPath): ShowOff xNVSE
- [`SetItemRefCurrentHealth`](https://geckwiki.com/index.php?title=SetItemRefCurrentHealth): JIP LN NVSE
- [`SetLeveledListFlags`](https://geckwiki.com/index.php?title=SetLeveledListFlags): JIP LN NVSE, Command Extender
- [`SetLockedOut`](https://geckwiki.com/index.php?title=SetLockedOut): JIP LN NVSE
- [`SetNoteImage`](https://geckwiki.com/index.php?title=SetNoteImage): JohnnyGuitar NVSE
- [`SetNoteRead`](https://geckwiki.com/index.php?title=SetNoteRead): JohnnyGuitar NVSE, Command Extender
- [`SetNoteSound`](https://geckwiki.com/index.php?title=SetNoteSound): JohnnyGuitar NVSE
- [`SetNoteSpeaker`](https://geckwiki.com/index.php?title=SetNoteSpeaker): JohnnyGuitar NVSE
- [`SetNoteTopic`](https://geckwiki.com/index.php?title=SetNoteTopic): JohnnyGuitar NVSE
- [`SetNoteType`](https://geckwiki.com/index.php?title=SetNoteType): JohnnyGuitar NVSE
- [`SetNoUnequip`](https://geckwiki.com/index.php?title=SetNoUnequip): JIP LN NVSE
- [`SetNthLevItem`](https://geckwiki.com/index.php?title=SetNthLevItem): JIP LN NVSE, Command Extender
- [`SetNthLevItemCount`](https://geckwiki.com/index.php?title=SetNthLevItemCount): JIP LN NVSE, Command Extender
- [`SetNthLevItemLevel`](https://geckwiki.com/index.php?title=SetNthLevItemLevel): JIP LN NVSE, Command Extender
- [`SetObjectHealth`](https://geckwiki.com/index.php?title=SetObjectHealth): xNVSE, FOSE
- [`SetOnUseAidItemEventHandler`](https://geckwiki.com/index.php?title=SetOnUseAidItemEventHandler): JIP LN NVSE
- [`SetOpenKey`](https://geckwiki.com/index.php?title=SetOpenKey): xNVSE, FOSE
- [`SetOwnershipTemp`](https://geckwiki.com/index.php?title=SetOwnershipTemp): ShowOff xNVSE
- [`SetPasswordNote`](https://geckwiki.com/index.php?title=SetPasswordNote): JIP LN NVSE
- [`SetRecipeCategory`](https://geckwiki.com/index.php?title=SetRecipeCategory): JIP LN NVSE
- [`SetRecipeInputCount`](https://geckwiki.com/index.php?title=SetRecipeInputCount): JIP LN NVSE
- [`SetRecipeOutputCount`](https://geckwiki.com/index.php?title=SetRecipeOutputCount): JIP LN NVSE
- [`SetRecipeRequiredSkill`](https://geckwiki.com/index.php?title=SetRecipeRequiredSkill): JIP LN NVSE
- [`SetRecipeRequiredSkillLevel`](https://geckwiki.com/index.php?title=SetRecipeRequiredSkillLevel): JIP LN NVSE
- [`SetRecipeSubcategory`](https://geckwiki.com/index.php?title=SetRecipeSubcategory): JIP LN NVSE
- [`SetTokenRef`](https://geckwiki.com/index.php?title=SetTokenRef): xNVSE
- [`SetTokenValue`](https://geckwiki.com/index.php?title=SetTokenValue): xNVSE
- [`SetTokenValueAndRef`](https://geckwiki.com/index.php?title=SetTokenValueAndRef): xNVSE
- [`SetValueAlt`](https://geckwiki.com/index.php?title=SetValueAlt): JIP LN NVSE
- [`SetWeaponRefModFlags`](https://geckwiki.com/index.php?title=SetWeaponRefModFlags): JIP LN NVSE
- [`StopHolotape`](https://geckwiki.com/index.php?title=StopHolotape): JohnnyGuitar NVSE
- [`ToggleItemUnique`](https://geckwiki.com/index.php?title=ToggleItemUnique): JIP LN NVSE
- [`UnequipItemAlt`](https://geckwiki.com/index.php?title=UnequipItemAlt): JIP LN NVSE
- [`UnequipMe`](https://geckwiki.com/index.php?title=UnequipMe): xNVSE
