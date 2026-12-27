---
topic: what-is-seen
system: records
status: draft
---

# Which model an object shows when it lies in the world

## Scope

A placed reference names an object, and the record of the object names one model or more. This says which of them is seen where the reference stands. Where it stands and how it is turned is in [placed-reference](placed-reference.md). What somebody wears or holds, people and creatures, trees and the textures of a single reference are not here.

## Sources

Pages read for this file on 2026-12-27. The pages of the GECK Wiki come from saved copies. Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| fopdoc, SCOL | https://tes5edit.github.io/fopdoc/Fallout3/Records/SCOL.html | read 2026-12-27 |
| fopdoc, ALCH | https://tes5edit.github.io/fopdoc/Fallout3/Records/ALCH.html | read 2026-12-27 |
| fopdoc, AMMO | https://tes5edit.github.io/fopdoc/Fallout3/Records/AMMO.html | read 2026-12-27 |
| fopdoc, NOTE | https://tes5edit.github.io/fopdoc/Fallout3/Records/NOTE.html | read 2026-12-27 |
| fopdoc, CHIP | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CHIP.html | read 2026-12-27 |
| fopdoc, CCRD | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CCRD.html | read 2026-12-27 |
| fopdoc, CMNY | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CMNY.html | read 2026-12-27 |
| fopdoc, IMOD | https://tes5edit.github.io/fopdoc/FalloutNV/Records/IMOD.html | read 2026-12-27 |
| fopdoc, WEAP | https://tes5edit.github.io/fopdoc/FalloutNV/Records/WEAP.html | read 2026-12-27 |
| fopdoc, ARMO | https://tes5edit.github.io/fopdoc/Fallout3/Records/ARMO.html | read 2026-12-27 |
| fopdoc, ARMA | https://tes5edit.github.io/fopdoc/Fallout3/Records/ARMA.html | read 2026-12-27 |
| fopdoc, the parts of a model | https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/Model.html | read 2026-12-27 |
| GECK Wiki, Weapons | https://geckwiki.com/index.php?title=Weapons&oldid=41177 | 2026-11-21 |
| GECK Wiki, Bethsoft Tutorial Static Collections | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Static_Collections&oldid=38886 | 2026-11-21 |
| GECK Wiki, GetBipedModelPath | https://geckwiki.com/index.php?title=GetBipedModelPath&oldid=26841 | 2026-11-21 |

## Claims

**One model**

### C1

- claim: Food and medicine (ALCH), ammunition (AMMO), notes (NOTE), groups of objects (SCOL), chips (CHIP), playing cards (CCRD), money of the casinos (CMNY) and parts for weapons (IMOD) name one model each, in `MODL`.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/ALCH.html
- method: read; the pages on the other seven types say the same of each, see the table of sources
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record of one of these types with a second model.

### C2

- claim: The model of a group of objects is one file in which all its objects are together. The record also has the objects and where each of them was, and these are not needed to show it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Static_Collections&oldid=38886
- method: read; page last edited 2026-01-08, saved 2026-11-21. It says how the editor puts the objects into a new file, and nothing of what the game does with the rest of the record, so that half is a conclusion
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A group whose file lacks one of its objects, and that shows it in the original.

### C3

- claim: A group stands in the world as one object, like any static one. Its origin is that of the first object that was chosen for it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Static_Collections&oldid=38886
- method: read
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A group of which the original shows a part alone.

**Weapons**

### C4

- claim: A weapon has a default model, and can have one for the world. Where it is placed in the world the second one is seen, when it has one, and else the default one.
- tag: documented
- source: https://geckwiki.com/index.php?title=Weapons&oldid=41177
- method: read; page last edited 2026-09-09, saved 2026-11-21
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A placed weapon with both models that shows the default one in the original.

### C5

- claim: The default model of a weapon is in `MODL` and the one for the world in `MOD4`. `MOD2` is the case of its cartridge and `MOD3` its scope.
- tag: observed
- source: observation:placed-kinds-and-models
- method: see request
- tried: rung 1: the page of fopdoc on WEAP names the case and the scope, and calls the fourth model the effect of the scope, which does not fit what is in the files.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon whose fourth model is no weapon.

**Armour and clothes**

### C6

- claim: An armour (ARMO) and a piece of one (ARMA) have up to four models: `MODL` is what a man wears, `MOD2` what is seen of it in the world for a man, `MOD3` what a woman wears, and `MOD4` what is seen in the world for a woman.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/ARMO.html
- method: read; https://geckwiki.com/index.php?title=GetBipedModelPath&oldid=26841 (last edited 2021-06-04, saved 2026-11-21) has the same four and calls the two for the world those of the ground
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that asks for the ground path of a man and gets another part than `MOD2`.

### C7

- claim: One that lies in the world shows the model for the world of a man, and that of a woman only when it has none for a man.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the pages of claim C6 name both and do not say which one is seen. Rung 2: the request placed-kinds-and-models says that the box of the record is that of `MOD2` as a rule, which is what the editor shows and not what the game does. Rung 3: the request armour-in-the-world is open.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An armour with both that lies in the original and shows `MOD4`.

### C8

- claim: One without a model for the world is not seen where it lies. What is worn is made for a body and would hang in the air.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: nothing on it. Rung 2: the request placed-kinds-and-models counts eight such places in both games. Rung 3: the request armour-in-the-world is open.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Such an armour that the original shows.

**Lists**

### C9

- claim: No placed reference of the two games has a list of objects as what it is, so nothing that lies there is picked when the game runs. Lists fill containers and people.
- tag: observed
- source: observation:placed-kinds-and-models
- method: see request
- tried: rung 1: no page says that a list can be placed, and none that it cannot.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A reference of a plugin that names an LVLI, LVLC or LVLN in `NAME`.

## Open questions

- Which model does an armour in the world show, and does one without a model for the world show anything (claims C7 and C8)? The request is [armour-in-the-world](../observations/armour-in-the-world.md).
- Bodies of things that fell have their own places in `XRGD`, which 111 weapons and 139 armours in New Vegas have. What of them is seen is not asked yet. It matters most for a model with bones: 85 of the 96 placed armours of New Vegas that have one, and 139 of the 155 of Fallout 3, carry `XRGD`, and so do 145 of 147 and 287 of 306 placed things of the type MISC with such a model. `[observed]` by a count of the plugins on 2026-12-27. Without it they have the pose of their file, and some clothes are then drawn a hand above the shelf that they lie on. `[hypothesis]` the first place in it, which is that of the thing itself in all four that were looked at, puts them down.
- A record can name other textures for its model, such as `MODS` and `MO2S`. Nobody here reads them, so such a thing has the textures of its file.
