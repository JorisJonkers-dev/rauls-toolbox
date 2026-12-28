---
topic: menu-files
system: menus
status: draft
---

# The format of the menu files, as far as it is published

## Scope

What a menu file of Fallout 3 and New Vegas holds and how its values follow each other: areas, texts, pictures, values worked out from other values, files inside files, templates, the values that the program and scripts fill in, fonts and colours. It is written for three pieces of code: a reader, an evaluator and something that draws. What nobody has published is a hypothesis here, with the request that settles it.

How a script names a part of a menu is in [script/xnvse-ui](../script/xnvse-ui.md) C1 to C5, and the protocol of the mod configuration menu in [mcm/menu-protocol](../mcm/menu-protocol.md). What each menu shows is in the other files of this folder. No line of a menu file of the game is written here; the names of elements are those of the tutorial.

## Sources

| Page | Address | Saved or read |
| --- | --- | --- |
| GECK wiki, Tutorial: Understanding XML (last edited 12 June 2025) | https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML | saved 2026-11-21 |
| GECK wiki, the pages of the script functions named in the claims | under https://geckwiki.com/index.php?title= | saved 2026-11-21 |

The tutorial says of itself that it is incomplete, and it points to the pages on the menu files of Oblivion for the rest. Those pages refuse automated readers; they are asked for in the open questions.

## Claims

### C1

- claim: A menu file is an XML text. Every element is closed, names of elements are told apart by upper and lower case, elements are nested without crossing, and one element at the top holds all others. A comment stands between the usual marks of XML and may not hold two hyphens in its middle.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A menu file of the unchanged game that the game shows, and that has two elements at the top or an element that is never closed.

### C2

- claim: A word between an ampersand and a semicolon is an entity: a fixed word of the program that stands for a value. Two of them stand for true and false.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A menu file of the unchanged game without any such word, or one in which such a word is defined inside the file itself.

### C3

- claim: The elements are of three kinds: object elements, which put a thing into the menu; property elements, also called traits, which say something about the object element they are in; and operator elements, which work a property out from numbers and from other properties.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An element of a menu file of the unchanged game that is none of the three, other than the element that puts another file in (C23).

### C4

- claim: The object elements are: menu, the element at the top of a menu file; rect, a region of the screen that is not seen itself and whose properties hold for what is in it; text; image, a rectangle filled with a texture; nif, a model that moves, which the loading menu and the meter for breath use; hotrect; and template. The tutorial does not say how hotrect differs from rect.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An object element with another name in a menu file of the unchanged game. Request menu-folder-inventory counts the names.

### C5

- claim: An object element gets a name in an attribute called name. Operators and script functions find it by that name.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An operator in a menu file of the unchanged game that names an element by something other than its name attribute or one of the forms of C20.

### C6

- claim: A property is a number, a text or an entity, or it is worked out by operator elements. When one element holds the same property twice, the last one counts. A property that is not given where it would mean something has a standard value, mostly 0 or the empty text.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A part with one property given twice, for which a script reads the first value.

### C7

- claim: When a property changes, by the program or by a script, every property that uses it is worked out again at once.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script sets a value that a second property copies, and reads the old value from the second one in the same run.

### C8

- claim: A property whose name starts with an underscore is one of the file's own. The program gives it no meaning, operators and scripts can name it, and it can hold operators, so it serves to keep a value and to work one out in steps.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A property with a leading underscore that changes what is drawn without any other property copying it.

### C9

- claim: x and y say where an object element stands, width and height how large it is. locus is true or false: when true, x and y of the elements inside count from this element; when false, they count from the screen.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A part inside an element with locus true whose place on the screen does not move when the x of that element is changed.

### C10

- claim: visible shows or hides an element with all that is in it. A hidden element takes no click and no pointer, and a script can still use it. alpha is how solid it is, from 0 to 255, and 255 is fully seen.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A hidden element that reacts to a click, or an alpha of 255 that is drawn half clear.

### C11

- claim: depth decides which of two elements that overlap is on top: the higher number. Without a depth an element inside another is above the one it is in. clips, with clipwindow on the element around it, hides whatever lies outside that element.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two elements that overlap, where the one with the lower depth is drawn on top.

### C12

- claim: systemcolor takes an entity that names one of the colours of the interface, mostly the main colour of the display while playing. An element inside a rect takes the systemcolor of that rect.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A text inside a rect with a systemcolor, without one of its own, that is drawn in another colour.

### C13

- claim: target is true or false and says whether a rect or an image reacts to the player. When it is true, the program sets mouseover to 1 while the pointer is on the element and to 0 otherwise. When the element also has an id, a click sets clicked to 1 for one frame and plays the sound that clicksound names by number.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An element with target false whose mouseover a script reads as 1 under the pointer, or a clicked that stays 1 for longer than a frame.

### C14

- claim: An image has: filename, the path of its texture below the folder of textures; zoom in percent, where more than 100 enlarges, 0 hides and -1 fits the texture into width and height instead of cutting it; tile, which repeats the texture when the element is larger than it; cropx and cropy, the point of the texture that goes to the upper left corner; and texatlas, which names a file that holds several textures. filewidth and fileheight are set by the program to the size of the loaded texture after the zoom, and are 0 when zoom is -1.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An image with zoom -1 that is cut instead of fitted, or a filewidth other than the width of the texture times the zoom.

