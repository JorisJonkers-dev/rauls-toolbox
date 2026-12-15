---
topic: xnvse-inventory-refs
system: script
status: draft
---

# xNVSE script functions: inventory references and container contents

## Scope

The temporary references that stand for a stack of items inside a container, how a script gets one, how long it lasts and what may be done with it, the functions that copy, remove and test them, and the older functions that read a container by position or read and set an item's weight. The count of a stack (GetRefCount, SetRefCount) is in xnvse-ui.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Inventory Reference | https://geckwiki.com/index.php?title=Inventory_Reference | 2026-11-21 |
| GECK Wiki, CopyIR | https://geckwiki.com/index.php?title=CopyIR | 2026-11-21 |
| GECK Wiki, CopyIRAlt | https://geckwiki.com/index.php?title=CopyIRAlt | 2026-11-21 |
| GECK Wiki, CreateTempRef | https://geckwiki.com/index.php?title=CreateTempRef | 2026-11-21 |
| GECK Wiki, GetFirstRefForItem | https://geckwiki.com/index.php?title=GetFirstRefForItem | 2026-11-21 |
| GECK Wiki, GetInvRefsForItem | https://geckwiki.com/index.php?title=GetInvRefsForItem | 2026-11-21 |
| GECK Wiki, GetNextRefForItem | https://geckwiki.com/index.php?title=GetNextRefForItem | 2026-11-21 |
| GECK Wiki, GetSoldItemInvRef | https://geckwiki.com/index.php?title=GetSoldItemInvRef | 2026-11-21 |
| GECK Wiki, IsEquipped | https://geckwiki.com/index.php?title=IsEquipped | 2026-11-21 |
| GECK Wiki, IsInventoryRef | https://geckwiki.com/index.php?title=IsInventoryRef | 2026-11-21 |
| GECK Wiki, RemoveMeIR | https://geckwiki.com/index.php?title=RemoveMeIR | 2026-11-21 |
| GECK Wiki, GetEquippedCurrentHealth | https://geckwiki.com/index.php?title=GetEquippedCurrentHealth | 2026-11-21 |
| GECK Wiki, GetInventoryObject | https://geckwiki.com/index.php?title=GetInventoryObject | 2026-11-21 |
| GECK Wiki, GetNumItems | https://geckwiki.com/index.php?title=GetNumItems | 2026-11-21 |
| GECK Wiki, GetWeight | https://geckwiki.com/index.php?title=GetWeight | 2026-11-21 |
| GECK Wiki, SetWeight | https://geckwiki.com/index.php?title=SetWeight | 2026-11-21 |

## Claims

**The model**

### C1

- claim: Items inside an actor's or a container's inventory are not references in the game. The extender makes a temporary reference for a stack of one or more such items, so that functions made for references can act on them.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inventory_Reference
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A reference function called on an inventory reference has no effect on the item in the container.

### C2

