---
topic: jip-script-runner
system: script
status: draft
---

# JIP LN NVSE script runner: scripts that run at game events

## Scope

How a mod author uses the text scripts that the JIP LN plugin runs on game events: the folder they sit in, the file name prefixes that choose the event, what a runner script may contain, its limits, how it differs from an ordinary script, and the ways the page gives to reach a mod's own forms and functions from it. The functions that run batch scripts are in the scripts and events file.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, JIP LN NVSE Script Runner Introduction | https://geckwiki.com/index.php?title=JIP_LN_NVSE_Script_Runner_Introduction | 2026-11-21 |

## Claims

**Where and when**

### C1

- claim: The plugin scans one folder, `Data\nvse\plugins\scripts`, for text files whose names begin with a fixed prefix, and runs each at the event the prefix stands for: `gr_` at game start, `gl_` at game load, `gs_` at game save, `gx_` at game exit, `xm_` at exit to the main menu, `gn_` at a new game and `ln_` at both a new game and a game load. The page puts the new-game prefix from JIP LN 56.34 and the last prefix from 56.95. Files have the extension `.txt`.
- tag: documented
- source: https://geckwiki.com/index.php?title=JIP_LN_NVSE_Script_Runner_Introduction
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file named with one of these prefixes in that folder does not run at the matching event, or a file with another prefix does.

### C2

- claim: Runner scripts are meant to replace the habit of starting setup logic from a quest that polls while the game runs or in a menu; each file is a list of console commands that the plugin fires when its event happens.
- tag: documented
- source: https://geckwiki.com/index.php?title=JIP_LN_NVSE_Script_Runner_Introduction
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mod's initialisation needs a quest to run at game start despite a runner script that does the same.

**What a runner script may contain**

### C3

- claim: Loops and lambdas work in runner scripts once the extender is at version 6.21: from that version the page counts nearly every extender expression as usable in a text script. It names one thing that is not: the dollar-sign operator in front of a string variable. A script writes the variable in parentheses instead, or uses the name function.
- tag: documented
- source: https://geckwiki.com/index.php?title=JIP_LN_NVSE_Script_Runner_Introduction
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A loop in a runner script is refused by the runner on a build with the extender at 6.21 or later.

### C4

- claim: A runner script file may be at most 16384 bytes.
- tag: documented
- source: https://geckwiki.com/index.php?title=JIP_LN_NVSE_Script_Runner_Introduction
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file of 20000 bytes runs.

### C5

- claim: A runner script cannot define a user-defined function, only call one that a mod already holds. A lambda inside the script serves the same need when its text is under 512 characters.
- tag: documented
- source: https://geckwiki.com/index.php?title=JIP_LN_NVSE_Script_Runner_Introduction
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A runner script defines a function that another script then calls.

### C6

- claim: The page advises that, when runner scripts behave unevenly or variables are not declared as expected, the player check that the mod Improved Console is at its newest version.
- tag: documented
- source: https://geckwiki.com/index.php?title=JIP_LN_NVSE_Script_Runner_Introduction
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A runner script with variables works on a build with an old console improvement mod and a recent extender.

**How it differs from an ordinary script**

### C7

- claim: Runner files execute the way console commands do, so a script cannot name a form by editor id unless helped, and plain form ids are what it can write. The page gives four ways round this. First: with the second plugin of the family (JohnnyGuitar) installed a script can be run by editor id, and the extender's call function works inside text scripts from version 6.0. Second: a mod builds a reference to its function from two parts, its own load-order place (read through any global variable of that mod) and the function's local id converted to decimal, and then calls it. Third: for forms of the base game's main file a literal id is enough, and for forms of other files a lookup by file name and local id does the job. Fourth: a mod that declares itself unmergeable may use that lookup freely.
- tag: documented
- source: https://geckwiki.com/index.php?title=JIP_LN_NVSE_Script_Runner_Introduction
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A runner script that names a form by its editor id with no helper still resolves it.

### C8

- claim: The method with a built reference relies on the local id of the function, so it is exposed to a change of local ids when mods are merged; the page names this as its possible drawback. The page offers the lookup by mod file for the base game's forms and for mods that will not be merged. It does not rank the methods beyond that.
- tag: documented
- source: https://geckwiki.com/index.php?title=JIP_LN_NVSE_Script_Runner_Introduction
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A merge of the mod keeps the local id of the function.

**Compatibility notes**

### C9

- claim: The page tells authors to read the load-order place from a tool as the first two hex digits of a form id and the local id as the last six. Design note of this project, not a statement of the page: form ids are 64 bits wide here with no fixed limit on plugins (ADR 0049), so a place can take more than two digits; the local id stays the low 24 bits, and the method that combines a place found at run time with a local id written in decimal keeps working. A script that cuts the place from an id by hand, at two digits, does not.
- tag: documented
- source: https://geckwiki.com/index.php?title=JIP_LN_NVSE_Script_Runner_Introduction
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page of the family writes the place of a plugin with more than two hex digits.

### C10

- claim: The page lists a tutorial by another author, on that author's own site, as its source. The saved copy is the wiki's text.
- tag: documented
- source: https://geckwiki.com/index.php?title=JIP_LN_NVSE_Script_Runner_Introduction
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The page names no other source.

## Open questions

- The order in which several files with the same prefix run, and whether a script that fails stops the others.
- Whether a runner script sees the game's own global variables other than through the console environment.
- What happens when a file is larger than the limit.
- Whether the folder is searched below its top level.
