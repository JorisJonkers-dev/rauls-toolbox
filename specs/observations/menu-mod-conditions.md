---
id: menu-mod-conditions
spec: menus/menu-files
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-28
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

# Observation: where a piece that a list names goes, and when

## Question

At which end of its tile does a piece go that a list names, which of several tiles with one name gets it, in which order do the pieces of several lists go in, and when does each kind of condition hold?

## Hypothesis

C70 and C71 of [menu-files](../menus/menu-files.md): a piece goes to the end of the first tile with its name, the order of the list of mods decides, a word for a mod holds when that mod has its folder among the pieces of menus, and of the two signs between conditions the one for "and" binds more.

## Tried above

- rung 1: the page of the User Interface Organizer on Nexus Mods refuses automated readers and has to be saved by a person. It is on the list of pages in the [design page](../../docs/design/existing-mods.md).
- rung 2: request menu-mod-files gives the forms of the lists and of the conditions, and not what the organizer does with them. None of the lists has both signs in one line, brackets, or a word other than the three.

## Inputs

The unchanged New Vegas with xNVSE, the User Interface Organizer and one made-up mod with lists and pieces of our own: two pieces that set the same property of one tile, in lists whose names and whose mods stand in both orders; a tile name that is there twice; a condition for each kind, for each word with and without the folder, and one with both signs. Each piece shows one letter at its own place. A person opens the menu and writes down which letters are there and what the property is worth.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| case | id | none | The name of the made-up case |
| letters_seen | id | none | The letters that are on the screen |
| value | float | none | What the property is worth that both pieces set |

## Expected

What C70 and C71 say.

## Proved wrong by

A letter that is there and should not be, or the other way round, or the value of the other piece.
