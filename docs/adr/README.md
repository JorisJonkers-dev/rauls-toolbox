# Architecture decision records

An ADR records one decision: what was chosen, why, and what it costs. A merged ADR is the
record. The plan ([../PLAN.md](../PLAN.md)) says what to build; the ADRs say why it is built
that way.

## When to write one

Write an ADR only when all three hold:

1. **Hard to reverse.** Changing your mind later costs real work.
2. **Surprising without context.** A later reader would ask why it was done this way.
3. **A real trade-off.** There were genuine alternatives and one was picked for stated reasons.

If one of the three is missing, do not write an ADR. Small decisions that still need a record
go into a shared record such as [0001-founding-decisions.md](0001-founding-decisions.md).

## Names

- While the repository is local only, files are numbered in sequence: `NNNN-slug.md`.
- After publication, a new ADR starts as a Decision issue and its file is named by that issue
  number: `<issue>-slug.md`. Two parallel branches then never pick the same number.
- Existing files are not renamed.

This is decision 35 of the plan.

## Status words

| Status | Meaning |
| --- | --- |
| Proposed | Written, not yet agreed by the owner |
| Accepted | Agreed. The repository follows it. |
| Accepted, with an open part | Agreed, and one named part is still open in [../open-decisions.md](../open-decisions.md) |
| Superseded by NNNN | Replaced. The file stays, with a pointer to its replacement. |

An accepted ADR is not edited to change its decision. Write a new ADR that supersedes it, and
change the plan in the same commit.

## Format

Each file has a title, then `Status`, `Date`, and the sections Context, Decision, Consequences
and Alternatives considered. Keep it short. Use the words of [../../GLOSSARY.md](../../GLOSSARY.md).

## Finding one

There is no hand-kept index, because a central list is a file every decision would edit. List
this folder; the file names say what each record is about. The founding record
[0001-founding-decisions.md](0001-founding-decisions.md) maps the plan's numbered decisions to
their ADRs.

ADRs that mention "old ADR-NNNN" refer to the records of the retired `rauls-trusty-toolbox`
repository, not to files in this folder.
