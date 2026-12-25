---
topic: loading-and-films
system: menus
status: draft
---

# Loading screens and films

## Scope

What a loading screen of Fallout 3 and New Vegas shows, where its picture and its text come from and what chooses them; and the films of the two games: which file format they have, as far as its description is published, and when one plays. The first screen is in [start-pause-settings](start-pause-settings.md). How the engine plays a film is in [the design page](../../docs/design/menus-like-the-original.md#films); this file states only what is known of the original.

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| GECK wiki, the pages of the script functions for loading screens | under https://geckwiki.com/index.php?title= | saved 2026-11-21 |
| MultimediaWiki: Bink Container, Bink Video, Bink Audio | https://wiki.multimedia.cx/index.php/Bink_Container | read 2026-12-25 |
| The manuals of both games, the line on the film library | https://store.steampowered.com/manual/22380 | read 2026-12-25 |
| The layouts of the records LSCR and LSCT in this repository | `crates/nvdata-records/layouts/fnv/` | a lead, see C4 |

## Claims

**Loading screens**

### C1

- claim: The loading screen is a menu with the number 1007, and its file uses a model that moves.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML
- method: read; page saved 2026-11-21; and the page MenuMode
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The top menu while a saved game loads is not 1007.

### C2

- claim: A loading screen is a record of the plugins. It names a texture, which lies in a folder for loading below the folder of the interface, and a second record, its type.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLoadScreenTexture
- method: read; page saved 2026-11-21; and the page GetLoadScreenType
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A loading screen record of the unchanged game for which the function gives no texture.

### C3

- claim: The type of a loading screen has a colour for its text, as red, green and blue. The example on the page reads 255, 180 and 53 from the type that the ordinary loading screens of New Vegas use.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLoadScreenTypeTextRGB
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives three other numbers for that type in the unchanged New Vegas.

### C4

- claim: A loading screen record can name where it belongs, either a cell or a world with a square of its grid, and can carry a mark that it shows on the first screen. Its type says what the screen adds to the picture, one of: nothing, the progress to the next level, an objective, a tip, or figures of the game so far. The type also holds a place and a size for the text, two fonts by number, how the text is set (left, middle, right), and a turn.
- tag: hypothesis
- source: none
- method: none; read the merged layouts crates/nvdata-records/layouts/fnv/lscr.json and lsct.json; the projects they come from were not opened
- tried: rung 1: the saved pages name the texture, the type and the colour of the text, and nothing else of the two records. rung 2: the two layouts in this repository come from two other projects, which give a public definition of the records as their basis; no file of a player was read for this claim. A request of rung 2 that counts the records by kind and place is still to be written with the group that builds the loading screen.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The record lane of the system test decodes the loading screens of the player's plugins and finds a type with a sixth kind, or a record with fields that the layout does not have.

### C5

- claim: Of all loading screens the game shows one that belongs to the place that is loaded, or one that belongs to no place. A script can make it show only those of the place.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLocationSpecificLoadScreensOnly
- method: read; page saved 2026-11-21. The page states the switch; that without it the screens without a place are shown too follows from the word "only"
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the switch on, the unchanged game shows a loading screen that names no place, or switching it changes nothing in which screens are shown over 20 loadings of one place.

### C6

- claim: A loading screen shows a tip, and a wheel that turns while the game loads. Loading a saved game, a fast travel and a door all show one.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-1](../tweaks/settings-menus-1.md), C22, and [tweaks/settings-menus-3](../tweaks/settings-menus-3.md), C13, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A door between two cells of the unchanged game shows no loading screen at all.

### C7

- claim: A loading screen goes as soon as loading is done, with a fade, and the game waits up to 3 seconds for that fade on the way to the first screen.
- tag: hypothesis
- source: none
- method: none; inferred from the merged spec [tweaks/settings-menus-1](../tweaks/settings-menus-1.md), C19, and [tweaks/settings-menus-3](../tweaks/settings-menus-3.md), C13, which says what a plugin of a collection of tweaks changes. That the unchanged game is as this claim says is the inference, and no page was opened for it
- tried: rung 1: the documentation of the plugin, as the merged spec has it, says what the plugin changes and not what the unchanged game shows. rung 3: request menu-time-and-keys, which tries each such claim once, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The loading screen of the unchanged game stays until a key is pressed.

### C8

- claim: While a loading screen shows, the console cannot be shown and Alt with F4 does not close the game.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: the merged spec read the page, which states what the original game does; it was not opened again here; taken from the merged spec [original-faults/engine-bugs-tweaks-menus](../original-faults/engine-bugs-tweaks-menus.md), C30 and C38
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Alt with F4 closes the unchanged game during a loading screen.

### C9

- claim: The picture fills the screen from side to side and keeps its shape. The text stands in the lower third. The level of the character and a bar for the progress to the next level stand in a lower corner, and the wheel in the other one.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-start-pause-settings, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The measurement of request menu-layout-start-pause-settings puts a part more than 5 percent of the height of the screen away from the place named here, finds the parts in another order, or finds that another clause of this claim (a frame, a colour, a mark, how a text is set, what is seen behind) does not hold; the request records each such clause by itself.

### C10

