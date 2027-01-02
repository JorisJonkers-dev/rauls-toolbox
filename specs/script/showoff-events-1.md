---
topic: showoff-events-1
system: script
status: draft
---

# ShowOff xNVSE event handlers: inventory, activation and item events

## Scope

The event handlers of the ShowOff plugin that concern items, inventories and activation: when an item is added, when something is activated, when an inventory item is used or dropped, when a book is read, when a sell price is calculated and when the lockpick menu closes. The combat, projectile, quest and interface events are in showoff-events-2. How handlers are registered, filtered and prioritised is in xnvse-events-1; this file states only what each ShowOff event passes and what a handler may change.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, ShowOff:OnAdd | https://geckwiki.com/index.php?title=ShowOff:OnAdd&oldid=33264 | 2026-11-21 |
| GECK Wiki, ShowOff:OnPreActivate | https://geckwiki.com/index.php?title=ShowOff:OnPreActivate&oldid=32796 | 2026-11-21 |
| GECK Wiki, ShowOff:OnPreActivateInventoryItem | https://geckwiki.com/index.php?title=ShowOff:OnPreActivateInventoryItem&oldid=32402 | 2026-11-21 |
| GECK Wiki, ShowOff:OnPreDropInventoryItem | https://geckwiki.com/index.php?title=ShowOff:OnPreDropInventoryItem&oldid=33467 | 2026-11-21 |
| GECK Wiki, ShowOff:OnReadBook | https://geckwiki.com/index.php?title=ShowOff:OnReadBook&oldid=33103 | 2026-11-21 |
| GECK Wiki, ShowOff:OnCalculateSellPrice | https://geckwiki.com/index.php?title=ShowOff:OnCalculateSellPrice&oldid=37380 | 2026-11-21 |
| GECK Wiki, ShowOff:OnLockpickMenuClose | https://geckwiki.com/index.php?title=ShowOff:OnLockpickMenuClose&oldid=32430 | 2026-11-21 |

## Claims

**What the events share**

### C1

- claim: Each event named in this file takes a handler registered through `SetEventHandler` or `SetEventHandlerAlt`, under a name that starts with `ShowOff:`. The handler is a user-defined function and the event's values arrive as its arguments, in the order given below. Which reference the handler is called on differs per event; the pages that name one say so below, and the page of `ShowOff:OnCalculateSellPrice` names none.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnAdd&oldid=33264
- method: read; page saved 2026-11-21; the same registration instruction stands on every page of this file
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler registered under one of these names is never invoked when its event occurs.

### C2

- claim: Several pages note that a handler registered through `SetEventHandlerAlt` is dropped when a save is loaded, so a mod must register it again after each load. The pages do not say whether a handler registered through `SetEventHandler` is also dropped.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnPreActivate&oldid=32796
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ShowOff:OnPreActivateInventoryItem&oldid=32402 (saved 2026-11-21), https://geckwiki.com/index.php?title=ShowOff:OnPreDropInventoryItem&oldid=33467 (saved 2026-11-21), https://geckwiki.com/index.php?title=ShowOff:OnLockpickMenuClose&oldid=32430 (saved 2026-11-21)
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler set with SetEventHandlerAlt still runs after a load without being registered again.

### C3

- claim: Three events of this file can stop the action they announce: `ShowOff:OnPreActivate`, `ShowOff:OnPreActivateInventoryItem` and `ShowOff:OnPreDropInventoryItem`. The handler communicates its decision through `SetFunctionValue`: zero stops the action, any other number or no call at all allows it, and a single handler returning zero suffices even when others are registered. Each of the three passes a flag among its arguments that reports whether an earlier handler has already stopped the action; the page of `ShowOff:OnPreActivate` says this flag reflects handlers called earlier on the same frame, and the other two pages say only that an earlier handler ran just before.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnPreActivate&oldid=32796
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ShowOff:OnPreActivateInventoryItem&oldid=32402 (saved 2026-11-21), https://geckwiki.com/index.php?title=ShowOff:OnPreDropInventoryItem&oldid=33467 (saved 2026-11-21)
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler returning zero fails to stop the action, or two handlers must both return zero to stop it.

**Items added and removed**

### C4