### C15

- claim: A text has: string, what is shown; red, green and blue from 0 to 255, which also work on an image; font, the number of a font in the list of the game's settings file, where a missing or wrong number means font 1; justify, with the three values left, center and right, which says where the text begins from the x of the element; wrapwidth, the widest a line may be before the text breaks; and wraplines, the most lines that are shown.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A text with a font number that is in no list and that is not drawn in font 1, or a text wider than its wrapwidth that stays on one line.

### C16

- claim: Three more properties of a text are named for text in pages, with a pointer to the pages on Oblivion and without a description.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The pages on Oblivion, once they are saved, describe no property for text in pages, or a menu file of the unchanged game shows text in pages without any of the three.

### C17

- claim: The element menu has: class, which says which part of the program fills the menu and hears the player, as one of the numbers of menus (see [list-of-menus](list-of-menus.md)) or as an entity for it; stackingtype, which says whether the menu keeps the player from other menus and from play, as most do; and menufade, the seconds that the menu takes to come and to go, during which it neither changes nor hears the player. A menu with a class that the program does not know opens, is never filled and hears nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A menu file with a made-up class number whose texts the game fills in.

### C18

- claim: id says which part of its menu's class an element is, so that the program knows which element to fill and which click means what; the tutorial calls its working in these two games unclear. Properties whose name is user and a number are places that single classes read and write.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A menu of the unchanged game in which an element can be given another id and is filled as before.

### C19

- claim: An operator changes the value so far by a number between its tags, or by a property of another element that the attributes src and trait name. The operators of one property are applied from the first to the last. An operator can hold operators, which are worked out first and give its number.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A property with the steps copy 10, add 5, mul 2 that a script reads as 20 and not as 30.

### C20

- claim: src is one of: the name of an element; me(), the element itself; parent(), the element it is in; sibling(name), an element beside it, and without a name the one written directly before it; child(name), an element inside it at any depth, and of several with one name the last one in the file; screen(), whose width and height are those of the screen; and io(), values that scripts set and that the file need not declare.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A child(name) with two elements of that name inside, for which the first one is taken.

### C21

- claim: The operators are: copy, add, sub, mul, div, mod, rand (a random number from 0 to its content), min and max (the smaller or the larger of the value so far and the content), the comparisons lt, lte, gt, gte, eq and neq, the joins and, or and not, and onlyif and onlyifnot, which let the step before them count only under a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An operator with another name in a menu file of the unchanged game. Request menu-folder-inventory counts the names.

### C22

- claim: By the tutorial the comparisons and joins give the entity for true, which stands for the number 2, or the entity for false, which stands for 1, and any other number counts as false too.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script reads a property that is the result of a comparison that holds, and gets a number other than 2.

### C23

- claim: The element include puts the content of another file in its place, named by the attribute src. The files of the game use it in many places.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An include whose file exists and whose content is not found in the menu by any script path.

### C24

- claim: A template is an object element with a name whose content is kept for use elsewhere and is not shown where it stands. The tutorial is not sure of its rules. A script function of an extender makes a new part from a template: it names the part that the new one goes into, the template, and optionally another name for the new part.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddTileFromTemplate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A template whose content is drawn once where it stands without anything asking for it.

### C25

- claim: A template is used once for each row of a list, such as each thing in a list of things or each saved game.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: no saved page and neither manual says. rung 2: request menu-folder-inventory, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The count of request menu-folder-inventory finds no template inside or beside an element that is a list, or a made-up list of three rows shows other than three copies.

### C26

- claim: Most menus are in memory only while they are open. Six are always there: the display while playing, the inventory, the map, the repair menu, the stats menu and the menu for weapon parts. What a script put into another menu is gone when that menu is opened again.
- tag: documented
- source: https://geckwiki.com/index.php?title=InjectUIXML
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A part that a script put into the pause menu and that is still there after the menu was closed and opened.

### C27

- claim: A script function of an extender puts the content of a file, or of a text with values filled in, into a menu that is in memory, at a part that it names. The file may lie loose or in an archive.
- tag: documented
- source: https://geckwiki.com/index.php?title=InjectUIXML
- method: read; page saved 2026-11-21; and the page InjectUIComponent
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file that is only in an archive and that the function refuses.

### C28

- claim: A menu file counts in units of its own and not in pixels of the screen: a script function gives the width and the height of the screen as menu files use them, the real width and height, and a number that converts between them.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetScreenTrait
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives the same numbers for the first and the second pair at every size of the window.

### C29

- claim: The height of the screen in the units of menu files is the same at every size of the window, and the width follows the shape of the window.
- tag: hypothesis
- source: none
- method: none; a guess from the two pairs of numbers that the function tells apart
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-screen-units, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Request menu-screen-units reads another height in menu units at 1280 by 720 than at 1920 by 1080, or the same width at 4:3 and at 16:9.

### C30

- claim: The interface has five colours that a script can read and set, each as red, green and blue from 0 to 255: the main one of the display while playing, a second one of the display, that of computers, that of the wrist computer, and that of the first screen and the pause.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSystemColor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sixth number that the function accepts, or a change of the fourth colour that does not change the wrist computer.

### C31

- claim: A font is known by a number. For each number a script can read and set the path of a font file, which ends in .fnt and lies below the folder of the game's data. The numbers 1 to 8 are the game's own, and an extender adds 10 to 89.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFontFile
- method: read; page saved 2026-11-21; and the page SetFontFile
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A font number from 1 to 8 for which the function gives no path in the unchanged game.

