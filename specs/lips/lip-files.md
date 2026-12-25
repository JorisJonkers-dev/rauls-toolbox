---
topic: lip-files
system: lip
status: draft
---

# The movement of lips

## Scope

What is known of the files that move the lips of who speaks (`.lip`). They lie beside the voices and have the same names.

No public page says what is in them, so there is no reader and nothing here is documented. The claims are the guesses that a first measurement can prove wrong. [The research page](../../docs/research/faces-lips-and-trees.md) says where was searched.

## Sources

| Page | Address | Read |
| --- | --- | --- |
| FaceFXWrapper, the page of a program that makes such files. It says nothing of what is in them. | https://github.com/Nukem9/FaceFXWrapper | 2026-12-26 |

## Claims

### C1

- claim: A file has a start of a fixed size and then a record of a fixed size for each step of time, so its length grows evenly with the length of the voice.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Lengths that lie on no straight line over the lengths of the voices ([lip-length-and-duration](../observations/lip-length-and-duration.md)).

### C2

- claim: The records are whole numbers of 8, 16 or 32 bits, not packed in another way.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: No distance at which the bytes of a file are like themselves ([lip-record-size](../observations/lip-record-size.md)).

### C3

- claim: A record says for each of the 16 shapes of a mouth how strong it is (claim C9 of [face-files](../faces/face-files.md)).
- tag: hypothesis
- source: none
- method: none
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A size of the records that no whole number of values for 16 shapes gives ([lip-record-size](../observations/lip-record-size.md)).

### C4

- claim: Fallout 3 and New Vegas have the same kind of file.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Other results for the two games in the same measurement.
