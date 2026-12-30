---
topic: furniture
system: nif
status: draft
---

# Marks of furniture in mesh files

## Scope

Where people sit, lie and lean on a piece of furniture: the marks in its mesh file, how its record switches them on, and how a mark and the animation of sitting down give the place where somebody rests. The files are those of Fallout 3 and New Vegas (container version 20.2.0.7, second user version up to 34). Which animation somebody plays at a mark is in [idles-of-a-person](../actors/idles-of-a-person.md), and when he goes there in [tasks-of-a-person](../actors/tasks-of-a-person.md).

Left out are the marks of the later games, which have other fields, and what somebody does with a workbench or a radio.

## Sources

| Page | Address | Read |
| --- | --- | --- |
| NifTools, the description of the format (GPL-3.0), revision 292bb940. Names, orders and sizes were taken from it, and none of its wording. | https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml | 2026-12-28 |
| fopdoc, FURN. It names the field `MNAM` and says nothing of its bits. | https://tes5edit.github.io/fopdoc/FalloutNV/Records/FURN.html | 2026-12-28 |

What was counted in the files is in the observation [furniture-marks](../observations/furniture-marks.md).

## Claims

### C1

- claim: The marks of a model stand in one block of the type `BSFurnitureMarker`: the name of extra data, a count of 32 bits, and for each mark three numbers of 32 bits, an angle of 16 bits and two numbers of 8 bits, 16 bytes in all.
- tag: documented
- source: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml
- method: read, 2026-12-28; the 178 blocks of the setup in [furniture-marks](../observations/furniture-marks.md) have no byte more and none less
- tried: rung 1
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A block of this type that these fields do not use up exactly.

### C2

- claim: The three numbers are a place in units, from the node that names the block. In every file that was read this is the root, and most roots have no place of their own; where one has, the place counts for the marks as it does for what is drawn.
- tag: hypothesis
- source: none
- method: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml calls them an offset and does not say from what. That the root names the block is counted in [furniture-marks](../observations/furniture-marks.md). That its place counts is seen from how people sit in pictures of this engine, and not measured in the original
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person of the original who sits beside a chair whose root is turned by a quarter, and on it when the turn of the root is left out.

### C3

- claim: The angle counts in thousandths of a radian, clockwise from +Y as seen from above, as the turn of a placed thing does. It is where somebody looks who begins to sit down.
- tag: hypothesis
- source: none
- method: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml calls it an orientation and names no unit. The numbers in [furniture-marks](../observations/furniture-marks.md): none is above 6,283, and nearly all are a multiple of a quarter of a turn in this unit. With this sense of the turn, a mark behind a chair looks at the chair
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person of the original who sits down with his face away from the chair.

### C4

- claim: The first of the two small numbers is the kind of the mark. The animations ask for it with `GetFurnitureMarkerID`. The second one is always the same.
- tag: hypothesis
- source: none
- method: https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml says that each stands for one of the files that show a mark in the editor, and that both seem to be the same. Both are the same in every mark of [furniture-marks](../observations/furniture-marks.md), and the conditions of the animations name the same numbers
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mark whose kind the function does not give back in the original.

### C5

- claim: The first four bytes of the field `MNAM` of a record of furniture are bits. The bit with the number n, counted from the lowest, switches the mark with the number n of the model on, in the order of the file.
- tag: hypothesis
- source: none
- method: https://tes5edit.github.io/fopdoc/FalloutNV/Records/FURN.html calls the field the flags of the marks. Of the records in [furniture-marks](../observations/furniture-marks.md) none has all marks of its model off, and only a few have a bit beyond the last mark
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person of the original on a mark whose bit is not set.

### C6

- claim: Bit 31 of that field says that people lie on the piece, and bit 30 that they sit. A mark is where the feet of somebody are who begins to sit or lie down, not where he rests.
- tag: hypothesis
- source: none
- method: the bits go with the kind of thing in [furniture-marks](../observations/furniture-marks.md). For the feet, see C7
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A piece with bit 31 for which `GetSitting`, and not `GetSleeping`, answers.

### C7

- claim: Somebody rests where the animation of sitting down ends. That animation moves the root of the skeleton over the ground, some fifty units for a chair, and turns the node below the root, whose name ends in ` NonAccum`. The pose in which he rests after it moves the root nowhere and begins with that node turned otherwise. The difference of the two turns, about the upright, is how far his body has turned; for a chair that one comes to from the side it is a quarter. The way of the root is the difference of its places at the end and at the start: the animations for a chair begin at the origin, the one for a stool begins 41 units behind it, and the animations of getting up begin where those of sitting down end.
- tag: hypothesis
- source: none
- method: that the files hold these movements is counted in [furniture-marks](../observations/furniture-marks.md). That the game puts the body there is seen from pictures of this engine, in which everybody whom it was looked at for sits on the seat and looks where the chair does
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person of the original who rests elsewhere than the way from his mark says.

## Open questions

- Whether the size of a placed chair makes the way of the animation longer. The first version makes the place of the mark longer and not the way.
- What the bits from the last mark up to bit 29 say, and what a piece is with neither bit 30 nor bit 31.
- Where somebody rests for whom the files have no way in. The first version leaves him standing at the mark.
- Whether somebody else can have the mark on which somebody has died, and how the fall of the dead one begins. Request: [furniture-of-the-dead](../observations/furniture-of-the-dead.md).
