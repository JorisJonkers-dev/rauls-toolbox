---
name: record-behaviour
description: Run a capture of the original game for a scenario into the private store, for an observation request or a parity recording. For the observer role.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Record behaviour

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: observer.

## When to use

- An observation request under `specs/observations/` is `open` and its scenario is merged (see the `observe-behaviour` skill).
- A parity scenario needs a recording of the original game.

## Steps

1. Check that a scenario file exists under `registry/scenarios/<area>/`. If not, write one as data: one TOML file per scenario.
2. Queue the capture: `cargo xtask lab parity record <scenario>`. The owner confirms each capture. With no person present the tool refuses.
3. Wait for the job: `cargo xtask lab job wait <job_id>`.
4. Read the summary: `cargo xtask lab logs summary <run_id>`. It gives counts and verdicts only.
5. Fill in the observation request: game store and version, extender and version, language, mods, the capture handle the lab printed, and the number of runs. Run a probe at least three times.
6. Leave the recording where the lab put it. Do not copy, move, attach or upload it.

## Rules

- The original game takes the machine exclusively. Do not start other GPU jobs during a capture.
- The capture plugin works through the script extender's public plugin interface only. No debugger, no memory dump, no access by address.
- A capture holds numbers, flags, ids, orderings and timings. If a scenario would record text from the game, refuse it and say so.
- Recordings and golden frames are private. Never publish them.

## Done when

- The run's verdict is `ok` and the recording is listed in the private store by handle.
- No recording, save, frame or game file left the private store.
- The observation request names the capture by handle, and no field it requires is `none`.

## Not available yet

- Not available yet: jobs, logs and history of the lab arrive in phase 9; `cargo xtask lab parity record` and the capture plugin arrive in phase 10.