### C32

- claim: A font has a base height, which is the height that a text element gets, and a line height.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFontTrait
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two fonts of the game for which the function gives the same two numbers although their letters differ in height on the screen.

### C33

- claim: A font is two files with one name: a table of a fixed size with one entry for each letter code, which says where the letter is in a picture and how wide it is, and the picture with all letters. What they hold is in [fonts](fonts.md).
- tag: observed
- source: observation:menu-font-file-layout
- method: counted in the owner's font files of New Vegas and Fallout 3, read as data; the numbers are in the observation
- tried: rung 1: no saved page and neither manual says. rung 2: observation:menu-font-file-layout.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A font file of one of the two games with another size, or without a picture of its letters beside it.

### C34

- claim: A part that can be clicked and has an id can be named by the name of its menu, a hash sign and the number of its id, so within one menu a number of an id means one part.
- tag: documented
- source: https://geckwiki.com/index.php?title=ClickMenuButton
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two parts of one menu of the unchanged game that can both be clicked and have the same id.

### C35

- claim: The pointer of the menus has an alpha, a width, a height and a colour of its own that scripts can read.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCursorTrait
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives no value while a menu with a pointer is open.

### C36

- claim: The text of the box that asks for a number comes from a game setting of the plugins whose value is a text.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowQuantityMenu
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Changing that setting by a script leaves the text of the box as it was.

### C37

- claim: Beside the menu files the folder of menus holds one file with texts by name, which menu files use for words that no game setting holds.
- tag: hypothesis
- source: none
- method: none; a guess, because prompts need words that belong to no record
- tried: rung 1: no saved page and neither manual says. rung 2: request menu-folder-inventory, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Request menu-folder-inventory finds no file in the folder of menus whose elements are only names with texts.

### C38

- claim: The file that texatlas names is a text with one line for each picture: its name, then the larger picture that holds it, a number and the kind of that one, how far the picture lies from its left end, from its upper end and in its depth, and how wide and how high it is, all as shares of 1. A line that begins with a number sign is a remark.
- tag: hypothesis
- source: none
- method: read; the guide of a public tool that writes text files with this ending, https://download.nvidia.com/developer/NVTextureSuite/Atlas_Tools/Creation_Utility_User_Guide.pdf, describes such lines. That the game reads files of that tool is a guess from the ending and from what the tutorial says the file is for
- tried: rung 1: the guide has the lines, and no page says that they are those of the game. rung 2: request menu-folder-inventory, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Request menu-folder-inventory finds that the files with that ending are not text, hold no line for each picture, or have other numbers in a line.

### C39

- claim: A menu file can name keys, so that a prompt shows the key that the player has bound; the names of the unchanged game do not cover the number keys, the function keys, the caps lock key, the tab key and the alt key.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: the merged spec read the page, which states what the original game does; it was not opened again here; taken from the merged spec [original-faults/engine-bugs-tweaks-menus](../original-faults/engine-bugs-tweaks-menus.md), C36
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A menu file of the unchanged game that shows the name of the tab key from a key name.

### C40

- claim: A property that depends on itself through other properties does not hang the game: it is worked out a limited number of times in a frame and then keeps its value until something else changes.
- tag: hypothesis
- source: none
- method: none; a guess, needed because the evaluator of the engine must end
- tried: rung 1: the tutorial does not say what a circle of properties does. rung 3: request menu-screen-units, which puts a made-up piece with two properties that each add 1 to the other into a menu with the documented function and reads both after 1 and after 60 frames, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The game hangs or closes on such a piece, or the two properties still grow from frame to frame.

### C41

- claim: What counts as true depends on where a value comes from: the result of a comparison is 2 (C22); a property that the program or a script sets for yes, such as mouseover or visible, is 1 (C13); an operator that asks whether a value holds takes both as yes and 0 as no; and a switch of the program, such as visible, is on for every number but 0.
- tag: hypothesis
- source: none
- method: none; a guess that makes the statements of the tutorial and of the other spec hold together
- tried: rung 1: the tutorial gives 2 for true and 1 for false in one place and has the program set mouseover to 1 and 0 in another, and does not say how the two meet; in [mcm/menu-protocol](../mcm/menu-protocol.md) a script shows a tile by setting visible to 1 and hides it with 0. rung 3: request menu-screen-units, which reads the result of a comparison, shows a made-up element only if mouseover holds, and sets visible to 0, 1 and 2 in turn, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The made-up element of that request stays hidden under the pointer, a comparison that holds reads as 1, or an element whose visible a script set to 1 is hidden.

### C42

- claim: The settings files of both games have two colours of the interface in the section for the interface: uHUDColor for the display and uPipboyColor for the wrist computer. Each is one whole number whose four bytes are red, green, blue and how solid it is, the highest byte first.
- tag: documented
- source: https://vandalfsen.me/tweakguides/Fallout3_8.html
- method: read; the page on Fallout 3 explains the number. The list of the settings of New Vegas at https://stepmodifications.org/forum/topic/14866-fallout-new-vegas-default-values-for-all-valid-ini-settings/ has the same two names, and its numbers read in that way are the amber of that game
- tried: rung 1; the other three colours of the interface are in neither page, request menu-default-colours asks for them
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Another number in uHUDColor leaves the colour of the display as it was, or changes it to one whose red is not in the highest byte.

