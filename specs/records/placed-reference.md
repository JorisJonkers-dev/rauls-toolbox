---
topic: placed-reference
system: records
status: draft
---

# Where a placed object stands, which way it faces and how large it is

## Scope

How the position and the rotation in the record of a placed object are read: which way the axes point, the unit, the sign of the angles and the order in which they are applied, and what the size in the same record does. The records are REFR, ACHR and ACRE. Enable parents and the nesting of cells are not here.

## Sources

Pages read for this file. Each is cited by its live address; a saved copy, where there is one, is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| fopdoc, DATA of ACHR and ACRE | https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/DATA%20(ACHR,%20ACRE).html | read 2026-12-24 |
| fopdoc, REFR | https://tes5edit.github.io/fopdoc/Fallout3/Records/REFR.html | read 2026-12-24 |
| fopdoc, ACHR | https://tes5edit.github.io/fopdoc/Fallout3/Records/ACHR.html | read 2026-12-26 |
| fopdoc, ACRE | https://tes5edit.github.io/fopdoc/Fallout3/Records/ACRE.html | read 2026-12-26 |
| fopdoc, PGRE | https://tes5edit.github.io/fopdoc/Fallout3/Records/PGRE.html | read 2026-12-26 |
| fopdoc, WRLD | https://tes5edit.github.io/fopdoc/Fallout3/Records/WRLD.html | read 2026-12-24 |
| GECK Wiki, GetExteriorCellState | https://geckwiki.com/index.php?title=GetExteriorCellState&oldid=41302 | 2026-11-21 |
| GECK Wiki, GetLinearVelocityAlt | https://geckwiki.com/index.php?title=GetLinearVelocityAlt&oldid=34875 | 2026-11-21 |
| GECK Wiki, GetDistanceToGround | https://geckwiki.com/index.php?title=GetDistanceToGround&oldid=40067 | 2026-11-21 |
| GECK Wiki, Bethsoft Tutorial Layout | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Layout&oldid=35652 | 2026-11-21 |
| GECK Wiki, Useful Scripts | https://geckwiki.com/index.php?title=Useful_Scripts&oldid=35731 | 2026-11-21 |
| GECK Wiki, GetHeadingAngleX | https://geckwiki.com/index.php?title=GetHeadingAngleX&oldid=33419 | 2026-11-21 |
| GECK Wiki, SetActorTiltAngle | https://geckwiki.com/index.php?title=SetActorTiltAngle&oldid=19752 | 2026-11-21 |
| GECK Wiki, GetAngleEx | https://geckwiki.com/index.php?title=GetAngleEx&oldid=33298 | 2026-11-21 |
| GECK Wiki, Bethsoft Tutorial Finalize and Connect | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Finalize_and_Connect&oldid=32819 | 2026-11-21 |
| GECK Wiki, Bethsoft Tutorial Lighting | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Lighting&oldid=16312 | 2026-11-21 |
| GECK Wiki, GetBaseScale | https://geckwiki.com/index.php?title=GetBaseScale&oldid=39755 | 2026-11-21 |
| GECK Wiki, SetCreatureBaseScale | https://geckwiki.com/index.php?title=SetCreatureBaseScale&oldid=27236 | 2026-11-21 |
| GECK Wiki, Checking if a Mod is affecting an Object | https://geckwiki.com/index.php?title=Checking_if_a_Mod_is_affecting_an_Object&oldid=34729 | 2026-11-21 |

## Claims

**Where it stands**

### C1

