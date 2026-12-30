---
topic: fonts
system: menus
status: draft
---

# The fonts of the menus

## Scope

What the two files of a font of Fallout 3 and New Vegas hold, and how a text is measured, broken and set with them. Which font a text has is in [menu-files](menu-files.md), C31 to C33 and C43. No letter, no name of a file and no text of a game stands here: only counts and sizes.

The reader is [`nvdata-font`](../../crates/nvdata-font/README.md).

## Claims

**The files**

### C1

- claim: A font is two files in the folder textures/fonts. The table ends in .fnt and has 14,632 bytes in every one of the nine fonts of New Vegas and the eight of Fallout 3; the picture with the letters, the sheet, ends in .tex.
- tag: observed
- source: observation:menu-font-file-layout
- method: counted in the owner's font files of New Vegas and Fallout 3, read as data; the numbers are in the observation
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Another length of a table in one of the two games.

### C2

- claim: A table begins with three numbers of 32 bits: the height of a line in pixels as a number with a dot, which is 2 more than the highest upper edge of any letter in every font, and two whole numbers that are 1 in all 17. The second of them is taken as the number of sheets, which only a font with more than one could show.
- tag: observed
- source: observation:menu-font-file-layout
- method: counted in the owner's font files of New Vegas and Fallout 3, read as data; the numbers are in the observation
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A font of the game with another number there and one sheet.

### C3

- claim: Behind them is room of 284 bytes for the name of the sheet without a folder and without the ending, filled up with zeros. The sheet lies in the folder of its table.
- tag: observed
- source: observation:menu-font-file-layout
- method: counted in the owner's font files of New Vegas and Fallout 3, read as data; the numbers are in the observation
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sheet of the game that lies elsewhere or has another name than its table says.

### C4

- claim: Then there are 256 entries of 56 bytes, one for each letter, each of 14 numbers with a dot. The first number is 0 in all of them.
- tag: observed
- source: observation:menu-font-file-layout
- method: counted in the owner's font files of New Vegas and Fallout 3, read as data; the numbers are in the observation
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An entry of the game with another first number.

**A letter**

### C5

- claim: The next eight numbers are the four corners of the letter in the sheet, from the left and from the top as shares of its size: upper left, upper right, lower left, lower right. Every letter is an upright box, and no two boxes of a sheet lie over each other.
- tag: observed
- source: observation:menu-font-file-layout
- method: counted in the owner's font files of New Vegas and Fallout 3, read as data; the numbers are in the observation
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A letter whose corners are no upright box, or a box beyond the sheet.

### C6

- claim: Two numbers are the width and the height of the box in pixels. In every entry they are the corners times the size of the sheet.
- tag: observed
- source: observation:menu-font-file-layout
- method: counted in the owner's font files of New Vegas and Fallout 3, read as data; the numbers are in the observation
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An entry in which the two ways to say the size are not equal.

### C7

- claim: Two numbers are the room before the letter and the room after it. They are the same in all letters of a font with a glow and less than nothing there, from 1 to 14 pixels, so that the glow of one letter lies over the next one. With them, 143 of the 144 letters of the font whose letters are all equally wide go on by 17 pixels.
- tag: observed
- source: observation:menu-font-file-layout
- method: counted in the owner's font files of New Vegas and Fallout 3, read as data; the numbers are in the observation
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A text of the running game in which the letters stand further apart than width, room before and room after say.

### C8

- claim: The last number is how far the upper edge of the box is above the line on which the letters stand: letters with a part below that line are higher than this number, and capitals are so by the width of their glow.
- tag: observed
- source: observation:menu-font-file-layout
- method: counted in the owner's font files of New Vegas and Fallout 3, read as data; the numbers are in the observation
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A font in which the lower edges of the capitals, counted so, are not on one line.

### C9

- claim: A blank has no width, and its room after it is its width, except in the font whose letters are all equally wide. A letter that a font lacks has only zeros, or in the heading font a width of 1 and less than nothing for all of its room.
- tag: observed
- source: observation:menu-font-file-layout
- method: counted in the owner's font files of New Vegas and Fallout 3, read as data; the numbers are in the observation
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A letter that the running game shows although its entry is like that.