### C43

- claim: The number of a font in a menu file is that of one of eight settings in the section for fonts, SFontFile_1 to SFontFile_8, each of which names a font file. New Vegas has a ninth. By their names the fifth is one whose letters are all equally wide, and the eighth is one of capital letters for headings.
- tag: hypothesis
- source: none
- method: read; https://stepmodifications.org/forum/topic/14866-fallout-new-vegas-default-values-for-all-valid-ini-settings/ has the eight settings with the names of their files. That the number in a menu file is that of the setting is a guess
- tried: rung 1. rung 2: observation:menu-font-file-layout: the settings files of both games name the fonts so. That the number in a menu file is that of the setting needs the running game.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A made-up menu with two texts of the numbers 5 and 8 shows letters of other files than those of the settings with these numbers.

### C44

- claim: The original menu files of both games lie in an archive and not as loose files, so a loose menu file in the folder of the game was put there by a mod or by the player.
- tag: hypothesis
- source: none
- method: none; a guess, because the other files of the two games lie in archives, and installers of menu mods put loose files into the folder of the game
- tried: rung 1: no saved page says where the menu files lie. rung 2: request menu-folder-inventory, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A new installation of one of the games that has a file in its folder of menus and none of that name in an archive.

### C45

- claim: The files of both games use forms of src that the tutorial does not have or has in another meaning: grandparent() in 46 places of New Vegas and 37 of Fallout 3, globals() in 180 and 141, and strings() in 10 of each. All but 7 of the 176 names that are asked of globals() are properties of the first element in menus/globals.xml of the same game. Of the properties that are asked of io(), 111 of 121 and 106 of 113 are written at the menu element of the same file.
- tag: observed
- source: observation:menu-folder-inventory
- method: counted over the 121 menu files of New Vegas and the 99 of Fallout 3 in their unchanged archives
- tried: rung 1: the tutorial has neither globals() nor strings(), and it names the element around the one around in one sentence only. rung 2: this count.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A count over the same files that has another number.

### C46

- claim: The files of both games use five operators that the tutorial does not have: mult (120 places in New Vegas, 84 in Fallout 3), floor (8), ceil (5), abs (2) and round (1).
- tag: observed
- source: observation:menu-folder-inventory
- method: counted over the 121 menu files of New Vegas and the 99 of Fallout 3 in their unchanged archives
- tried: rung 1: the tutorial has twelve operators for numbers and none of these. rung 2: this count. That mult multiplies, and that the four others do what their names say and ignore their content, is a guess: mult stands where only a product gives a place on the screen, and the four are written with a 0.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A count over the same files that has another number; for the guess, a menu whose parts stand in other places in the running game than this gives.

### C47

- claim: Elements of both games have a property brightness, which the tutorial does not have: 143 in 45 files of New Vegas and 120 in 39 of Fallout 3. Where it is a number it is from 0 to 255.
- tag: observed
- source: observation:menu-folder-inventory
- method: counted over the 121 menu files of New Vegas and the 99 of Fallout 3 in their unchanged archives
- tried: rung 1: not in the tutorial. rung 2: this count. That it is how much of the light of the colour is left is a guess from its name and from the values for something that cannot be used, which are about half of the others.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A count over the same files that has another number, or a number above 255.

### C48

- claim: The files of both games ask the screen for five properties: width, height, cropx, cropy and resolutionconverter. The third is asked 40 times in New Vegas and 29 times in Fallout 3, the fourth 54 and 43 times, the last once in each.
- tag: observed
- source: observation:menu-folder-inventory
- method: counted over the 121 menu files of New Vegas and the 99 of Fallout 3 in their unchanged archives
- tried: rung 1: the tutorial has the first two. rung 2: this count. The settings file that each game comes with has the number 15 in four settings for a safe zone; that cropx and cropy are these, and that the last one is 1 on a screen of 4:3, are guesses.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A count over the same files that has another number; for the guess, a setting of the safe zone that leaves the first screen as it was.

### C49

- claim: The menus of both games share one list, in menus/prefabs/list_box.xml (37 lists in New Vegas, 30 in Fallout 3), and one row for it, in menus/prefabs/list_box_template.xml (28 and 23 templates). The list has a frame around one row, which stands at _highlight_y and is as high as _selected_height, and a scroll bar with _number_of_items, _number_of_visible_items and _current_value. A row stands at its _y less the number of the scroll bar times _scroll_delta of the list, is seen from listindex 0 on, and can be used with _enabled. None of these has a value in the file that depends on the rows.
- tag: observed
- source: observation:menu-folder-inventory
- method: counted over the 121 menu files of New Vegas and the 99 of Fallout 3 in their unchanged archives; how one property follows from another was read as data, with every text left out
- tried: rung 1: no page has it. rung 2: this count. That the program fills them, and with these meanings, is a guess that follows from what is worked out from them. Request menu-bound-traits asks for it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The running game shows a row in another place than the one that follows from these properties.

### C50

