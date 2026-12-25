---
id: menu-font-file-layout
spec: menus/menu-files
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-25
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
