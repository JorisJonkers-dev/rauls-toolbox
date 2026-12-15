---
topic: jip-inventory
system: script
status: draft
---

# JIP LN NVSE script functions: inventory contents, item references, dropping, equipping and item values

## Scope

The functions of the JIP LN plugin filed under its inventory categories: adding, removing, dropping and equipping items on a reference, the same on the base container of a form, lists of a container's items, the state of one item through an inventory reference (health, weapon mods, effective resistance, the no-unequip mark), item values, the unique mark and the event for eating or drinking. The hotkey functions have their own file. What an inventory reference is, and how scripts get one, is in the file on inventory references of the script extender.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetInventoryWeight | https://geckwiki.com/index.php?title=GetInventoryWeight | 2026-11-21 |
| GECK Wiki, AddItemAlt | https://geckwiki.com/index.php?title=AddItemAlt | 2026-11-21 |
| GECK Wiki, DropAlt | https://geckwiki.com/index.php?title=DropAlt | 2026-11-21 |
| GECK Wiki, DropMeAlt | https://geckwiki.com/index.php?title=DropMeAlt | 2026-11-21 |
| GECK Wiki, RemoveItemTarget | https://geckwiki.com/index.php?title=RemoveItemTarget | 2026-11-21 |
| GECK Wiki, RemoveMeIRAlt | https://geckwiki.com/index.php?title=RemoveMeIRAlt | 2026-11-21 |
| GECK Wiki, EquipItemAlt | https://geckwiki.com/index.php?title=EquipItemAlt | 2026-11-21 |
| GECK Wiki, UnequipItemAlt | https://geckwiki.com/index.php?title=UnequipItemAlt | 2026-11-21 |
| GECK Wiki, EquipItemData | https://geckwiki.com/index.php?title=EquipItemData | 2026-11-21 |
| GECK Wiki, BaseAddItem | https://geckwiki.com/index.php?title=BaseAddItem | 2026-11-21 |
| GECK Wiki, BaseRemoveItem | https://geckwiki.com/index.php?title=BaseRemoveItem | 2026-11-21 |
| GECK Wiki, BaseGetItemCount | https://geckwiki.com/index.php?title=BaseGetItemCount | 2026-11-21 |
| GECK Wiki, BaseAddItemHealth | https://geckwiki.com/index.php?title=BaseAddItemHealth | 2026-11-21 |
| GECK Wiki, GetBaseItems | https://geckwiki.com/index.php?title=GetBaseItems | 2026-11-21 |
| GECK Wiki, GetAllItems | https://geckwiki.com/index.php?title=GetAllItems | 2026-11-21 |
| GECK Wiki, GetAllItemRefs | https://geckwiki.com/index.php?title=GetAllItemRefs | 2026-11-21 |
| GECK Wiki, GetItemRefCurrentHealth | https://geckwiki.com/index.php?title=GetItemRefCurrentHealth | 2026-11-21 |
| GECK Wiki, SetItemRefCurrentHealth | https://geckwiki.com/index.php?title=SetItemRefCurrentHealth | 2026-11-21 |
| GECK Wiki, GetWeaponRefModFlags | https://geckwiki.com/index.php?title=GetWeaponRefModFlags | 2026-11-21 |
| GECK Wiki, SetWeaponRefModFlags | https://geckwiki.com/index.php?title=SetWeaponRefModFlags | 2026-11-21 |
| GECK Wiki, GetArmorEffectiveDR | https://geckwiki.com/index.php?title=GetArmorEffectiveDR | 2026-11-21 |
| GECK Wiki, GetArmorEffectiveDT | https://geckwiki.com/index.php?title=GetArmorEffectiveDT | 2026-11-21 |
| GECK Wiki, GetNoUnequip | https://geckwiki.com/index.php?title=GetNoUnequip | 2026-11-21 |
| GECK Wiki, SetNoUnequip | https://geckwiki.com/index.php?title=SetNoUnequip | 2026-11-21 |
| GECK Wiki, GetSelfAsInventoryRef | https://geckwiki.com/index.php?title=GetSelfAsInventoryRef | 2026-11-21 |
| GECK Wiki, GetValueAlt | https://geckwiki.com/index.php?title=GetValueAlt | 2026-11-21 |
| GECK Wiki, SetValueAlt | https://geckwiki.com/index.php?title=SetValueAlt | 2026-11-21 |
| GECK Wiki, ToggleItemUnique | https://geckwiki.com/index.php?title=ToggleItemUnique | 2026-11-21 |
| GECK Wiki, IsItemUnique | https://geckwiki.com/index.php?title=IsItemUnique | 2026-11-21 |
| GECK Wiki, SetOnUseAidItemEventHandler | https://geckwiki.com/index.php?title=SetOnUseAidItemEventHandler | 2026-11-21 |

