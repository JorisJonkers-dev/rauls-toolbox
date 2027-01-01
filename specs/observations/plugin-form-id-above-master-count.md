---
id: plugin-form-id-above-master-count
spec: esm/form-ids
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-24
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

# Observation: what the game does with a form id whose top byte is above the number of masters

## Question

Does the original load a record whose form id has a top byte above the number of masters of its plugin, and under which id?

## Hypothesis

The game treats every top byte at or above the number of masters as the plugin itself: the record loads, and its id in play has the place of the plugin in the load order as its top byte and keeps its object index.

## Tried above

- rung 1: question 10.4.11 of the xEdit manual says so for the tool (specs/esm/form-ids.md C20). The same manual, chapter 18, calls these ids a fault that its functions have to deal with. No page says what the game does.
- rung 2: observation:plugin-form-id-top-byte found 1 such record in New Vegas (a placed reference with top byte 02 in a plugin of one master) and 6 in Fallout 3 (3 INFO, 2 QUST, 1 REFR). The data shows that they exist, not what becomes of them.
- rung 2, on 2027-01-01, the test `game_data_observed_form_ids_that_no_master_explains` (`cargo nextest run -p nvdev-systest --profile game-data -E 'test(no_master_explains)'`, with the variables of the game-data lane). All 7 records (1 of New Vegas in 1 plugin, 6 of Fallout 3 in 4) have a top byte of exactly the master count plus one. The object index is below 0x1000 for the 1 and for 5 of the 6. None of the 7 shares its object index with a record that its plugin numbers with the master count, and no other plugin of its game has a record for it. A field of exactly 4 bytes in the same plugin holds the id as stored for 0 of the 1 and 2 of the 6, and the id with the top byte of the plugin itself for 0 of the 1 and 2 of the 6. The plugins of the owner's mod folders hold no record above their master count. So the files do not say what the game makes of these ids.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin. A test plugin T made by this project with one master, the base master, and in one interior cell of its own:

- an activator form with the id 01000800 and a placed reference 01000801 of it, the calibration;
- an activator form with the id 02000900 and a placed reference 02000901 of it;
- a placed reference FE000902 of the form 01000800.

Find a form with three functions of the extender itself, which are no part of JIP LN: [GetModIndex](https://geckwiki.com/index.php?title=GetModIndex&oldid=29906) gives the place of a plugin, [BuildRef](https://geckwiki.com/index.php?title=BuildRef&oldid=28829) makes a form from a place and an object index, and [IsFormValid](https://geckwiki.com/index.php?title=IsFormValid&oldid=38932) tells whether a form is there. Ask IsFormValid before anything else is done with the form, since a wrong one can end the game. The calibration comes first: the forms 000800 and 000801 must be found at the place of T, and the object index 000AAA, which T does not have, must not.

Run it with T at place 01 of the load order, then at place 04 with three empty plugins of this project before it. In each run:

1. Move the player to the cell. List its references with GetRefs and record the id of each and of its base form (GetBaseObject).
2. Look for the object indexes 000900, 000901 and 000902 at every place from 00 to the one after T, and at place FE. Record which exist. The base master can have objects with these indexes itself, so look at place 00 without T first and count only what T adds.
3. Disable the placed reference 000901, save, load, and record whether it is still disabled.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| load_place | int | none | The place of T in the load order |
| id_in_file | id | none | The id as stored in T |
| found_at_place | int | none | Each place under which the form exists |
| id_in_play | id | none | The id the game gives it |
| base_id_in_play | id | none | For placed references, the id of the base form |
| change_kept | bool | none | Whether the change survived the save and the load |

## Expected

All five objects exist at the place of T. At place 04 their ids in play are 04000800, 04000801, 04000900, 04000901 and 04000902, and the base form of 04000901 is 04000900. The change is kept.

## Proved wrong by

A record that is missing while the calibration is found, that keeps the top byte 02 or FE in play, or that ends up under another plugin of the load order.

## Result

Not run yet.
