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

The original with the script extender xNVSE and no other extender plugin; no capture plugin takes part. What runs is written by `observe write plugin-form-id-above-master-count --out <folder>`, the `observe` command of `crates/nvdev-lab`: two starts of the game, the test plugin T at place 01 of the load order, and at place 04 with three empty plugins of this project before it. Each start has the plugin `ObserveAboveMaster.esp` (made by code with the writer of `crates/nvdata-testkit` from the record layouts of `crates/nvdata-records/layouts/fnv/`; one master, the base master, and one interior cell `ObserveAboveCell`, 01000400, with:

- an activator form with the id 01000800 and a placed reference 01000801 of it, the calibration;
- an activator form with the id 02000900 and a placed reference 02000901 of it;
- a placed reference FE000902 of the form 01000800,

all references persistent), the script texts `nvse/user_defined_functions/plugin-form-id-above-master-count/probe.txt` and `afterload.txt`, the load order and a numbered START-HERE page.

The scripts are text files and not compiled bytes in the plugin: no crate of this project encodes a program back to compiled bytes, and the opcodes of the extender's functions are not known (the observation `xnvse-function-opcodes` is open). xNVSE compiles them at run time with `CompileScript` (specs/script/xnvse-scripts-and-variables.md C20 to C23; the geckwiki page of CompileScript, saved 2026-11-21).

Find a form with functions of the extender itself, which are no part of JIP LN: [GetModIndex](https://geckwiki.com/index.php?title=GetModIndex&oldid=29906) gives the place of a plugin, [BuildRef](https://geckwiki.com/index.php?title=BuildRef&oldid=28829) makes a form from a place and an object index, the index in decimal, and [IsFormValid](https://geckwiki.com/index.php?title=IsFormValid&oldid=38932) tells whether a form is there. Ask IsFormValid before anything else is done with the form, since a wrong one can end the game. No script text names a form of the plugins by its editor id: an editor id of a plugin is not known to a text compiled at run time, and a text that names a form that is not loaded may not compile at all, so nothing would be printed exactly in the cases that should refute the hypothesis. Every form is built from a place and an object index with BuildRef and tested with IsFormValid, and with IsReference before a call that needs a reference, each test on its own line (specs/script/xnvse-identity-and-load-order.md C24 to C26, specs/script/xnvse-debugging.md C18 and C19); a form that is not there gives a row with found=0.

The person installs the folder as a mod (with a mod manager or by copying it into the Data folder), activates the plugins of one start in the order of its `load-order.txt`, starts the game, types `coc ObserveAboveCell` in the console (the console works at the main menu), so that the references of the cell are loaded, and types the console line of the start, for place 01:

`Call (CompileScript "plugin-form-id-above-master-count/probe.txt") "observe33a-place01.txt"`

The calibration comes first: `cal` rows `observe plugin-form-id-above-master-count cal place=<p> idx=<n> found=<0|1> id=<id>` — the forms 000800 and 000801 must be found at the place of T, each with its id in play, and the object index 000AAA (2730 in decimal), which T does not have, must not; its row carries no `id`. The `id` on the two rows whose form must be found is a guard, as in the requests #32 and #33b: an id printed in another way fails the guard and the run is not decided, not refuted. Then the script looks for the five objects at every place from 00 to the one after T, and at place FE, and prints an `obj` row per object and place: `observe plugin-form-id-above-master-count obj place=<p> obj=<0-4> asked=<place> found=<0|1> id=<id>`, and for the placed references also `base=<id>`. `obj` names the objects in the order of the list above (0 = the activator 01000800, 1 = the placed reference 01000801, 2 = the activator 02000900, 3 = the placed reference 02000901, 4 = the placed reference FE000902); `asked` is the place asked about, in decimal, and 254 is FE; `id` is the id the game gives the form found at the place asked, and `base`, on the rows of the placed references, the id of the base form read with GetBaseObject on the form found at the place asked, when that form is a reference (IsReference), and 00000000 when nothing is found or the form found is not a reference. The base master can have objects with these indexes itself, so the rows at place 00 are recorded, not judged, and only what T adds counts.

Then the run disables the placed reference with the object index 000901 at the place of T — built from the place and the index with BuildRef and tested with IsFormValid and IsReference, never named by its editor id — saves and loads the game itself with `Con_Save` and `Con_LoadGame` (specs/script/xnvse-debugging.md C28 and C29), and the handler registered with `SetEventHandler` for `LoadGame` — handlers survive loading another save (specs/script/xnvse-events-1.md C2) — runs `afterload.txt`, which prints the `change` row `observe plugin-form-id-above-master-count change place=<p> found=<0|1> kept=<0|1>`, whether the reference is there after the load and still disabled (GetDisabled, called on the reference built and tested in the same way), then `done plugin-form-id-above-master-count start=<name>`, which names the start, and ends the game with `Con_QuitGame` (C30). Do not touch the keyboard while it runs.

The lines go into the console output file of the start (`observe33a-place01.txt`, `observe33a-place04.txt`) with `Con_SCOF` (specs/script/xnvse-debugging.md C9). Numbers and ids only: whole numbers in decimal, ids as eight hexadecimal digits [hypothesis: specs/script/xnvse-string-formatting.md C13 does not state how many digits a loaded id gets], flags as 0 or 1. After both starts have run, one read with both files prints the recorded values and the verdict: `observe read plugin-form-id-above-master-count <game folder>/observe33a-place01.txt <game folder>/observe33a-place04.txt`. Each file holds one start: exactly one end marker, which names the start, and only the rows of that start; a start that is missing, named twice, or a row in the file of the wrong start is not decided, with the reason. Every line that begins with the prefix of the tool must belong to one row of the start, with all of the row's keys and a value that parses, in front of the end marker; anything else is not decided, with the line in the reason. The tool never changes the game's own folder; the console output file lands in the game's installation folder and is deleted there by hand. A result comes from the extender, a compatibility layer: class B and provisional until it is cross-checked on the original game alone (ADR 0040).

## Recorded values

The print-out has one line per row, `observe plugin-form-id-above-master-count <step> <key>=<value> …`, with the steps `cal`, `obj` and `change`, and ends with `done plugin-form-id-above-master-count start=<name>`, one file per start.

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| place | int | none | The place of T in the load order (all steps) |
| idx | int | none | The object index in decimal, in the calibration (step `cal`); 2730 is 000AAA |
| found | bool | none | Whether the form exists under the place asked (steps `cal`, `obj`, `change`) |
| obj | enum | none | The object: 0 = activator 01000800, 1 = reference 01000801, 2 = activator 02000900, 3 = reference 02000901, 4 = reference FE000902 (step `obj`) |
| asked | int | none | The place asked about, in decimal; 254 is FE (step `obj`) |
| id | id | none | The id the game gives the form found at the place asked (steps `cal`, `obj`); on the two calibration rows whose form must be found it is a guard |
| base | id | none | On the rows of the placed references: the id of the base form read on the form found at the place asked (step `obj`) |
| kept | bool | none | Whether the disabled state survived the save and the load (step `change`) |

## Expected

All five objects exist at the place of T. At place 04 their ids in play are 04000800, 04000801, 04000900, 04000901 and 04000902, and the base form of 04000901 is 04000900. The change is kept.

## Proved wrong by

A record that is missing while the calibration is found, that keeps the top byte 02 or FE in play, or that ends up under another plugin of the load order.

## Result

Not run yet.