## Claims

**Weight**

### C1

- claim: `GetInventoryWeight`, short form `GetInvWeight`, is called on a reference and returns, as a float, the summed weight of the items in its inventory. Its one parameter, playable, is optional; when it is given and non-zero the items that are not playable are left out of the sum. The function came from the older Lutana plugin that JIP LN absorbed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInventoryWeight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with playable set on a reference that carries a non-playable item gives the same sum as a call without it.

**Adding, removing, dropping and equipping on a reference**

### C2

- claim: `AddItemAlt` is called on a reference and adds a count of an item to its inventory. Its parameters in order are item, quantity, condition, equipItem and noMessage. Item may be an item, a leveled item or a form list of items. Condition is optional, a health percent from 0 to 100 that is 100 when omitted; a negative number skips the parameter. EquipItem is optional; non-zero on an actor equips what was added. NoMessage is optional and is 1 when omitted; while it is non-zero no corner messages show. The function works only in scripts, not in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddItemAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Adding a weapon to an actor with the function leaves the actor with a weapon that cannot be seen, or a negative condition is taken as a real health percent.

### C3

- claim: `AddItemAlt` is offered as the way around the fault of the plain add commands that leaves an actor with an invisible weapon: the page says it does not cause it. Skipping the condition with a negative number was added by a JohnnyGuitar release, 5.24, according to the page's note.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddItemAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A negative condition is refused on a version of JohnnyGuitar of 5.24 or later.

### C4

- claim: `DropAlt` is called on a reference and puts a count of an item on the ground beside it. Unlike the plain drop command, the caller can be any container, not just an actor. Its parameters are item-or-list, quantity and clearOwnership, in that order, and a form list may take the item's place. What was dropped keeps its health, script, weapon mods and ownership, and the drop event handlers of scripts fire where relevant. A quantity that is missing, zero or negative drops every instance of the item.
- tag: documented
- source: https://geckwiki.com/index.php?title=DropAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with no quantity drops one item, or the dropped weapon comes out with full health after being damaged.

### C5

- claim: `DropMeAlt` is called on an inventory reference and places that item on the ground beside the container that held it. Its parameters are quantity and clearOwnership. Health, script, weapon mods and ownership carry over, and script drop events fire where relevant. A quantity that is missing, zero or negative means the entire count of the inventory reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=DropMeAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stack of five dropped without a quantity leaves any of the stack in the inventory.

### C6

- claim: `RemoveItemTarget` is called on a reference and moves a count of an item out of that reference's inventory into the container or actor given as target. The plain remove command deletes what it removes; this one does not. Its parameters are item-or-list, target, quantity and clearOwnership. Health, script, mods and ownership of the moved items are kept. A quantity that is missing, zero or negative moves every instance. A form list may replace the item and may itself contain lists. If a moved item was worn, the unequip block of its script does not run.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveItemTarget
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The moved item arrives with changed health, or the unequip block runs for an equipped item that is moved.

### C7

- claim: `RemoveMeIRAlt` is called on an inventory reference and takes it out of the container that holds it. Its parameters are quantity, clearOwnership and targetRef, all optional. With no quantity, or zero or less, the whole count goes. Ownership is cleared unless clearOwnership is given as zero. With a targetRef the items are moved to that container and keep health, script and mods; without one they are destroyed. The drop and add events of scripts run where they apply.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveMeIRAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Without targetRef the items still exist afterwards in some container, or ownership stays set when clearOwnership is left out.

### C8

- claim: `EquipItemAlt` is called on an actor and forces it to equip an item. Its parameters are item (a base form), noUnequip and hideMessage. Unlike the plain equip command, it runs the equip event of scripts where one applies. The page states that it does the same as the extender's `EquipItem2`.
- tag: documented
- source: https://geckwiki.com/index.php?title=EquipItemAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script with an equip block does not run it when the item is equipped through this function.

### C9

- claim: `UnequipItemAlt` is called on an actor and forces it to take an item off. Its parameters are item, noEquip and hideMessage. Unlike the plain unequip command it also fires the unequip event of scripts where relevant. With noEquip set the actor, the player included, cannot put the item back on until it is equipped through the plain equip command. The flag does not bind companions: one of them puts the item on again when nothing it carries ranks higher. With hideMessage set the player gets no message about the unequip.
- tag: documented
- source: https://geckwiki.com/index.php?title=UnequipItemAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A player given noEquip equips the item normally from the inventory menu, or the unequip block does not run.

