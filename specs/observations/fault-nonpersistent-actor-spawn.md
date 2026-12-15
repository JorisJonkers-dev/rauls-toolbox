---
id: fault-nonpersistent-actor-spawn
spec: original-faults/unofficial-patch-nvse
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

# Observation: whether non-persistent actors appear only on every other load of their cell

## Question

Is a non-persistent actor of the original present on the first load of its cell, absent on the second and present on the third?

## Hypothesis

Over six loads of one cell in one session, a living non-persistent actor placed in it is present on loads 1, 3 and 5 and absent on loads 2, 4 and 6.

## Tried above

- rung 1: the page of Unofficial Patch NVSE Plus states the pattern and names the key that switches its fix; it gives no steps and no conditions.

## Inputs

The unmodified original with the script extender and the capture plugin. A test plugin with one interior cell that holds three non-persistent actors of a harmless base and one persistent one as a control, and a door to a second cell. Enter the cell, count the actors that exist and are enabled, leave through the door, wait ten game minutes, enter again; six entries. Repeat the whole run with a wait of four game days between entries.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| load_index | count | loads | Which entry into the cell, from 1 |
| nonpersistent_present | count | actors | How many of the three non-persistent actors exist and are enabled |
| persistent_present | bool | none | Whether the control actor is present |
| wait_between | enum | none | Ten game minutes or four game days |

## Expected

Three present on odd entries and none on even entries; the control always present.

## Proved wrong by

Three present on every entry, or an absence pattern that does not alternate.

## Result

Not run yet.
