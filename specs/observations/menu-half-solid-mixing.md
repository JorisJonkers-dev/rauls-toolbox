---
id: menu-half-solid-mixing
spec: menus/menu-files
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-27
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

# Observation: how a menu mixes what is half solid with what is behind it

## Question

Which number does a dot of the picture have, from 0 to 255, where a tile with a known colour and a known alpha lies over a ground with a known colour?

## Hypothesis

The numbers are mixed as they are: the number of the tile times its share, and the number of the ground times the rest. The light that the numbers stand for is not mixed (claim C58).

## Tried above

- rung 1: the pages on the menus of the games and the tutorial for menu files say nothing about it. The reference of Microsoft for Direct3D 9 says that a program has to ask for the other way (D3DRS_SRGBWRITEENABLE), and not whether these two did.
- rung 2: a menu file has the alpha of a tile and says nothing about how it is mixed.

## Inputs

The unchanged New Vegas with xNVSE and the extension that has the documented function that puts a piece of XML into an open menu; Fallout 3 only if an extension with such a function exists for it. Brightness and the correction of the picture stand as at first, and the picture is saved without loss. At the first screen a made-up piece, written for this test and holding nothing of the game, puts three grounds beside each other, each 200 units wide and in a colour of its own: white, a grey of 128, and black. Across all three lie three bars, each 40 units high: a black one with an alpha of 64, one with 128 and one with 192. Three more bars like them are white. All is made with tiles of one colour, without a picture and without a text.

A person reads the number of one dot in the middle of each of the 18 crossings and of each of the three grounds from the saved picture. The picture itself is not kept: it shows the first screen.

Then, in the same picture, an entry of the list that cannot be chosen, moved over the white ground by a script: the number of the brightest dot in a letter and of the darkest dot at its edge, and the same for an entry that can be chosen.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | new-vegas, fallout-3 |
| ground | int | none | The number that the ground was given: 255, 128, 0 |
| bar | int | none | The number that the bar was given: 0 or 255 |
| alpha | int | none | The alpha that the bar was given: 64, 128, 192 |
| ground_seen | int | none | The number of the ground in the picture |
| crossing_seen | int | none | The number of the crossing in the picture |
| can_be_chosen | bool | none | Whether the entry can be chosen |
| letter_seen | int | none | The largest of the three numbers of the brightest dot in a letter of the entry |
| edge_seen | int | none | The largest of the three numbers of the darkest dot at the edge of that letter |

## Expected

A black bar with an alpha of 128 leaves white at 127 or 128, and one with 64 leaves it at 191. An engine that mixes light would have 188 and 225 there. The grounds have the numbers that they were given.

## Proved wrong by

A crossing that is nearer to the number for mixed light than to the one for mixed numbers. When the grounds do not have their numbers, something else changes the picture, and the run says nothing.

## Result
