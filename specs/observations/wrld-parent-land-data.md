---
id: wrld-parent-land-data
spec: records/cell-world-land
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-25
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

# Observation: what a child worldspace takes from its parent with the land data bit

## Question

Has a worldspace whose PNAM has the bit 0x01 land of its own in its cells, and default heights of its own?

## Hypothesis

It has no land of its own where it takes it from the parent: it has cells without LAND records.

## Tried above

- rung 1: the page on the record (https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html) names the bit and does not say what it covers.

## Inputs

Read WNAM, PNAM and DNAM of every WRLD record of the New Vegas root as data, and count the LAND records in the cells of each. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| children | count | records | Worldspaces with a parent and the bit |
| with_land | count | records | Of those, with at least one LAND record of their own |
| land_records | count | records | LAND records in them |
| same_dnam | count | records | Of the children, with the DNAM of their parent |
| without_dnam | count | records | Of the children, without DNAM |

## Expected

`with_land` is 0.

## Proved wrong by

A child with the bit that has LAND records of its own: then its own land and that of the parent both exist, and a request for the running game has to say which is drawn.

## Result

Not run yet.
