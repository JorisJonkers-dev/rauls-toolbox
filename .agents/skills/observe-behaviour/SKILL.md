---
name: observe-behaviour
description: Answer one question about how the game behaves by measuring the running original game from the outside, or by reading the player's data files as data. Use when public documentation does not answer and before anyone thinks of analysis.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Observe behaviour

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: builder (writes the request), observer (runs the probe on a machine that has the game).

## When to use

- A spec claim is a `hypothesis` and public documentation does not settle it.
- A lead from upstream code needs confirming.
- Documentation and the game seem to disagree.

## Steps

1. Read the loop in [docs/research-method.md](../../../docs/research-method.md#the-observation-loop).
2. Copy `specs/_templates/observation.md` to `specs/observations/<id>.md`. The id is lower case with hyphens, starts with the topic, and equals the file name.
3. Fill in the top half before anything runs: Question, Hypothesis, Tried above, Inputs, Recorded values, Expected, Proved wrong by. If no result could prove the hypothesis wrong, rewrite it until one can.
4. Choose the rung. Rung 2: the answer is in the shape of the data files (which fields exist, sizes, counts, ranges); read them with the project's own tools. Rung 3: the answer needs the game running.
5. List the values to record. Each has one of the types int, float, bool, id, enum, count, order, duration. If you want to record text, stop: redesign the probe so that it records an id, a count or a flag.
6. For rung 3, write the scenario as one TOML file under `registry/scenarios/<area>/`. It may use the console, documented script functions in a test plugin you write, and the extender's public plugin interface. Nothing else.
7. Open a pull request with the request (status `open`) and the scenario. The capture itself is run by the observer with the `record-behaviour` skill.
8. After the capture: fill in the front matter (game, extender, language, mods, scenario, capture handle, runs) and the Result section with the measured values and their spread. Set status `done` or `refuted`.
9. Update the spec claim: `tag: observed`, `source: observation:<id>`. A refuted hypothesis gets a corrected claim and a new request.

## Rules

- Never attach a debugger to the game, dump its memory, trace its instructions, or read or hook it by address. Those are not observation.
- Never change the game's program on disk.
- Never write down, paste or upload text from the game, a frame, a save or a capture. The request holds numbers and a handle.
- Run a rung 3 probe at least three times. Report how much the values vary.
- A refuted request stays in the repository.

## Done when

- The request has status `done` or `refuted` and no required field is `none`.
- A stranger could repeat the probe from the request alone.
- The spec claim names the request as its source.

## Not available yet

- Not available yet: `cargo xtask lab parity record` and the capture plugin arrive in phase 10. Until then a request can be written and merged with status `open`, and rung 2 requests can be answered with `nvdata` tools as they arrive.
