---
topic: rooms-and-lamps
system: light
status: draft
---

# The light of a room and its lamps

## Scope

What the records of New Vegas and Fallout 3 say about the light inside: the light of a cell, the template that it takes values from, the lamps, and what a placed lamp has of its own. It also says what a script can read and set of them. The light outside comes with the weather and is not here, nor how much light falls on a person, which is claim C10 of [noticing](../actors/noticing.md). Which reference is switched on is in [jip-references-1](../script/jip-references-1.md) and [showoff-misc](../script/showoff-misc.md).

## Sources

Pages read for this file. The wiki pages were read as saved copies ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Read |
| --- | --- | --- |
| fopdoc, CELL of New Vegas | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html | 2026-12-26 |
| fopdoc, CELL of Fallout 3 | https://tes5edit.github.io/fopdoc/Fallout3/Records/CELL.html | 2026-12-26 |
| fopdoc, LGTM of New Vegas | https://tes5edit.github.io/fopdoc/FalloutNV/Records/LGTM.html | 2026-12-26 |
| fopdoc, LGTM of Fallout 3 | https://tes5edit.github.io/fopdoc/Fallout3/Records/LGTM.html | 2026-12-26 |
| fopdoc, LIGH of New Vegas | https://tes5edit.github.io/fopdoc/FalloutNV/Records/LIGH.html | 2026-12-26 |
| fopdoc, LIGH of Fallout 3 | https://tes5edit.github.io/fopdoc/Fallout3/Records/LIGH.html | 2026-12-26 |
| fopdoc, REFR of New Vegas | https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html | 2026-12-26 |
| fopdoc, REFR of Fallout 3 | https://tes5edit.github.io/fopdoc/Fallout3/Records/REFR.html | 2026-12-26 |
| UESP, CELL of Oblivion | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL | saved 2026-11-21 |
| GECK Wiki, Bethsoft Tutorial Lighting | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Lighting | saved 2026-11-21 |
| GECK Wiki, Interior Emittance | https://geckwiki.com/index.php?title=Interior_Emittance | saved 2026-11-21 |
| GECK Wiki, Adding lights to models in NifSkope | https://geckwiki.com/index.php?title=Adding_lights_to_models_in_NifSkope | saved 2026-11-21 |
| GECK Wiki, GetInteriorLightingTraitNumeric | https://geckwiki.com/index.php?title=GetInteriorLightingTraitNumeric | saved 2026-11-21 |
| GECK Wiki, SetInteriorLightingTraitNumeric | https://geckwiki.com/index.php?title=SetInteriorLightingTraitNumeric | saved 2026-11-21 |
| GECK Wiki, GetLightingTemplateTraitNumeric | https://geckwiki.com/index.php?title=GetLightingTemplateTraitNumeric | saved 2026-11-21 |
| GECK Wiki, SetLightingTemplateTraitNumeric | https://geckwiki.com/index.php?title=SetLightingTemplateTraitNumeric | saved 2026-11-21 |
| GECK Wiki, GetLightingTemplateCell | https://geckwiki.com/index.php?title=GetLightingTemplateCell | saved 2026-11-21 |
| GECK Wiki, SetLightingTemplateCell | https://geckwiki.com/index.php?title=SetLightingTemplateCell | saved 2026-11-21 |
| GECK Wiki, GetCellLightingTemplate | https://geckwiki.com/index.php?title=GetCellLightingTemplate | saved 2026-11-21 |
| GECK Wiki, SetCellLightingTemplate | https://geckwiki.com/index.php?title=SetCellLightingTemplate | saved 2026-11-21 |
| GECK Wiki, GetCellFlag | https://geckwiki.com/index.php?title=GetCellFlag | saved 2026-11-21 |
| GECK Wiki, SetCellFlag | https://geckwiki.com/index.php?title=SetCellFlag | saved 2026-11-21 |
| GECK Wiki, GetLightTraitNumeric | https://geckwiki.com/index.php?title=GetLightTraitNumeric | saved 2026-11-21 |
| GECK Wiki, SetLightTraitNumeric | https://geckwiki.com/index.php?title=SetLightTraitNumeric | saved 2026-11-21 |
| GECK Wiki, GetLightFlag | https://geckwiki.com/index.php?title=GetLightFlag | saved 2026-11-21 |
| GECK Wiki, SetLightFlag | https://geckwiki.com/index.php?title=SetLightFlag | saved 2026-11-21 |
| GECK Wiki, GetRadius | https://geckwiki.com/index.php?title=GetRadius | saved 2026-11-21 |
| GECK Wiki, SetRadius | https://geckwiki.com/index.php?title=SetRadius | saved 2026-11-21 |

