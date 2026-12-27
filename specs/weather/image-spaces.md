---
topic: image-spaces
system: weather
status: draft
---

# Image spaces: the colours, the glow and the eye of a place and of a weather

## Scope

What the records of image spaces and of their modifiers say, which of them count in a room and in a worldspace, how a weather changes them in the course of a day, and what the numbers do to the picture. The functions with which a script reads and writes them are in [jip-globals-grass-imagespace-impact](../script/jip-globals-grass-imagespace-impact.md). What a modifier for the sight at night, for a blow or for drink does beside its numbers is not here.

## Claims

**What an image space says**

### C1

- claim: An image space says how the picture of a place looks as a whole. It has four numbers for how the eye gets used to the light (how fast, the brightness that it aims at, the brightest that it takes up, and a radius and passes of a blur that belong to it), one for how strongly things that shine do so, two for the glow of bright spots (its strength and from which brightness on a spot has one), four that are for a machine that cannot do this, a factor for the light of the sun, one each for grass, trees and skin, three more for the glow of a machine that cannot do the first, three for a blow, a colour and a brightness for the sight at night, and the colours: saturation, the average brightness of the contrast, the contrast, the brightness, and a tint with its share.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/IMGS.html
- method: read 2026-12-27
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A number of the record that is none of these.

### C2

- claim: The record has three lengths. One of 152 bytes is whole. One of 148 has no number for skin, so all that follow it stand one number earlier. One of 132 also lacks the four numbers before the last field that no page gives a meaning. The last four bytes are always marks.
- tag: observed
- source: observation:image-space-fields
- method: counted in the plugins of both games, read as data; the numbers are in the observation
- tried: rung 1: the page of the record gives one length.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record of 148 or 132 bytes in the editor whose contrast is not the number that stands one place earlier.

### C3

- claim: The last field has a mark each for saturation, contrast, tint and brightness. A number counts also where its mark is not set.
- tag: hypothesis
- source: none
- method: the request image-space-curve. In both games about half of the records have a number that is not neutral and whose mark is not set, among them the image space of the main worldspace of Fallout 3, and the upper bytes of some hold what looks like rests of memory.
- tried: rung 1: the page of the record names the four marks and says no more.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A picture that is the same with and without a number whose mark is not set.

**What a modifier says**

### C4

- claim: A modifier has 21 numbers of an image space, each as two curves: one by which the number is multiplied, and one that is added after that. A curve is a list of moments with a value each. It has the same kind of curves for a tint and for a colour that covers the picture, each with four values, and for a blur, a doubled picture, a blur that goes out from the middle and one by distance.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/IMAD.html
- method: read 2026-12-27; that the number is multiplied first is from https://geckwiki.com/index.php/ImageSpace_Modifiers, by the extract that a search engine shows of the page; the page itself does not let programs read it
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A modifier with a factor of zero and a sum of one half that gives another value than one half.

### C5

- claim: Of the two numbers for the contrast, the one with the number 18 is the average brightness and the one with 19 is the contrast itself, which is also their order in an image space. Public pages have them the other way round.
- tag: observed
- source: observation:image-space-fields
- method: counted in the plugins of both games, read as data; the numbers are in the observation
- tried: rung 1: the page of the record and the list of traits of the GECK Wiki call 18 the contrast. A contrast of zero makes a picture of one flat grey, and that is what they would say of a day in Fallout 3.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A modifier that sets number 19 to zero and leaves the picture as it was.

### C6

- claim: The moments of a curve go from 0, where the modifier begins, to 1, where it ends. The record says how many seconds that is, and whether the modifier changes at all.
- tag: observed
- source: observation:image-space-fields
- method: counted in the plugins of both games, read as data; the numbers are in the observation
- tried: rung 1: the page of the record names the two fields and gives no unit for the moments.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A modifier of four seconds that is at its end after one.

### C7

- claim: A modifier that does not change has the values of its first moment all the time. The later ones do not count.
- tag: hypothesis
- source: none
- method: the request image-space-modifiers. No modifier that a weather names changes, and nearly all have a second moment whose tint is another one, half of them full blue, which no picture of these games shows.
- tried: rung 1: no page says it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A modifier of a weather whose tint is that of its second moment.

### C8

- claim: Between two moments a value goes in a straight line.
- tag: hypothesis
- source: none
- method: the request image-space-modifiers
- tried: rung 1: no page says it. The editor shows curves as lines, by pictures of it on public pages.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A value half of the way between two moments that is not half of the way between their values.

**Which of them count**

### C9

- claim: The numbers of several modifiers count one after the other. Of their tints the colour is the mean, each weighted by its share, and the share is the highest among them. In the same way with the colour that covers the picture. A tint of a modifier takes the place of that of the image space.
- tag: hypothesis
- source: none
- method: the request image-space-modifiers. The mean and the highest share are from https://geckwiki.com/index.php/ImageSpace_Modifiers, by the extract that a search engine shows of the page; the page itself does not let programs read it. The last sentence is a reading of it.
- tried: rung 1: the extract speaks of the modifiers that are on and not of the tint of the image space.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A picture with an orange image space and a blue modifier of half its share that is not blue.

