---
topic: xnvse-items
system: script
status: draft
---

# xNVSE script functions: item condition, value, flags, hotkeys, tokens and cloned forms

## Scope

The functions of the script extender on item condition and value, repair lists, the playable and quest-item flags, adding items with an owner, the player's hotkeys, the token functions, base forms of references and cloning of base forms.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetCurrentHealth | https://geckwiki.com/index.php?title=GetCurrentHealth | 2026-11-21 |
| GECK Wiki, SetCurrentHealth | https://geckwiki.com/index.php?title=SetCurrentHealth | 2026-11-21 |
| GECK Wiki, GetBaseHealth | https://geckwiki.com/index.php?title=GetBaseHealth | 2026-11-21 |
| GECK Wiki, SetObjectHealth | https://geckwiki.com/index.php?title=SetObjectHealth | 2026-11-21 |
| GECK Wiki, GetItemValue | https://geckwiki.com/index.php?title=GetItemValue | 2026-11-21 |
| GECK Wiki, SetBaseItemValue | https://geckwiki.com/index.php?title=SetBaseItemValue | 2026-11-21 |
| GECK Wiki, GetEquipType | https://geckwiki.com/index.php?title=GetEquipType | 2026-11-21 |
| GECK Wiki, GetRepairList | https://geckwiki.com/index.php?title=GetRepairList | 2026-11-21 |
| GECK Wiki, SetRepairList | https://geckwiki.com/index.php?title=SetRepairList | 2026-11-21 |
| GECK Wiki, GetObjectEffect | https://geckwiki.com/index.php?title=GetObjectEffect | 2026-11-21 |
| GECK Wiki, IsPlayable | https://geckwiki.com/index.php?title=IsPlayable | 2026-11-21 |
| GECK Wiki, SetIsPlayable | https://geckwiki.com/index.php?title=SetIsPlayable | 2026-11-21 |
| GECK Wiki, IsQuestItem | https://geckwiki.com/index.php?title=IsQuestItem | 2026-11-21 |
| GECK Wiki, SetQuestItem | https://geckwiki.com/index.php?title=SetQuestItem | 2026-11-21 |
| GECK Wiki, AddItemOwnership | https://geckwiki.com/index.php?title=AddItemOwnership | 2026-11-21 |
| GECK Wiki, AddItemHealthPercentOwner | https://geckwiki.com/index.php?title=AddItemHealthPercentOwner | 2026-11-21 |
| GECK Wiki, GetHotkeyItem | https://geckwiki.com/index.php?title=GetHotkeyItem | 2026-11-21 |
| GECK Wiki, SetHotkeyItem | https://geckwiki.com/index.php?title=SetHotkeyItem | 2026-11-21 |
| GECK Wiki, ClearHotkey | https://geckwiki.com/index.php?title=ClearHotkey | 2026-11-21 |
| GECK Wiki, GetTokenValue | https://geckwiki.com/index.php?title=GetTokenValue | 2026-11-21 |
| GECK Wiki, GetTokenRef | https://geckwiki.com/index.php?title=GetTokenRef | 2026-11-21 |
| GECK Wiki, SetTokenValue | https://geckwiki.com/index.php?title=SetTokenValue | 2026-11-21 |
| GECK Wiki, SetTokenRef | https://geckwiki.com/index.php?title=SetTokenRef | 2026-11-21 |
| GECK Wiki, SetTokenValueAndRef | https://geckwiki.com/index.php?title=SetTokenValueAndRef | 2026-11-21 |
| GECK Wiki, GetPaired | https://geckwiki.com/index.php?title=GetPaired | 2026-11-21 |
| GECK Wiki, GetBaseObject | https://geckwiki.com/index.php?title=GetBaseObject | 2026-11-21 |
| GECK Wiki, GetBaseForm | https://geckwiki.com/index.php?title=GetBaseForm | 2026-11-21 |
| GECK Wiki, TempCloneForm | https://geckwiki.com/index.php?title=TempCloneForm | 2026-11-21 |
| GECK Wiki, IsClonedForm | https://geckwiki.com/index.php?title=IsClonedForm | 2026-11-21 |
| GECK Wiki, AddSpellNS | https://geckwiki.com/index.php?title=AddSpellNS | 2026-11-21 |

## Claims

**Item health and value**

### C1

- claim: `GetCurrentHealth` is called on a reference, takes nothing and returns a float: the reference's current condition. It is meant for items such as weapons and armour and also works on destructible objects. A reference that cannot have health gives 0. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentHealth
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call on a damaged weapon returns the weapon's full health.

### C2

- claim: Called on an actor, `GetCurrentHealth` returns the actor's base health and never the current one; an actor's present health is read as an actor value.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentHealth
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call on a wounded actor returns a number below the actor's base health.

### C3