- claim: The position and the rotation of a placed character or creature (ACHR, ACRE) are the subrecord DATA of its record: six 32-bit floats, in the order position X, Y, Z and rotation X, Y, Z. The record of any other placed object (REFR) has a subrecord with the same name for its position and rotation, and the pages do not give its layout.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/DATA%20(ACHR,%20ACRE).html
- method: read 2026-12-24. The page on REFR (https://tes5edit.github.io/fopdoc/Fallout3/Records/REFR.html) lists the subrecord and gives no layout
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A DATA subrecord of an ACHR or ACRE record in the data files that is not 24 bytes long.

### C2

- claim: Positions are in game units. An exterior cell is a square of 4096 units, and the grid number of the cell on an axis is the position on that axis divided by 4096 and rounded down.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetExteriorCellState&oldid=41302
- method: read; page last edited 2026-10-20, saved 2026-11-21; the rule is in the example of the page
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An exterior reference in the data files whose position, divided in this way, is not in the cell that holds it, for more than a few references per plugin.

### C3

- claim: One metre is 70 game units as far as the physics of the game goes: the page gives a speed of a tenth of a metre per second as 7 units per second.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLinearVelocityAlt&oldid=34875
- method: read; page last edited 2024-04-30, saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An object that falls freely in the original with an acceleration that no reading of the gravity setting fits at 70 units per metre.

### C4

- claim: The Z axis points up: the page on the distance to the ground measures it downwards along Z.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDistanceToGround&oldid=40067
- method: read; page last edited 2026-04-10, saved 2026-11-21; the tutorial on layout (https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Layout&oldid=35652) calls Z the vertical axis
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A player who is moved to a greater Z and is lower than before.

### C5

- claim: X grows to the east and Y to the north.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the page on the worldspace record (https://tes5edit.github.io/fopdoc/Fallout3/Records/WRLD.html, read 2026-12-24) names the fields of the map bounds, the north-west and the south-east cell, each X then Y, without saying which way the numbers grow. Rung 2: the request placed-axes-from-map-bounds reads them.
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A worldspace in the data files whose north-west map cell has a greater X or a smaller Y than its south-east cell.

### C12

- claim: The DATA of a REFR has the layout of C1.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page read gives the layout of this subrecord. The layout of this repository (crates/nvdata-records/layouts/fnv/refr.json) has it as six floats and names the xEdit definitions as its basis. Rung 2: the request placed-rotation-unit reads the size and the values of all three kinds.
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A DATA subrecord of a REFR record in the data files that is not 24 bytes long, or whose first two floats are not in the cell that holds the record for more than a few exterior records per plugin.

**Which way it turns**

### C6

- claim: The angle about Z is 0 along +Y and grows clockwise seen from above: at the angle a, the front of an object points along X = sin a and Y = cos a. Script functions give the angle in degrees.
- tag: documented
- source: https://geckwiki.com/index.php?title=Useful_Scripts&oldid=35731
- method: read; page last edited 2024-09-22, saved 2026-11-21. Two scripts on the page work this out in the same way; a sentence below the second says that a greater angle moves an object anti-clockwise round the player, which contradicts both scripts and is taken for a slip
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A player turned to the angle 90 who walks forward and whose Y grows, or whose X falls.

### C7

- claim: A positive angle about X turns the front of an object down: looking down gives the player a positive angle about X.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHeadingAngleX&oldid=33419
- method: read; page last edited 2023-08-13, saved 2026-11-21; read from the example that turns the player to a target, and the same in https://geckwiki.com/index.php?title=Useful_Scripts&oldid=35731
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A player who looks at the ground and has a negative angle about X.

### C8

- claim: A positive angle about Y tilts an object to its left, and one about X tilts it to the front. The page says it of actors.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorTiltAngle&oldid=19752
- method: read; page last edited 2021-03-02, saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor given a tilt of 20 about Y who leans to the right.

### C9

- claim: The three signs of C6 to C8 are one rule: each angle turns the object clockwise, seen from the positive end of the axis towards the origin. In the usual notation, where a positive turn is anti-clockwise, the stored angles are negative.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: this is a conclusion from C6 to C8. The page on REFR of Oblivion at UESP seems to say it outright, to judge by the summary of a web search on 2026-12-24; the page refuses automated requests, no saved copy exists, and so it was not read. Rung 3: the request placed-rotation-order measures it.
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An object with only an angle about Y whose top leans to its right.

### C10

- claim: The three angles are applied about the fixed axes of the world, first the one about Z, then the one about Y, last the one about X.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the pages on GetAngleEx and SetAngleEx (https://geckwiki.com/index.php?title=GetAngleEx&oldid=33298) know two readings of the angles, about the axes of the world and about those of the object, and give no order. The page on REFR of Oblivion at UESP seems to give this order, by the same summary as in C9; it was not read. No page on Fallout 3 or New Vegas was found that gives an order. Rung 3: the request placed-rotation-order measures it.
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The result of the request placed-rotation-order fits another of the six orders, whatever the signs are.

### C11

- claim: In the plugin file the angles are in radians.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the page on the subrecord leaves the unit open; the layout of this repository (crates/nvdata-records/layouts/fnv/refr.json) calls the fields radians and names the xEdit definitions as its basis. Rung 2: the request placed-rotation-unit counts the values.
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An angle in a DATA subrecord of the data files that is greater than 7 or smaller than -7 in more than a few records.

**How large it is**

### C13

- claim: The record of a placed object (REFR), character (ACHR), creature (ACRE) and grenade (PGRE) can have the subrecord XSCL, one 32-bit float that is the size of that one reference.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/REFR.html
- method: read 2026-12-26; the same row is on https://tes5edit.github.io/fopdoc/Fallout3/Records/ACHR.html, https://tes5edit.github.io/fopdoc/Fallout3/Records/ACRE.html and https://tes5edit.github.io/fopdoc/Fallout3/Records/PGRE.html. The pages give the type and a name and no rule
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An XSCL subrecord in the data files that is not 4 bytes long.

### C14

- claim: A reference without XSCL is as large as its model, as if it had the size 1.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the pages of claim C13 list the subrecord as one that can be there and do not say what counts without it.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A reference without XSCL that is drawn larger or smaller than its model in the original.

### C15

- claim: The size belongs to one reference and not to its object: one placed door is made larger or smaller to fit its frame, and what is seen of it changes.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Finalize_and_Connect&oldid=32819
- method: read; page last edited 2023-03-30, saved 2026-11-21; it says so of the editor
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two references to one object with different sizes that look equally large in the original.

### C16

- claim: The size multiplies everything of the model, along all three axes alike and around the place of the reference: what is drawn, and what is solid. The place itself is not multiplied.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: it is one number, so no axis can have its own, and the tutorial of claim C15 shows that it changes what is seen. No page that was read names the point that stays where it is, and none says that a solid shape follows. Rung 3: not asked yet, see the open questions.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: In the original, a wall of the size 2 that a player walks into before or behind the place where it is drawn, or whose foot is not where the foot of the same wall of the size 1 is.

### C17

- claim: For a placed light the same action in the editor changes how far it shines.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Lighting&oldid=16312
- method: read; page last edited 2018-10-06, saved 2026-11-21. Whether the editor writes XSCL for it, or another subrecord, is not on the page
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two references to one light with different sizes in the editor that light equally far.

### C18

- claim: In a plugin file the size is above 0. No limit upwards is known.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: a script can give a reference the size 0, and then nothing of it is seen (https://geckwiki.com/index.php?title=Checking_if_a_Mod_is_affecting_an_Object&oldid=34729, last edited 2024-02-27, saved 2026-11-21), so 0 has a meaning in play. The page of the function SetScale seems to name limits; it refuses automated requests, no saved copy exists, and so it was not read. Summaries of a web search on 2026-12-26 speak of a tenth and of ten. Rung 2: not asked yet, see the open questions.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An XSCL in the data files that is 0 or less.

### C19

- claim: A character and a creature have a size of their own as well, in the record of who they are: for a character it is the height. It is read and set apart from the size of the reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseScale&oldid=39755
- method: read; page last edited 2026-03-29, saved 2026-11-21; https://geckwiki.com/index.php?title=SetCreatureBaseScale&oldid=27236 (last edited 2021-06-05, saved 2026-11-21) says that one changes every creature of that kind and the other a single reference
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A creature whose reference is given another size in play, and whose other references change with it.

### C20

- claim: A character or creature is as large as both sizes multiplied.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the pages of claim C19 keep the two apart and do not say how they come together.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A creature with 2 in both places that is not four times as large as its model in the original.

## Open questions

- In which order are the angles applied (claims C9 and C10)? The request is [placed-rotation-order](../observations/placed-rotation-order.md). The page that seems to answer it for Oblivion, https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/REFR, is wanted for the private archive.
- Do X and Y point east and north (claim C5)? The request is [placed-axes-from-map-bounds](../observations/placed-axes-from-map-bounds.md).
- Are the angles in the file in radians (claim C11)? The request is [placed-rotation-unit](../observations/placed-rotation-unit.md).
- Do actors follow the same order? They have no angle about Y in play, and the scripts of claim C6 turn them about their own X axis after the turn about Z. The request placed-rotation-order asks it for objects only.
- What exactly grows with the size, and around which point (claim C16)? One object placed three times, with the sizes 0.5, 1 and 3, on a flat floor, answers it for the picture, and a player who walks into each of them for the solid shape. No request is written for it yet.
- Between which numbers can a size be (claim C18)? Counting the values of XSCL in the data files answers what is used. What the game does with more is on the page https://geckwiki.com/index.php?title=SetScale, which is wanted for the private archive, like https://geckwiki.com/index.php?title=GetScale. No request is written for it yet.
