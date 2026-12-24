---
id: tweaks-local-map-cell-colours
spec: tweaks/settings-hud-1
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

# Observation: which cells the local map of the Tweaks plugin colours white

## Question

With bLocalMapRespawnedCellIndicator on, does the local map colour the cells white that the player has visited, or those the player has not?

## Hypothesis

White marks cells that the player has not visited yet, as the name of the option bColorUnvisitedCells says; red marks cells that have reset; a visited cell that has not reset keeps the usual colour.

## Tried above

- rung 1: the readme and the description of the mod disagree within themselves. The summary line of the feature gives white to visited cells. The text of the option, its key name and the changelog of version 5.70 speak of unvisited cells. Read as saved on 2026-11-21.
- rung 2: no data file holds the answer.

## Inputs

The original with the script extender and one extender plugin, lStewieAl's Tweaks, which is what the request is about; its version is part of the result. No other mod. In the settings file the main key and both options are 1, and everything else is at its default. A test plugin made by this project with one hub cell that has three doors, to the interior cells P, Q and R. R holds a container that resets, with one item in it.

Whether a cell was visited is known from the steps and is not asked of any other plugin. No text says what exactly gets the colour. This request takes it to be the marker of a door, by the cell behind it; the second and third run of the calibration show whether that is so. The colour is read from the screen in a local session, which the research method allows for checking a view; keep no picture.

A cell resets by the game's own timer, with no function called: it is due once as many game hours have passed since the player left it as the setting iHoursToRespawnCell says, 72 by default ([IsCellExpiredEx](https://geckwiki.com/index.php?title=IsCellExpiredEx&oldid=41281), saved 2026-11-21). Let the hours pass in the hub with the game's own menu for waiting: 24 hours, four times.

Calibrate first:

- With the main key at 0, note the marker colour of the three doors. This is the usual colour.
- In a run of its own, take the item out of the container in R, return to the hub, let the 96 hours pass and go back in. The item must be there again, or R did not reset and the runs below say nothing about red.
- With only bColorRespawnedCells at 1, R must be red once the hours have passed, on which all texts agree. If no marker turns red, write down what does. If nothing does, the markers are the wrong thing to look at: make P, Q and R three exterior cells next to an exterior hub, read the colour of their part of the map instead of a marker, and start again.

Then, with both options at 1:

1. Start a new game and move the player to the hub with the console.
2. Enter R and return. Let the 96 hours pass.
3. Enter P and return. P is visited after the wait, so it is not due. Do not enter Q at all.
4. Open the local map in the hub. Record the colour of the marker of each door as one of the listed values.
5. Repeat with bColorUnvisitedCells at 0.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| cell | enum | none | P, Q or R |
| visited | bool | none | Whether the player was in the cell, from the steps |
| reset | bool | none | Whether the cell is due to reset, from the steps |
| option_on | bool | none | Whether bColorUnvisitedCells is 1 |
| marker_colour | enum | none | Usual colour, white, red, or other, of the marker or of the part of the map |

## Expected

With both options on: P has the usual colour, Q is white, R is red. With bColorUnvisitedCells off, Q has the usual colour and the others do not change.

## Proved wrong by

With both options on, P is white, or Q is not.

## Result

Not run yet.