- claim: `SetCurrentHealth` is called on a reference, takes NewHealth (float) and sets the reference's current condition. It returns nothing and is not meant for actors, whose health is changed through actor values.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetCurrentHealth
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetCurrentHealth` on the same reference returns another number.

### C4

- claim: `GetBaseHealth`, short form `GetHealth`, takes an optional base form and may be called on a reference, whose base form is then used. It returns the form's full health as an integer. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseHealth
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns the current condition of the calling reference instead of the base form's health.

### C5

- claim: `SetObjectHealth`, short form `SetHealth`, takes newHealth (integer) and an optional base form, and may be called on a reference. It sets the full health of the base form. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetObjectHealth
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetBaseHealth` on the form returns another number.

### C6

- claim: `GetItemValue`, short form `GetValue`, takes an optional base form and may be called on a reference. It returns the base value of the item as an integer. It comes from the Fallout 3 script extender. For ingestibles it returns no usable value, because their value is kept elsewhere in the record; the page marks the function as outdated for that reason and names a replacement from another plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetItemValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call on a food item returns the value the editor shows.

### C7

- claim: `GetItemValue` is filed as a condition function but is not offered as a condition in perk entry points.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetItemValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The editor with the extender offers it in a perk entry point's condition list.

### C8

- claim: `SetBaseItemValue`, short form `SetValue`, takes the base form first and newValue (integer) second, and sets the form's value. Here the form is required and comes first, unlike most setters of the extender. The page marks it as outdated in favour of a function of another plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetBaseItemValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with the value first compiles and sets the value.

### C9

- claim: `GetEquipType` takes an optional item base form and may be called on a reference. It returns the item's equip type as an integer: 0 big guns, 1 energy weapons, 2 small guns, 3 melee weapons, 4 unarmed weapons, 5 thrown weapons, 6 mine, 7 body wear, 8 head wear, 9 hand wear, 10 chems, 11 stimpack, 12 food, 13 alcohol. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquipType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stimpack's base form gives a number other than 11.

### C10

