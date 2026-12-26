---
id: archive-override-file
spec: bsa/archive-layout
rung: 3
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

# Observation: over which archives an archive with an override file wins

## Question

With JIP LN installed and an empty file `<archive>.override` beside the archive of a plugin, does that archive supply a file that an archive of the list in the settings file holds too, the archives of the game itself included?

## Hypothesis

`[hypothesis]` It does. An archive with an override file wins over every archive without one, whichever loads first and whether the settings file or a plugin loads it. Of two archives with the file, the one loaded later wins. Only the name of the file counts, not what is in it.

## Tried above

- rung 1: the page on archive files says that the file lets an archive win over the archives before it, and names four meshes for which it does nothing because the game reads them only from the archives of the settings file ([archive-layout](../bsa/archive-layout.md), claims C24 and C29). That suggests that other files are taken from those archives, but the page does not say so. A second page has two archives of plugins with the file, and the later one wins (claim C25). No page says what happens when the file is not empty, or how its name is compared. Read as saved on 2026-11-21.
- rung 2: the player's data files show which archives and which override files there are. They cannot show which copy the game uses.

## Inputs

The original with the script extender, JIP LN and the capture plugin of this project, and no other extender plugin. This is on purpose not the setup of [archive-same-file-winner](archive-same-file-winner.md), which leaves JIP LN out and asks for the plain order. Archive invalidation is off, and the file under test is never present as a loose file.

The readout, the slabs of 20 and 60 units, the test cell, and the way in which archives are bound to plugins are those of that request. The height that is read tells which copy the game used.

P is the archive of a plugin and holds the slab of 60. The other archive holds the slab of 20 under the same path, in one of these four places:

- **list**: a made-up archive in the list of the settings file, behind those of the game;
- **front**: the same archive, before those of the game;
- **earlier**: the archive of a plugin that loads before that of P;
- **later**: the archive of a plugin that loads after that of P.

For each place there are these setups, all with the same load order:

| Setup | Beside P | Beside the other archive |
| --- | --- | --- |
| none | nothing | nothing |
| ours | an empty override file | nothing |
| theirs | nothing | an empty override file |
| both | an empty override file | an empty override file |
| filled | an override file with 16 bytes in it | nothing |
| case | an empty override file with its name in capital letters | nothing |

Run "ours" for the place "list" once more without JIP LN, as "unread".

The last question is about an archive of the game itself. Take the path of one mesh that the tools of this project find in an archive of the game and in no other, and put the slab of 60 under that path into P. Place it in the test cell and read the height with and without the override file, as "game". Write down only whether the height is 60. Do not write down the path, and keep no picture.

Calibrate as in the other request: with one archive at a time the height is that of its own slab, and with neither it is 0. Run every setup five times, each from a new start of the game with nothing changed in between.

The four meshes of claim C29 stay out. They are parts of the sky, the camera and the hands, and this readout cannot tell which copy of them is used.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| place | enum | none | List, front, earlier, later or game |
| setup | enum | none | None, ours, theirs, both, filled, case or unread |
| run | count | runs | The number of the run of this setup, 1 to 5 |
| height_alone | float | units | Calibration: the height read with one archive or none |
| height_read | float | units | The height read with both archives |
| ours_wins | bool | none | Whether the height is that of the slab in P |

## Expected

| Setup | list | front | earlier | later | game |
| --- | --- | --- | --- | --- | --- |
| none | other | other | other | P | not 60 |
| ours | P | P | P | P | 60 |
| theirs | other | other | other | other | not run |
| both | P | P | P | other | not run |
| filled | P | P | P | P | not run |
| case | P | P | P | P | not run |
| unread | other | not run | not run | not run | not run |

## Proved wrong by

| Result | What it means |
| --- | --- |
| The other archive wins in "ours" for list or front, or "game" is not 60 | The file does not lift an archive above those of the settings file. Then a pack in archives cannot replace a texture of the game in this way, and the rule of this project must keep those archives on top. |
| The other archive wins in "ours" for earlier | Claims C24 and C25 are refuted for this version of JIP LN. |
| P wins in "both" for later, or the other archive wins in "both" for earlier | Among archives with the file the order is not turned round, and claim C25 is refuted. |
| "filled" differs from "ours" | What is in the file counts. |
| "case" differs from "ours" | The name is compared letter by letter. |
| P wins in "unread" | The game reads the file by itself, and claim C30 is refuted. |

"none" gives the plain order and belongs to the other request. When its result differs from the one expected here, this request is written again with the order found there.

## Result

Not run yet.
