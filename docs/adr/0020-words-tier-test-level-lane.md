# 0020: One meaning per word: tier, test level, Lane

- Status: Accepted
- Date: 2026-12-13
- Plan: decision 36

## Context

The plan used "tier" for three things: what may happen with a source's code (Home, A, B, Mixed,
C), how much a test needs (T0 to T4), and who may take a Task (`agent`, `human-only`,
`needs-owner`). Rules are written in these words and agents act on them. "A tier B file" and "a
tier 2 test" in one sentence invite a wrong reading.

## Decision

- **Tier** means a source tier only.
- Tests have **test levels**, T0 to T4.
- The issue field that says who may take a Task is the **Lane**.

[GLOSSARY.md](../../GLOSSARY.md) carries the definitions.

## Consequences

- The plan, the issue forms, the Project fields and the documents use the three words this way.
- The names T0 to T4 stay, so nextest profiles and CI lanes keep short names.
- "Lane" is also used loosely for a CI job group ("the nightly data lane"). In issues it means
  the field.
- These words end up in field names and labels on GitHub, which are tedious to rename later.

## Alternatives considered

- **Always qualify**: "source tier", "test tier", "work tier". Rejected: the bare word would
  still slip in.
- **Leave it to context.** Rejected.