- claim: A file adds up two sides of a text, of which a condition always leaves out one, and compares the sum with a side: 8 sides are copied or added and 28 are compared in each game. So left, right and center are numbers, and no two of them are the same. A picture whose zoom is the word scale fills its place: 146 such pictures in New Vegas and 91 in Fallout 3.
- tag: observed
- source: observation:menu-folder-inventory
- method: counted over the 121 menu files of New Vegas and the 99 of Fallout 3 in their unchanged archives
- tried: rung 1: the tutorial has the three words and says that a zoom of -1 fills the place, and does not name the word scale. rung 2: this count. Which numbers they are is not known, and no file depends on it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file in which the sum of two sides is a third one.

### C51

- claim: The words for the colours of the interface in the files of both games are hudmain (71 in New Vegas, 49 in Fallout 3), hudalt (3), terminal (4), pipboy (7 and 5), mainmenu (2) and nosystemcolor (10 and 9). Two more words, system and main, are in 5 places and 1 place.
- tag: observed
- source: observation:menu-folder-inventory
- method: counted over the 121 menu files of New Vegas and the 99 of Fallout 3 in their unchanged archives
- tried: rung 1: the tutorial has the first word. rung 2: this count. That hudalt is the second colour of the display, terminal that of computers, pipboy that of the wrist computer, mainmenu that of the first screen and the pause, and that nosystemcolor leaves a picture as it is, is a guess from the names and from the five colours of C30.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A count over the same files that has another number; for the guess, the colour of the wrist computer changes the first screen.

### C52

- claim: In menus/options/start_menu.xml the elements have the same ids in both games, 24 of them, and New Vegas has two more. The lists of C49 in it are 0, which stands at the right end of the screen, 1, which stands to the left of it and is narrow, and 2, which is in the middle, nine rows high and in front of a dark picture. The picture 3 stands at the left end of the screen, the button 5 at the lower right. Three templates in the file make rows with a text (lb_item_template), with a text and a line (lb_meter_template), and with a text, a value and an arrow on both sides (lb_toggle_template). Rows of the last two show the arrow on the left while their user2 is less than 2, and the one on the right while it is more than 0.
- tag: observed
- source: observation:menu-folder-inventory
- method: counted over the 121 menu files of New Vegas and the 99 of Fallout 3 in their unchanged archives; where an element stands was worked out from its properties for a screen of 1280 by 960
- tried: rung 1: no page has it. rung 2: this count. That 0 has the entries of the first screen and of the pause, 1 the pages of the settings, 2 the options of a page, that 3 is the name of the game and 5 the way back, is a guess from their names and places. Request menu-bound-traits asks for it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The running game shows an entry of the first screen in another list than 0.

### C53

- claim: A condition (onlyif, onlyifnot) decides about all of the value that the steps before it made, not only about the last of them: when it does not count, the value is 0 and the next step goes on from there. New Vegas has 103 formulas with a condition after more than one step and Fallout 3 has 99. Many of them are sums with one part for each case, where every part is a formula of its own that ends with its condition, and only this reading leaves out the parts of the other cases.
- tag: observed
- source: observation:menu-folder-inventory
- method: counted over the 121 menu files of New Vegas and the 99 of Fallout 3 in their unchanged archives; the places of the bar of a list and of the text of a button were worked out by both readings
- tried: rung 1: the tutorial says that a condition is for the element before it, and its example has one step before the condition, where both readings give the same (C21). rung 2: this count.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The running game places the bar of a list whose scroll bar is hidden at the width of that scroll bar.

### C54

- claim: In the files of both games the word true counts as 1 and false as 0, and so does the result of a comparison. In each game 10 series of properties (C55) are chosen by a yes or a no, one of them by the result of a comparison, and all of them begin at 0 and end at 1. A list says false, -1 or 1 for its scroll bar, and only 1 always shows one.
- tag: observed
- source: observation:menu-folder-inventory
- method: counted over the 121 menu files of New Vegas and the 99 of Fallout 3 in their unchanged archives
- tried: rung 1: the tutorial has 1 and 0 for the two words where it explains them, and 2 and 1 where it explains the comparisons (C22). rung 2: this count. Two series that a yes chooses begin at 1; what chooses there is not known.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script reads a property that is the result of a comparison that holds, and gets another number than 1.

### C55

- claim: A step whose property ends in the sign _ reads one of several: the value so far is the number behind that sign, so that a value of 3 and the property _filename_ give _filename_3. New Vegas has 60 such steps and Fallout 3 has 57, all of them with copy and with me() or parent(). No file gives a property whose name ends so without a number. 58 and 55 elements have such a series; each begins at 0 or at 1 and has no gap.
- tag: observed
- source: observation:menu-folder-inventory
- method: counted over the 121 menu files of New Vegas and the 99 of Fallout 3 in their unchanged archives
- tried: rung 1: the tutorial does not have it. rung 2: this count. What a number does that the series has not, and one with a part behind the dot, is not known.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The line of a slider in the settings of the running game has another picture than the one with the number 0.

### C56

- claim: menus/prefabs/text_box.xml has a picture for a button of a controller beside its text. In New Vegas it is seen only while the property _Has360Controller of what all menus share holds, and the file has false there. In Fallout 3 the picture asks its own property _360Controller, which the file fills with the word for the console. The picture comes from a series (C55) of 13 in New Vegas and 11 in Fallout 3, and as many again that glow; the number is that of the button less that of the word default_accept, and 1. By the names of the pictures the buttons follow each other as a, b, x, y, lt, rt, lb, rb, ls, rs, back, and in New Vegas l and r.
- tag: observed
- source: observation:menu-folder-inventory
- method: read as data in the unchanged archives of both games
- tried: rung 1: no page has it. rung 2: this reading. That the words for the buttons are numbers in this order is a guess from the calculation, as is that the property user5 of the first screen, which has the word for the console, stands for a controller in the hand: with it that file makes room for the picture, in both games, so the picture of Fallout 3 is taken to be seen then too.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The button for the way back in the running game shows another picture than that for b.