- claim: `GetRepairList`, short form `grl`, returns the form list of items an item can be repaired with; `SetRepairList` takes repairFormList and sets it. Both take an optional item base form as last argument and may be called on a reference instead. Both come from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRepairList
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetRepairList (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetRepairList` with a list, `GetRepairList` returns another form.

### C11

- claim: `GetObjectEffect`, short form `GetEnchantment`, takes an optional item base form and may be called on a reference. It returns the object effect attached to the item as a base form. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetObjectEffect
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call on an item with an object effect returns 0.

**Playable and quest-item flags**

### C12

- claim: `IsPlayable` takes an optional form, ToCheck, and may be called on a reference. It returns 1 when the form has the playable flag. It was added in version 4.2 for armour, widened to weapons and ammunition in 4.5.7 and to races in 5.0.2. Hair, eyes and perks also carry such a flag but this function does not read it.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsPlayable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call on a playable race returns 0 on version 5.0.2.

### C13

- claim: What the playable flag means in the original game: an item that is not playable is not shown in any inventory but the player's. Wearable items that are not playable are hidden in the Pip-Boy, so the player cannot put them on or take them off by hand, though scripts can; dropped in the world they look normal. Weapons and ammunition that are not playable do show in the Pip-Boy and can be equipped, but cannot be picked up from the world; such a weapon shows no activation prompt, such ammunition does.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsPlayable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon that is not playable, lying in the world, can be picked up.

### C14

- claim: `SetIsPlayable` takes IsPlayable (flag) and an optional item form, and may be called on a reference, whose base form is then changed. It works on wearable forms only. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetIsPlayable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call changes the flag of a weapon.

### C15

- claim: `IsQuestItem` takes an item form and returns 1 when it is marked as a quest item. It comes from the Fallout 3 script extender. The compiler refuses a form that cannot be carried in an inventory, such as an actor; given one through a variable the function returns 0. The low form flags, bit 10, tell it for such forms.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsQuestItem
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with a variable that holds an actor flagged as quest item returns 1.

### C16

- claim: `SetQuestItem` takes QuestFlag (flag) and an optional item form, and may be called on a reference, whose base form is then used. It sets or clears the quest-item mark, and the change is stored in the save. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetQuestItem
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The mark set in one session is gone after saving and loading.

### C17

- claim: The kinds of form that can be quest items, with their type codes: talking activator 22, armour 24, book 25, miscellaneous item 31, weapon 40, ammunition 41, character 42, creature 43, key 46, ingestible 47, weapon mod 103.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsQuestItem
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetQuestItem (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetQuestItem` marks a form of a kind outside this list and `GetFlagsLow` shows bit 10 set afterwards.

**Adding items with an owner**

### C18

- claim: `AddItemOwnership` is called on an actor or container and takes Item (object), Count (integer), Owner (a character or a faction) and Rank (integer). It adds the items as the game's own add function does and records the owner on them. It works in scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddItemOwnership
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The added items carry no owner when checked with `GetOwner` on a dropped copy.

### C19

- claim: `AddItemHealthPercentOwner` is called on an actor or container and takes Item, Count (integer), HealthPercent (float), Owner (a character or a faction) and Rank (integer). It adds the items at that condition and records the owner. For an item that cannot have a condition, such as money, it does nothing; `AddItemOwnership` is the function for those. It works in scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddItemHealthPercentOwner
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Called with a money item it adds the items.

### C20

- claim: Neither page says whether Rank applies only when the owner is a faction, which arguments are optional, or what scale HealthPercent uses.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddItemOwnership
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AddItemHealthPercentOwner (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page or observation settles the three points.

**Hotkeys**

### C21

- claim: `GetHotkeyItem` takes hotkey (integer, 1 to 8) and returns the base form of the item bound to that hotkey of the player. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHotkeyItem
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with 1 returns nothing while an item is bound to the first hotkey.

### C22

- claim: `SetHotkeyItem` takes WhichHotKey (integer) and Item and binds the item to that hotkey; the item must already be in the player's inventory. `ClearHotkey` takes WhichHotKey (integer) and removes the binding. Both return nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetHotkeyItem
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ClearHotkey (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `ClearHotkey 3`, `GetHotkeyItem 3` still returns an item.

**Tokens**

### C23

- claim: A token here is an item in an actor's inventory that carries two extra values: one number and one form. The token functions are called on the actor and name the token by its base form. `GetTokenValue` returns the number as a float; `GetTokenRef` returns the form. As a condition `GetTokenRef` is useless, because the editor offers no form to select for it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTokenValue
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetTokenRef (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetTokenValue` with 7 on an actor that holds the token, `GetTokenValue` returns another number.

### C24

- claim: `SetTokenValue` takes Token (base form) and NewValue (float). `SetTokenRef` takes Token and a form of any kind. `SetTokenValueAndRef` takes Token, the number and the form, in that order. All are called on the actor that holds the token and return nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetTokenValue
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetTokenRef (saved 2026-11-21), https://geckwiki.com/index.php?title=SetTokenValueAndRef (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetTokenValueAndRef` the two getters return other values than those written.

### C25

- claim: Since version 4.5.6 the compiler refuses a reference written directly as the form of `SetTokenRef`. A base form compiles, and so does a reference passed through a reference variable or inside a compiler-override block.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetTokenRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script with an editor id of a placed reference in that place compiles on version 4.5.6.

### C26

- claim: `GetPaired` is called on an actor and takes Token (base form) and Another (actor). It returns 1 when the two actors point at each other through the form values of that token in their inventories, else 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPaired
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With only one of the two tokens pointing at the other actor the call returns 1.

**Base objects and clones**

### C27

- claim: `GetBaseObject`, short form `gbo`, is called on a reference and returns its base form. For an actor spawned from a base form that takes its data from a levelled list, that is a form made at run time. `GetBaseForm`, short form `gbf`, returns for such a reference the base form that was placed in the cell.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseObject
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetBaseForm (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a levelled actor the two functions return the same form.

### C28

- claim: `TempCloneForm` takes ToClone (base form) and an optional flag indexToCallingScript, and returns a new base form that copies the given one. It comes from the Fallout 3 script extender. The copy's id normally lies in the range of forms made at run time. With the flag set, the id instead takes the load-order place of the plugin that owns the calling script and the first free number in it.
- tag: documented
- source: https://geckwiki.com/index.php?title=TempCloneForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Without the flag the clone's id carries the place of a plugin.

### C29

- claim: A cloned form is not written to the save, while a variable that held it is. After a load the variable therefore points at nothing valid, and the script has to make the clone again when it sees that the game was started or loaded.
- tag: documented
- source: https://geckwiki.com/index.php?title=TempCloneForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A clone made before a save is valid after that save is loaded.

### C30

- claim: `IsClonedForm`, short form `IsCloned`, takes an optional base form and may be called on a reference. It returns 1 when the form is owned by no plugin, that is when its id lies in the run-time range; clones are the main case. It also returns 1 for a clone that was given the calling plugin's place.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsClonedForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 0 for a clone made with indexToCallingScript set.

### C31

- claim: Compatibility note: the pages describe the run-time range by the one-byte load-order place 255 and an eight-digit id. Here the id is wide (ADR 0049) and place 255 stays the place of run-time forms; a script must test with `IsClonedForm`, not by the digits of the id.
- tag: documented
- source: https://geckwiki.com/index.php?title=TempCloneForm
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsClonedForm (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that only uses `IsClonedForm` gets a different answer here than in the original for the same clone.

### C32

- claim: `AddSpellNS` is called on a reference, takes a spell base form and adds it as the game's own function does, without the message on screen. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddSpellNS
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A message appears on screen after the call.

## Open questions

- Whether `SetCurrentHealth` clamps to the base form's health.
- Whether a hotkey binding made by script is stored in the save.
- What a token function does when the actor holds no item of the token's base form, or several.
- Whether a clone with the calling plugin's place can collide with a form a later version of that plugin adds.
- The opcodes of these functions. The reference pages state none.
