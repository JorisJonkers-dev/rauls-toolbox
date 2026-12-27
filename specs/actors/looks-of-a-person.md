---
topic: looks-of-a-person
system: actors
status: draft
---

# How a person looks

## Scope

Which files a person is put together from, and what the records change in them: the skeleton, the body, the head, the hair, the eyes and the clothes. What the numbers of a face do to a file is in [face-files](../faces/face-files.md). How the skin, the hair and the eyes are lit is left to the files of the shaders. How things are drawn from a levelled list is in [leveled-lists](../inventory/leveled-lists.md).

## Sources

Nothing is quoted from these pages. The pages of the wiki of the editor could not be opened on the day of reading, so only the extracts that a web search shows were read, and what rests on them alone is a hypothesis.

| Page | Address | Saved |
| --- | --- | --- |
| fopdoc, NPC_ | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html | read 2026-12-26 |
| fopdoc, RACE | https://tes5edit.github.io/fopdoc/FalloutNV/Records/RACE.html | read 2026-12-26 |
| fopdoc, HDPT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/HDPT.html | read 2026-12-26 |
| fopdoc, ARMO | https://tes5edit.github.io/fopdoc/FalloutNV/Records/ARMO.html | read 2026-12-26 |
| fopdoc, ARMA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/ARMA.html | read 2026-12-26 |
| fopdoc, BMDT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/BMDT.html | read 2026-12-26 |
| fopdoc, Model | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/Model.html | read 2026-12-26 |

## Claims

### C1

- claim: The record of a person holds the race, the hair with its length and its colour as red, green and blue, the eyes, any number of further head parts, 50, 30 and 50 numbers of the face, a height and a weight. A mark of its configuration makes the person a woman.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record that stores one of these elsewhere, or with another number.

### C2

- claim: The model that the record of a person names is the skeleton, and it names no body: the body and the head come from the race. In both games it is one skeleton for men and women, or a marker without bones for some people who have a template.
- tag: observed
- source: observation:person-files-counted
- method: counted in the owner's data files of both games, read as data; the numbers are in the observation
- tried: rung 1: the page of the record lists a model and does not say of what. rung 2: observation:person-files-counted.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record of a person whose model is a body, or a person whose skeleton is not the file that the record names.

### C3

- claim: The record of a race has the parts of a head and of a body for men and for women, each with a number, a model and a texture. The numbers of a head are 0 head, 1 ears, 2 mouth, 3 lower teeth, 4 upper teeth, 5 tongue, 6 left eye and 7 right eye. Those of a body are 0 upper body, 1 left hand, 2 right hand and 3 texture of the upper body. It also has the usual face and the height for each sex, and a mark for a race of children.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/RACE.html
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record that stores one of these elsewhere, or with another number.

### C4

- claim: A hair has a model and a texture. Eyes have a texture alone, so their models are those of the race. A head part has a model and can name further parts that come with it.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/HDPT.html
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record that stores one of these elsewhere, or with another number.

### C5

- claim: A garment covers places on a body, one bit for each: 0 head, 1 hair, 2 upper body, 3 left hand, 4 right hand, 5 weapon, 6 computer on the arm, 7 backpack, 8 necklace, 9 headband, 10 hat, 11 glasses, 12 nose ring, 13 earrings, 14 mask, 15 choker, 16 something in the mouth, 17 to 19 more of the body. It can name a list of pieces that come with it.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/BMDT.html
- method: read 2026-12-26; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/ARMO.html and https://tes5edit.github.io/fopdoc/FalloutNV/Records/ARMA.html
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record that stores one of these elsewhere, or with another number.

### C6

