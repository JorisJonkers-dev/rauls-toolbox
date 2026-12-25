---
id: nif-spline-degree
spec: nif/skins-and-animations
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

# Observation: the degree of a compressed spline

## Question

Is the degree of the B-splines in animation files 3?

## Hypothesis

Yes.

## Tried above

- rung 1: the description of the format says that a curve has as many points as frames plus the degree minus one (spec C36), and gives no degree (C37).

## Inputs

Read every animation file with the extension kf of the New Vegas root as data. Copies that are the same byte for byte count once. For each interpolator with a compressed spline take the number of points and the length of its time. Under the hypothesis the number of points minus 2 is the number of frames, and frames minus 1 divided by the length is the rate, which for a tool's export is 30 per second or a divisor of it. Work out the rate for degrees 1 to 4 and count how often it is a whole number within 1 percent. Record counts only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| curves | count | curves | Interpolators with a spline |
| whole_rate_1 | count | curves | Whole rate with degree 1 |
| whole_rate_2 | count | curves | Whole rate with degree 2 |
| whole_rate_3 | count | curves | Whole rate with degree 3 |
| whole_rate_4 | count | curves | Whole rate with degree 4 |
| fewest_points | int | points | Smallest number of points of a curve |
| handles_outside | count | curves | Curves that run past the end of their list |

## Expected

Degree 3 has by far the most whole rates, no curve has fewer than 4 points, and none runs past its list.

## Proved wrong by

Another degree has more, or a curve has fewer than 4 points.

## Result

Not run yet.
