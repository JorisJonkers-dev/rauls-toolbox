---
id: plugin-record-compression
spec: inflate/zlib-streams
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-14
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: lane-report-game-data-observed
runs: 2
reproduced-by: none
---

# Observation: the compressed records of the plugins and the streams that hold them

## Question

Does every compressed record of the plugins hold an inflated size and a zlib stream that inflates to exactly that size, which header bytes do the streams have, and does the Adler-32 at the end always match?

## Hypothesis

Every compressed record inflates to its stated size, and at least one record has an Adler-32 that does not match the output while the data ends cleanly.

## Tried above

- rung 1: the zlib page (specs/inflate/zlib-streams.md) documents the stream format; C6 to C8 about the game's own files are hypotheses.

## Inputs

For every record with flag 0x00040000, take the 32-bit size and the stream, inflate with the crate's reader that reports the trailer, and count the outcomes. The lane test is `game_data_observed_compressed_records_inflate_to_their_stated_size`. Repeat: set the three variables, then run `cargo nextest run -p nvdev-systest --profile game-data -E 'test(game_data_observed_compressed_records)'`, or `cargo xtask game-data` for the whole lane. The tests print only counts and sizes. The report folder is named by `NVENGINE_GAME_DATA_REPORT`.

The tests read three roots, named by environment variable and never by path: `NVENGINE_GAME_DATA` (New Vegas), `NVENGINE_GAME_DATA_FO3` (Fallout 3) and `NVENGINE_GAME_DATA_MODS`. The third points at the Instance folder of the mod manager. Its `mods` folder holds no file; the walk reads the staging copy next to it, which is a second copy of base game files (ten plugins of the same size as the game's, 22 archives of which 17 are empty stubs, and loose files). The lane counts these as `mods`. The counts below are for the `game` and `fo3` roots; the `mods` counts are in the lane report and add nothing new. No file of any mod was read.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| records_compressed | count | records | Records with the compression flag |
| inflated_length_equals_stated | count | records | Records whose inflated length equals the stated size |
| zlib_first_two_bytes | count | records | Streams per value of their first two bytes |
| trailer_classes | count | records | Correct, wrong, missing, or with extra bytes |

## Expected

All inflate to the stated size; first two bytes always the same; one record with a wrong Adler-32.

## Proved wrong by

A record that does not inflate to its stated size.

## Result

Supported. 46,696 compressed records in the New Vegas root and 50,255 in Fallout 3 all inflate to their stated size. Every stream starts with 0x78 0x9C. The Adler-32 is correct in 46,695 and in 50,255; one New Vegas record has a wrong Adler-32 and clean deflate data, which supports the claim in C7 of the zlib page. No stream in a plugin has a missing Adler-32 or extra bytes; the missing Adler-32 (C6) is seen only in the archives (see archive-layout-and-compression). Whether the game accepts a stream with trailing bytes (C8) cannot be decided from data.
