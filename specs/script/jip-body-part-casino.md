---
topic: jip-body-part-casino
system: script
status: draft
---

# JIP LN NVSE script functions: body-part data and casinos

## Scope

The functions of the JIP LN plugin filed under the families body-part data and casino, in the order of the register. 29 names.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetBodyPartData | https://geckwiki.com/index.php?title=GetBodyPartData | 2026-11-21 |
| GECK Wiki, SetBodyPartData | https://geckwiki.com/index.php?title=SetBodyPartData | 2026-11-21 |
| GECK Wiki, GetBodyPartDataRagdoll | https://geckwiki.com/index.php?title=GetBodyPartDataRagdoll | 2026-11-21 |
| GECK Wiki, SetBodyPartDataRagdoll | https://geckwiki.com/index.php?title=SetBodyPartDataRagdoll | 2026-11-21 |
| GECK Wiki, GetBodyPartDataSkeleton | https://geckwiki.com/index.php?title=GetBodyPartDataSkeleton | 2026-11-21 |
| GECK Wiki, SetBodyPartDataSkeleton | https://geckwiki.com/index.php?title=SetBodyPartDataSkeleton | 2026-11-21 |
| GECK Wiki, GetBodyPartDataHasPart | https://geckwiki.com/index.php?title=GetBodyPartDataHasPart | 2026-11-21 |
| GECK Wiki, GetBodyPartName | https://geckwiki.com/index.php?title=GetBodyPartName | 2026-11-21 |
| GECK Wiki, SetBodyPartName | https://geckwiki.com/index.php?title=SetBodyPartName | 2026-11-21 |
| GECK Wiki, GetBodyPartFlag | https://geckwiki.com/index.php?title=GetBodyPartFlag | 2026-11-21 |
| GECK Wiki, SetBodyPartFlag | https://geckwiki.com/index.php?title=SetBodyPartFlag | 2026-11-21 |
| GECK Wiki, GetBodyPartReplacementModel | https://geckwiki.com/index.php?title=GetBodyPartReplacementModel | 2026-11-21 |
| GECK Wiki, SetBodyPartReplacementModel | https://geckwiki.com/index.php?title=SetBodyPartReplacementModel | 2026-11-21 |
| GECK Wiki, GetBodyPartTraitForm | https://geckwiki.com/index.php?title=GetBodyPartTraitForm | 2026-11-21 |
| GECK Wiki, SetBodyPartTraitForm | https://geckwiki.com/index.php?title=SetBodyPartTraitForm | 2026-11-21 |
| GECK Wiki, GetBodyPartTraitNumeric | https://geckwiki.com/index.php?title=GetBodyPartTraitNumeric | 2026-11-21 |
| GECK Wiki, SetBodyPartTraitNumeric | https://geckwiki.com/index.php?title=SetBodyPartTraitNumeric | 2026-11-21 |
| GECK Wiki, GetCasinoBJ17Stand | https://geckwiki.com/index.php?title=GetCasinoBJ17Stand | 2026-11-21 |
| GECK Wiki, SetCasinoBJ17Stand | https://geckwiki.com/index.php?title=SetCasinoBJ17Stand | 2026-11-21 |
| GECK Wiki, GetCasinoBJPayout | https://geckwiki.com/index.php?title=GetCasinoBJPayout | 2026-11-21 |
| GECK Wiki, SetCasinoBJPayout | https://geckwiki.com/index.php?title=SetCasinoBJPayout | 2026-11-21 |
| GECK Wiki, GetCasinoMaxWinnings | https://geckwiki.com/index.php?title=GetCasinoMaxWinnings | 2026-11-21 |
| GECK Wiki, SetCasinoMaxWinnings | https://geckwiki.com/index.php?title=SetCasinoMaxWinnings | 2026-11-21 |
| GECK Wiki, GetCasinoNumDecks | https://geckwiki.com/index.php?title=GetCasinoNumDecks | 2026-11-21 |
| GECK Wiki, SetCasinoNumDecks | https://geckwiki.com/index.php?title=SetCasinoNumDecks | 2026-11-21 |
| GECK Wiki, GetCasinoShufflePercent | https://geckwiki.com/index.php?title=GetCasinoShufflePercent | 2026-11-21 |
| GECK Wiki, SetCasinoShufflePercent | https://geckwiki.com/index.php?title=SetCasinoShufflePercent | 2026-11-21 |
| GECK Wiki, GetCasinoReelStops | https://geckwiki.com/index.php?title=GetCasinoReelStops | 2026-11-21 |
| GECK Wiki, SetCasinoReelStops | https://geckwiki.com/index.php?title=SetCasinoReelStops | 2026-11-21 |

## Claims

**Body-part data of a creature**

### C1

