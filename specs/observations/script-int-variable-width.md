---
id: script-int-variable-width
spec: script/language-variables-and-values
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

# Observation: whether an int variable of a script holds whole numbers up to 2 to the power 53 exactly

## Question

Does an int variable give back exactly every whole number of up to 53 bits that is stored in it, in play and after a save and a load, and if not, from which size on does it lose something? Larger numbers are not asked: the extender hands numbers over in double precision, so nothing larger can be told apart.

## Hypothesis

An int variable holds every whole number up to 9007199254740992 (2 to the power 53) exactly, as a double-precision number does, in play and after a load. The limit of 32 flags comes from the bit functions of the extender, which work on 32-bit numbers, and not from the variable.

## Tried above

- rung 1: the page on int says that an int variable is stored as a double-precision number (language-variables-and-values C7). The page on bitmasks says that an int usually has 32 bits (language-expressions-and-calls C25); the pages of LogicalAnd and LeftShift give 32 bits for the numbers these functions take. The page of SetOptionalPatch says that the original compares and calculates in scripts in single precision (jip-utility C21), so a comparison in a script cannot be trusted to read the variable back.
- rung 2: observation:script-variables-and-layout-sets found two type values and no third one for a wider number; the data does not show how a value is held in play.

## Inputs

The original with the script extender xNVSE and no other extender plugin; no capture plugin takes part. JIP LN is left out because its patch for double precision changes the arithmetic of scripts. What runs is written by `observe write script-int-variable-width --out <folder>`, the `observe` command of `crates/nvdev-lab`: one start of the game, with the plugin `ObserveIntWidth.esp` (made by code with the writer of `crates/nvdata-testkit` from the record layouts of `crates/nvdata-records/layouts/fnv/`; the base master `FalloutNV.esm` and one quest, `ObserveIntWidthQuest`, id 01000800, quest delay 0.01), the script sources as text files under `nvse/user_defined_functions/script-int-variable-width/` (`boot.txt`, `quest.txt`, `afterload.txt`), the load order and a numbered START-HERE page.

The scripts are text files and not compiled bytes in the plugin: no crate of this project encodes a program back to compiled bytes, `nvdata-script-compile` compiles the plain language only, and the opcodes of the extender's functions are not known (the observation `xnvse-function-opcodes` is open). xNVSE compiles them at run time with `CompileScript`, whose path is relative to `Data/nvse/user_defined_functions` and may include sub-folders (specs/script/xnvse-scripts-and-variables.md C20 and C21; the geckwiki page of CompileScript, saved 2026-11-21).

The person installs the folder as a mod (with a mod manager or by copying it into the Data folder), activates the plugin, starts the game, begins a new game or loads a save — the block of the quest script runs only in play, and the script is attached at run time, so the world must be up before the console line — and types one console line:

`Call (CompileScript "script-int-variable-width/boot.txt") "observe31.txt"`

`boot.txt` builds the quest from the place of its plugin and its object index with `GetModIndex` and `BuildRef` and tests it with `IsFormValid` before anything is done with it (specs/script/xnvse-identity-and-load-order.md C24 to C26, specs/script/xnvse-debugging.md C18). No script text names a form of the plugins by its editor id: an editor id of a plugin is not known to a text compiled at run time, and a text that names a form that is not loaded may not compile at all, so nothing would be printed exactly in the cases that should refute the hypothesis. When the quest is not there, `boot.txt` prints the `boot` row with `quest_found=0`, the end marker and ends the game; when it is there, it compiles `quest.txt` at run time and attaches it to the quest held by the variable with `SetScript` (specs/script/xnvse-scripts-and-variables.md C3; [hypothesis] the order of the arguments when the owner is a quest is not stated on the page), then starts the quest with `StartQuest`, and `quest.txt` prints the `boot` row with `quest_found=1` at its first run. The int variable lives in the script of the quest. Whether a script compiled at run time and its variables survive a save and a load is an open question; the survival row measures it, and the watchdog `afterload.txt`, registered for the event LoadGame before the first save, prints the row with `survived=0` and ends the game when the script did not survive. The run saves and loads the game itself, once per number and kind of store (28 times), with `Con_Save` and `Con_LoadGame` (specs/script/xnvse-debugging.md C28 and C29), and ends the game with `Con_QuitGame` (C30). Around each save the script changes the variable and a mark of its own to known other values and prints them as a `guard` row, then loads: only what comes back from the save can pass, the mark on the rows after the load tells whether the load happened, and a load that did not happen is not decided. Do not touch the keyboard while it runs.

