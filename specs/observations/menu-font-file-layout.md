---
id: menu-font-file-layout
spec: menus/menu-files
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-25
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: lane-report-font-files
runs: 2
reproduced-by: none
---

# Observation: how a font file of the game is built

## Question

What does a font file of the two games hold, in which order and in which sizes?

## Hypothesis

A font is two files with the same name: a table of fixed size with one entry for each of 256 letters, and a texture with all letters. An entry gives the place of the letter in the texture as four corners, its width and height, and the space before and after it.

## Tried above

- rung 1: the pages of the script functions give the numbers of the fonts, the path of a font and two heights. A search of the web on 2026-12-25 found no public description of the layout.

## Inputs

The font files that the settings file of an unchanged New Vegas and Fallout 3 lists, read as data. For each: its size in bytes, whether a texture with the same name exists and its size in pixels. Then the file as rows of numbers of 32 bits, as whole numbers and as floating point: which size of a row makes the columns regular, which columns stay between 0 and 1 (places in a texture), which are small whole numbers, and whether the values of a row describe a box that lies inside the texture. The height that the documented function reports for the font is compared with the columns.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| font_number | int | none | Number of the font, 1 to 8 |
| file_bytes | int | bytes | Size of the font file |
| texture_exists | bool | none | A texture with the same name is there |
| texture_size | int | pixels | Width and height of the texture |
| header_bytes | int | bytes | Bytes before the regular part |
| entry_bytes | int | bytes | Size of one regular entry |
| entries | count | none | Number of entries |
| column_kind | enum | none | For each column of an entry: share-of-texture, pixels, small-int, zero, unknown |
| boxes_inside | count | none | Entries whose corners lie inside the texture |
| height_matches | bool | none | A column or a header value equals the documented height of the font |

## Expected

One header of a few numbers and 256 entries of the same size in every font; every entry in use gives a box inside the texture.

## Proved wrong by

Files whose size is no header plus a whole number of equal entries; no texture beside the file; boxes outside the texture.

## Result

Supported: one head and 256 equal entries in every font, and every letter in use is a box inside the sheet. Read as data on 2026-12-27, twice with the same numbers. New Vegas has 9 tables and 9 sheets, Fallout 3 has 8 and 8, all in archives below textures/fonts.

| What | Value |
| --- | --- |
| file_bytes | 14,632 in all 17 tables: 296 of the head and 256 times 56 |
| texture_exists, texture_size | Yes for all 17, under the name that the table has in its head; 256 or 512 pixels in both directions; the file is 8 bytes and four for each pixel long |
| Head | Height of a line 25, 26, 31 (twice), 34, 36 (three times) and 52 pixels in New Vegas; then 1 and 1; then the name in 284 bytes |
| height_matches | The height is the highest upper edge of a letter and 2 more, in all 17 |
| column_kind | Number 1 zero; 2 to 9 share-of-texture; 10 to 14 pixels |
| boxes_inside | All; none lies over another one of its sheet |
| Size of a box | Equal to the corners times the size of the sheet in all entries |
| Room before and after | The same for all letters of a font: 0, 6, or from -1 to -14 with a glow |
| Grey of the pixels that are solid | 254 or 255 in nine of ten and more of them in every font but number 2 of both games, where all are from 192 to 206 |
| Letters in use | 143 or 144, from 33 to 126 and a part of 161 to 252; in the heading font 114 in New Vegas and 103 in Fallout 3, where those that it lacks are 1 wide and go back by 13 |
| Capitals, upper edge above the line and lower edge below it | Fonts 1 to 9 of New Vegas: 25 and 5, 24 and 2, 22 and 5, 28 and 2, 18 and 2, 27 and 5, 30 and 6, 47 and 11, 26 and 6 pixels |

The settings that each game ships name the fonts by number, as claim C43 of [menu-files](../menus/menu-files.md) has it: eight in Fallout 3, and a ninth in New Vegas. The documented function that reports a height was not run, because that needs the running game.
