---
id: shapes-of-the-sky
spec: weather/weather-climate-and-day
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-27
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: Tale of Two Wastelands
scenario: none
capture: shapes-of-the-sky-2026-12-27
runs: 1
reproduced-by: none
---

# Observation: the shapes of the sky and which layer of clouds is on which

## Question

Which shapes do the models of the sky have, and which picture of a weather belongs to which shape of the clouds?

## Hypothesis

The model of the clouds has one part for each of the four layers of a weather, in the order of the four pictures in the record.

## Tried above

- rung 1: the page of the record names four pictures of clouds and says nothing of a shape.

## Inputs

The models of the clouds, of the air and of the stars in the archives of both games, and the weathers of both games in one, read as data with the project's readers. Of each part of a model take how many corners it has, how high above the horizon it reaches, and how its corners are coloured and where they are in the picture. Of each picture of clouds take the size, and how thick it is in each eighth of its height and on the whole. Count for each of the four fields of the record which sizes occur. Write down no path and no picture.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| part | int | none | The number of a part of the model |
| from | float | degrees | How high its lowest corner is seen |
| to | float | degrees | How high its highest corner is seen |
| rows | int | none | How many rows of clouds lie over each other in a picture |
| weathers | count | records | How many have a picture of this kind in this field |
| hidden | float | none | How much of the sky the pictures of the first and the last field hide together, from 0 to 1 |

## Expected

Four parts, and one kind of picture for each field.

## Proved wrong by

Another number of parts, or pictures of one kind in all four fields.

## Result

Supported.

The model of the clouds has four parts in both games, and they are the same. The first one is a dome from the horizon to straight up, which gets thicker from 4 to 16 degrees above the horizon. The second and the third are rings of upright cards at the horizon, up to 17 and 13 degrees high, that end in nothing at their sides. The cards take the upper or the lower half of a picture. The last one is a flat dome below the first one, which is thick from about 25 degrees up. How thick a part is at a corner is the alpha of the corner. The block that says how a part is drawn does not have the flag by which that alpha counts in other models.

Of 109 weathers, 57 have in the first field a picture of 32 by 32 points that is all but clear, 80 in the second one, 83 in the third one and 21 in the last one. All others of the second field, and all but one of the third, are twice as wide as high and have two rows of clouds with a clear line between them, as the cards need it. All others of the first and of the last field are square and have no rows. One picture is in no archive.

How much of the sky the two domes hide is the mean alpha of their two pictures, one behind the other. By that the weathers are in two groups with a gap between them: 57 hide at most 0.42 of the sky, and the other 52 from 0.72 to all of it. The weathers of the class for rain are all in the second group.

Of the layers with a picture 98 of the first, 7 of the second, 6 of the third and 94 of the last one move. The speeds are from 0.0004 to 0.1 with the middle at 0.02, when the byte is divided by 2550.

The model of the air is a dome whose corners are red at the horizon and below it, green a little above it and blue towards the top, and the three go over into each other. Those of the two games differ in how high each colour reaches. The model of the stars is a whole ball with one picture.
