---
id: archive-layout-and-compression
spec: bsa/archive-layout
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

# Observation: the header, the flags, the records and the compression of the archives

## Question

Does an archive of the two games follow the layout of version 104 on the archive page, which flag says that files are compressed by default, does bit 0x40000000 of the size field invert this, and are there embedded names, big-endian archives and archives that deviate?

## Hypothesis

All archives are version 104, flag 0x4 means compressed by default, the size bit inverts it for one file, flag 0x100 puts the path before the data, flag 0x40 does not occur, and every compressed entry inflates to its stated size.

## Tried above

- rung 1: the archive pages (specs/bsa/archive-layout.md) state all of this as documented; this observation checks the pages against the player's archives.

## Inputs

Read the directory of every archive as bytes (a reader of this lane's own, not the format reader of the crate), check each count and offset against its header, and for every file try to inflate it under each of four readings of the flag and the size bit. The lane tests are `game_data_observed_archive_headers_and_records_match_the_layout_of_version_104` and `game_data_observed_archive_compression_follows_the_archive_flag_and_the_size_bit`. Repeat: set the three variables, then run `cargo nextest run -p nvdev-systest --profile game-data -E 'test(game_data_observed_archive_headers | test(game_data_observed_archive_compression)'`, or `cargo xtask game-data` for the whole lane. The tests print only counts and sizes. The report folder is named by `NVENGINE_GAME_DATA_REPORT`.

The tests read three roots, named by environment variable and never by path: `NVENGINE_GAME_DATA` (New Vegas), `NVENGINE_GAME_DATA_FO3` (Fallout 3) and `NVENGINE_GAME_DATA_MODS`. The third points at the Instance folder of the mod manager. Its `mods` folder holds no file; the walk reads the staging copy next to it, which is a second copy of base game files (ten plugins of the same size as the game's, 22 archives of which 17 are empty stubs, and loose files). The lane counts these as `mods`. The counts below are for the `game` and `fo3` roots; the `mods` counts are in the lane report and add nothing new. No file of any mod was read.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| archives_by_version | count | archives | Archives per version number |
| archives_by_flags | count | archives | Archives per flag value |
| records_where_the_record_says | count | blocks | Folder blocks that lie where the folder record says |
| files_inflating_by_reading | count | files | Files that inflate under each reading of the flags |
| trailer_classes | count | files | Streams with a correct, a wrong or a missing Adler-32, or with extra bytes |
| size_bit_set | count | files | Files with bit 0x40000000 or 0x80000000 set in the size field |

## Expected

Version 104 in all, 0x4 predicting inflation, the size bit set in some files, flag 0x100 in a few archives.

## Proved wrong by

A file in an archive without flag 0x4 that inflates, a compressed file in an archive with 0x4 that does not, or an archive of another version.

## Result

Supported in the main, with one claim that the data cannot decide. All 21 archives of the New Vegas root and all 16 of the Fallout 3 root are version 104; the folder records start at 36; the folder records and the file records are 16 bytes, and every folder block of the 4,584 and 2,923 folders lies where its record says. The counts equal the header. The folder-name length counts the terminators and not the length bytes. The file-name block is as long as the names with their terminators in 20 of 21 archives (New Vegas) and 14 of 16 (Fallout 3); the other 3 archives have extra zero bytes after the names, a deviation from the page, and the file data starts straight after the block in every archive. Flags 0x1 and 0x2 are set in all; 0x4 in 4 and 3 archives; 0x40 (high byte first) in none, and reading the counts high byte first fits no archive; 0x100 in 2 and 1 archives, and there the embedded path equals the folder and file name in 22,075 of 22,075 and 12,280 of 12,280 files. The flag values that occur are 0x3, 0x7, 0x13, 0x83, 0x87 and 0x107. The 16 bits after the file-type flags are non-zero in 2 archives of New Vegas and 7 of Fallout 3, so the padding is not always zero.

Compression: bit 0x40000000 and bit 0x80000000 of the size field are set in 0 of 182,177 files (New Vegas) and 0 of 159,155 (Fallout 3), so whether the bit inverts the default cannot be decided from this data. In archives with flag 0x4, 41,803 of 41,804 files and 26,573 of 26,574 inflate to their stated length; the one exception in each is a 4-byte entry that holds an inflated size of 0 (an empty compressed file). In archives without 0x4 no file inflates (about 140,000 and 132,000 files). The reading by the flag alone agrees with this for all files but that one; the readings by the size bit alone and the inverse lose. Every stream begins with 0x78 0x9C; 41,802 and 26,572 streams have a correct Adler-32 and 1 in each root has none; none is wrong and none has extra bytes. In the New Vegas root 7 files in archives without 0x4 have a stored size of 0.
