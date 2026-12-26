---
id: room-like-outside
spec: light/rooms-and-lamps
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

# Observation: what a room that behaves like the outside shows

## Question

What gives the light of a room that is marked to behave like the outside?

## Hypothesis

The weather of the climate that the room names, as outside: with a sky, a sun and the fog of that weather. The light that the room states is not used.

## Tried above

- rung 1: the pages name the mark (fopdoc, CELL; GECK Wiki, GetCellFlag). The page Cell Common Data of the GECK Wiki, which explains some of the marks, is not in the archive. For Oblivion a page says that such a room uses its climate.

## Inputs

The same game and plugin as for `lamp-falloff`, with a room without a ceiling. Its light around is pure red, its fog green, and it names a climate with one weather whose light is pure blue at every hour. Read a white card in the middle and the colour above the walls at noon and at midnight: first without the mark, then with it and without a climate, then with both. Read GetCurrentWeather in each case in New Vegas. The brightness is read from the picture of the running game on the machine that records it, as the mean of a square of 20 by 20 points in the middle of the surface. The picture stays private.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| has_the_mark | bool | none | Whether the room behaves like the outside |
| has_a_climate | bool | none | Whether the room names a climate |
| hour | int | hours | 12 or 0 |
| card_red | float | share of white | Red of the card |
| card_blue | float | share of white | Blue of the card |
| fog_green | float | share of white | Green of what is seen far away |
| has_a_sky | bool | none | Whether something other than the colour of the fog is above the walls |
| weather | id | none | What GetCurrentWeather gives, 0 for nothing |

## Expected

Without the mark the card is red and no weather is on. With the mark and the climate the card is blue, there is a sky, and the weather is that of the climate.

## Proved wrong by

A card that stays red with the mark and the climate, or a weather in a room without the mark.

## Result

Not run yet.
