---
id: mcm-ini-number-format
spec: mcm/ini-storage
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

# Observation: how SetModINISetting writes a number and what GetModINISetting reads back

## Question

In what text form does the original plugin store a number, and what does a read return for a missing file, a missing key, and a key that holds text?

## Hypothesis

A number is written as decimal text with exactly four digits after the decimal point, and a read of anything missing or not numeric returns 0.

## Tried above

- rung 1: the author's guide shows one sample file with one value; the two GECK Wiki pages say only that 0 is returned when the file or key is missing.

## Inputs

The original game with the script extender and version 1.5 of the mod. From the console, write the values 2, 0.5, -3.25, 1234567.125 and 0.00004 to five keys of a new file name with SetModINI, then read each back with GetModINI. Read one key that does not exist and one file that does not exist. Then look at the file's digits per value in the Config folder (the digits only, compared with the written numbers).

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| decimals_written | count | digits | Digits after the decimal point in the stored text, per value |
| value_read_back | float | none | What GetModINI returns for each key |
| missing_key_result | float | none | The result for a key that does not exist |
| missing_file_result | float | none | The result for a file that does not exist |
| file_created_by_read | bool | none | Whether a read of a missing file created it |

## Expected

Four digits after the point for every value; each value read back rounded to four decimals; 0 for both missing cases; no file created by a read.

## Proved wrong by

A stored value with another number of decimals, a read that returns a value that was never written, or a read that creates a file.

## Result

Not run yet.