- claim: `GetBodyPartData` takes creature, a base form, and returns its body-part data form; it is meant for base forms and not for references. With later plugin versions it also accepts NPC base forms, for which it always returns the default body-part data (form id 1D). The player's base object (form id 7) gets the default as well, while the player reference uses a dedicated one (form id 1C). It came from the older Lutana plugin. `SetBodyPartData` takes creature and bodyPartData and replaces the creature's body-part data; loaded references show the change only after a 3D update.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBodyPartData
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBodyPartData (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetBodyPartData` on an ordinary NPC base form returns a form other than the one with id 1D.

### C2

- claim: `GetBodyPartDataRagdoll` takes bodyPartData and returns the ragdoll it uses; `SetBodyPartDataRagdoll` takes bodyPartData and newRagDoll. `GetBodyPartDataSkeleton` takes bodyPartData and returns the path of its skeleton model as a string; `SetBodyPartDataSkeleton` takes bodyPartData and modelPath.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBodyPartDataRagdoll
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBodyPartDataRagdoll (saved 2026-11-21), https://geckwiki.com/index.php?title=GetBodyPartDataSkeleton (saved 2026-11-21), https://geckwiki.com/index.php?title=SetBodyPartDataSkeleton (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetBodyPartDataSkeleton` with a new path, `GetBodyPartDataSkeleton` on the same data returns the old path.

**Parts**

### C3

- claim: The body-part type ids of these functions run 0 to 14: 0 torso, 1 and 2 the heads, 3 and 4 the left arm parts, 5 and 6 the right arm parts, 7 to 9 the left leg parts, 10 to 12 the right leg parts, 13 brain, 14 weapon. `GetBodyPartDataHasPart` takes bodyPartData and partID and returns 1 when the data has a part of that type.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBodyPartDataHasPart
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetBodyPartDataHasPart` returns 1 for id 2 on body-part data that has only one head.

### C4

- claim: `GetBodyPartName` takes bodyPartData and partID and returns the name of that part as a string; `SetBodyPartName` takes bodyPartData, partID and newName.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBodyPartName
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBodyPartName (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetBodyPartName` after `SetBodyPartName` returns the earlier name.

### C5

- claim: `GetBodyPartFlag` takes bodyPartData, partID and flagID (0 to 6) and returns 1 or 0. `SetBodyPartFlag` takes the same and newValue (0 or 1) and returns the flag. The flags are 0 severable, 1 inverse-kinematics data, 2 inverse-kinematics data for biped, 3 explodable, 4 inverse-kinematics data marks the head, 5 inverse-kinematics head tracking, 6 explodable absolute.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBodyPartFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBodyPartFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A part that the editor shows as severable gives 0 for flag 0.

### C6

- claim: `GetBodyPartReplacementModel` takes bodyPartData and partID and returns the path of the limb replacement model of that part as a string. `SetBodyPartReplacementModel` takes bodyPartData, partID and modelPath.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBodyPartReplacementModel
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBodyPartReplacementModel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path set with `SetBodyPartReplacementModel` is not what `GetBodyPartReplacementModel` returns.

**Part traits**

### C7

- claim: `GetBodyPartTraitForm` takes bodyPartData, partID and traitID (0 to 5) and returns a form; `SetBodyPartTraitForm` takes the same and newValue (a form) and returns the value. Trait 0 is the explosion type for severing, 1 the explosion type for exploding, 2 the generic debris for severing, 3 the generic debris for exploding, 4 the blood spurt or decal impact data for severing and 5 the same for exploding.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBodyPartTraitForm
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBodyPartTraitForm (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 3 of a part returns a form that is not the one shown as its explodable debris in the editor.

### C8

- claim: `GetBodyPartTraitNumeric` takes bodyPartData, partID and traitID (0 to 18) and returns a float; `SetBodyPartTraitNumeric` takes the same and newValue and returns a float. The traits are 0 actor value code, 1 damage multiplier, 2 health percent, 3 chance to hit, 4 maximum tracking angle, 5 severable debris count, 6 severable debris scale, 7 severable decal count, 8 explosion chance, 9 limb replacement scale, 10 explodable debris count, 11 explodable debris scale, 12 explodable decal count, 13 to 15 local translation x, y, z, and 16 to 18 local rotation x, y, z.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBodyPartTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBodyPartTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 1 of a part with a double damage multiplier returns a number other than 2.

**Casinos**

### C9

- claim: `GetCasinoBJ17Stand` takes casino and reports with 1 or 0 whether the dealer keeps a soft 17 without drawing; `SetCasinoBJ17Stand` takes casino and value (0 or 1). `GetCasinoBJPayout` gives the ratio paid on a blackjack, as a float; `SetCasinoBJPayout` takes casino and payout. `GetCasinoMaxWinnings` returns the maximum winnings as an integer; `SetCasinoMaxWinnings` takes casino and maxWinnings. `GetCasinoNumDecks` returns the number of decks used for blackjack as an integer; `SetCasinoNumDecks` takes casino and numDecks. All came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCasinoBJ17Stand
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCasinoBJ17Stand (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCasinoBJPayout (saved 2026-11-21), https://geckwiki.com/index.php?title=SetCasinoBJPayout (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCasinoMaxWinnings (saved 2026-11-21), https://geckwiki.com/index.php?title=SetCasinoMaxWinnings (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCasinoNumDecks (saved 2026-11-21), https://geckwiki.com/index.php?title=SetCasinoNumDecks (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: At a casino form where the dealer stands on soft 17 in play, `GetCasinoBJ17Stand` returns 0.

### C10

- claim: `GetCasinoShufflePercent` takes casino and returns, as a float, how much of the decks is used up before a reshuffle, where 1.0 means all of it; `SetCasinoShufflePercent` takes casino and percToShuffle. `GetCasinoReelStops` takes casino and symbol (1 to 7) and gives, as an integer, the number of stops of that symbol on a reel of the slot machine; `SetCasinoReelStops` takes casino, symbol and numStops. Symbol 7 is the winning symbol, and the stops of one reel must add up to 14. All came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCasinoShufflePercent
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCasinoShufflePercent (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCasinoReelStops (saved 2026-11-21), https://geckwiki.com/index.php?title=SetCasinoReelStops (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetCasinoReelStops` for symbols whose stops add up to 14, a reel does not show them with those counts.

## Compatibility notes

The form ids written in the first claim are small fixed numbers of the base game's own main file; they are not load-order dependent and stay valid with wide form ids (ADR 0049).

## Open questions

- What does the plugin do when the stops set for a slot machine reel do not add up to 14? The pages only say they must.
- What range is allowed for the shuffle percentage beyond the example of 1.0 for all decks?
