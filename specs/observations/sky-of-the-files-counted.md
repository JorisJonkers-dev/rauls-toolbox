---
id: sky-of-the-files-counted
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
capture: sky-of-the-files-2026-12-27
runs: 1
reproduced-by: none
---

# Observation: what the files say of the sun, the moon, the stars and the air

## Question

Which pictures, colours, sizes and times do the files of both games have for the sky, and how are the corners of the model of the air coloured?

## Hypothesis

There is a picture of the moon for each of its eight phases, and the parts of the three colours of the sky are 1 together at each corner.

## Tried above

- rung 1: the pages of the records name the fields, and give neither the pictures of a moon nor the model of the air.

## Inputs

The climates, the weathers and the settings in the plugins of New Vegas, of Fallout 3 and of both games in one, the file with the first settings of each game, and the pictures and models of the sky in the archives, read as data with the project's readers. Of a climate take the byte of the moons and the four times. Of a weather take the colours of the sun and of the stars and the glare. Of a picture take the size, and in rings around its middle how bright and how thick it is. Of the model of the air take the colour of each corner and how high it is seen. Write down no path and no picture.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| moons | int | none | The two highest bits of the byte |
| phase_days | int | days | The other six |
| time | float | h | One of the four times |
| up | float | degrees | How high a corner is seen |
| red, green, blue | float | none | The parts of its colour, from 0 to 1 |
| ring | int | tenths | How far from the middle of a picture, in tenths of half its width |
| thick | float | of 255 | The mean alpha in a ring |

## Expected

Eight pictures of each moon that a climate names, and 1 as the sum of the parts.

## Proved wrong by

A moon without a picture for each phase, or corners with another sum.

## Result

Supported for one moon and for Fallout 3.

- **Climates.** Both games in one have 52. 48 have only the moon of the higher bit, with 3 days for a phase. One has only the other moon, and three have none. The sun rises from 5:00 to 9:00 and sets from 16:00 to 20:00 in 20 of them, and from 6:00 to 8:00 and 18:00 to 20:00 in 18. 48 name a picture of the sun, one of its glare and a model of the night sky.
- **Moons.** There are eight pictures of the moon called Masser, by their names one for each phase, and one of the other moon or of none in particular, which is full. In a picture the moon itself reaches to three tenths of half its width, and a glow that gets thinner to nine tenths. One more picture is white and thick up to three tenths and clear from four on.
- **Settings.** Both games have the same: 800, -100 and -100 for three axes of the sun, 85 and 240 for the sizes of the two moons, 35 and 20 degrees for the beginning and the end of the fading of both, 750 and 800 for the sizes of the sun and its glare, and 0.25 for the least glare.
- **The sun.** Its picture is thickest in the middle, with half of 255, and gets evenly thinner to the edge. That of the glare is white in the middle and black at the edge.
- **Colours.** In the 109 weathers the sun is black at night in 90 and at midnight in 97. The stars are white by day in 72, and at night most weathers have white ones too. The glare is 54 of 255 in 45 weathers and 255 in 27.
- **The air.** The first number is New Vegas and the second Fallout 3. At the horizon the part of red is 0.66 and 0.90, that of green 0.42 and 0.10. At 14 degrees red is 0.11 and 0, green 0.63 and 1, blue 0.43 and 0. At 45 degrees green is 0.21 and 0.59 and blue 0.70 and 0.41. At 72 degrees green is 0.04 and 0.13 and blue 0.55 and 0.87. So in Fallout 3 the sum is 1 everywhere, and in New Vegas it is 1.08 at the horizon, 1.17 at 14 degrees, 0.91 at 45 and 0.59 at 72.
