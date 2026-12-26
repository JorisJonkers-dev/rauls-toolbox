---
id: nif-surface-node-property
spec: nif/surfaces
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-26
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

# Observation: properties of a node

## Question

Do meshes of the games have properties on a node, and do the shapes below have their own of the same kind?

## Hypothesis

There are such nodes, and the shapes below them that lack the kind are few.

## Tried above

- rung 1: the description says of the property for the colours of the vertices that the root of a file names it, and nothing of the others (spec C2).

## Inputs

Read every mesh of each game as data. For each property that a node names, write down its kind, and go through the shapes below that node: how many name a property of that kind themselves, and how many do not. Each kind is counted by itself, and a shape counts once for a kind, also when several nodes above it name one.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| root | enum | none | Which of the two games the files are from |
| kind | enum | none | The kind of the property, by the names of the spec; one row for each |
| nodes | count | nodes | Nodes with a property of that kind |
| shapes_with | count | shapes | Shapes below them that have their own |
| shapes_without | count | shapes | Shapes below them that have none |

## Expected

In each root at least one row, and in every row `shapes_without` is at most a tenth of `shapes_with`.

## Proved wrong by

A root without any row, so that the question does not come up, or a row with more than a tenth: then those shapes need a look at the running game.

## Result

Not run yet.
