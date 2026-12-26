---
id: lip-length-and-duration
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

# Observation: how the length of a file of lips follows the length of its voice

## Question

How many bytes does a `.lip` file have for each second of the `.ogg` file of the same name, and how many for no time at all?

## Hypothesis

The lengths lie on a straight line, and the largest distance from it is that of one record.

## Tried above

- rung 1: no page says what is in these files (see the research page).

## Inputs

Run `cargo xtask game-data -- -E 'test(game_data_observed_lips)'` on a machine that has the game, with the variables that [the page of the lane](../../docs/features/game-data-lane.md) names. The test reads the files as data and prints counts under fixed words: no name of a file and none of its bytes. It takes up to 2,000 files of lips from each archive. The length of a voice is the place of its last page divided by the rate in its first, as the descriptions of Ogg (RFC 3533) and Vorbis say. The pages are gone through from the first one on, and a voice in which one is not where the page before it ends has no length. The line is the one with the least squares.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| `lip.files` | count | files | Files of lips that were read |
| `lip.with_a_voice` | count | files | Of these, files with a voice of known length |
| `ogg.length.<known or not_known>` | count | files | Voices beside a file of lips by whether their length is known |
| `archive.refused.<why>`, `<lip or ogg>.not_extracted.<why>` | count | files | Archives that could not be opened, and files that could not be taken out of one, by reason. The test fails then |
| `lip.length_mod_4.<n>` | count | files | Files by the rest of their length divided by 4 |
| `lip.line.bytes_at_no_time` | int | bytes | Where the line starts |
| `lip.line.bytes_for_a_second` | int | bytes | How steep it is |
| `lip.line.within_<n>_bytes` | count | files | Files that near to the line |
| `lip.word_at_<place>.<what>` | count | files | Files whose word at that place is the same as in the first file, is below 256, is the length or up to 32 less, or is near the length of the voice in milliseconds |

## Expected

Most files lie within 255 bytes of the line, and one of the first words is the length or the time.

## Proved wrong by

Files of one length for voices of very different lengths, or no line. Then the records are packed, or only changes are stored.

## Result

Not run yet.