Not in the archive, and asked for: the pages Light, Lighting Template, External Emittance and Cell Common Data of the GECK Wiki. They describe the windows of the editor, so they may say what a value means. Until they are there, a meaning that only they can give is a hypothesis here.

## Claims

**The light of a room**

### C1

- claim: A cell can state a light of ten values: the colour of the light around, the colour of one directed light, the colour of the fog, the near and the far distance of the fog, two whole numbers for the direction of the directed light, one named XY and one named Z, how strong the directed light is, called its fade, the distance at which drawing ends, and the power of the fog. Both games have the same ten.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html
- method: read 2026-12-26; also read https://tes5edit.github.io/fopdoc/Fallout3/Records/CELL.html (read 2026-12-26), https://geckwiki.com/index.php?title=GetInteriorLightingTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cell whose light has a value that is none of these ten.

### C2

- claim: Only a room uses that light, a cell that lies in no worldspace. A cell of a worldspace has the light of its weather, whatever its record says.
- tag: hypothesis
- source: none
- method: not requested yet: give a cell outside a red light and look at a white wall there; for Oblivion a page says it: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL (saved 2026-11-21)
- tried: rung 1: the pages on the two games describe the field and not who uses it.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A cell outside that changes its look with the light in its record.

### C3

- claim: The two numbers for the direction are degrees, and they say where the light goes: XY around the vertical axis, clockwise from north, and Z up. So a light with 270 for Z comes from straight above.
- tag: hypothesis
- source: none
- method: the request room-shadows measures the direction for five pairs of numbers. The files speak for it: of the 421 rooms of both games in one with a directed light and with numbers that are not both 0, Z points down by more than 17 degrees in 336 and up by as much in 51 (observation lights-of-rooms). With the other reading most rooms would be lit from under their floor
- tried: rung 1: the pages name the two values and give no unit.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A directed light that turns by another angle than the difference between the two numbers, or a room with 270 for Z whose ceiling is lighter than its floor.

### C4

- claim: The last three values, the fade, the end of drawing and the power of the fog, can be missing in a record. Then the room does not say them, and whoever draws takes a value of its own. A script that asks for one gets 0.
- tag: hypothesis
- source: none
- method: not requested yet: count the lengths of the field in the masters, on rung 2
- tried: rung 1: the layout of the field in nvdata-records allows a shorter field; the pages show the ten values without a word on their number.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script that asks such a room for its fade and gets another number than 0.

### C5

- claim: A room can be marked to behave like the outside.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html
- method: read 2026-12-26; also read https://geckwiki.com/index.php?title=GetCellFlag (saved 2026-11-21), which gives the mark the number 7
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cell whose mark 0x80 means something else.

### C6

- claim: A room that behaves like the outside has a sky, a sun and the weather of its own climate, and the light of that weather takes the place of the light of the room.
- tag: hypothesis
- source: none
- method: the request room-like-outside; for Oblivion a page says that such a room uses the climate that it names: https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/CELL (saved 2026-11-21)
- tried: rung 1: the pages on the two games name the mark and say nothing more.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Such a room whose walls keep the colour of its own light at noon and at midnight.

### C7

- claim: The directed light of a room throws no shadow.
- tag: hypothesis
- source: none
- method: the request room-shadows
- tried: rung 1: no saved page speaks of shadows inside.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A pillar in a room without a lamp that throws a shadow.

**Templates**

### C8

- claim: A template of light is a record of its own with the same ten values. Both games have it.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/LGTM.html
- method: read 2026-12-26; also read https://tes5edit.github.io/fopdoc/Fallout3/Records/LGTM.html (read 2026-12-26), https://geckwiki.com/index.php?title=GetLightingTemplateTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A template with a value that a room does not have.

### C9

- claim: A room can name a template, and nine marks say which values it takes from there: the light around (1), the directed light (2), the colour of the fog (4), its near distance (8), its far distance (0x10), the direction (0x20), the fade (0x40), the end of drawing (0x80) and the power of the fog (0x100). Every other value is its own.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html
- method: read 2026-12-26; also read https://tes5edit.github.io/fopdoc/Fallout3/Records/CELL.html (read 2026-12-26); the page calls the field the inheritance
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A room with a template and no mark that has the look of the template.

### C10

