---
topic: sound
system: records
status: draft
---

# What the record of a sound says and how loud it is heard

## Scope

The sound record (SOUN): which file it plays, how its loudness goes down with the distance, and which of its flags the engine follows. Music, radio, the lines of a dialogue, the echo of a room and the records of the media sets are not here.

## Sources

Pages read for this file. Each is cited by its live address; a saved copy, where there is one, is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| fopdoc, SOUN | https://tes5edit.github.io/fopdoc/Fallout3/Records/SOUN.html | read 2026-12-25 |
| GECK Wiki, GetSoundFlag | https://geckwiki.com/index.php?title=GetSoundFlag | 2026-11-21 |
| GECK Wiki, GetSoundTraitNumeric | https://geckwiki.com/index.php?title=GetSoundTraitNumeric&oldid=14011 | 2026-11-21 |
| GECK Wiki, GetSoundSourceFile | https://geckwiki.com/index.php?title=GetSoundSourceFile&oldid=30217 | 2026-11-21 |
| GECK Wiki, PlaySound3DFromPath | https://geckwiki.com/index.php?title=PlaySound3DFromPath&oldid=37648 | 2026-11-21 |
| GECK Wiki, How to Set Up a Looping Sound | https://geckwiki.com/index.php?title=How_to_Set_Up_a_Looping_Sound&oldid=37962 | 2026-11-21 |
| GECK Wiki, Weapons | https://geckwiki.com/index.php?title=Weapons | 2026-11-21 |

What the script functions do with these fields is in [jip-recipes-and-sounds](../script/jip-recipes-and-sounds.md).

## Claims

**What the record holds**

### C1

- claim: A sound record (SOUN) names its file in the subrecord FNAM. The rest is in SNDD, 36 bytes long, or in the older SNDX, which is as long as the first 12 bytes of SNDD and has the same fields; a record with SNDX has the five points of the curve in ANAM, the reverb number in GNAM and the priority in HNAM.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/SOUN.html
- method: read 2026-12-25; the test `sound.rs` of `nvdata-records` holds the layout against the places of the fields on the page
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A SOUN record in the data files that has neither SNDD nor SNDX, or one of them with another length.

### C2

- claim: FNAM names a file or a folder, and it is relative to the folder `sound` of the game. For a folder, one of the sound files that are straight in it is heard, each as likely as the others.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: that the path of a sound can be a file or a folder is on the page https://geckwiki.com/index.php?title=GetSoundSourceFile&oldid=30217 (saved 2026-11-21). The example on https://geckwiki.com/index.php?title=PlaySound3DFromPath&oldid=37648 (saved 2026-11-21) has its sound files below `Data\Sound`. No page says to which folder FNAM is relative, or how a file of a folder is picked
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A record of the data files whose path names something below the folder of the game and nothing below its folder `sound`; or a sound with a folder that plays its files in turn.

### C3

- claim: The two distances are numbers of 8 bits: the near one counts steps of 5 and the far one steps of 100.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/SOUN.html
- method: read 2026-12-25. The factors are on the page. It does not name the unit: see C9
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two sounds with the far numbers 1 and 2, of which the second is not heard twice as far away.

**How loud it is**

### C4

- claim: The static attenuation is a number of hundredths of a decibel by which the sound is quieter. A positive number makes it quieter, and a negative one takes nothing off.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the page on the record gives the unit and not the direction (https://tes5edit.github.io/fopdoc/Fallout3/Records/SOUN.html, read 2026-12-25). The page https://geckwiki.com/index.php?title=GetSoundTraitNumeric&oldid=14011 (saved 2026-11-21) names the number only
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A sound that is louder in the running game when this number is greater.

### C5

- claim: Up to the near distance a sound is as loud as at its place, and from the far distance on it is silent. Between the two the five points of the curve stand at equal steps, the first at the near distance and the last at the far one, each a percentage of the loudness, with straight lines between them. When all five are 0 or missing, the loudness goes down along one straight line.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the page on the record names the field and does not say this. The page of the GECK Wiki on the sound form is not in the private archive (Open questions). That a sound is not heard beyond the far distance fits the page https://geckwiki.com/index.php?title=Weapons (saved 2026-11-21), where the sound of a distant attack begins there
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A recording of one sound at several distances whose loudness is not on these lines.

### C6

- claim: The flags of a sound are, from the lowest bit: a random shift of the frequency, play at random, environment ignored, random location, loop, menu sound, no place (2D), low-frequency channel, dialogue sound, envelope fast, envelope slow, a radius without direction (2D radius), silent when submerged.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/SOUN.html
- method: read 2026-12-25; the same names stand in the same order on https://geckwiki.com/index.php?title=GetSoundFlag (saved 2026-11-21), which has one more, start at a random position
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sound with only the bit of loop set that is heard once in the running game.

**Which sound is heard**

### C7

- claim: When there are more sounds than voices, the one with the higher priority is heard.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the page on the record names the field and does not say this. The page of the GECK Wiki on the sound form is not in the private archive (Open questions)
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two sounds with different priorities and one free voice, of which the one with the lower number is heard.

### C8

- claim: A sound with the flag of a dialogue sound follows the volume of the voices, one with the flag of a menu sound that of the interface, and every other one that of the effects.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the page on the record names the field and does not say this. The page of the GECK Wiki on the sound form is not in the private archive (Open questions)
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A sound with the flag of a menu sound whose loudness changes with the volume of the effects.

### C9

- claim: The distances of a sound are in game units, the unit of the places of objects.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the page on the record gives the factors of the two numbers and no unit (https://tes5edit.github.io/fopdoc/Fallout3/Records/SOUN.html, read 2026-12-25)
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A sound that can be heard at another distance than 100 game units for each step of the far number.

## Open questions

- Wanted for the private archive, because it probably answers claims C2, C4, C5, C7, C8 and C9: the page of the GECK Wiki on the sound form, https://geckwiki.com/index.php?title=Sound, and the pages on PlaySound and PlaySound3D there. Where they are silent, each of these claims needs an observation request.
- What do the start and the stop time do? The page https://geckwiki.com/index.php?title=GetSoundTraitNumeric&oldid=14011 gives them in minutes and does not say of what.
- Where does a repeating sound begin again? Only the page on looping sounds (https://geckwiki.com/index.php?title=How_to_Set_Up_a_Looping_Sound&oldid=37962) says something: the numbers of the first and the last sample of the loop come from the sound file. The layout has them in the last 8 bytes of SNDD, by the definitions of xEdit, and the public page on the record does not know these bytes.
- What do the frequency shift, the random place, the low-frequency channel, the radius without direction and the reverb number do, and by how much?
