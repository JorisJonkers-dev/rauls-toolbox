---
id: cell-expiry-start
spec: world/time-and-cell-reset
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

# Observation: from which moment a cell expires

## Question

Do the 72 hours run from the moment at which the player enters a cell or from the moment at which he leaves it, and are exactly 72 hours enough?

## Hypothesis

From the moment of leaving, in whole hours, and 72 whole hours are enough.

## Tried above

- rung 1: the page of OnReset says three days after the last entry; the page of IsCellExpired says after the last visit; the page of IsCellExpiredEx says that the stored moment of leaving is compared.

## Inputs

The original game with xNVSE and JIP LN, a new game, and a plugin of this project's own. One interior cell with a container that respawns and holds one item, next to an exterior cell far enough away. Enter the cell, take the item, wait 71 hours inside with the wait menu, leave, move to the far cell and wait 2 hours. Read IsCellExpired, enter and look for the item. Then leave the cell at a quarter to the hour and go to the far cell. Wait 71 hours with the menu and read. Then stand still until the clock has passed the next full hour, which takes less than a minute, and read again. Then wait 1 hour, read again, and enter.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| case | order | none | Number of the step |
| hours_since_enter | float | h | Game hours since the cell was last entered |
| hours_since_leave | float | h | Game hours since the cell was last left |
| expired | int | none | What IsCellExpired returned |
| item_back | bool | none | Whether the item was in the container |

## Expected

Not expired 2 hours after leaving, though 73 hours after entering. Not expired after 71 hours outside. Expired once the full hour has passed, at about 71.3 hours, because whole hours are counted. Expired after 72.

## Proved wrong by

The item is back after a stay of 71 hours and 2 hours outside: the time runs from the entry. Or not expired at 71.3 hours: exact time is counted and not whole hours.

## Result

Not run yet.
