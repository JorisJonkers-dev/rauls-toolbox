---
topic: looks-of-a-creature
system: actors
status: draft
---

# How a creature looks

## Scope

Which files a creature is put together from, how large it is and by which files it moves. A person is in [looks-of-a-person](looks-of-a-person.md), and what both have in common is there: where a path counts from (C16), and what a template and a levelled list are. How a model hangs from a skeleton is in [skins-and-animations](../nif/skins-and-animations.md).

## Sources

Nothing is quoted from this page.

| Page | Address | Saved |
| --- | --- | --- |
| fopdoc, CREA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CREA.html | read 2026-12-27 |

## Claims

### C1

- claim: The record of a creature holds a model, a list of names of models, a list of names of animations, a base scale as one number, and a template that is a creature or a levelled list of creatures.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/CREA.html
- method: read 2026-12-27
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record that stores one of these elsewhere, or as something else.

### C2

- claim: The model of a creature is its skeleton, and the names in the list are files in the folder of that skeleton. Together they are the whole creature.
- tag: observed
- source: observation:creature-files-counted
- method: counted in the owner's data files of both games, read as data; the numbers are in the observation
- tried: rung 1: the page of the record names the list and does not say from where it counts. rung 2: observation:creature-files-counted.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A creature whose models lie in another folder than its skeleton, or a creature with a part that neither names.

### C3

- claim: The base scale makes the whole creature larger or smaller, in every way alike, and 1 is the size of its files.
- tag: hypothesis
- source: none
- method: a guess from the name of the field; the request `creature-look` waits for it
- tried: rung 1: the page has the name and the kind of number alone. rung 2: the data files hold numbers from 0.1 to 4 and do not say what they do.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A creature with a base scale of 2 that is not twice as tall and twice as wide as one with 1.

### C4

- claim: The mark of a template for the model gives the skeleton with the list of the models, and the mark for the numbers of the fight gives the base scale.
- tag: hypothesis
- source: none
- method: a guess from the names of the marks and from how often a record repeats what its template has, which is in observation:creature-files-counted; the request `creature-look` waits for it
- tried: rung 1: the page has the names of the marks alone. rung 2: with the mark a record nearly always has the values of its template, and without it often others. That is what an editor writes and not what the game does.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A creature with one of the marks that keeps its own model or its own size.

### C5

- claim: A creature has `mtidle.kf` beside its skeleton. Its walks and runs have the names of those of people (C10 of looks-of-a-person) and lie beside the skeleton too or in the folder `locomotion` there. No creature has the same movement in both places, many have only some of them, and some that stay where they are have none.
- tag: observed
- source: observation:creature-files-counted
- method: counted in the owner's data files of both games, read as data; the numbers are in the observation
- tried: rung 1: no page lists the files of a folder. rung 2: observation:creature-files-counted.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A creature with a movement of one name in both places, or whose movements lie elsewhere.

### C6

- claim: A creature plays the movements of C5 for what their names say, and its head stays as they have it. A creature that a plugin put somewhere stands turned as its reference says and does not turn to who comes near.
- tag: hypothesis
- source: none
- method: a guess from what the files hold; the request `creature-look` waits for it
- tried: rung 1: nothing was found. rung 2: the data files hold the movements and not who plays them.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A creature that moves by another file while a changed copy of one of these lies in its place, or whose head turns to who is near.

### C7

- claim: A creature of which one model of the list has no file is shown with the others.
- tag: hypothesis
- source: none
- method: a guess from the numbers of observation:creature-files-counted: 136 creatures that a plugin of New Vegas put somewhere come, or can come from a list, from records that have such a name beside other models; the request `creature-look` waits for it
- tried: rung 1: nothing was found. rung 2: the data files hold the names and not what is done with one that names nothing.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Such a creature that is not seen at all, or that has a mark in the place of the model.

## Open questions

- What the base scale and the marks of a template do, what the head of a creature does and what a model without a file does (C3, C4, C6, C7): request `creature-look`.
- What the list of animations of a record is for. The files that it names lie in the folder `specialanims`, and nothing here plays them.
- What the four files for a creature that is hurt do. They lie in `locomotion\hurt`.
- How high above the ground a creature stands that flies.
