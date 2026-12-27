---
id: nif-surface-third-slot
spec: nif/surfaces
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-26
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: count-of-surfaces-2026-12-27
runs: 2
reproduced-by: none
---

# Observation: what the third texture of a set is

## Question

Does the number of the shader, with the flags for faces and hair, say what the third texture is?

## Hypothesis

Shader 14 and the flag of a face go with a skin, the flag of hair with a hair texture, and everything else with a glow.

## Tried above

- rung 1: the description names glow, skin and hair for the slot, and no rule (spec C21).

## Inputs

Read every mesh of each game as data. For each shape whose set has a third path, take its group: `face` with shader 14 or bit 10 of the first flags, `hair` with bit 18 and not in the first group, `other`. Take the last letters of the file name behind the last underline, before the dot: `g` for a glow, `sk` for a skin, `hl` for hair, anything else as `none`. Count each pair. Write down no name of a file.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| root | enum | none | Which of the two games the files are from |
| group | enum | none | face, hair or other |
| ending | enum | none | g, sk, hl or none |
| shapes | count | shapes | Shapes with this pair |

## Expected

In each root and group at least nine of ten shapes with an ending have the one of the hypothesis: `sk`, `hl` and `g`.

## Proved wrong by

A group with at least ten shapes that have one of the three endings, in which another of the three is as frequent as that of the hypothesis, or more frequent.

## Result

Supported. Read on 27 December 2026 with `nvdata-nif`: every model of both games, loose and in archives. The two runs gave the same numbers.

| root | group | g | sk | hl | none |
| --- | --- | ---: | ---: | ---: | ---: |
| New Vegas | face | 0 | 238 | 0 | 1 |
| New Vegas | hair | 0 | 0 | 159 | 0 |
| New Vegas | other | 3,603 | 46 | 1 | 238 |
| Fallout 3 | face | 0 | 117 | 0 | 0 |
| Fallout 3 | hair | 0 | 0 | 158 | 0 |
| Fallout 3 | other | 2,935 | 17 | 0 | 92 |

None of the 63 shapes of the group `other` whose texture is that of a skin has a glow colour above 0, so none of them glows by it.
