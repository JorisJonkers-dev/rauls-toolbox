---
id: plugin-form-id-several-masters
spec: esm/form-ids
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-24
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

# Observation: which master the top byte of a form id names in a plugin with several masters

## Question

In a plugin with two or more masters, does each top byte below the number of masters name the master at that position of the list, and does 00 name the first master only?

## Hypothesis

The top byte is the position in the master list, counted from 0. An id with the top byte 00 names a record of the first master, never one that only a later master defines.

## Tried above

- rung 1: the question 10.4.11 of the xEdit manual (specs/esm/form-ids.md C20) gives this reading for a tool, and the header page of the Oblivion wiki agrees. One sentence of the Oblivion page on form ids can be read as 00 for any master. No page says what is found in plugins of New Vegas.
- rung 2: observation:plugin-form-id-top-byte counted every plugin of the game roots; each has 0 or 1 master, so the two readings give the same answer there.

## Inputs

Plugins of the owner's own mod setup for New Vegas that name two or more masters, with every master present. At least three plugins with two masters and one with three or more. Read them as data with the project's plugin reader; write down no plugin name and no content.

For each record id and each reference id with a top byte below the number of masters:

1. Take the object index (the low three bytes).
2. Look the object index up in every master of the plugin, among the records that this master defines itself.
3. Note whether the master at the position of the top byte defines it, and whether another master does.

Count the ids with the top byte 00 apart from the others. Leave out object indexes below 0x1000, which name default objects of the engine. An id whose object index is defined by exactly one master decides between the two readings; count those apart too.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| plugins_read | count | plugins | Plugins with two or more masters |
| master_count | count | masters | Number of masters, per plugin |
| ids_by_top_byte | count | ids | Ids per top byte below the master count |
| named_by_position | count | ids | Ids whose object index the master at that position defines, per top byte |
| named_only_by_other | count | ids | Ids whose object index only a master at another position defines, per top byte |
| zero_named_only_by_other | count | ids | The same, for the top byte 00 |

## Expected

`named_by_position` is close to the number of ids for every top byte. `named_only_by_other` is 0 or a few single records, and `zero_named_only_by_other` is not larger in share than for the other top bytes.

## Proved wrong by

More than one in a hundred ids of any one top byte that only a master at another position defines, or a plugin in which another order than that of the master list resolves more ids.

## Result

Not run yet.