- claim: Fallout 3: a loading screen changes its picture and its text every few seconds while loading lasts. New Vegas: one picture and one text stay.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals of both games name the parts of this screen and not where they stand, the saved pages of the GECK wiki do not describe the screen, and PCGamingWiki refuses automated readers. rung 2: the menu file of the player holds the places, and no tool of this project reads it yet. rung 3: request menu-layout-start-pause-settings, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A long loading of Fallout 3 shows one picture throughout, or one of New Vegas shows two.

### C11

- claim: The pictures of the loading screens are as wide as high or wider than high by a fixed share, so on a screen of another shape the game cuts them or leaves bars.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: no saved page and neither manual says. rung 2: request menu-folder-inventory, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Request menu-folder-inventory finds loading pictures of several shapes without a common one.

**Films**

### C12

- claim: Both games play their films with the library Bink, as the manuals say in their legal lines.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read; the manual of the PC version of New Vegas as the store serves it, read 2026-12-25; the last page; the manual of Fallout 3 has the same line
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A film file of either game that starts with the signature of another format.

### C13

- claim: A file of that format starts with three letters, BIK for the first kind and KB2 for the second, and a fourth letter for the revision. All numbers are little-endian. The first 44 bytes are: the signature, the size of the file without its first 8 bytes, the number of frames, the size of the largest frame, the number of frames once more, the width and the height of the picture, the two parts of the frame rate, flags, and the number of sound tracks. Then come three tables with one entry of 4 bytes for each sound track, 12 bytes a track in all: first one that the page gives as two unknown bytes and two for the number of channels, then one with the sample rate and the flags of the track, then one with its id. The page names both the number of channels and a flag for stereo; a reader takes the flag and checks the number against it.
- tag: documented
- source: https://wiki.multimedia.cx/index.php/Bink_Container
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file with the signature BIK whose two numbers at the bytes 20 to 27 are not the size of its picture, or whose table of frames does not begin 44 bytes plus 12 for each sound track into the file.

### C14

- claim: In the flags of the film, one bit says that there is a plane for how solid the picture is, one that the picture is grey, and four bits how the picture is to be made twice as high or wide. In the flags of a sound track, one bit says stereo and one which of two transforms the sound uses.
- tag: documented
- source: https://wiki.multimedia.cx/index.php/Bink_Container
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A film with the bit for grey whose frames hold colour.

### C15

- claim: After the headers comes a table with one more entry than there are frames. An entry is the place of a frame in the file; its lowest bit says that the frame is a key frame and is not part of the place. A frame is as long as the distance to the next entry, and the last entry is the size of the file. A frame holds, for each sound track, a length, a number of samples and the sound, and then the picture.
- tag: documented
- source: https://wiki.multimedia.cx/index.php/Bink_Container
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file in which the last entry of the table is not its size.

### C16

- claim: The published description of the coding of the picture is not complete: it lists the ten kinds of block and the six kinds of bundle, and it leaves out the tables of the trees, the transform and the reading of the coefficients. The description of the sound is an outline: the sizes of a frame for three ranges of sample rate, the bands and how a quantiser is read, without the transforms and without how the coefficients are packed.
- tag: documented
- source: https://wiki.multimedia.cx/index.php/Bink_Video
- method: read 2026-12-25; and the page Bink Audio; both pages were read through a summary on 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A decoder written from those two pages alone decodes a film made with the tools of the library.

### C17

- claim: The films of both games have the signature BIK, a revision from f to i, and one sound track.
- tag: hypothesis
- source: none
- method: none; a guess from the years of the two games, which are before the second kind of the format
- tried: rung 1: no saved page and neither manual says. rung 2: request film-container-header, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Request film-container-header finds a film with the signature KB2, or one with no or several sound tracks.

### C18

- claim: The films lie loose in a folder of their own below the folder of data, and not in an archive.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: no saved page and neither manual says. rung 2: request film-container-header, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Request film-container-header finds no such folder, or the films inside an archive.

### C19

- claim: A film plays: when the program starts, before the first screen; at the first screen, while the game loads (C6 of [start-pause-settings](start-pause-settings.md)); when a new game begins; and at the end of the game. A script can start one.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-time-and-keys, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The unchanged game shows no film when a new game begins.

### C20

- claim: A film fills the screen and keeps its shape, with black beside or above it on a screen of another shape. Any key ends it, except while the game loads behind it. It shows no subtitles.
- tag: hypothesis
- source: none
- method: none; a guess from how the screen is remembered, to be measured
- tried: rung 1: the manuals and the saved pages of the GECK wiki do not say. rung 3: request menu-time-and-keys, not run.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A film of the unchanged game cannot be ended with a key, or a film is stretched on a wide screen.

## Open questions

- Which signature, revision, size, frame rate and sound tracks the films of both games have, and where they lie: request film-container-header (rung 2). It decides which decoder the engine needs.
- How many loading screens there are of each kind, how many name a place and how many carry the mark for the first screen: a count of rung 2, to be asked for by the group that builds the loading screen.
- The places on the loading screen: request menu-layout-start-pause-settings.
- When films play and how they end: request menu-time-and-keys.
- The page "Loading screen" of the GECK wiki, which the function pages link, is not saved; it is asked for in [the design page](../../docs/design/menus-like-the-original.md#pages-to-save).
