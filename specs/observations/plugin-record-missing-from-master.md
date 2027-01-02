---
id: plugin-record-missing-from-master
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

# Observation: what the game does with a record that has the prefix of a master which does not define it

## Question

Does the original load a record whose top byte names a master when that master has no record with this object index?

## Hypothesis

The record loads as a form of its own under the place of the master, as if the master had defined it, and other plugins with the same master can change it.

## Tried above

- rung 1: the xEdit manual, chapter 18, has a name for such records, injected records, and a function that makes them, so they are known and used by mods. It does not say what the game does with them.
- rung 2: observation:plugin-form-id-top-byte found 39 of them in 5 of 9 plugins of New Vegas that have a master, none deleted, and no plugin of the roots defines them. The data does not say why they are there or whether they load.
- rung 2, on 2027-01-01, the test `game_data_observed_form_ids_that_no_master_explains` (`cargo nextest run -p nvdev-systest --profile game-data -E 'test(no_master_explains)'`, with the variables of the game-data lane). New Vegas, its own files alone: 39 records in 5 plugins; 38 have an object index of 0x1000 or above; 30 are named by a field of exactly 4 bytes in their own plugin, so the plugin itself uses them; no other plugin of the game has a record for any of them. Their types: STAT 10, MESG 5, QUST 5, SCPT 5, ARMO 4, WEAP 4, TXST 3, AVIF 1, MISC 1, SPEL 1. Fallout 3: none. The plugins of the owner's mod folders, with masters read from all copies: 26 such records in 8 plugins, 20 with an object index of 0x1000 or above, 1 named by such a field, none held by another plugin. Files can show that the records are used, not that the game loads them.

## Inputs

The original with the script extender xNVSE and no other extender plugin; no capture plugin takes part. Four plugins made by this project, in this load order after the base master: an empty plugin `ObservePad.esp`, so that the place of M in play (02) differs from its place in the lists of T and U (01); `ObserveM.esp`; `ObserveT.esp`; and `ObserveU.esp`. T and U have the masters base master and M. None of the four has the master flag, or the empty plugin would load after M. The plugins are made by code with the writer of `crates/nvdata-testkit` from the record layouts of `crates/nvdata-records/layouts/fnv/`.

- M defines a miscellaneous item with the object index 000800 and the weight 1.
- T holds an item with the id 01000900 and the weight 2, which M does not define, and a persistent placed reference 02000901 of it in a cell of T (`ObserveMissingCellT`, 02000400). It also changes the item 01000800 of M to the weight 3.
- U holds an item with the id 01000900 and the weight 4.

What runs is written by `observe write plugin-record-missing-from-master --out <folder>`, the `observe` command of `crates/nvdev-lab`: four starts over this one load order, with different active sets — M alone (`cal-m-alone`), M and T (`m-t`), M, T and U (`m-t-u`), and M and U (`m-u`). The empty plugin is active in every start. Each start has the script text `nvse/user_defined_functions/plugin-record-missing-from-master/probe.txt`, the load order, which says which of the four plugins are active, and a numbered START-HERE page. The script is a text file and not compiled bytes in the plugin: no crate of this project encodes a program back to compiled bytes, and the opcodes of the extender's functions are not known (the observation `xnvse-function-opcodes` is open). xNVSE compiles it at run time with `CompileScript` (specs/script/xnvse-scripts-and-variables.md C20 to C23; the geckwiki page of CompileScript, saved 2026-11-21).

