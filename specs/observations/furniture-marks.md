---
id: furniture-marks
spec: nif/furniture
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-28
game: the owner's New Vegas with all add-ons and Tale of Two Wastelands, edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: Tale of Two Wastelands
scenario: none
capture: lane-report-787-counts
runs: 1
reproduced-by: none
---

# Observation: what the files hold of the marks of furniture and of the animations for them

## Question

Do the marks in the models, the bits in the records and the conditions of the animations fit together, so that a pose and a place follow from them for whoever sits down?

## Hypothesis

The claims C1 to C7 of the spec, and C1 to C8 of [idles-of-a-person](../actors/idles-of-a-person.md).

## Tried above

- rung 1: the description of the format has the fields of the block and no unit, and the page about the record has the name of the field alone.

## Inputs

The records of furniture, of animations and of placed things of a load order with New Vegas, its add-ons and Tale of Two Wastelands, and the models and animations that they name, read as data. Counted were marks, bits, angles, numbers of kinds, numbers in conditions, and the movements of two nodes. No text of the game was written down. The rules of the two specs were applied to every placed piece by a script, apart from the code of this repository.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| models | count | models | How many models have a block with marks, and where it hangs |
| marks | count | marks | How many marks there are, by their kind |
| angle | int | thousandths of a radian | The angle of a mark |
| bits | count | records | How many records have a bit |
| poses | count | marks | How many marks of placed furniture have a pose, and a way in |

## Expected

Every mark that a record switches on has a pose for a grown man.

## Proved wrong by

Marks beyond the last one in most records, or many marks without a pose.

## Result

Supported in most parts.

- **Models**: 184 models of furniture were found. 178 have one block with marks, which the root names each time, and 6 have none. Of the roots 25 have a place of their own, and 3 of them a real turn.
- **Marks**: 319, up to 6 in a model. The two small numbers are the same in all of them, and 17 kinds of them are there. The angle goes from 0 to 6,283; more than nine of ten are a multiple of a quarter of a turn when it counts in thousandths of a radian.
- **Records**: 198 of 369 have bit 30, 87 bit 31, and 84 neither. Of the 353 whose model was found none has all marks off, 191 leave some marks of the model off, and 21 have a bit beyond the last mark.
- **Animations**: 2,352 records, of which 1,819 name a file and 533 a folder. 828 are at the top, and 8 of those ask whether somebody sits or lies. 15 places are named by more than one record as the one before.
- **Conditions**: outside of these records 183 of 191 conditions with `GetSitting` compare with 3.
- **Poses**: of the 33,132 marks of placed furniture that a record switches on, 32,312 have a pose for a grown man by the rules of the spec, and all of these have a way to sit down as well. The others are of the kinds 10 (29 marks), 19 (609) and 22 (182 of 833): their records ask for functions that this script could not answer, and those of kind 10 for a list of records, which it did not know either.
- **Movements**: the way to sit down on a chair moves the root by about 50 units, that into a bed by 69, and the poses move it nowhere. Most of them begin at the origin. The two for a stool begin 41 and 38 units behind it, and the ways to get up from a chair, a bed and the floor begin where the ways to sit down end.

What the original does with these numbers was not looked at. Requests to the running game: [actor-task-unloaded](actor-task-unloaded.md) for where somebody is when his cell is loaded, and the open questions of the spec.
