---
id: texture-headers-and-formats
spec: dds/texture-formats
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

# Observation: the headers, formats, mip chains and cube maps of the textures in the archives

## Question

Which pixel formats and header variants do the textures of the two games use, do block-compressed textures follow the 4 by 4 block rules, which have a full mip chain, and how many are cube maps?

## Hypothesis

The textures are DDS files with the 124-byte header and the formats DXT1, DXT3, DXT5 and some uncompressed ones; compressed textures have sides that are multiples of 4; textures have mip chains; cube maps are DXT1 or uncompressed.

## Tried above

- rung 1: the texture page (specs/dds/texture-formats.md) is documented; this observation counts what the archives hold.

## Inputs

Read the first 128 bytes and the length of every file of the type dds in every archive and classify them; no pixel is read or kept. The lane test is `game_data_observed_textures_use_the_dds_header_and_the_formats_the_page_names`. Repeat: set the three variables, then run `cargo nextest run -p nvdev-systest --profile game-data -E 'test(game_data_observed_textures)'`, or `cargo xtask game-data` for the whole lane. The tests print only counts and sizes. The report folder is named by `NVENGINE_GAME_DATA_REPORT`.

The tests read three roots, named by environment variable and never by path: `NVENGINE_GAME_DATA` (New Vegas), `NVENGINE_GAME_DATA_FO3` (Fallout 3) and `NVENGINE_GAME_DATA_MODS`. The third points at the Instance folder of the mod manager. Its `mods` folder holds no file; the walk reads the staging copy next to it, which is a second copy of base game files (ten plugins of the same size as the game's, 22 archives of which 17 are empty stubs, and loose files). The lane counts these as `mods`. The counts below are for the `game` and `fo3` roots; the `mods` counts are in the lane report and add nothing new. No file of any mod was read.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| textures_by_format | count | textures | Textures per pixel format |
| data_length_equals_surfaces | count | textures | Textures whose data length equals the surfaces the header describes |
| mip_chain | count | textures | Textures with the mip flag, and of those with a full chain |
| cube_maps | count | textures | Cube maps and their format |

## Expected

The formats the page names only; length equals surfaces; cube maps are DXT1.

## Proved wrong by

A format the page does not name in a quantity beyond a few files, a texture that is shorter than its header says, or a cube map of DXT3 or DXT5.

## Result

Supported. New Vegas 26,907 textures: DXT1 19,437, DXT3 1,486, DXT5 5,955, and 29 uncompressed (ARGB8888 13, ARGB4444 8, RGB888 8). Fallout 3 16,336: DXT1 11,721, DXT3 888, DXT5 3,705, and 22 uncompressed (ARGB8888 13, ARGB4444 8, RGB888 1). No ATI2 and no extended header. The header size field is 124 and the pixel format size is 32 in all. The data length equals the surfaces of the header in every texture. Whenever the mip flag is present the chain is full (24,693 and 15,072 textures); the flag is absent in 2,214 (1,774 under the interface folder) and 1,264 (1,159 under it), so almost all textures without mips are interface textures. Every block-compressed texture has power-of-two sides of at least 4; uncompressed ones are powers of two and some are smaller than 4. Cube maps: 6 in New Vegas and 4 in Fallout 3, all DXT1, with the six face flags set; no volume textures. The reader `nvdata-dds` refuses the 29 and 22 uncompressed textures as an unsupported format, which is its design (it reads block formats) and not a fault. Whether a DXT1 texture uses its alpha mode was not measured.