### C10

- claim: With the player's inventory menu open, `UnequipItemAlt` shows a display flaw: the visible equipped mark refreshes at once only when hideMessage is 0, and otherwise lags until another part of the menu redraws. The page's workaround is to add one copy of the item and remove it again.
- tag: documented
- source: https://geckwiki.com/index.php?title=UnequipItemAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With hideMessage set to 1 the mark in the open inventory menu updates at once.
- engine: do not reproduce: the fixed behaviour is the target

### C11

- claim: `EquipItemData` is called on an actor and equips an item chosen by its health and its weapon-mod flags. Its parameters are item, itemHealth, modFlags, noUnequip and noMessage. An itemHealth of -1 means health is not part of the match and only the flags count. It fires the equip event of scripts. It came from the older Lutana plugin and is also filed under the actor functions.
- tag: documented
- source: https://geckwiki.com/index.php?title=EquipItemData
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An item with the wanted mod flags but another health is not equipped when itemHealth is -1.

**Base containers**

### C12

- claim: `BaseAddItem` is called on a reference and takes itemToAdd (form), count (integer) and baseContainerForm (form). It adds the item to the base container of that form. The addition is gone when the game session ends, since it is not written to the save; the page sets this apart from the other functions that add items. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=BaseAddItem
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A base container item added with this function is present after saving and loading.

### C13

- claim: `BaseRemoveItem` is called on a reference and takes itemToRemove, count and baseContainerForm, a base form. It removes the item from that base container. The page gives no note on whether the change is stored in the save.
- tag: documented
- source: https://geckwiki.com/index.php?title=BaseRemoveItem
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call the base container still lists the item.

### C14

- claim: `BaseGetItemCount` takes item and container, both base forms, and returns as an integer how many of the item the base container of the second holds. The page shows it called on a reference too.
- tag: documented
- source: https://geckwiki.com/index.php?title=BaseGetItemCount
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns the count of the item in a placed reference's current inventory instead of the base container's.

### C15

- claim: `BaseAddItemHealth` is marked deprecated on its page. It adds an item with a health fraction to a base container; its parameters are itemToAdd, count, health (a float) and baseContainerForm. The page says it does not work properly on base forms and names `AddItemAlt` for a specific health. Notes on the page: not stored in the save; an older version gave the item full health whatever the number, and a fix is seen from JIP LN 56.78; a leveled list works but all its items get the one health; an integer where the float goes fails silently, so a float of 0.99 at most is used.
- tag: documented
- source: https://geckwiki.com/index.php?title=BaseAddItemHealth
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The added item comes out with full health on a version later than 56.78.

### C16

- claim: `GetBaseItems` is called on a reference or given a form: it takes baseForm and returns an array that lists the items held by that base form, which is a container or an actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseItems
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The array holds the current inventory of a placed reference of the base form instead of its item list.

**Lists of inventory contents**

### C17

- claim: `GetAllItems`, called on a reference, returns an array of the base forms of what its inventory holds. It has four optional filters, in this order: typeCode (only that item type; 0 admits every type), noNonPlayable (skips non-playable items, which can only occur among clothing, weapons and ammunition), noQuestItems and noEquipped.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAllItems
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With noQuestItems set the array holds a quest item.

### C18

- claim: `GetAllItemRefs` takes the same four optional filters in the same order and returns an array of inventory references. A stack of items with the same health is one entry: only one reference stands for the stack, and the page points at `GetRefCount` for the size, so the array can be shorter than the item count.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAllItemRefs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stack of ten identical items yields ten entries.

**One item through its inventory reference**

### C19

- claim: `GetItemRefCurrentHealth` is called on an item reference, an inventory reference included, and the item need not be equipped. Its optional parameter percOrBase selects the result: 0 (the default) the current health, 1 the current health as a fraction from 0 to 1, 2 the base health with the bonuses of weapon mods. It returns a float.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetItemRefCurrentHealth
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With 1 the result is above 1 for a damaged item.

### C20

- claim: `SetItemRefCurrentHealth` is called on an inventory reference and sets the item's current health to newHealth (float). With setPercent non-zero the number is a fraction from 0 to 1 instead. It returns 1 on success and 0 otherwise. The item need not be equipped.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetItemRefCurrentHealth
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With setPercent set to 1 and the value 0.5 the item's health is 0.5 points.

### C21

- claim: `GetWeaponRefModFlags` is called on an inventory reference of a weapon and returns a bit mask of the weapon mods installed: 1 for the first mod, 2 for the second, 4 for the third. The weapon need not be equipped. The page names `GetAllSlotMods` as the more general function, since it also covers the extended item mod system of another plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponRefModFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon with the second mod only returns anything other than 2.