- claim: The one mark for the direction stands for both numbers of it.
- tag: hypothesis
- source: none
- method: not requested yet: a room with that mark alone, whose template turns both numbers
- tried: rung 1: there are ten values and nine marks, and the page gives one mark the name of the direction.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: With this mark one of the two numbers still comes from the room.

### C11

- claim: A room whose template no plugin has, or whose template cannot be read, has its own values, whatever its marks say.
- tag: hypothesis
- source: none
- method: a choice of this project: a damaged record costs the light that it holds and never the room
- tried: rung 1: no page says what the game does with a missing template.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: none: it is a rule about damaged data and not a statement about the original.

**Lamps**

### C12

- claim: A lamp is a record with a time, a radius, a colour, marks, an exponent for how its light falls off, an angle of view, a value and a weight for one that can be carried, a fade, and perhaps a sound and a model. Both games have the same fields.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/LIGH.html
- method: read 2026-12-26; also read https://tes5edit.github.io/fopdoc/Fallout3/Records/LIGH.html (read 2026-12-26), https://geckwiki.com/index.php?title=GetLightTraitNumeric (saved 2026-11-21). The page for New Vegas gives the subrecord of the fade another name than the page for Fallout 3; the layout in nvdata-records has the name of the second
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A lamp whose radius is in no field of its record.

### C13

- claim: The marks of a lamp are: dynamic (1), can be carried (2), takes light away (4), flickers (8), off at the start (0x20), flickers slowly (0x40), pulses (0x80), pulses slowly (0x100), a spot (0x200), a spot with a shadow (0x400).
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/LIGH.html
- method: read 2026-12-26; also read https://tes5edit.github.io/fopdoc/Fallout3/Records/LIGH.html (read 2026-12-26), https://geckwiki.com/index.php?title=GetLightFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A lamp with the mark 0x80 that shines evenly.

### C14

- claim: A script can also read and set two marks by the numbers 11 and 12, for a colour that shifts and for one that shifts slowly. The page of the record does not list them.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLightFlag
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Mark 11 of a lamp that is set and changes nothing in the picture.

### C15

- claim: How bright a lamp is follows from the distance divided by the radius: full at the lamp, nothing at the radius and beyond, and in between one minus that share raised to the exponent. The fade multiplies the whole, and a lamp that states none has the fade 1. All of it is counted in the numbers that the files and the screen have, with 1 for the byte 255, as in C33: a grey lamp of 64 with the fade 2 shows a white wall close by as 128.
- tag: hypothesis
- source: none
- method: the request lamp-falloff
- tried: rung 1: the page of the record names the radius, the exponent and the fade and says nothing of how they work together; the page of Light is not in the archive.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A wall outside the radius that a lamp lights, two lamps with the exponents 1 and 4 that light a wall at half the radius alike, or a fade of 2 that makes the number of a wall less or more than twice as large.

### C16

- claim: A lamp that takes light away takes as much as it would give without that mark.
- tag: hypothesis
- source: none
- method: the request lamp-falloff has one such lamp
- tried: rung 1: the pages give the mark a name and no more.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A wall that is as bright with such a lamp as without it.

### C17

- claim: A lamp that flickers changes its brightness without a pattern that repeats, and one that pulses goes up and down evenly. The slow marks do the same at a lower speed. The colour stays.
- tag: hypothesis
- source: none
- method: the request lamp-flicker
- tried: rung 1: the pages give the marks names and no numbers.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A pulsing lamp whose brightness jumps.

### C18

- claim: A lamp inside a model that names the record of a lamp is off at the start when that record has the mark for it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Adding_lights_to_models_in_NifSkope
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A model whose lamp shines although the record is marked.

### C19

- claim: The same holds for a lamp that is placed: with that mark it is dark although its reference is switched on, until a script takes the mark away.
- tag: hypothesis
- source: none
- method: the request lamp-falloff has one such lamp
- tried: rung 1: the only page that says what the mark does speaks of lamps inside models.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A placed lamp with the mark that lights a wall when the game starts.

**A placed lamp**

### C20

- claim: A reference can have a number for the radius of its own. A script reads the radius of a reference of any type and sets it, and the number is made when the reference had none.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html
- method: read 2026-12-26; also read https://tes5edit.github.io/fopdoc/Fallout3/Records/REFR.html (read 2026-12-26), https://geckwiki.com/index.php?title=SetRadius (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRadius (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A radius that a script sets for a reference without one, and that reads back as another number.

### C21

