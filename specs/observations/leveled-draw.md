---
id: leveled-draw
spec: inventory/leveled-lists
rung: 3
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

# Observation: how a leveled list of items is drawn

## Question

How does a list choose among its entries, when does it give nothing, and what do its three marks do?

## Hypothesis

One draw among the entries of the highest level that fits, or among all that fit with the mark 1, with equal chance. With the mark 1 an entry that lies further below the level than the setting is left out; without it the distance does not matter. The chance of nothing is tested once for each draw and once for each list inside. With the mark 2 each item of the count is a draw of its own. With the mark 4 every entry is given.

## Tried above

- rung 1: read the pages on the functions of leveled lists and the description of the record. They give the names of the marks. The page Leveled Item is not saved.

## Inputs

The original game with xNVSE and JIP LN, a new game, and a plugin of this project's own. All items are misc items that exist nowhere else. The player has the level 10. Read iLevItemLevelDifferenceMax and write it down; then set it to 100, so that it does not hide an entry. Lists: (1) four entries of level 1, 5, 5 and 9; (2) the same with the mark 1; (3) two entries of level 1, where one stands twice; (4) one entry and a chance of 50, inside a list with a chance of 50; (5) two entries of level 1, asked for 10 at once; (6) the same with the mark 2; (7) entries of level 1 and 20 with counts of 2 and 3 and the mark 4; (8) the mark 4 and a chance of 50; (9) one entry of level 20; (10) one entry with a count of 3 that is a list with a chance of 50; (11) one entry of level 1. Last, repeat the lists 2 and 11 with the setting at 5. A script adds each list 1000 times to an empty container (the lists 5 and 6: 200 times with a count of 10), counts each item after each time, and empties the container.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| level_difference | int | none | iLevItemLevelDifferenceMax, first as the game comes and then as set |
| list | enum | none | Number of the list |
| item | enum | none | Number of the entry in the list |
| times | count | none | In how many of the runs the item was given at all |
| total | count | none | How many of the item were given in all runs |
| nothing | count | none | In how many runs nothing was given |
| kinds_max | count | none | The largest number of different items in one run |

## Expected

List 1 gives the entry of 9 every time. List 2 gives each entry in a quarter of the runs. List 3 gives two to one. List 4 gives nothing in three quarters. List 5 gives one kind in each run, list 6 both. List 7 gives 2 and 3 each time. List 8 gives nothing in half of the runs. List 9 gives nothing. List 10 gives 0 to 3 items, and nothing in an eighth of the runs. List 11 gives its entry every time. With the setting at 5 list 2 gives the entries of 5 and 9 alone, and list 11 still gives its entry.

## Proved wrong by

A share that is off by more than 5 percent of the runs, an item of level 20 from list 9, or an entry of level 1 from list 2 with the setting at 5. If list 11 gives nothing with the setting at 5, the limit holds without the mark as well.

## Result

Not run yet.