### C57

- claim: A picture without a zoom is as large as its texture. When its place is smaller it is cut off, and when its place is larger its last dots go on to the end. The arrows of the settings are 11 by 21 dots at the upper left of a texture of 16 by 32, in a place of 13 by 23; the ramp for the brightness ends at 140 of 256 dots, in a place of 146. The lines of a frame, the ground of a bar and the edge of the screen are pictures of 4 by 4 dots or a small part of a larger picture, in places of any size: 15 such pictures with sizes written as numbers in each game, and more with sizes that are worked out.
- tag: observed
- source: observation:menu-folder-inventory
- method: measured in the textures and counted in the menu files of both games in their unchanged archives
- tried: rung 1: the tutorial says that a zoom of -1 fits a picture into its place instead of cutting it, and not what fills a larger place. rung 2: this measurement. One picture of New Vegas, a tick, does not fit it: it is 111 dots wide in a place of 64.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The frame around the chosen entry of the first screen has gaps in the running game.

### C58

- claim: The games mix a picture or a letter that is half solid with what is behind it by the numbers in the files, from 0 to 255, and not by the light that those stand for. So the dark edge of a letter and the shade behind the options are darker than when the light is mixed.
- tag: hypothesis
- source: none
- method: none; a guess from the pages of Microsoft on the time of both games: Direct3D 9 mixes the numbers unless a program asks it to change them to light and back (D3DRS_SRGBWRITEENABLE in the reference of Microsoft), and few programs asked for that then.
- tried: rung 1: no page on the menus of the games says it. rung 3: not measured; request menu-half-solid-mixing asks for it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A black shade with an alpha of 128 leaves a white wall behind it brighter than 128 in a picture of the running game.

### C59

- claim: A template can be put in by the program too, not only by a tile of the file: the file of the display has more than ten templates, and no tile that names them. The program gives each a name of its own and fills in the properties, such as filename, width and string. The template of the crosshair has the paths of both of its pictures as the properties user0 and user1, and shows one of them.
- tag: observed
- source: observation:menu-folder-inventory
- method: read as data in the unchanged archives of both games; that the program does it follows from what is seen in the pictures of the manual and is in no tile of the file
- tried: rung 1: the tutorial has templates only for the rows of a list. rung 2: this reading.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A tile of the file of the display names one of its templates.

### C60

- claim: The property systemcolor of a group of the display is the word hudmain, and the words hudmain and hudalt mean the first and the second colour of the display. So a program that gives a group the word hudalt gives everything in it the second colour.
- tag: observed
- source: observation:menu-folder-inventory
- method: read as data in the unchanged archives of both games, with the list of colours in C30 and C51
- tried: rung 1: C30 has the names of the colours. rung 2: this reading. That a thing of somebody else is shown in this way is a guess: the manual says only that the text is red.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The text about a thing of somebody else has a red in the running game that is not the second colour of the display.

### C61

- claim: The program reads a file with an element whose first tag lacks its last mark and which is closed right after it. The file of the display while playing of New Vegas has one such element, the property systemcolor in the group with the arrows for the state of the weapon.
- tag: observed
- source: observation:menu-folder-inventory
- method: read as data in the unchanged archive of New Vegas; that the program reads the file all the same follows from the display, which every player sees
- tried: rung 1: no page says what the program does with a file that is not XML. rung 2: this reading.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The display while playing of New Vegas comes from another file than menus/main/hud_main_menu.xml.

### C62

- claim: A font that is not given is worth 0 to whoever reads it, and not 1. The file menus/prefabs/text_box.xml has a text whose font is that of the tile around it, and 2 when that is 0, or 7 when that is 0 and the tile glows. The tiles that put the file in mostly give no font, so with 1 the text would never have one of the two.
- tag: observed
- source: observation:menu-folder-inventory
- method: read as data in the unchanged archives of both games
- tried: rung 1: C15 has the tutorial, which says that a text with a missing font has font 1. rung 2: this reading. Both agree when a font of 0 is drawn as one that does not exist.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The line for what can be used has font 1 in the running game.

### C63

- claim: A text that is not empty and is no number counts as yes for an operator that asks. In the file menus/prefabs/text_box.xml the label with the key is visible when the menu has no controller and the property with the name of the key holds, and that property is a text such as a letter.
- tag: observed
- source: observation:menu-folder-inventory
- method: read as data in the unchanged archives of both games; that the label is seen is in the pictures of the manual of New Vegas ([display-while-playing](display-while-playing.md), C43)
- tried: rung 1: C22 says only which numbers are true. rung 2: this reading. What a text that begins with a digit is worth is not known.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The key for using something is not beside the line in the running game.

### C64