Find a form with functions of the extender itself, which are no part of JIP LN: [GetModIndex](https://geckwiki.com/index.php?title=GetModIndex&oldid=29906) gives the place of a plugin, [BuildRef](https://geckwiki.com/index.php?title=BuildRef&oldid=28829) makes a form from a place and an object index, the index in decimal, and [IsFormValid](https://geckwiki.com/index.php?title=IsFormValid&oldid=38932) tells whether a form is there. Ask IsFormValid before anything else is done with the form, since a wrong one can end the game. Read the weight with GetWeight. No script text names a form of the plugins by its editor id: an editor id of a plugin is not known to a text compiled at run time, and a text that names a form that is not loaded may not compile at all, so nothing would be printed exactly in the cases that should refute the hypothesis — among them the starts without T. Every form is built from a place and an object index with BuildRef and tested with IsFormValid, and with IsReference before a call that needs a reference, each test on its own line (specs/script/xnvse-identity-and-load-order.md C24 to C26, specs/script/xnvse-debugging.md C18 and C19); a form that is not there gives a row with found=0.

The person installs the folder as a mod (with a mod manager or by copying it into the Data folder), activates the plugins of one start in the order of its `load-order.txt`, starts the game — the starts with T active type `coc ObserveMissingCellT` in the console first (the console works at the main menu), so that the placed reference of T is loaded and GetBaseObject can be called on it — and types the console line of the start, for `m-t`:

`Call (CompileScript "plugin-record-missing-from-master/probe.txt") "observe33b-m-t.txt" "m-t"`

The script reads which plugins are active (IsModLoaded) and the places of M, T and U (GetModIndex), and prints a `mod` row per start: `observe plugin-record-missing-from-master mod active=<0-3> place_m=<n>`, with `active` 0 = M alone, 1 = M and T, 2 = M, T and U, 3 = M and U. The empty plugin is active in every run; check with GetModIndex that M is at place 02.

The calibration comes first: with M alone the item 000800 of M weighs 1 and nothing is found at the index 000900 of M; with M and T the item 000800 of M weighs 3. Then, in each run, the script looks for the object index 000900 at the places of M, T and U, as far as they are active, and for the item 000800 of M, and prints an `item` row per look: `observe plugin-record-missing-from-master item active=<0-3> asked=<0|1|2> idx=<n> found=<0|1> id=<id> weight=<f>`, with `asked` 0 = M, 1 = T, 2 = U, and `idx` in decimal (2048 = 000800, 2304 = 000900); `id` is the id of the form in play and `weight` the weight of the item, which tells whose record is in force. The base form of the placed reference in T, the index 000901 at the place of T, is read with GetBaseObject on the reference built from the place of T and its object index, when that reference is there and is a reference (IsFormValid and IsReference, each on its own line), and printed as a `base` row: `observe plugin-record-missing-from-master base active=<0-3> found=<0|1> base=<id>`, with `found` whether the reference is there and is a reference, and `base` 00000000 when it is not.

Then the script prints `done plugin-record-missing-from-master start=<name>`, which names the start, and ends the game with `Con_QuitGame` (specs/script/xnvse-debugging.md C30). The lines go into the console output file of the start (`observe33b-cal-m-alone.txt`, `observe33b-m-t.txt`, `observe33b-m-t-u.txt`, `observe33b-m-u.txt`) with `Con_SCOF` (specs/script/xnvse-debugging.md C9). Numbers and ids only: whole numbers in decimal, ids as eight hexadecimal digits [hypothesis: specs/script/xnvse-string-formatting.md C13 does not state how many digits a loaded id gets], floats as the script prints them, flags as 0 or 1. After all four starts have run, one read with all four files prints the recorded values and the verdict: `observe read plugin-record-missing-from-master <game folder>/observe33b-cal-m-alone.txt <game folder>/observe33b-m-t.txt <game folder>/observe33b-m-t-u.txt <game folder>/observe33b-m-u.txt`. Each file holds one start: exactly one end marker, which names the start, and only the rows of that start; a start that is missing, named twice, or a row in the file of the wrong start is not decided, with the reason. Every line that begins with the prefix of the tool must belong to one row of the start, with all of the row's keys and a value that parses, in front of the end marker; anything else is not decided, with the line in the reason. The tool never changes the game's own folder; the console output file lands in the game's installation folder and is deleted there by hand. A result comes from the extender, a compatibility layer: class B and provisional until it is cross-checked on the original game alone (ADR 0040).

## Recorded values

The print-out has one line per row, `observe plugin-record-missing-from-master <step> <key>=<value> …`, with the steps `mod`, `item` and `base`, and ends with `done plugin-record-missing-from-master start=<name>`, one file per start.

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| active | enum | none | The active set: 0 = M alone, 1 = M and T, 2 = M, T and U, 3 = M and U (all steps) |
| place_m | int | none | The place of M in the load order, which must be 02 (step `mod`) |
| asked | enum | none | The plugin asked about: 0 = M, 1 = T, 2 = U (step `item`) |
| idx | int | none | The object index in decimal: 2048 = 000800, 2304 = 000900 (step `item`) |
| found | bool | none | Whether the form exists under that plugin, and on the base row whether the reference is there and is a reference (steps `item`, `base`) |
| id | id | none | The id of the form in play (step `item`) |
| weight | float | none | Weight of the item, which tells whose record is in force (step `item`) |
| base | id | none | The base form of the placed reference in T, read on the reference built at the place of T (step `base`) |

## Expected

The form exists at the place of M, as 02000900, and not at the places of T or U. It weighs 2 with M and T, and 4 with M, T and U and with M and U. The placed reference in T has it as its base form.

## Proved wrong by

The form is missing while the calibration holds, exists under T or U instead of M, or keeps the weight 2 when U is active.

## Result

Not run yet.