- claim: `ShowOff:OnAdd` (plugin version 1.60) fires when an item enters any reference's inventory, whether through an AddItem-style call, a transfer between containers, or a pickup in the world. It fires a moment after the game's own OnAdd block — less than one frame later — and while the item is still being moved. The reference the handler is called on is the world item that was picked up, or nothing when the item came from a container or a function call. Two arguments are passed: first the base form of the item, then the reference that receives it. The page's example also uses the companion function `GetAddedItemRefShowOff`, which gives the reference of the added item itself — a world reference or an inventory reference — and from which the count of items is read with `GetRefCount`; `IsInventoryRef` tells the two kinds apart.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnAdd&oldid=33264
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler is invoked only after the item has fully arrived, or the reference it is called on is the receiving container rather than the picked-up world item.

### C5

- claim: `ShowOff:OnPreDropInventoryItem` (plugin version 1.50) fires just before the player drops an item from the inventory by hand; script functions of the Drop family do not trigger it. The handler is always called on the player. Three arguments arrive: the item's base form, an inventory reference for that item, and a flag that is 1 while no preceding handler has stopped the drop. Returning zero through `SetFunctionValue` stops the drop.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnPreDropInventoryItem&oldid=33467
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A Drop-style script call triggers the event, or the handler is called on something other than the player.

**Activation**

### C6

- claim: `ShowOff:OnPreActivate` (plugin version 1.50) fires immediately before any actor activates an object in the world; a script call to the Activate function does not trigger it. Its place in the order is after the OnActivate event but before the OnActivate block. The handler is called on the object being activated; the page advises `GetSelfAlt` over `GetSelf` because the latter yields a null form when the object is non-persistent clutter. Two arguments arrive: first the actor who activates, then a flag that is 1 while no earlier handler on the same frame has stopped the activation. Returning zero through `SetFunctionValue` stops it.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnPreActivate&oldid=32796
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script call to Activate triggers the event, or the handler is called on the activator rather than the object.

### C7

- claim: `ShowOff:OnPreActivateInventoryItem` (plugin version 1.50) fires before the player uses an item from the inventory, where using means equipping, unequipping or ingesting it, and where a hotkey press counts as well. The handler is always called on the player. Four arguments arrive: the item's base form, an inventory reference for it, a flag that is 1 while no preceding handler has stopped the use, and the hotkey number when a hotkey was pressed, else 0. Returning zero through `SetFunctionValue` stops the use.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnPreActivateInventoryItem&oldid=32402
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The hotkey number arrives first, or the handler is called on the item rather than the player.

### C8

- claim: `ShowOff:OnReadBook` (plugin version 1.60) fires once a book has been read but before the interface message about it is queued. The handler is always called on the player. One argument arrives: the base form of the book.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnReadBook&oldid=33103
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The event fires before the book is read, or the argument is a book reference rather than its base form.

**Selling and lockpicking**

### C9

- claim: `ShowOff:OnCalculateSellPrice` (plugin version 1.50) exists under three names: `ShowOff:OnCalculateSellPrice:*`, `ShowOff:OnCalculateSellPrice:+` and `ShowOff:OnCalculateSellPrice:-`. The number a handler sets with `SetFunctionValue` is applied to the price according to the name: `*` multiplies, `+` adds, `-` subtracts. The `*` dispatch goes out first, so multipliers are applied before addends and subtrahends, and the final figure is capped at the item's base price. Two arguments arrive: the item's base form and an inventory reference. The page names no reference the handler is called on.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnCalculateSellPrice&oldid=37380
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The `+` dispatch goes out before the `*` dispatch, or the final figure can exceed the base price.

### C10

- claim: `ShowOff:OnLockpickMenuClose` (plugin version 1.50) fires when the lockpick menu closes. The handler is called on the reference being picked. One argument arrives, an integer that gives the reason: 0 the lock opened, 1 the player failed to force it, 2 the player ran out of lockpicks while forcing (possible only with the ForceLockUsesBobbyPins option of lStewieAl's Tweaks), 3 the player left on purpose.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnLockpickMenuClose&oldid=32430
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The argument is the lockpick reference instead of a reason code, or reason 2 occurs without the Tweaks option.

## Open questions

- How `ShowOff:OnAdd` announces several items added together, once per item or once with a count; the page reads the count from `GetAddedItemRefShowOff` with `GetRefCount` and dispatches only the item's base form and the new owner, so the count itself is not among the arguments.
- Whether the cap on the sell price result of `ShowOff:OnCalculateSellPrice` applies before or after all handlers have run.
- The exact frame timing of `ShowOff:OnAdd` relative to the game's own OnAdd block; the page says only that the gap is less than one frame.
- The opcodes of these events. The reference pages state none.