- claim: Of the 91 pictures in the shared one (textures/interface/interfaceshared.tai) 6 are there at half the size of the file of their own that the game has too: the frames at the left and at the right of the display, the frame of a message, that of experience, that of radiation and a divider. All others are there in the size of their own file, or are lines and shades that are drawn at any length. The menu files give those 6 places of the size of their own file, so such a picture fills its place and does not end in the middle of it. With it the double line of the left frame is where the pictures of the manual have it (C39 of [display-while-playing](display-while-playing.md)): 68 units below the upper end of its place, and 34 with the picture as it is in the shared one. C77 says why it fills its place.
- tag: observed
- source: observation:menu-folder-inventory
- method: the sizes in the headers of the textures and in the list of the shared one, in the unchanged archives of both games, which are the same in this
- tried: rung 1: no page says it. rung 2: this measurement. Which of the two files the program shows is not known.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The frame around health in the running game ends in the middle of the marks.

### C65

- claim: A hotrect that names a texture shows it, as an image does. The map of the world on the wrist computer is such an element in both games, and no other element of that file names a picture of a map. So are the cursors and some backgrounds of the menus for computers, for breaking into them and for making a face, and in New Vegas the wheel for companions.
- tag: observed
- source: observation:menu-folder-inventory
- method: read as data in the unchanged archives of both games; that the map is seen follows from the manual, which has a page for it
- tried: rung 1: C4 has the tutorial, which does not say how a hotrect differs from a rect. rung 2: this reading.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page with the map of the world is empty in the running game although a texture for it is there.

### C66

- claim: The brackets of a source can be left out where nothing stands in them: me, parent, sibling, child, screen, io, grandparent and globals mean the same without them. The buttons of both unchanged games are written so, and most sources of a much used menu mod. A child without a name is a tile directly inside.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetUITypewriter
- method: read; page saved 2026-11-21. Its example has parent and sibling without brackets. The other words were counted in request menu-mod-files
- tried: rung 1: this page. rung 2: menu-mod-files.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A menu file in which a tile is called parent and a source with that word reads that tile.

### C67

- claim: The program reads a file whose closing tags do not all have the name of the element that they close. The closing tag of an object closes the innermost object, and any other one closes the innermost property or step. A property can also be closed by its first tag once more, a property without a closing tag ends where the next one begins, and a closing tag with nothing to close does nothing. Six files of New Vegas and four of Fallout 3 are written so, among them the menu for the deck of cards and the list of saved games, and 13 of mods.
- tag: observed
- source: observation:menu-mod-files
- method: read as data in the unchanged archives and in mods; that the program reads the files all the same follows from the menus, which every player sees
- tried: rung 1: no page says what the program does with a file that is not XML. rung 2: this reading.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The list of saved games in the running game lacks what stands behind the closing tag with another name in its file.

### C68

- claim: A text that is hidden has a width and a height all the same, and another tile can read them. A much used menu mod has a hidden text for each font in the file of the shared values, and takes the height of the rows of its lists from them.
- tag: observed
- source: observation:menu-mod-files
- method: read as data in the files of the mod; that it works in the running game follows from the lists, which would have no height otherwise
- tried: rung 1: the tutorial says of the width and the height of a text that the program gives them, and nothing of a hidden one. rung 2: this reading.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With that mod the rows of a list in the running game lie all at one place.

### C69

- claim: A mod adds a piece to a menu without replacing its file by a text file in the folder uio/public. A line has the file of the piece, the menu and, if need be, the name of a tile, with two colons between them, and the line under it says when the piece goes in. The path of the piece counts from menus/prefabs, also with two dots. In the place of the menu stands an @ with the path of a file from menus on when the piece goes into that file, wherever a menu puts it in. A line that begins with a semicolon is a remark. The name of a menu is that of its file without the lines, in letters of any size. The organizer that reads these files has a list of its own beside the folder, with one colon, for mods without one.
- tag: observed
- source: observation:menu-mod-files
- method: read as data in 26 such files of 16 mods; the paths were compared with the files of the mods
- tried: rung 1: the saved page of the organizer says nothing of it. rung 2: this reading.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A piece that such a line names and that is not in the menu of the running game although its condition is the word for yes.

### C70

- claim: The line under a piece holds the word true, or parts with && or || between them, each with a ! before it when it is meant the other way round: # and a path from menus/prefabs on asks whether that file is there, ? and a name whether that plugin is loaded, and the words vui+, darn and darnui for another mod of the menus.
- tag: observed
- source: observation:menu-mod-files
- method: read as data in the same files: 351 lines, and the one of the organizer
- tried: rung 1: the saved page of the organizer says nothing of it. rung 2: this reading.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A list with a condition of another form that works in the running game.

### C71

- claim: A piece goes to the end of its tile, so that a property that it sets counts more than that of the file, and of several tiles with one name the first one gets it. The pieces go in by the order of the list of mods, so the last mod counts. A word for a mod holds when that mod has its folder among the pieces of menus: vui+ or darn. A && binds more than a ||. A piece that a menu file puts in by itself, or that two lists name for one place, is there once.
- tag: hypothesis
- source: observation:menu-mod-conditions
- method: worked out from how the pieces are written and from C6 and C27
- tried: rung 1: the saved page of the organizer says nothing of it. rung 2: menu-mod-files has the forms and not what comes of them. rung 3: asked for in menu-mod-conditions.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: What request menu-mod-conditions finds.

### C73

