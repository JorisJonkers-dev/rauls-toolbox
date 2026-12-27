---
id: image-space-fields
spec: weather/image-spaces
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-27
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none, and Tale of Two Wastelands in the third run
scenario: none
capture: count-of-image-spaces-2026-12-27
runs: 3
reproduced-by: none
---

# Observation: which number stands where in an image space and in a modifier

## Question

Where in an image space of 148 or 132 bytes do the colours stand, which of the numbers 18 and 19 of a modifier is the contrast, and from where to where do the moments of its curves go?

## Hypothesis

A shorter image space lacks the number for skin, so that all after it stand one number earlier. Number 18 is the average brightness of the contrast and 19 the contrast. The moments go from 0 to 1.

## Tried above

- rung 1: the page of the record IMGS gives one length, 152 bytes. The pages of IMAD and of the traits call number 18 the contrast and number 19 the average brightness.

## Inputs

The main plugins of New Vegas and of Fallout 3, read as data, and after them the 18 plugins of New Vegas with Tale of Two Wastelands in their order. For every image space the length of its field DNAM, its last eight numbers before the marks by both readings, and the marks. For every modifier the first value of its curves 17 to 20, those that multiply and those that add, and all moments of its curves. A modifier *sets* a number when it multiplies it by zero: then what it adds is the value.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| length | count | records | Image spaces by the bytes of DNAM |
| colours | float | none | The lowest and the highest of each colour number by each reading |
| marks | enum | none | None, some or all of the four |
| set_to | float | none | What a modifier sets a number to |
| moment | float | none | The first and the last moment of a curve |

## Expected

By the right reading the contrast is near 1 in every record and never 0, a tint has numbers from 0 to 1 and a share, and no modifier sets the contrast to 0.

## Proved wrong by

A reading by which some contrast is 0, or a curve that goes on until the number of seconds.

## Result

Supported. The numbers of New Vegas come first, then those of Fallout 3.

The lengths are 152 in 44 and 25 records, 148 in 12 and 12, and 132 in 11 and 11. By the reading one number earlier the contrast of the shorter ones lies between 1.0 and 1.9 and the brightness between 0.9 and 1.5, in both games. By the reading of the whole record the 148 ones have a brightness from 0 to 1 and no share of a tint above 0, and those of 132 have a contrast from 0.9 and an average brightness from 1 to 1.9, with the place of the share outside of the numbers. In the whole ones the contrast lies between 0.8 and 1.9, and 0.7 and 1.7.

The marks: all four in 27 and 18 records, some in 22 and 16, none in 18 and 14. In 31 and 24 records a colour number is not neutral and its mark is not set. In 13 and 8 the upper three bytes are not zero.

Of 215 and 112 modifiers, 64 and 45 set number 18, to values from 0 to 1.4, and 10 and 3 of them to 0. One of these 3 is that of the day in the main weather of Fallout 3. 58 and 40 set number 19, to 0.9 to 1.7 and 1.02 to 1.06, and none to 0.

94 and 44 modifiers change. Their last moment is 1 in every one, and they go on for up to 106 seconds. The moments of every curve stand in their order. Of the modifiers that do not change, 2 and 1 have a moment after 1. The weathers name 71 and 40 modifiers. None of them changes, and in 64 and 33 the tint of the last moment is another one than that of the first; in 33 and 16 it is full blue with a share of 1.

With Tale of Two Wastelands, which plays both games as one, the plugins hold 118 image spaces, 359 modifiers and 109 weathers. A later plugin changes none of the image spaces, 2 of the modifiers, which no weather names, and 44 of the weathers. In 36 of these it adds a modifier for noon that was missing, 34 times the one of the day, and in 35 one for midnight, 34 times the one of the night.

What the picture shows is not part of this. It is asked in image-space-curve and image-space-modifiers.
