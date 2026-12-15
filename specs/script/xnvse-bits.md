---
topic: xnvse-bits
system: script
status: draft
---

# xNVSE script functions: bits, shifts and flag masks of forms

## Scope

The functions of the script extender that work on single bits and whole 32-bit masks, and the functions that read and write the flag masks of forms, actors, eyes, hair and armour. The bit operators of the expression language are in xnvse-expressions.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetBit | https://geckwiki.com/index.php?title=GetBit | 2026-11-21 |
| GECK Wiki, SetBit | https://geckwiki.com/index.php?title=SetBit | 2026-11-21 |
| GECK Wiki, ClearBit | https://geckwiki.com/index.php?title=ClearBit | 2026-11-21 |
| GECK Wiki, LeftShift | https://geckwiki.com/index.php?title=LeftShift | 2026-11-21 |
| GECK Wiki, RightShift | https://geckwiki.com/index.php?title=RightShift | 2026-11-21 |
| GECK Wiki, LogicalAnd | https://geckwiki.com/index.php?title=LogicalAnd | 2026-11-21 |
| GECK Wiki, LogicalOr | https://geckwiki.com/index.php?title=LogicalOr | 2026-11-21 |
| GECK Wiki, LogicalXor | https://geckwiki.com/index.php?title=LogicalXor | 2026-11-21 |
| GECK Wiki, LogicalNot | https://geckwiki.com/index.php?title=LogicalNot | 2026-11-21 |
| GECK Wiki, GetFlagsLow | https://geckwiki.com/index.php?title=GetFlagsLow | 2026-11-21 |
| GECK Wiki, GetFlagsHigh | https://geckwiki.com/index.php?title=GetFlagsHigh | 2026-11-21 |
| GECK Wiki, SetFlagsLow | https://geckwiki.com/index.php?title=SetFlagsLow | 2026-11-21 |
| GECK Wiki, SetFlagsHigh | https://geckwiki.com/index.php?title=SetFlagsHigh | 2026-11-21 |
| GECK Wiki, GetActorBaseFlagsLow | https://geckwiki.com/index.php?title=GetActorBaseFlagsLow | 2026-11-21 |
| GECK Wiki, GetActorBaseFlagsHigh | https://geckwiki.com/index.php?title=GetActorBaseFlagsHigh | 2026-11-21 |
| GECK Wiki, SetActorBaseFlagsLow | https://geckwiki.com/index.php?title=SetActorBaseFlagsLow | 2026-11-21 |
| GECK Wiki, SetActorBaseFlagsHigh | https://geckwiki.com/index.php?title=SetActorBaseFlagsHigh | 2026-11-21 |
| GECK Wiki, GetEyesFlags | https://geckwiki.com/index.php?title=GetEyesFlags | 2026-11-21 |
| GECK Wiki, SetEyesFlags | https://geckwiki.com/index.php?title=SetEyesFlags | 2026-11-21 |
| GECK Wiki, GetHairFlags | https://geckwiki.com/index.php?title=GetHairFlags | 2026-11-21 |
| GECK Wiki, SetHairFlags | https://geckwiki.com/index.php?title=SetHairFlags | 2026-11-21 |
| GECK Wiki, GetEquipmentSlotsMask | https://geckwiki.com/index.php?title=GetEquipmentSlotsMask | 2026-11-21 |
| GECK Wiki, SetEquipmentSlotsMask | https://geckwiki.com/index.php?title=SetEquipmentSlotsMask | 2026-11-21 |
| GECK Wiki, GetEquipmentBipedMask | https://geckwiki.com/index.php?title=GetEquipmentBipedMask | 2026-11-21 |
| GECK Wiki, SetEquipmentBipedMask | https://geckwiki.com/index.php?title=SetEquipmentBipedMask | 2026-11-21 |

## Claims

**Single bits and whole masks**

### C1

- claim: `GetBit` takes BitMask (integer) and BitIndex (integer) and returns 1 when that bit of the mask is set and 0 when it is clear. Bits count from 0. The page warns against an index above 20, because larger values pass through a number conversion and come out unreliable.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBit
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetBit 5 2` returns 0, or `GetBit 5 1` returns 1.

### C2

- claim: `SetBit` takes Target (integer), BitToSet (integer) and NewBitValue (flag) and returns Target with that one bit set, or cleared when NewBitValue is 0. Bits count from 0 to 31. The page advises against touching bits above 29 because of sign and conversion trouble. The function returns the new number; it does not change a variable.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetBit
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetBit 0 3 1` returns a value other than 8.

### C3

- claim: The page of `SetBit` describes clearing as optional but writes NewBitValue without the mark for an optional argument. Whether a call with two arguments compiles is not settled.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetBit
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script with `SetBit 0 3` compiles, or does not.

### C4

