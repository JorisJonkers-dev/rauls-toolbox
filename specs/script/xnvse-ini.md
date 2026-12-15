---
topic: xnvse-ini
system: script
status: draft
---

# xNVSE script functions: the game's own INI settings

## Scope

The functions of the script extender that read and write settings of the game's own INI files from a script, and the console-command wrappers for them. Settings files of mods are read through other plugins' functions (see the Mod Configuration Menu specs for one pair).

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Con GetINISetting | https://geckwiki.com/index.php?title=Con_GetINISetting | 2026-11-21 |
| GECK Wiki, Con RefreshINI | https://geckwiki.com/index.php?title=Con_RefreshINI | 2026-11-21 |
| GECK Wiki, Con SaveINI | https://geckwiki.com/index.php?title=Con_SaveINI | 2026-11-21 |
| GECK Wiki, Con SetINISetting | https://geckwiki.com/index.php?title=Con_SetINISetting | 2026-11-21 |
| GECK Wiki, GetNumericINISetting | https://geckwiki.com/index.php?title=GetNumericINISetting | 2026-11-21 |
| GECK Wiki, GetNumericIniSetting | https://geckwiki.com/index.php?title=GetNumericIniSetting | 2026-11-21 |
| GECK Wiki, GetStringINISetting | https://geckwiki.com/index.php?title=GetStringINISetting | 2026-11-21 |
| GECK Wiki, SetNumericINISetting | https://geckwiki.com/index.php?title=SetNumericINISetting | 2026-11-21 |
| GECK Wiki, SetStringINISetting | https://geckwiki.com/index.php?title=SetStringINISetting | 2026-11-21 |

## Claims

**Naming a setting**

### C1

- claim: A setting is named by one string: the setting's name, a colon, and the name of the section it stands under in the file.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_SetINISetting
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNumericINISetting (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with section first and setting second finds the setting.

### C2

- claim: The functions act on the settings the game read from its three INI files: Fallout.ini, FalloutPrefs.ini and FalloutCustom.ini.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumericINISetting
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetStringINISetting (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A setting that only FalloutCustom.ini holds is not found.

### C3

- claim: The colon appears to be required; the page words this as an impression, not as a rule.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetStringINISetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A name without a colon finds a setting.

**Functions**

### C4

- claim: `GetNumericINISetting` takes settingName (string) and returns the value of a numeric setting.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumericINISetting
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNumericIniSetting (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C5

- claim: Two pages describe this function under names that differ only in letter case. One gives the result as whole number or fraction depending on the setting and credits the Fallout 3 script extender; the other gives a float and credits the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumericINISetting
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNumericIniSetting (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The function returns a value that is not a number for a numeric setting.

### C6

- claim: `SetNumericINISetting` takes settingName (string) and newValue (float), accepts variables for both, and returns 1 when the value was changed and 0 when it was not, for instance because no such setting exists.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetNumericINISetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call for a setting that does not exist returns 1.

### C7

- claim: `GetStringINISetting` takes Setting (string) and returns a string: the value of a text setting. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetStringINISetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C8

- claim: `SetStringINISetting` takes Setting (string) and NewValue (string) and sets a text setting. It returns nothing. It was added by the New Vegas extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetStringINISetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C9

- claim: `SetStringINISetting` did not work before version 6.3.1. A script compiled before the repair keeps the old behaviour until it is compiled again, so the compiled form of the call changed with the repair.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetStringINISetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script compiled against version 6.3.0 sets the text correctly when run on 6.3.1.

### C10

- claim: `Con_SetINISetting` takes setting (string) and newValue (string) and does what the console command does: it sets the named setting. It does not accept variables as arguments, only literals.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_SetINISetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that passes a variable as the value compiles and sets the variable's value.

### C11

- claim: `Con_GetINISetting` takes settingName (string) in the same form. It returns nothing; it prints the value to the console.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_GetINISetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns the setting's value to the script.

### C12

- claim: `Con_SaveINI` takes nothing and writes the game's INI files to disk.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_SaveINI
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The files' time stamps do not change after the call.

### C13

- claim: `Con_RefreshINI` takes nothing and reads the settings again from the files.
- tag: documented
- source: https://geckwiki.com/index.php?title=Con_RefreshINI
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A value edited in the file while the game runs is not in effect after the call.

## Open questions

- Which of the three files a changed value is written to on Con_SaveINI or on leaving the game, and whether a value set by script is saved at all without it.
- Whether setting and section names are matched without regard to case.
- What GetNumericINISetting returns for a name that does not exist, and what GetStringINISetting returns for one.
- Whether a changed setting takes effect at once in the game or only where the game reads the setting again.
- The opcodes of these functions. The reference pages state none.