- claim: The number of the reference is added to the radius of its lamp. It is below 0 where the light goes less far there than elsewhere.
- tag: observed
- source: observation:lights-of-rooms
- method: counted in the plugins of both games in one, read as data: 22,927 placed lamps state the number, 8,129 of them one below 0, and the sum is above 0 for every single one. The least number is 0.925 times the radius of its lamp, below 0
- tried: rung 1: the page of the record names the field and gives no meaning. A tutorial says that a placed light has its default radius until somebody makes that larger or smaller: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Lighting (saved 2026-11-21).
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A placed lamp whose number is further below 0 than its lamp has radius, or one with the number 100 on a lamp with 200 that does not reach 300 units.

### C22

- claim: Placed lamps are switched on and off while playing, as when a generator replaces a dim light by a bright one.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Lighting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A lamp that is disabled by a script and still lights its room.

### C23

- claim: A reference can name a lamp or a region as the source of its glow. What glows then takes its colour and its brightness from there.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html
- method: read 2026-12-26; also read https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Lighting (saved 2026-11-21), https://geckwiki.com/index.php?title=Interior_Emittance (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A beam of light that keeps its white colour after a source was named.

### C24

- claim: For a placed lamp the source of the glow changes the look of its model and not the light that it throws.
- tag: hypothesis
- source: none
- method: not requested yet: a red lamp with a blue one as its source, before a white wall
- tried: rung 1: the two tutorials speak of glows, beams, particles and windows only.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A wall that the lamp of that test lights blue.

**What a script reads and sets**

### C25

- claim: A script reads and sets each of the values of a room, of a template and of a lamp by a number, the marks of a lamp, the template of a room, and the radius of a reference or a lamp. The numbers and the names are in the specs of the extenders.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetInteriorLightingTraitNumeric
- method: read; page saved 2026-11-21; claims C2 and C4 of [jip-cell](../script/jip-cell.md), C10 to C12 of [jip-land-leveled-light-loadscreen-lock](../script/jip-land-leveled-light-loadscreen-lock.md), C17 of [johnnyguitar-forms-and-files](../script/johnnyguitar-forms-and-files.md) and C9 of [johnnyguitar-markers-shaders-nodes](../script/johnnyguitar-markers-shaders-nodes.md)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A value of a room that was set and reads back as it was before.

### C26

- claim: What is read of a room is its own value, also where a mark says that it comes from the template.
- tag: hypothesis
- source: none
- method: not requested yet: a room with all nine marks, read before and after its template is changed
- tried: rung 1: the page names the cell and not the template.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The function gives the value of the template.

### C27

- claim: A change counts at once, for every room and every lamp that it concerns.
- tag: hypothesis
- source: none
- method: not requested yet: set the light around of the room in which the player stands and look at a wall
- tried: rung 1: the pages say that a value is set and not when it is seen.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A room that changes its look only when the player comes back.

### C28

- claim: A part of a colour is a whole number from 0 to 255, and the two numbers for the direction and the radius of a lamp are whole numbers too. A fraction is dropped, and what is too small or too large becomes the nearest number that fits. The own radius of a reference keeps its fraction.
- tag: hypothesis
- source: none
- method: not requested yet: set 300 and 12.7 and read them back
- tried: rung 1: the functions take and give numbers with a fraction, and the record has whole ones, but for the radius of a reference.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A red of 12.7 that reads back as 12.7.

### C29

- claim: A value that a script has set is kept in the save.
- tag: hypothesis
- source: none
- method: a choice of this project; the pages do not say whether the extenders keep it, and that of SetRadius says that it can depend on the type of the reference
- tried: rung 1: the pages of the functions, all read.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: none: it is a rule of this project for its own saves.

### C30

