---
id: fault-vats-chance-delay
spec: original-faults/vats-lag
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-14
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

# Observation: how long the original waits before showing hit chances in V.A.T.S.

## Question

How long after V.A.T.S. opens do hit chances appear in the unmodified original, and in which cases is the wait about 2 seconds?

## Hypothesis

In some openings the hit chances appear about 2 seconds after the menu is up, whatever the menu's own load time, and in the others within a quarter of a second.

## Tried above

- rung 1: the page of VATS Lag Fix states a wait of 1 to 2 seconds that occurs only sometimes and does not depend on menu load time; it does not say when.

## Inputs

The unmodified original with the script extender and the capture plugin only. A fixed save with one hostile actor in view at 10 metres. Open V.A.T.S. 30 times: 10 times at once after loading, 10 times after the target moved behind cover and back, 10 times with a second target in view. For each opening record the time from the menu becoming visible to the first frame in which the hit-chance trait of a body part is above 0. Timing needs an oracle of class A.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| chance_delay | duration | milliseconds | Time from menu visible to first non-zero hit chance |
| menu_load | duration | milliseconds | Time from key press to menu visible |
| case | enum | none | Which of the three opening cases |
| openings | count | openings | How many openings were measured per case |

## Expected

Two groups of delays: one under 250 milliseconds and one near 2,000, the second not changing with menu load time.

## Proved wrong by

All 30 delays under 250 milliseconds, or delays that scale with menu load time.

## Result

Not run yet.
