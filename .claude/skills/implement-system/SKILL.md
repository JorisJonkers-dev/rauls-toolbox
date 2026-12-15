---
name: implement-system
description: Implement one game system or one ported piece from a spec: crate, tests, mutation twin and catalogue tags. For the builder role.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Implement a system

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: builder.

## When to use

- You hold a claim on a Task that implements a spec or completes a port.
- The plan for the change has been approved.

## Steps

1. Read the spec under `specs/` and the Task's Done-when commands. If the spec has a `[hypothesis]` that your code would depend on, stop and ask.
2. Find the home crate from the family rules. Create a crate only if this change brings its first caller.
3. Write the tests first, at test level T0, with fixtures from the family's testkit.
4. Write the code. Simulation code goes in an `nvsim` crate and never links Bevy or a GPU.
5. Add the mutation twin: a test that fails when the feature is broken on purpose.
6. Tag the tests with the catalogue items they prove: `covers(&[ids::…])`.
7. Run `cargo xtask guard`, `cargo xtask lint`, `cargo xtask deps` and `mise exec -- cargo nextest run -p <crate>`.
8. If the change adds or alters a reader of game files, it lands only after `cargo xtask game-data` has passed on a machine that has the game ("The game-data lane" in `docs/testing.md`). A new reader adds one test function to the lane. A failure the lane finds becomes a unit test on a generated fixture of the same shape before anything else. State the counts of the summary in the pull request, never a file name or content.
9. Open the pull request with the evidence of the checks.

## Rules

- Write from the spec, not from memory of another implementation.
- A hand-written file stays under 1,500 lines. Split before that.
- No central registry file. One file per entry, discovered at build.

## Done when

- The Task's Done-when commands pass.
- The crate's tests pass offline, without game files.
- The mutation twin fails when the feature is broken and passes when it is not.
- `cargo xtask deps` passes: no forbidden family edge, no Bevy outside the engine.

## Not available yet

- Not available yet: `covers` and the catalogues arrive when tally moves in (phase 2 step 5, after the bootstrap run).