- claim: The menus that are open stand beside each other, so sibling with the name of a menu, written at the outermost element of another one, reads a property of that menu. A much used menu mod keeps its settings in the file of the display, among them the place and the size of the wrist computer, and twelve of its menus read them there.
- tag: observed
- source: observation:menu-mod-files
- method: read as data in the files of the mod: none of these menus has an element with that name inside, and without the values the pages of the wrist computer have no size
- tried: rung 1: the tutorial says of sibling only that it is an element beside this one. rung 2: this reading.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With that mod the pages of the wrist computer in the running game stay as they are when the numbers in its file of settings are others.

### C74

- claim: The words for the colours of the interface (C51) are numbers that differ from each other and from 0, so a file can calculate with them: it begins with one, takes it away if a condition does not hold, and adds the one of another element. A much used menu mod finds the colour of all its texts this way.
- tag: observed
- source: observation:menu-mod-files
- method: read as data in the files of the mod
- tried: rung 1: the tutorial calls the first word an entity and does not say that it is a number. rung 2: this reading. Which numbers they are is not known, and no file depends on it.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With that mod the names of the pages of the wrist computer in the running game are white when its colour is another.

### C75

- claim: One of the four operators that round (C46) can be the first in an element and have a content or operators of its own. Then it rounds that, since there is no value yet that it could round. A much used menu mod works out the thickness of all its lines this way, as a whole number of dots of the screen.
- tag: hypothesis
- source: observation:menu-mod-files
- method: read as data in the files of the mod: the element has one operator that rounds and nothing before it, a remark beside it says that it is there for lines that are not blurred, and without the content every line would be worked out from 0
- tried: rung 1: the tutorial has none of the four. rung 2: this reading. What the program does with a content behind a value that is there already is not known: some files of mods write a 0.5 or a 1 there, and it is ignored as before.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With that mod the lines in the running game are one dot thick at 2560x1440 and not three.

### C76

- claim: An element whose red, green and blue are worth 255 each has no colour of its own, so it is shown in the colour of the interface that comes from around it. The box of a much used menu mod copies the three to its lines from the element around it, which mostly names none, and the pages of the wrist computer are framed with that box. The fading lines at the corners in the files of New Vegas copy the three in the same way.
- tag: hypothesis
- source: observation:menu-mod-files
- method: read as data in the files of the mod: the lines copy the three, name no colour of the interface, and in the same file of the game they copy none
- tried: rung 1: the tutorial has red, green and blue and the colour of the interface, and not which of them counts for more. rung 2: this reading. In the files of New Vegas one text alone is given 255 for each without a colour of the interface, in a file that no menu puts in.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With that mod the frame around the chosen page of the wrist computer is white in the running game.

### C77

- claim: A picture that is a part of a larger one (`texatlas`) fills its place when the file says no zoom, however many dots it has there. With a zoom in percent the dots of the part count. A much used mod for the display brings the shared picture of the game with four times the dots to each side. It leaves the seven pictures of the display that have no zoom without one, in places as large as those of the game (one is 495 instead of 500 units wide), and the one picture with a zoom of 100, the points of the compass, is the one whose zoom it changes, to that which fits it into its place. That mod names 36 of 100 of the points of the compass as the part, as much as is seen at once, and the rest is beside it in the picture, so the program goes on beyond the end of the part. Another one cuts the frames of the display into an upper and a lower part without a zoom, at half the size of their places.
- tag: observed
- source: observation:menu-mod-files
- method: the lists of the shared picture and the traits of the pictures in the files of the two mods, read as data and compared with those of the game; the remarks of the first mod say that the zoom and the length of the points of the compass were changed so that their size is right
- tried: rung 1: the tutorial gives no zoom for a picture without one. rung 2: this comparison. In the game itself it explains the six pictures of C64, and the hollow square beside a thing in use, which has 32 dots in a place of 25 and would be without its right and lower side if it were cut off.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The hollow square beside a thing in use ends without its right side in the running game.

## Open questions

- C22 and C13 do not agree as they stand: by C22 only the number 2 is true and 1 is false, while by C13 the program sets mouseover to 1 for yes, and in [mcm/menu-protocol](../mcm/menu-protocol.md) a script shows a tile with visible set to 1. A file that shows something only if mouseover holds would never show it under C22. The files of both games count true as 1 and false as 0 (C54), which agrees with C13, so a reader builds that and not C22. C41 is the guess that every number but 0 is a yes, and request menu-screen-units measures it.
- What hotrect is for, what a template may hold and when it is used, where the path of an include counts from, and every property that the tutorial leaves out: the pages on the menu files of Oblivion that the tutorial links (the category "Oblivion XML" of the Construction Set wiki, with its pages on object, property and operator elements and on entities) answer part of it. They refuse automated readers and are asked for in [the design page](../../docs/design/menus-like-the-original.md#pages-to-save).
- Which elements and properties the files of the two games really use, and how often: request menu-folder-inventory (rung 2). The forms of src, the operators, the words for sides and colours and the ids of the first screen are counted (C45 to C57); both games use the same.
- The layout of a font file: request menu-font-file-layout (rung 2).
- The units of the screen: request menu-screen-units (rung 3).
- Which id means what in each menu, and which properties the program fills in: request menu-bound-traits (rung 3), run menu by menu.
- Whether the program counts true as 1 everywhere, as the files do (C54), or as 2, as C22 has it from the tutorial.
- What a circle of properties does (C40).
- Where a piece of a list goes, in which order, and when its condition holds (C71): request menu-mod-conditions (rung 3).