- claim: A garment has a model on the body for men and one for women. When it has one of the two alone, both wear that one.
- tag: hypothesis
- source: none
- method: a guess from the names of the fields and from public posts; the request `person-worn-choice` waits for it
- tried: rung 1: the page of the record (https://tes5edit.github.io/fopdoc/FalloutNV/Records/ARMO.html) lists the four models and does not say what happens without one of them. rung 2: which garments of the game have one model can be counted in the data files, but not what is drawn then.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A woman who wears a garment with a model for men alone and has nothing on.

### C7

- claim: Of two garments that cover a place in common a person wears one: one that covers the upper body before one that does not, then the one with the higher threshold, then the higher resistance, then the higher value, then the lower number of its record.
- tag: hypothesis
- source: none
- method: a guess from the names of the fields and from public posts; the request `person-worn-choice` waits for it
- tried: rung 1: an extract of the page Armor of the GECK Wiki says that garments which cover a part in common exclude each other. Posts say that people take what holds off most. Nothing on what decides between two that hold off the same. rung 2: the data files do not say what is worn. Without the upper body first, 2 of 2,175 people of New Vegas who are on at the start and have something for it would have a bare one.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person who has the two garments of a case of the request and wears the other one.

### C8

- claim: The mark for traits of a template gives all that is seen of a face and a body: sex, race, face, hair, eyes, head parts and height. The mark for the model gives the skeleton and the mark for the things gives what the person starts with.
- tag: hypothesis
- source: none
- method: a guess from the names of the fields and from public posts; the request `person-template-looks` waits for it
- tried: rung 1: public pages name the marks, and a post says that the traits decide the race and the sex. None lists hair, eyes and height one by one. rung 2: the data files hold the marks and not what they do.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person with the mark for traits alone who has hair, eyes or a height of their own record.

### C9

- claim: The part 3 of a body names an EGT file.
- tag: observed
- source: observation:person-files-counted
- method: counted in the owner's data files of both games, read as data; the numbers are in the observation
- tried: rung 1: the page of the race calls the part a texture of the upper body and does not name the kind of file. rung 2: observation:person-files-counted.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A race whose part 3 is a file of another kind.

### C10

- claim: The folder `locomotion` beside the skeleton has `mtidle.kf` for everybody, and in its folders `male`, `female` and `child` the walks `mtforward`, `mtbackward`, `mtleft` and `mtright`, and the runs with the same names after `mtfast`.
- tag: observed
- source: observation:person-files-counted
- method: counted in the owner's data files of both games, read as data; the numbers are in the observation
- tried: rung 1: posts and lists of files of public mods name some of these files. rung 2: observation:person-files-counted.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A game whose files of these names lie elsewhere.

### C11

- claim: The file of a hair has two shapes, whose names begin with NoHat and Hat, and the shapes of a face for them lie in files of their own, named like the hair with `nohat` and `hat` at the end. Beside many models that are worn on the head lies a file with the shapes of a face too.
- tag: observed
- source: observation:person-files-counted
- method: counted in the owner's data files of both games, read as data; the numbers are in the observation
- tried: rung 1: posts and a page of a public mod (https://www.nexusmods.com/newvegas/mods/63649) say it. rung 2: observation:person-files-counted.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A hair file whose shapes have other names.

### C12

- claim: A garment on the places 0, 2, 3 or 4 takes the place of the head, the body, the left hand or the right hand of the race. One on the place 1 hides the hair and, with the place 0, everything on the head.
- tag: hypothesis
- source: none
- method: a guess from the names of the fields and from public posts; the request `person-worn-choice` waits for it
- tried: rung 1: the page of the garment names the places and says nothing about what is hidden. rung 2: the data files do not say what is drawn.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person who wears a garment on one of these places and still shows the part of the race.

### C13

- claim: The places of a hair, an eye, a mouth, a beard or a hat without a skin count from the head bone, along the axes of the figure as it stands at rest and not along those of the bone. The files of most eyes, mouths, teeth and tongues have the turn from these axes to those of the bone at their root already, and are not turned again.
- tag: observed
- source: observation:person-files-counted
- method: counted in the owner's data files of both games, read as data; the numbers are in the observation. Every head has a skin, which gives the turn
- tried: rung 1: nothing found on models without bones. rung 2: observation:person-files-counted.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A part of a head in the files of a game that lies around the feet of the figure, or on its side.

### C14

- claim: The colour of the hair is multiplied with the texture of the hair, of a beard and of brows. The colour is stored as a texture stores colours.
- tag: hypothesis
- source: none
- method: a guess from the names of the fields and from public posts; the request `person-head-parts` waits for it
- tried: rung 1: the page of the record names the colour and not what it does. rung 2: the data files do not say how it is drawn.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A hair with a white texture whose colour in the picture is another one than that of the record.

### C15

- claim: A part of a garment that shows skin has the texture of the body of the race and the colour of the skin of the person who wears it.
- tag: hypothesis
- source: none
- method: a guess from the names of the fields and from public posts; the request `person-worn-choice` waits for it
- tried: rung 1: a page of the marks of a model (https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/Model.html) lists marks for the parts of a face and a body and does not say what they do. rung 2: the marks can be counted in the data files.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two people of different races in one garment whose bare arms have the same colour.

### C16

- claim: A path of a model in a record counts from the folder `meshes`, and one of a texture from the folder `textures`.
- tag: observed
- source: observation:person-files-counted
- method: counted in the owner's data files of both games, read as data; the numbers are in the observation
- tried: rung 1: the pages of the records call them paths and do not say from where. rung 2: observation:person-files-counted.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record whose path names a file only when it is counted from another folder.

### C17

- claim: The height of a person is the height of the race for their sex times their own, and the whole body grows by it in every way.
- tag: hypothesis
- source: none
- method: a guess from the names of the fields and from public posts; the request `person-template-looks` waits for it
- tried: rung 1: the pages give a height to both and do not say how they go together. rung 2: the data files do not say it either.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person with a height of 1.1 in a race with 1.1 who is not 1.21 times as tall as the skeleton.

### C18

- claim: The pieces of a skin with a number from 100 to 113 or from 200 to 213 close a body where a limb came off, and are not seen on a body that is whole.
- tag: hypothesis
- source: none
- method: a guess from what the files hold
- tried: rung 1: what the numbers stand for is claim C13 of [skins and animations](../nif/skins-and-animations.md); no page says when they are drawn. rung 2: observation:person-files-counted counts them and does not say when they are drawn.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person with all limbs on whom such a piece is seen.

### C19

- claim: The numbers of the colour of a face shade the skin of the body by the EGT file of the race (C9) as they shade the head by the EGT file beside the model of the head.
- tag: hypothesis
- source: none
- method: a guess from what the files hold
- tried: rung 1: posts say that a body is tinted by an EGT file, and that a seam shows at the neck without one. rung 2: the data files do not say how it is drawn; the request `person-files` waits for it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A body that keeps its colour while the numbers of the colour of the face change.

### C20

- claim: A person plays the movements of C10 for what their names say: a man those of `male`, a woman those of `female` and somebody of a race with the mark for children those of `child`.
- tag: hypothesis
- source: none
- method: a guess from what the files hold
- tried: rung 1: posts name two of the files. rung 2: the data files hold the files and not who plays them; the request `person-files` waits for it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person who moves by another file while a changed copy of one of these lies in its place.

### C21

- claim: A person with something on the places 1, 9 or 10 shows the shape of their hair for under a hat, and what is worn on the head takes the shape of the face when a file beside it says how.
- tag: hypothesis
- source: none
- method: a guess from what the files hold
- tried: rung 1: posts say that hats need such files. None says which places count as a hat. rung 2: the data files do not say what is drawn; the request `person-head-parts` waits for it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person with a headband alone whose hair keeps the first shape, or a hat that is the same on two faces.

### C22

- claim: A person whose record names the marker without bones (C2) is seen with the usual skeleton of people.
- tag: hypothesis
- source: none
- method: a guess from what the files hold
- tried: rung 1: nothing found. rung 2: all of these people have a template, a race and things, so they are meant to be seen; how they are drawn the files do not say.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Such a person in the game who is not seen, or who stands without moving.

### C23

- claim: The numbers of the colour of a face are those of the race and those of the person added up, and both count the same. Each game has a ready picture of this sum for most of its people, `textures\characters\facemods\<plugin>\<FormID>_0.dds`. A pixel of it is one half, plus half of the sum of [claim C6 of the face files](../faces/face-files.md) as a share of a full colour.
- tag: observed
- source: observation:person-files-counted
- method: the mean colour of 3,032 and 1,731 of these pictures was compared with the sums that `nvdata-face` gives for the same people, by least squares over the numbers of the person and of the race
- tried: rung 1: posts name the folder and say that the pictures tint a face. rung 2: observation:person-files-counted.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person whose picture is not this sum.

### C24

- claim: As a texture stores colours, the colour of a skin is that of its texture times one plus the sum of C23, so times twice the ready picture.
- tag: hypothesis
- source: none
- method: a guess from the form of the ready pictures: a picture around one half with half of the range is what one multiplies by and doubles. Added to the texture instead, as the maker of the faces describes it, the sums make many people of the dark races pure red and black
- tried: rung 1: the pages on the face files say that the sum is added to a picture that no game has. rung 2: the ready pictures hold the sum and not how it is used; the request `person-files` waits for it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Dark skin in the game that is darker or redder than this product.

### C25

- claim: The texture that a race names for a body or a hand is for the parts that the model marks as skin. Other parts of the model keep the texture of their file.
- tag: hypothesis
- source: none
- method: a guess from the files: the body of a man has one part that is marked as skin and one that is not, which is what he wears when he has no clothes
- tried: rung 1: nothing found. rung 2: observation:person-files-counted counts the marks, and does not say which texture is drawn.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Somebody without clothes who wears nothing in the game.

### C26

- claim: What the corners of a hair, a beard and a brow store in the place of a colour is no colour, and the picture is not multiplied by it.
- tag: hypothesis
- source: none
- method: counted: in 126 of these 142 shapes green and blue are 1 at every corner, and the mean of red is 0.06 to 0.78 in all of them. As a colour that would turn the hair of both games blue and green. What the game does with it was not measured
- tried: rung 1: nothing found. rung 2: observation:person-files-counted.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A hair in the game that changes its colour when these numbers do.

## Open questions

- What a person puts on, what it hides and what a garment with one model does (C6, C7, C12, C15): request `person-worn-choice`.
- What comes from a template, and how the heights go together (C8, C17): request `person-template-looks`.
- When the smaller shape of a hair is shown, and what the colour of the hair does (C14, C21): request `person-head-parts`.
- Which of its files a person moves by, and how its colour is shaded (C19, C20, C22, C24): request `person-files`.
- When the pieces are drawn that close a body (C18). It belongs to whoever builds the loss of limbs.
- What the length of the hair and the weight of a person do. Nothing here uses them.