- claim: `ClearBit` takes ValueToChange (integer) and BitToClear (integer) and returns the value with that bit cleared.
- tag: documented
- source: https://geckwiki.com/index.php?title=ClearBit
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `ClearBit 15 0` returns a value other than 14.

### C5

- claim: `LeftShift` takes Value (integer) and ShiftAmount (integer) and returns the 32-bit value moved left by that many bits. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=LeftShift
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `LeftShift 1 4` returns a value other than 16.

### C6

- claim: `RightShift` takes two integers, the value and the number of bits, and returns the 32-bit value moved right by that many bits. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=RightShift
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `RightShift 16 4` returns a value other than 1.

### C7

- claim: `LogicalAnd` takes two integers and returns the bitwise AND of the two as 32-bit values. Despite its name it works bit by bit. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=LogicalAnd
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `LogicalAnd 6 3` returns a value other than 2.

### C8

- claim: `LogicalOr` takes two integers and returns their bitwise OR as 32-bit values. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=LogicalOr
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `LogicalOr 6 3` returns a value other than 7.

### C9

- claim: `LogicalXor` takes two integers and returns their bitwise exclusive OR as 32-bit values. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=LogicalXor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `LogicalXor 6 3` returns a value other than 5.

### C10

- claim: `LogicalNot` takes one integer and returns it with every one of its 32 bits inverted. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=LogicalNot
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `LogicalAnd (LogicalNot 0) 255` returns a value other than 255.

**Flags of any form**

### C11

- claim: `GetFlagsLow` takes an optional form, Target, and may be called on a reference. It returns an integer mask: the first sixteen of the form's record flags. Any kind of form is accepted.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFlagsLow
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns bits above bit 15.

### C12

- claim: `GetFlagsHigh` takes the same arguments as `GetFlagsLow` and returns the second sixteen record flags, numbered again from bit 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFlagsHigh
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a form flagged as multibound, bit 15 of the result is clear.

### C13

- claim: `SetFlagsLow` takes FlagsBitMask (integer) and an optional form, Target, may be called on a reference, and returns nothing. It replaces the whole first set of sixteen flags by the mask: bits not in the mask are cleared.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetFlagsLow
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetFlagsLow 0` on a form, `GetFlagsLow` on it returns a value other than 0.

### C14

- claim: `SetFlagsHigh` takes FlagsBitMask (integer) and an optional form, Target, and replaces the whole second set of sixteen flags in the same way.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetFlagsHigh
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetFlagsHigh` returns a mask that differs from the one written.

### C15

- claim: In the first set the reference page gives these meanings: bit 0 the form comes from a master file; bit 5 deleted; bit 7 turn off fire; bit 8 inaccessible; bit 9 casts shadows, is on the local map or has motion blur, by kind of form; bit 10 quest item, or persistent for a reference; bit 11 initially disabled; bit 12 ignored; bit 13 no voice filter; bit 15 visible when distant. Bit 6 has five meanings by kind of form, among them a constant global and a reference hidden from the local map. Bits 2, 3, 4 and 14 are run-time state of the original program and a script should leave them alone.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFlagsLow
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quest item's form has bit 10 clear, or a form from a plugin that is not a master has bit 0 set.

### C16

- claim: In the second set the page gives: bit 0 random animation start or high-priority LOD; bit 1 dangerous, or off limits for an interior cell, or radio station for a talking activator; bit 2 compressed; bit 3 cannot wait here, or dead; bit 9 obstacle or no AI acquire; bits 10, 11 and 14 navmesh generation (filter, bounding box, ground); bit 12 not shown in the Pip-Boy, or reflected by water; bit 13 usable by children, or refracted by water; bit 15 multibound. Bits 5 and 8 are run-time state.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFlagsHigh
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cell where waiting is forbidden has bit 3 of the second set clear.

**Flags of actor base forms**

### C17

- claim: `GetActorBaseFlagsLow` takes an optional actor base form and may be called on a reference instead. It returns an integer mask of the first sixteen flags of the actor's base data.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorBaseFlagsLow
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call on a female character's reference returns an even number.

### C18

- claim: `GetActorBaseFlagsHigh` takes the same arguments and returns the second sixteen flags of the actor's base data, numbered from bit 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorBaseFlagsHigh
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns bits above bit 15.

### C19

- claim: `SetActorBaseFlagsLow` takes FlagsMask (integer) and an optional actor base form, may be called on a reference, and returns nothing. It replaces the first set of base flags by the mask. The page warns that setting bits of unknown meaning can cause erratic behaviour.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorBaseFlagsLow
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetActorBaseFlagsLow` returns a mask that differs from the one written.

### C20

- claim: `SetActorBaseFlagsHigh` takes FlagsMask (integer) and an optional actor base form and replaces the second set of base flags by the mask.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetActorBaseFlagsHigh
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetActorBaseFlagsHigh` returns a mask that differs from the one written.