- claim: A template can name a cell from which it copies its values. A script reads and sets that cell.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetLightingTemplateCell
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetLightingTemplateCell (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives the cell that was set and the template has other values than that one.

### C31

- claim: No plugin states such a cell. While a template has one, its ten values are those that the cell itself has, also when they change later, and not those that the cell takes from a template. A value that a script sets for the template by itself goes before.
- tag: hypothesis
- source: none
- method: not requested yet: name a cell, change the light around of that cell, and read the template
- tried: rung 1: the record of a template has no field for a cell; the pages say that values are copied and not when.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A template that keeps the old value after its cell was changed.

### C32

- claim: The radius of a reference to a lamp reads as the whole one, that of the lamp with the number of the reference in it, and one that a script sets is the whole one too. For a reference that is no lamp it is the number alone, and 0 without one.
- tag: hypothesis
- source: none
- method: not requested yet: read the radius of a placed lamp without the field and of one with it
- tried: rung 1: the page of GetRadius says that it gives the radius of a reference and not what a reference without one gives.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: GetRadius gives 0 for a placed lamp that shines, or a number below 0.

### C33

- claim: In a room a surface shows its own colour multiplied by one sum: the light around, the directed light as far as it falls on the surface straight, and every lamp by its fade, its curve and the same angle. All of it is counted in the numbers that the files and the screen have, with 1 for the byte 255, as outside (claim C36 of [weather and climate](../weather/weather-climate-and-day.md)). A lamp takes part outside too. The sum may be more than 1.
- tag: hypothesis
- source: none
- method: the request lights-of-a-room-added
- tried: rung 1: the pages of the records name the values and say nothing of how they come together.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two equal lamps at the same distance from a white wall that show it with another number than twice that of one.

### C34

- claim: The fog of a room is mixed with what is behind it in the same numbers. So half of the way into the fog shows the number in the middle between the two.
- tag: hypothesis
- source: none
- method: the request lights-of-a-room-added
- tried: rung 1: the pages name the colour, the two distances and the power of the fog and give no curve.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A black wall in half of a grey fog of 128 that shows another number than 64.

### C35

- claim: Colour, exponent, angle and fade of a placed lamp are always those of the lamp.
- tag: hypothesis
- source: none
- method: not requested yet: the page of the reference has no field for any of them
- tried: rung 1: the page of the record lists the fields of a reference, and only the radius is among them.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two references to one lamp with different colours.

### C36

- claim: The light of a lamp with a model is at the node of that model whose name is `AttachLight`, with or without a number behind it. A lamp whose model has no such node, and one without a model, shines from the place of its reference.
- tag: hypothesis
- source: none
- method: rung 2, 2026-12-28: counted in the player's files of a Tale of Two Wastelands. Of 28,028 placed lamps 1,043 have a model, one of 38. 13 of those models have a node with that name and 3 one with a number behind it, and 871 of the lamps have one of the 16. In 10 of them the node is not at the foot: 102 units over that of a burning barrel, which stands 603 times, and 224 units beside the middle of an alarm light that turns. The request `lamp-in-its-model` asks the games
- tried: rung 1: no page that was read says it for these two games. A search finds advice of modders of older and newer games of the family, who put a node with this name where the light of a torch shall be
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A lamp whose model has such a node two metres over its foot, and that lights a wall the most beside its foot.

### C37

- claim: An effect that is placed without a source for its glow, such as a beam of light, is white.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Lighting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A beam of light without a source that has the colour of its texture alone in a room with coloured light.

### C38

- claim: With a region as the source of a glow it is the colour of the sunlight in the weather of that region that counts, also in a room. The weather changes the glow with the hour.
- tag: documented
- source: https://geckwiki.com/index.php?title=Interior_Emittance
- method: read; page saved 2026-11-21
- tried: rung 1: the page says which of the colours of a weather to change for a glow in a room, and not which weather of a region with several counts.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A window in a room that keeps its colour when the sunlight of the weather of its region is changed.

### C39

- claim: A sheet of light in the air whose lamp is brighter than white adds no more to the picture than white would, times its alpha. What is above white is cut off for each colour alone, so a bright orange gets yellower.
- tag: hypothesis
- source: none
- method: not requested yet: a request needs a sheet with a lamp of twice the white before a black wall, once in each of the two kinds of picture that the settings of the game offer
- tried: rung 1: a picture with 8 bits for each colour takes no number above 1, neither from a shader nor for its mixture, by the rules of every graphics interface (Vulkan specification, chapter Framebuffer, Blending). Which kind of picture the game has while it draws such a sheet is said by no page that was read. Counted in a Tale of Two Wastelands installation: about 2,445 of 7,560 placed beams with a lamp name one whose colour times its fade is above white `[observed]`
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A sheet with an alpha of a tenth and a lamp of four times the white that adds more than 26 of 255 to a black wall.

## Open questions

- Which weather counts for the glow of a region that has several while no player is there.
- Which way a spot points, seen from the reference that is placed, and whether its angle is the whole width of the cone. The request `lamp-falloff` records both.
- What the time of a lamp and the mark "dynamic" do. The page of the record gives the names.
- What a room looks like that states no light and names no template. This project then says nothing of its light, and whoever draws takes a light of its own.
- Whether models of the games have lamps inside.
- Whether the light of an alarm light goes round with the node that its animation turns.