### C22

- claim: `SetWeaponRefModFlags` is called on an inventory reference and takes newFlags, the same bit mask. It returns 1 on success and 0 otherwise. The page notes, marked as not verified, that setting 0 on a weapon that can take no mods shows wrongly, and that setting a mod that changes durability leaves the durability wrong. The page credits another plugin, JIP PP LN, with making the function accept weapons placed in the world, where before only inventory references worked, and with a short form of the name, `SetWeaponModFlags`. The page names `AttachMod` as the more general function.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponRefModFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The call on a weapon placed in the world succeeds without JIP PP LN.

### C23

- claim: `GetArmorEffectiveDR` and `GetArmorEffectiveDT` are called on an inventory reference of an armour, or on an armour placed in the world, and return as floats the resistance and the threshold that count after the item's condition is taken into account.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetArmorEffectiveDR
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetArmorEffectiveDT (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A badly damaged armour returns the same value as the editor shows for the base form.

### C24

- claim: `GetNoUnequip` is called on the inventory reference of an item that is worn and returns 1 when only script commands, not the player's ordinary actions, can take the item off.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNoUnequip
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 1 for an item that the inventory menu unequips.

### C25

- claim: `SetNoUnequip` is called on the inventory reference of a worn item and takes noUnequip (0 or 1). With 1 only script commands can take the item off, and the setting is stored in the save. The player is also unable to drop the worn item in the ordinary way. The text shown on a refused unequip and on a refused drop each comes from its own game setting.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetNoUnequip
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A marked item is dropped by the player from the inventory menu, or the mark is lost on saving and loading.

### C26

- claim: `GetSelfAsInventoryRef` takes nothing and is meant for the script attached to an item. While the item sits in a container or an inventory, the call gives the script an inventory reference to its own item, and that reference can be handed to the functions that work on inventory references. It was added in version 56.95.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSelfAsInventoryRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called in a script of an object lying in the world it returns an inventory reference.

**Values and the unique mark**

### C27

- claim: `GetValueAlt` takes baseForm and returns, as an integer, the base value of that form, or of the calling reference when none is given. It differs from the extender's item value function in that it also works for ingestible items.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetValueAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 0 for an ingestible item whose editor value is not 0.

### C28

- claim: `SetValueAlt` takes baseItem and newValue (integer), sets the base value and returns the old value. It differs from the extender's function for setting a base value in that it also works for ingestible items.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetValueAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The returned number is the new value, or an ingestible item keeps its old value.

### C29

- claim: `ToggleItemUnique` takes item-or-list and doToggle (1 or 0). It flags the form, or each form in the list, as unique, or clears that flag. A form flagged this way no longer turns up as a possible donor of parts when the player repairs gear through the repair menu.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleItemUnique
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A form marked unique is still offered as a repair part.

### C30

- claim: `IsItemUnique` takes item and returns 1 when the form was marked through `ToggleItemUnique`, else 0. It was added in version 56.90.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsItemUnique
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ToggleItemUnique (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 0 for a form that was marked.

**The event for using aid items**

### C31

- claim: `SetOnUseAidItemEventHandler` takes handlerScript (a form), setORremove (1 adds the handler, 0 removes it) and itemOrList, which is one ingestible or a form list of ingestibles. The handler is a user-defined function. Whenever an actor consumes one of the listed items, the function runs with that actor as its calling reference and receives the consumed item as its single argument.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnUseAidItemEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler is called when the actor uses an item that is not on the list, or with the item as calling reference.

**Compatibility notes**

### C32

- claim: The inventory functions pass references to items and to containers as forms, and the only numbers their pages ask a script to write are small ones, such as the type code filters. Design note of this project, not a statement of the pages: form ids are 64 bits here (ADR 0049), and nothing on these pages depends on a narrower id.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAllItems
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page of this family asks a script to write a form id as a number of fixed width.

### C33

- claim: The weapon mod flags form a bit mask with one bit per mod. The page lists three values, 1, 2 and 4, and no others.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponRefModFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page gives a weapon more than three mod flags.

## Open questions

- What the optional trailing parameters of `BaseAddItem`, `BaseRemoveItem` and `BaseGetItemCount` do when left out; the pages show no defaults.
- Whether the weight function counts the equipped items and the contents of containers carried.
- What `EquipItemData` returns, and what `GetAllItems` returns for an empty inventory.
- The meaning of the numbers a type code takes: the pages point at another list.
- Whether the no-unequip mark is dropped when the item leaves the inventory.
- The opcodes of these functions. The reference pages state none.