### C21

- claim: First set, for a character: bit 0 female, bit 1 essential, bit 2 face preset of character creation, bit 3 respawns, bit 4 stats calculated automatically, bit 7 level follows the player's by a multiplier, bit 9 no low-level processing, bit 11 no blood spray, bit 12 no blood decal. For a creature bits 1, 3, 7, 9, 11 and 12 mean the same, and bit 0 is biped, bit 4 swims, bit 5 flies, bit 6 walks, bit 15 no head.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorBaseFlagsLow
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An essential character's mask has bit 1 clear.

### C22

- claim: The two blood bits are stored inverted against the editor's check boxes: the bit is 1 when the actor has no spray or no decal. Bit 8 was once described as "uses a template", but reads 0 both on a templated base form and on a form used as a template.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorBaseFlagsLow
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Bit 8 reads 1 on a base form that takes its data from a template.

### C23

- claim: Second set, for a character: bit 4 no melee attacks in VATS, bit 6 can be of any race, bit 7 service prices calculated automatically, bit 10 cannot be knocked down, bit 11 cannot be pushed, bit 14 does not turn to track with the head. For a creature bits 4, 10, 11 and 14 mean the same, and bit 0 no right arm, bit 1 no left arm, bit 2 no combat in water, bit 3 no shadow, bit 5 allows dialogue with the player, bit 6 cannot open doors, bit 7 immobile, bit 8 tilts front and back, bit 9 tilts left and right, bit 12 can be pickpocketed, bit 13 ghost, bit 15 invulnerable.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorBaseFlagsHigh
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A creature marked immobile has bit 7 of the second set clear.

**Flags of eyes and hair**

### C24

- claim: `GetEyesFlags` takes an eyes form and returns an integer mask: bit 0 playable, bit 1 not for male characters, bit 2 not for female characters.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEyesFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The mask of playable eyes is even.

### C25

- claim: `SetEyesFlags` takes an eyes form first and FlagsMask (integer) second, and replaces the eyes' flags by the mask. It returns nothing. Note the order: form first, where the actor and form flag setters take the mask first.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEyesFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with the mask first compiles and sets the flags.

### C26

- claim: `GetHairFlags` takes a hair form and returns an integer mask: bit 0 playable, bit 1 not for male characters, bit 2 not for female characters, bit 3 fixed colour.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHairFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The mask of a hair form with fixed colour has bit 3 clear.

### C27

- claim: `SetHairFlags` takes a hair form first and FlagsMask (integer) second, and replaces the hair's flags by the mask. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetHairFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetHairFlags` returns a mask that differs from the one written.

**Masks of equipment**

### C28

- claim: `GetEquipmentSlotsMask`, short form `GetESM`, takes an optional base form, ToGetMaskOf, and may be called on a reference, whose base form is then used. It returns an integer mask of the body slots the item occupies. Bit numbers are the slot numbers that `GetEquippedObject` uses and the editor's slot list shows: 0 is the head, 11 is eyeglasses, 19 is the third body add-on.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquipmentSlotsMask
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For an item that takes the eyeglasses slot, bit 11 of the result is clear.

### C29

- claim: `SetEquipmentSlotsMask`, short form `SetESM`, takes BitMask (integer) and an optional base form, ToSetSlotsOf, and may be called on a reference. It replaces the item's slot mask. Its page writes an integer result named like the mask; `GetEquipmentSlotsMask` after the call is the reliable way to read it back.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEquipmentSlotsMask
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetEquipmentSlotsMask` returns a mask that differs from the one written.

### C30

- claim: `GetEquipmentBipedMask`, short form `GetEBM`, takes an armour form, ToGetMaskOf, and returns an integer mask of the armour's general flags: bit 2 has a backpack, bit 3 medium armour, bit 5 power armour, bit 6 not playable, bit 7 heavy armour. The other bits are unused or unknown.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquipmentBipedMask
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For an armour marked as power armour, bit 5 of the result is clear.

### C31

- claim: `SetEquipmentBipedMask`, short form `SetEBM`, takes NewBitMask (integer) and an armour form, ToModify, and replaces the armour's general flags by the mask. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEquipmentBipedMask
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call `GetEquipmentBipedMask` returns a mask that differs from the one written.

## Open questions

- What `GetBit` and `SetBit` do with an index of 32 or more, and whether the documented limits (20 and 29) are hard or only advice.
- Whether `RightShift` fills with zeros or with the sign bit for a negative value, and what a shift by 32 or more gives.
- Whether a change by `SetFlagsLow`, `SetFlagsHigh` or the actor flag setters is stored in the save or lasts for the session only.
- Whether the equipment and flag setters act on the base form for every reference of it at once, and whether worn items update.
- The opcodes of these functions. The reference pages state none.
