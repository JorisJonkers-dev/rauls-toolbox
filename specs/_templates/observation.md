---
id: replace-with-file-name
spec: system/topic
rung: 3
status: open
requested-by: your-handle
date: 2026-01-31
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

# Observation: replace with the question in a few words

<!--
Rules for filling this in. Delete this comment when done.
- `id` equals the file name without `.md`. `spec` is the spec this serves.
- `rung` is 2 (the player's data files, read with the project's tools) or 3 (the running game).
- `status`: open | running | done | refuted | withdrawn.
  `done`: the result supports the hypothesis. `refuted`: it does not; keep the file.
- Fill the top half (Question to Proved wrong by) BEFORE the probe runs.
- For status done or refuted, these may not be `none` or 0: game, oracle-class (rung 3), extender (rung 3), language,
  scenario (rung 3), capture, runs. `runs` is at least 3 on rung 3.
- `oracle-class`: A | B (rung 3 only; `none` on rung 2). A is Windows on x86-64 hardware with
  a real GPU. B is every other way to run the unmodified game. A timing (type duration) is
  recorded on class A only.
- `provisional`: yes | no. `yes` for a class B capture made before the cross-check has run
  against a class A machine (ADR 0040). It becomes `no` or the observation is withdrawn when
  the cross-check first runs.
- `game`: store and version as the game shows it, for example `gog 1.4.0.525`.
- `capture`: the handle the lab printed. Never a path, never an attachment.
- `reproduced-by`: the handle of a second person or session that repeated it from this file
  alone, or `none`.
- Recorded values have one of these types only:
  int, float, bool, id, enum, count, order, duration. No text type exists, on purpose.
-->

## Question

One sentence.

## Hypothesis

One sentence that a measurement can prove wrong.

## Tried above

- rung 1: searched <where>; found <what was missing>.

## Inputs

The start point and the steps, exact enough for a stranger: the save or the console commands
that set the scene, then each step in order.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| example_value | float | points | What it measures |

## Expected

The values the hypothesis predicts.

## Proved wrong by

The values that would refute the hypothesis.

## Result

Fill in after the probe. The measured values, how much they varied between runs, and one
sentence: supported or refuted. No text from the game, no frames.
