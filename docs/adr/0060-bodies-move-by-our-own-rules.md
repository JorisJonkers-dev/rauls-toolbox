# 0060: Bodies move by our own rules over the geometry of parry3d

- Status: Accepted
- Date: 2026-12-25
- Plan: section 6 (it names Rapier for physics), section 8.3 (`nvsim-physics`)
- Related: [first-playable.md](../design/first-playable.md#moving-and-colliding), decisions D1, D13,
  D27, D35 and P18 of [design/README.md](../design/README.md#decisions)

## Context

The simulation decides where a body stands. Every machine of a session has to reach the same bits,
a save has to go on like the game it was made from, and a peer that differs is repaired store by
store. Rapier promises equal results on different systems when its bodies are added and removed in
the same order everywhere. It keeps state between steps that no store of ours holds. A machine that
loaded a save, joined late or was repaired has another history than the host, so that promise does
not cover it.

## Decision

1. `nvsim-physics` uses `parry3d`, the geometry crate of the same family, with its switch for equal
   results. It answers questions about shapes and keeps nothing.
2. How a body walks, climbs a step, slides, falls and jumps is a pure function of our own. It takes
   the place, the body, the wish, the rules and the solids, and gives the new place and body.
3. The solids of a cell are a cache made from the stores, in the order of the ids. They are never
   saved, hashed or sent.
4. The first change proves with 10,000 questions that Linux, macOS and Windows give the same bits.
   When they do not, geometry of our own on whole numbers takes the place of `parry3d`.
5. Rapier can come in later for loose things that fall and roll, on the same shapes. That is a
   decision of its own.

## Consequences

- Saves, joining, repair and prediction need nothing special for bodies.
- The feel of walking is ours to write and to tune, with its corners and edges. A finished
  controller would have given that at once.
- Nothing falls or rolls by itself until a later decision.
- The plan names Rapier in two places. For bodies that walk, this record goes before it.