The script prints one line per row into the console output file `observe31.txt`, with `Con_SCOF` (specs/script/xnvse-debugging.md C9) and `PrintToConsole` (C1), then the line `done script-int-variable-width start=play`, which names the start of the game the file belongs to. Numbers and ids only: whole numbers in decimal, ids as eight hexadecimal digits [hypothesis: the page of the format specifier `%i` gives eight zeros for a reference that is not loaded and does not state how many digits a loaded id gets (specs/script/xnvse-string-formatting.md C13)], floats as the script prints them, flags as 0 or 1. After the game ends, `observe read script-int-variable-width <game folder>/observe31.txt` prints the recorded values and the verdict: as expected, refuted by which row, or not decided and why; the verdict says which numbers were left out of the answer. Every line that begins with the prefix of the tool must belong to one row of the start, with all of the row's keys and a value that parses, in front of the end marker; anything else is not decided, with the line in the reason. The tool never changes the game's own folder; the console output file lands in the game's installation folder (C9) and is deleted there by hand. A result comes from the extender, a compatibility layer: class B and provisional until it is cross-checked on the original game alone (ADR 0040).

The list: 16777216, 16777217, 2147483647, 2147483648, 4294967295, 4294967296, 4294967297, 9007199254740991 and 9007199254740992, the negatives of the first four, and 0.5 as a number that an int should not keep.

**Calibration, without the variable.** For each number of the list, the script hands the number straight to the print path in one extender expression and prints a `cal` row: `observe script-int-variable-width cal idx=<n> calibration_read=<f>`, with `idx` the place of the number in the list. A number that does not come back exactly is beyond the readout: it is left out of the answer with its rows, the verdict says which numbers were left out, and the answer is given for the numbers that remain. If 16777217 already fails, the readout is in single precision and the whole request waits for a better one.

**The variable.** The script stores all 14 numbers of the list in the int variable, whatever the calibration gave: only `observe read` leaves a number whose calibration did not come back exactly out of the answer, with its rows. Each number is stored once with a `let` statement of the extender and once with a `set` statement of the original, and read back directly and through `GetVariable` (specs/script/xnvse-scripts-and-variables.md C27), before and after the save and the load. It prints a `var` row per number, kind of store and moment: `observe script-int-variable-width var idx=<n> stored_by=<0|1> after_load=<0|1> number=<f> variable_read=<f> get_variable_read=<f>`, and on the rows after the load also `mark=<0|1>`, with `stored_by` 0 for the let statement and 1 for the set statement. Around each save it prints a `guard` row with the variable and the mark changed to known other values before the load: `observe script-int-variable-width guard idx=<n> stored_by=<0|1> mark=<0|1> variable_read=<f>`. Where the GetVariable read differs from the direct read, the loss is in GetVariable and not in the variable. Whether the stores and comparisons in a text compiled by the extender are the original ones is [hypothesis] and part of what the first run shows.

**The bit functions.** The script hands each whole number to LogicalAnd with a mask of one bit, for the bits 0, 23, 24 and 31, once straight from the number and once from the variable, and prints a `bit` row per number and bit, in play, in the let pass: `observe script-int-variable-width bit idx=<n> bit=<b> bit_from_source=<i> bit_from_variable=<i>`.

**Survival.** Around the first load, the script prints one `survival` row: `observe script-int-variable-width survival survived=<0|1>`, whether the script compiled at run time still ran; the watchdog prints it with `survived=0` when the script did not survive.

**The boot row.** At its first run the script prints one `boot` row: `observe script-int-variable-width boot quest_found=<0|1>`, whether the quest form built from the place of its plugin and its object index is there.

## Recorded values

The print-out has one line per row, `observe script-int-variable-width <step> <key>=<value> …`, with the steps `boot`, `cal`, `survival`, `var`, `guard` and `bit`, and ends with `done script-int-variable-width start=play`.

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| quest_found | bool | none | Whether the quest form built from the place and the object index is there (step `boot`) |
| idx | int | none | The place of the number in the list (steps `cal`, `var`, `guard`, `bit`) |
| calibration_read | float | none | What the print path gave back without the variable (step `cal`) |
| survived | bool | none | Whether the script compiled at run time still ran after the first load command (step `survival`) |
| stored_by | enum | none | Let statement (0) or set statement (1) (steps `var`, `guard`) |
| after_load | bool | none | Whether the row was read after a save and a load (step `var`) |
| number | float | none | The number of the list, as the script hands it to the print path (step `var`) |
| variable_read | float | none | What the print path gave back from the variable (steps `var`, `guard`) |
| get_variable_read | float | none | What the print path gave back from GetVariable (step `var`) |
| mark | bool | none | On the rows after the load: whether the load happened; on the guard rows: the mark changed after the save (steps `var`, `guard`) |
| bit | int | none | The bit asked about: 0, 23, 24 or 31 (step `bit`) |
| bit_from_source | int | none | What LogicalAnd returns for the number itself (step `bit`) |
| bit_from_variable | int | none | What LogicalAnd returns for the variable (step `bit`) |

## Expected

For every whole number that passed the calibration, `variable_read` equals `number` after a let statement, before and after the load. 0.5 does not come back as 0.5. What a set statement stores above 16777216 is not predicted. The bit functions give the same for the number and for the variable.

## Proved wrong by

A whole number that passed the calibration and that the variable gives back changed after a let statement, for instance 16777217 as 16777216, or 4294967296 as 0. If it comes back right in play and changed after the load, the hypothesis is wrong for the saved game only.

## Result

Not run yet.