- claim: An inventory reference is valid for one frame only. A script must not keep one in a variable and use it on a later frame.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inventory_Reference
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CreateTempRef (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An inventory reference stored on one frame still reaches its stack on the next frame.

### C3

- claim: A script gets an inventory reference in three ways: by walking a container with the extender's loop over a reference, from `GetInvRefsForItem` and its relatives, or by making one with `CreateTempRef`.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inventory_Reference
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A loop over a container yields base forms.

### C4

- claim: In the loop, each pass gives one stack of identical items. Items are identical when health, ownership and the other extra values agree; items that differ in any of them come as separate stacks.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inventory_Reference
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two items of one base form with different health come in one stack.

### C5

- claim: The order of stacks is not fixed, except that stacks of one base form follow each other. The stacks need not agree with what the inventory menu shows.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inventory_Reference
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Stacks of one base form are separated by a stack of another.

### C6

- claim: When the loop moves on, the reference of the previous pass stops being valid; when the loop ends, the last one stops being valid and the loop variable becomes empty.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inventory_Reference
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the loop the loop variable still holds the last stack.

### C7

- claim: Inside such a loop the container's contents must not be changed with the game's add, remove, equip, unequip or remove-all commands on the container. Equipping or unequipping the current reference itself with the extender's two commands for that is allowed.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inventory_Reference
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Removing items from the container inside the loop leaves the remaining passes correct in the original.

### C8

- claim: The page tells authors not to change the count of an inventory reference with `SetRefCount`.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inventory_Reference
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page allows SetRefCount on an inventory reference without reservation.

### C9

- claim: With JIP LN NVSE, a container can also be walked through an array of item references returned by that plugin's function `GetAllItemRefs`, which takes optional filters.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inventory_Reference
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: GetAllItemRefs returns base forms.

**Getting, copying and removing**

### C10

- claim: `GetInvRefsForItem` is called on a container reference, takes a base form, and returns an array of inventory references, one per stack of that base form in the container.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInvRefsForItem
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C11

- claim: `GetFirstRefForItem` is called on a container reference, takes a base form, and returns the first inventory reference of that list.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFirstRefForItem
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C12

- claim: `GetNextRefForItem` is called on a container reference, takes the same base form, and returns the next inventory reference of the list started by `GetFirstRefForItem`. It has to be called on the same frame.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNextRefForItem
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C13

- claim: The page's usage ends the walk when the returned reference is empty.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNextRefForItem
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the last stack GetNextRefForItem returns the first stack again.

### C14

- claim: `CreateTempRef` takes a form and returns an inventory reference to it that is in no container and not in the world, valid for one frame. Its use is to build a stack that is then put into a container with `CopyIR`.
- tag: documented
- source: https://geckwiki.com/index.php?title=CreateTempRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C15

- claim: `CopyIR` is called on an inventory reference, takes a container reference, and puts a copy of the stack into that container. It returns 1 on success.
- tag: documented
- source: https://geckwiki.com/index.php?title=CopyIR
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C16

- claim: The reference a copy is made from need not be in a container and stays valid after the call. The copy is not equipped even when the original is.
- tag: documented
- source: https://geckwiki.com/index.php?title=CopyIR
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CopyIRAlt (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The copy of an equipped item is equipped in the target container.

### C17

- claim: `CopyIRAlt` is called on an inventory reference, takes a container reference, copies as `CopyIR` does, and returns the inventory reference of the copy. It exists since version 6.3.3.
- tag: documented
- source: https://geckwiki.com/index.php?title=CopyIRAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C18

- claim: `RemoveMeIR` is called on an inventory reference and takes an optional container reference. It takes the stack out of its container and, when a container is given, moves it there, like the game's own command for an item removing itself.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveMeIR
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C19

- claim: After `RemoveMeIR` the inventory reference is no longer valid, at once.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveMeIR
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Inventory_Reference (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The reference can still be used on the same frame after RemoveMeIR.

### C20

- claim: `GetSoldItemInvRef` takes nothing and returns the inventory reference of the item being sold, inside a handler of the extender's sell event. It does not work inside the game's own script block for selling. It exists since version 6.2.8.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSoldItemInvRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Inside the game's own sell block the function returns the sold item.

**Tests**

### C21

- claim: `IsInventoryRef` is called on a reference and returns 1 when it is an inventory reference, else 0. It exists since version 6.3.0.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsInventoryRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C22

- claim: `IsEquipped` is called on an item reference and returns 1 when the item is equipped by the one who holds it.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsEquipped
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C23

- claim: Since version 4.5.7 of the extender `IsEquipped` has to be called on an inventory reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsEquipped
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: IsEquipped called on a reference lying in the world returns 1.

**Containers by position, and weight**

### C24

- claim: `GetNumItems` (also `GetNumObjects`) is called on a container reference and returns as an integer how many different items it holds. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumItems
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C25

- claim: `GetInventoryObject` (also `GetNthObject`) is called on a container reference, takes index (integer, from 0), and returns the base form of the item at that position.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInventoryObject
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C26

- claim: For these two functions all items of one base form count as one entry, whatever their condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInventoryObject
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A container with two pistols of one base form and different health reports two entries.

### C27

- claim: Removing items while walking by position shifts the positions of later entries; the page's pattern walks from the highest position down.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInventoryObject
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Positions of later entries stay the same after an earlier entry is removed.

### C28

- claim: `GetEquippedCurrentHealth` (also `GetEqCurHealth`) is called on an actor reference, takes equipmentSlotID (integer), and returns as a float the current health of the item in that slot. The value is the health itself, not a share of the maximum.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedCurrentHealth
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function returns a value between 0 and 1 for a worn item.

### C29

- claim: Equipment slots are numbered 0 head, 1 hair, 2 upper body, 3 left hand, 4 right hand, 5 weapon, 6 Pip-Boy, 7 backpack, 8 necklace, 9 headband, 10 hat, 11 eyeglasses, 12 nose ring, 13 earrings, 14 mask, 15 choker, 16 mouth object, 17 to 19 three body add-on slots.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedCurrentHealth
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Slot 5 is not the weapon slot.

### C30

- claim: `GetWeight` takes an optional base form, or is called on a reference whose base form is then used, and returns the base weight as a float. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C31

- claim: `SetWeight` takes a float and an optional base form, or is called on a reference whose base form is then used, and sets the base weight.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: SetWeight on a reference changes only that one reference's weight.

### C32

- claim: In the original game a weapon mod item that is given a weight crashes when it is placed in the world or taken out of the inventory. The page names lStewieAl's Tweaks as a cure.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon mod item with a weight can be dropped in the unmodified original without a crash.

**Compatibility notes**

### C33

- claim: The page's sample output shows inventory references with ids that begin with FF, the block of ids the original program uses for forms made at run time. That is a 32-bit convention of the original. Here ids are 64 bits wide (ADR 0049); an inventory reference still has to print and compare as a run-time form, and scripts that test the top byte for FF are a case to look for.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInvRefsForItem
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The original gives inventory references ids outside the FF block.

## Open questions

- What a function returns when it is called on an inventory reference that is no longer valid, and whether the original detects that at all.
- Whether a change made through an inventory reference (health, ownership) splits its stack at once or when the frame ends.
- Whether SetRefCount on an inventory reference is safe: the Inventory Reference page forbids it, while the SetRefCount page only says it must not be used that way before version 6.2.6.
- Whether a weight set with SetWeight is kept in the save or lasts for the session only.
- The opcodes of these functions. The reference pages state none.
