---
id: fault-removeallitems-unequip
spec: original-faults/engine-bugs-open
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-14
game: none
oracle-class: none
provisional: no
extender: none
language: none
mods: none
scenario: none
capture: none
runs: 0
reproduced-by: none
---

# Observation: whether RemoveAllItems skips the unequip blocks of worn items

## Question

Does the original run an item's unequip script block, and remove the effects the item applied, when RemoveAllItems or RemoveAllTypedItems takes a worn item away?

## Hypothesis

Neither command runs the unequip block, and an actor value changed by the item's equip block stays changed after the item is gone.

## Tried above

- rung 1: the GECK Wiki engine bug list states it in two entries, without steps.

## Inputs

The unmodified original with the script extender and the capture plugin. A test plugin with one armour whose object script raises a global by 1 in its equip block and a second global by 1 in its unequip block, and whose enchantment adds 10 to one actor value. Equip it on the player; read both globals and the actor value. Call RemoveAllItems on the player; read them again. Repeat with RemoveAllTypedItems for the armour type, and as a control with an ordinary unequip.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| equip_count | int | none | The global raised by the equip block |
| unequip_count | int | none | The global raised by the unequip block |
| actor_value | float | points | The actor value the enchantment changes |
| removal | enum | none | RemoveAllItems, RemoveAllTypedItems or ordinary unequip |

## Expected

After either command the unequip global is unchanged and the actor value is still 10 above its base; after an ordinary unequip the global is 1 higher and the value is back at its base.

## Proved wrong by

The unequip global rising, or the actor value returning to its base, after either command.

## Result

Not run yet.
