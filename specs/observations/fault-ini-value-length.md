---
id: fault-ini-value-length
spec: original-faults/crash-guard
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

# Observation: whether the original reads an INI value longer than 255 characters

## Question

Does the unmodified original read the whole value of sArchiveList when that value is longer than 255 characters?

## Hypothesis

Only the first 255 characters of the value are used: an archive whose name lies wholly beyond the 255th character is not loaded.

## Tried above

- rung 1: the page of New Vegas Anti Crash states the limit of 255 characters and that the plugin raises it; it gives no steps and no measurement.

## Inputs

The unmodified original with the script extender and the capture plugin. Synthetic archives made by the testkit, each holding one synthetic file that no other archive holds, with names long enough that the value of sArchiveList is 200, 250, 260 and 300 characters long in four runs; in each run the last archive's name starts after the 255th character where the value is long enough. Start the game to the main menu and ask through the capture plugin, for each archive, whether its file is found.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| value_length | count | characters | Length of the value of sArchiveList |
| archives_named | count | archives | Archives named in the value |
| archives_found | count | archives | Archives whose file the game finds |
| last_archive_found | bool | none | Whether the file of the last archive is found |

## Expected

Every archive found at 200 and 250 characters; the last archive not found at 260 and 300.

## Proved wrong by

The file of the last archive found at 300 characters.

## Result

Not run yet.
