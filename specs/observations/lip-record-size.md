---
id: lip-record-size
spec: lips/lip-files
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

# Observation: the size of a record in a file of lips

## Question

At which distance are the bytes of a `.lip` file most like themselves?

## Hypothesis

At one distance in all files, a multiple of 4.

## Tried above

- rung 1: no page says what is in these files (see the research page).

## Inputs

Run `cargo xtask game-data -- -E 'test(game_data_observed_lips)'` on a machine that has the game, with the variables that [the page of the lane](../../docs/features/game-data-lane.md) names. The test reads the files as data and prints counts under fixed words: no name of a file and none of its bytes. For each file and each distance from 1 to 132 bytes it counts, in the first 4,096 bytes, how many bytes are the same as the one that far on. Pairs of zeros do not count, and a distance with fewer than 64 other pairs is left out. The share of each distance is in whole per cent. A file has a size when the best share is at least 10 points above the mean of all shares, such as 25 above a mean of 15. The size is then the smallest distance whose share is at most 3 points below the best one, because two records are almost as much like the next two as one is like the next.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| `lip.stride.<bytes>` | count | files | Files by the size that this rule gives |
| `lip.stride.none` | count | files | Files without one |

## Expected

One distance has nearly all files.

## Proved wrong by

Most files have none, or the sizes differ. Then the bytes are packed.

## Result

Not run yet.