### C10

- claim: The number of an entry is the number of the letter in the code page for western Europe, Windows-1252: 33 to 126 are used in every font but that for headings, which lacks some, and above 160 those that French, German, Italian and Spanish need. A font has 103 to 144 letters.
- tag: observed
- source: observation:menu-font-file-layout
- method: counted in the owner's font files of New Vegas and Fallout 3, read as data; the numbers are in the observation
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A text of the game whose letters above 126 come out as others with this table.

**A text**

### C11

- claim: The lines of a text are as far from each other as the height in the table says.
- tag: hypothesis
- source: none
- method: none; a guess from the numbers of the tables and from the places of the texts in the menu files
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout, which has what the files say and not what the program does with it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two lines of a text in the running game that are further apart or nearer.

### C12

- claim: The top of a capital is at the y of the text, so the line on which the letters stand is as far below it as a capital is high without its glow. In the menu files this puts the letters of each row into the middle of its frame, while with the upper edge of the glow at the y they would stand 8 pixels too low.
- tag: hypothesis
- source: none
- method: none; a guess from the numbers of the tables and from the places of the texts in the menu files
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout, which has what the files say and not what the program does with it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A text of the running game whose capitals begin elsewhere than at its y.

### C13

- claim: A sheet begins with its width and its height as whole numbers of 32 bits, 256 or 512 each. Then come its pixels from the top, four bytes each: red, green and blue, which are equal, and how solid it is. The file has no byte more. Where nothing is solid, the three others are 0.
- tag: observed
- source: observation:menu-font-file-layout
- method: counted in the owner's font files of New Vegas and Fallout 3, read as data; the numbers are in the observation
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sheet of the game with a red other than its green, or with more bytes.

### C14

- claim: A line breaks at the last blank that has room. A word that alone has no room is broken between two letters.
- tag: hypothesis
- source: none
- method: none; a guess from the numbers of the tables and from the places of the texts in the menu files
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout, which has what the files say and not what the program does with it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A text of the running game with a word that is longer than its wrapwidth, which goes on beyond it.

### C15

- claim: The grey of a letter is multiplied with the colour of the interface, as that of a picture is.
- tag: hypothesis
- source: none
- method: none; a guess from the numbers of the tables and from the places of the texts in the menu files
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout, which has what the files say and not what the program does with it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A text of the running game whose glow has another colour than its letters.

### C16

- claim: The letters of font 2 are four fifths as bright in their sheet as those of every other font: its solid pixels have a grey from 192 to 206 of 255, and nearly all of the others have 255.
- tag: observed
- source: observation:menu-font-file-layout
- method: counted in the owner's font files of New Vegas and Fallout 3, read as data; the numbers are in the observation
- tried: rung 1: two searches of the web on 2026-12-27 found no public description of the layout. rung 2: observation:menu-font-file-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sheet of font 2 of the game with solid pixels that are white.

### C17

- claim: The letters of font 2 stand 17 units below the y of their text, which is 5 higher than C12 gives for it. In the pictures of a container and of the skills at a new level, whose rows are 51 units high with the text at 20, the line under the letters is 16.6 to 17 units below that place, and the capitals are in the middle of the frame within a unit. For fonts 6 and 7 the pictures of a talk and of the first menu agree with C12 within 1 to 4 units.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: measured in the pictures of the manual of the PC version of New Vegas, which the store serves to everybody. The scale of each picture is the width of the frame around the chosen row, which the menu file has as a number; the widths of the words, by the table of the font, give the same scale within 1 in 100
- tried: rung 1: these pictures. The files agree: menus/prefabs/text_box.xml puts its text into the middle of its frame and moves it down by 7 units with font 7 and by 10 with font 2, and with C12 alone only the first of the two would be in the middle. No number in the table of the font says why.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A row of a list in the running game whose capitals are not in the middle of its frame.

## Open questions

- How far apart two lines of a text are, and where the first one begins (C11, C12): the request [menu-screen-units](../observations/menu-screen-units.md) puts texts of known fonts on the screen of the running game.
- What a font with more than one sheet looks like. None of the two games has one, so the reader refuses it.
- What the second of the three first numbers means. It is 1 in every font.