### C10

- claim: A room names its image space itself, and one without a name has none. The template of its light has no part in it.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html
- method: read 2026-12-27. The page of the template does not name an image space.
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A room without an image space of its own whose picture follows that of another place.

### C11

- claim: A worldspace names its image space, and one that takes this from its parent has that of the parent ([C23](../records/cell-world-land.md)). It counts in the whole worldspace, also where a cell of it names another one.
- tag: hypothesis
- source: none
- method: the request image-space-modifiers. Of the cells outside, 1 in the main plugin of New Vegas and 13 in that of Fallout 3 name one.
- tried: rung 1: the page of the record names the field and the bit. No page says what a cell outside does with its own.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A cell outside whose picture follows the image space that it names.

### C12

- claim: A weather names a modifier for each time of the day. While one time becomes the next, both count, each by its share: of the numbers and of the share of the tint the mean, and of the tint the mean weighted by share. Where a weather names none for midnight that of the night counts, and where it names none for noon that of the day. The game has two faults here, which nobody should see again: those for noon and for midnight are not on when they should be ([C28 and C29](../original-faults/engine-bugs-jip-jg-ttw.md)).
- tag: hypothesis
- source: none
- method: the request image-space-modifiers. Of the 63 weathers in the main plugin of New Vegas 23 name five and lack only midnight, and 17 name the first four. The makers of Tale of Two Wastelands filled in what the weathers of Fallout 3 leave out: by [the count](../observations/image-space-fields.md) 34 of 36 got that of the day for noon, and 34 of 35 that of the night for midnight.
- tried: rung 1: the page of the record names the six fields.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A picture that jumps or loses its tint between the day and the evening.

**What the numbers do to a picture**

### C13

- claim: The colours are done in the numbers of the screen, from 0 to 1, in this order. The brightness of a point is 0.2126 of its red, 0.7152 of its green and 0.0722 of its blue. Saturation: the point goes from its brightness towards its colour by this share, so 0 is grey and more than 1 is more colour. Tint: it goes by the share of the tint towards the colour of the tint multiplied by the brightness of the point. Brightness: all is multiplied by it. Contrast: the distance to the average brightness of the contrast is multiplied by the contrast.
- tag: hypothesis
- source: none
- method: the request image-space-curve. This is one of three formulas that were tried on the same pictures, and it was chosen by the picture: with it New Vegas is warm and sandy, and Fallout 3 is a grey green without a blue shade in the shadows. In numbers of light instead of the screen the tint makes New Vegas dark and brown, and with the tint as a flat colour over the picture both games lose their dark parts.
- tried: rung 1: extracts of https://geckwiki.com/index.php/ImageSpace say that a saturation of 0 is black and white, that a brightness of 0 is darkness and one of 100 is white, that a tint alone cannot wash out a picture, and that its value is how much it covers. They give no order and no formula.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A grey card that shows another number than this arithmetic gives, or the same number with the order of two steps changed.

### C14

- claim: The factor for the sun multiplies the light of the sun and of the moon. The eye then takes back a part of it, because it aims at one brightness of the picture. Which one, and from what it measures, is not known.
- tag: hypothesis
- source: none
- method: the requests image-space-eye and light-of-a-weather. The factor is from https://geckwiki.com/index.php/ImageSpace, by the extract that a search engine shows of the page; the page itself does not let programs read it. In the main weathers it is 1.2 in New Vegas and 2.5 in Fallout 3, and with it and without an eye Fallout 3 is burned out, so something takes it back.
- tried: rung 1: two pages contradict each other on the highest brightness of the eye: one says that it is not used, and one that it is how far the eye changes the picture, with 0 for not at all.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A white card in the sun that stays as it is when the factor is doubled and the eye is off.

### C15

- claim: The glow has the strength of its number, begins at the brightness of its other number, and is wider with a greater radius. It cannot be switched off by the radius.
- tag: hypothesis
- source: none
- method: the request image-space-eye; from https://geckwiki.com/index.php/ImageSpace, by the extract that a search engine shows of the page; the page itself does not let programs read it
- tried: rung 1: the extract gives no unit.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A bright spot that glows as before with half of the strength.

## Open questions

- The formula and the order of the colours, and whether the marks count (C3 and C13). Request: [image-space-curve](../observations/image-space-curve.md).
- What of a modifier counts, and how several of them and two times of the day go together (C7, C8, C9, C11 and C12). Request: [image-space-modifiers](../observations/image-space-modifiers.md).
- The eye, the glow and the factor of the sun (C14 and C15). Request: [image-space-eye](../observations/image-space-eye.md).
- In which unit the radius of the glow is, and what the four numbers before the marks are.
