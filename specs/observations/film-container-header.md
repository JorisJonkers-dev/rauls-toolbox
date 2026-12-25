---
id: film-container-header
spec: menus/loading-and-films
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-25
game: none
oracle-class: none
provisional: no
extender: none
language: none
mods: none
scenario: none
capture: none
runs: 0
reproduced-by: none
---

# Observation: which version, size and sound the films of both games have

## Question

Which signature and revision do the film files of New Vegas and Fallout 3 have, how large is their picture, how fast do they run, how many sound tracks do they carry, and where do they lie?

## Hypothesis

Every film has the signature of the first kind of the format, a revision from f to i, and one sound track; the films lie loose in a folder of their own below the folder of data.

## Tried above

- rung 1: the manuals name the library. The public description of the container gives every field of the header. No public page says which version the games use.

## Inputs

An unchanged New Vegas and an unchanged Fallout 3. Every file below the folder of data and in its archives that begins with one of the two signatures of the container; from each only the first 44 bytes and the headers of its sound tracks are read, as the spec describes them. No frame is decoded.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | new-vegas, fallout-3 |
| films | count | none | Files with a signature of the container, for each game |
| folders | count | none | Different folders that hold films, for each game |
| film | order | none | One row for each film from here on: its place in the list of films sorted by name |
| loose | bool | none | This film is a loose file, not in an archive |
| kind | enum | none | first, second |
| revision | enum | none | The fourth letter, as its place in the alphabet |
| width | int | pixels | Width of the picture |
| height | int | pixels | Height of the picture |
| frames | count | none | Number of frames |
| rate | float | frames per second | The two numbers of the rate, divided |
| seconds | float | seconds | Frames by rate |
| alpha | bool | none | The flag for a plane of how solid the picture is |
| grey | bool | none | The flag for a grey picture |
| scaling | enum | none | The four bits for doubling, as a number |
| sound_tracks | count | none | Number of sound tracks |
| sound_rate | int | hertz | Sample rate of a track |
| sound_stereo | bool | none | The flag for stereo |
| sound_transform | enum | none | Which of the two transforms the flag names |
| table_ok | bool | none | The last entry of the table of frames is the size of the file |

## Expected

The first kind in every film, one revision or two neighbouring ones, one sound track each, no plane for how solid, all in one folder.

## Proved wrong by

A film of the second kind; a film with several sound tracks or none; a film inside an archive, or films in several folders; a file whose table of frames does not end at its size.

## Result
