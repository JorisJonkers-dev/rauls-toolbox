---
id: xnvse-event-handler-first-and-last
spec: script/xnvse-events-1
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

# Observation: which handlers stand in the way for IsEventHandlerFirst and IsEventHandlerLast

## Question

Which other handlers of the same event make IsEventHandlerFirst return 0 for a handler, and which make IsEventHandlerLast do so: those with a greater priority, a smaller one, or an equal one?

## Hypothesis

IsEventHandlerFirst returns 0 when another handler has a greater or an equal priority, and IsEventHandlerLast when another has a smaller or an equal one. So as long as all priorities differ, the first is 1 for the handler that runs first and the last for the one that runs last. With a tie for the greatest number the first is 0 for both, although one of them does run first. The pages of the two functions have the words for lower and higher the wrong way round.

## Tried above

- rung 1: the pages of the two functions state the tests as no handler at a lower or equal priority (first) and at a higher or equal priority (last). The page on the priority system and the page of SetEventHandler state that the greatest number runs first; the priority page adds that handlers with an equal number run in the order in which they were registered. The release notes from 6.2.9 to 6.4.9 name the functions once, when they were added, and correct nothing. The pages were read as saved on 2026-11-21, the release notes on 2026-12-24.
- rung 2: no data file holds the answer.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin. The version of the extender is part of the result. A quest script of a test plugin made by this project, run once after the main menu:

1. Define a test event and register three handlers for it, each a function that notes its place in a shared counter: A with priority 10, B with 5, C with -5.
2. Dispatch the event once and record the order in which the handlers ran. This is the calibration: it must be A, B, C, as the page on the priority system says.
3. Call IsEventHandlerFirst and IsEventHandlerLast for A, B and C, each with its own priority.
4. Register D with priority 10 as well. Repeat steps 2 and 3 for A, B, C and D.
5. Remove D, register E with priority -5. Repeat steps 2 and 3 for A, B, C and E.
6. Last, in a run of its own, call both for A with priority 5, where it is not registered.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| handlers | enum | none | No tie, tie at the greatest number, or tie at the smallest |
| handler | enum | none | A, B, C, D or E |
| priority_asked | int | none | The priority given to the call |
| run_place | order | none | The place of the handler when the event is dispatched |
| is_first | bool | none | What IsEventHandlerFirst returns |
| is_last | bool | none | What IsEventHandlerLast returns |

## Expected

| Handlers | Run in the order | `is_first` is 1 for | `is_last` is 1 for |
| --- | --- | --- | --- |
| A 10, B 5, C -5 | A, B, C | A | C |
| with D 10 | A, D, B, C | none | C |
| with E -5 | A, B, C, E | A | none |

For A with priority 5, where it is not registered, nothing is predicted.

## Proved wrong by

Without a tie, `is_first` is 1 for C or `is_last` is 1 for A: then the pages are right as written and the names mislead. With a tie, a 1 for one or both of the tied handlers: then an equal number does not count, or the order of registration does. This second part is judged on its own and does not touch the first.

## Result

Not run yet.
