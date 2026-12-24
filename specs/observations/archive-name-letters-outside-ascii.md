---
id: archive-name-letters-outside-ascii
spec: bsa/archive-layout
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

# Observation: whether the game folds the case of letters outside ASCII in the names of an archive

## Question

Does the original find a file in an archive when the name it asks for differs from the stored name only in the case of a letter outside ASCII?

## Hypothesis

No. The game folds the letters A to Z only; every other byte has to be the same in the plugin and in the archive.

## Tried above

- rung 1: the pages on the format say that the names of an archive are in lower case and that a path is put in lower case before its hash is taken (specs/bsa/archive-layout.md C14 and C19). None says what happens to letters outside ASCII or which code page counts.
- rung 2: the stored hashes of all 348,839 names in the archives of both games equal the hash after folding A to Z (observation:archive-name-hash-prose). That does not decide the question unless some of those names have letters outside ASCII, and the observation did not count them.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin. JIP LN and JohnnyGuitar are left out on purpose: they look files up in archives by themselves, and JIP LN can change the order of archives, so they cannot be the measure here. Archive invalidation is off.

The readout is a height, so nobody has to look at the picture. Each mesh made for this request is a flat slab with collision, and its top lies at a height of its own above the floor of the test cell. The floor is a loose mesh of this project at height 0. For one reading, move the player to a marker above the slab, wait 5 seconds, and let the capture plugin record the height that GetPos gives for the player. The height tells which file the game read; 0 means that it used no mesh.

One archive made by code, version 104, named in the archive list of the settings file. An archive in the list has a name that begins with the name of no plugin, and stands behind the archives of the game itself. The test plugin has the base master, holds the cell, and has no archive of its own. The names use the letter e with an acute accent, which is the byte 0xE9 in lower case and 0xC9 in upper case in code page 1252.

1. An ASCII name in lower case, asked for in upper case. The calibration for A to Z.
2. A name with the byte 0xE9, asked for with the byte 0xE9. The calibration for bytes outside ASCII.
3. The same name, asked for with the byte 0xC9.
4. Another name with the byte 0xC9 stored as it is, asked for with 0xC9.
5. The name of case 4, asked for with 0xE9.
6. A folder name with the byte 0xE9, asked for with 0xC9.

Cases 2 and 3 use the same slab, and so do 4 and 5; otherwise each slab has its own height. The hash of every stored name is taken over the stored bytes after folding A to Z only. The test plugin has one activator per case with the path as written above, in one interior cell. If case 1 or 2 reads 0, the run says nothing about the others.

Run it with the system code page 1252 and again with 1251, where the same two bytes are also the upper and the lower case of one letter. Then repeat all cases with loose files instead of the archive, as a comparison; there the file system does the folding. Run each three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| case | int | none | 1 to 6 as in the list |
| system_code_page | int | none | The code page of the system |
| source | enum | none | Archive or loose file |
| height_in_file | float | units | Height of the slab in the file |
| height_read | float | units | Height the player stands at, 0 when the game used no mesh |

## Expected

From the archive, cases 1, 2 and 4 give the height of their slab and cases 3, 5 and 6 give 0, under both code pages.

## Proved wrong by

Case 3 or 6 gives the height of its slab: the game folds letters outside ASCII. If case 4 gives 0 as well, it folds the name it asks for and expects the archive to be folded the same way. If cases 3, 4 and 5 all give their slab, it folds the stored names too when it loads the archive. Case 5 alone, without case 3, fits none of these: write a new request. A result that changes with the code page means that the folding depends on the system.

## Result

Not run yet.
