---
topic: identity-and-settings-model
system: tweaks
status: draft
---

# lStewieAl's Tweaks: identity, files and the settings model

## Scope

What the plugin is called and needs, which files hold its settings, how keys are named and typed, how a main switch relates to its options, how overrides and the in-game menu work, and the one documented script command with the way a key maps to it. What each setting does is in the settings files of this folder; faults of the original program that the plugin repairs are under original-faults.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Nexus, lStewieAl's Tweaks and Engine Fixes, description | https://www.nexusmods.com/newvegas/mods/66347 | 2026-11-21 |
| Nexus, lStewieAl's Tweaks and Engine Fixes, documentation tab (readme for version 9.87) | https://www.nexusmods.com/newvegas/mods/66347?tab=docs | 2026-11-21 |
| Nexus, lStewieAl's Tweaks and Engine Fixes, changelog | https://www.nexusmods.com/newvegas/mods/66347?tab=logs | 2026-11-21 |
| GECK Wiki, LStewieAl's Tweaks | https://geckwiki.com/index.php?title=LStewieAl%27s_Tweaks | 2026-11-21 |
| GECK Wiki, StewieGetValue | https://geckwiki.com/index.php?title=StewieGetValue | 2026-11-21 |
| GECK Wiki, NVSE Opcode Base | https://geckwiki.com/index.php?title=NVSE_Opcode_Base | 2026-11-21 |
| A Tweaks INI shared as a gist (one player's file) | https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini | 2026-11-21 |
| Portmod package page for Stewie Tweaks | https://portmod.gitlab.io/fallout-nv/base/stewie-tweaks/ | 2026-11-21 |

## Claims

**Identity and requirements**

### C1

- claim: The plugin is a script extender plugin. Since version 9.60 it needs version 6.3.0 or later of xNVSE.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page names another least version of the script extender for current versions.

### C2

- claim: The in-game settings menu of the plugin needs JIP LN NVSE 52.70 or later and User Interface Organizer 2.30 or later; the plugin itself works without them.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page lists these two as needed for the plugin as a whole.

### C3

- claim: The newest version on the saved pages is 10.05. The saved readme describes version 9.87.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/66347?tab=logs (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The saved changelog's first entry is another version, or the readme's first line names another version.

### C4

- claim: A package of version 8.60 exists for Portmod, with an optional flag that installs a ready-made INI with only the essential fixes and conveniences switched on.
- tag: documented
- source: https://portmod.gitlab.io/fallout-nv/base/stewie-tweaks/
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The package page names another version or no such flag.

### C5

- claim: Installing, changing settings, updating and removing the plugin are all safe in the middle of a playthrough; no new save is needed.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A save made with the plugin fails to load without it.

### C6

- claim: One option, the unrounded experience scaling, keeps a fraction in the co-save. So the plugin writes co-save data for at least that feature.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A co-save of a session with that option on holds no record of this plugin.

### C7

- claim: The plugin's author owns the opcode range 0x2132 to 0x213F, which is 14 opcodes.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Opcode_Base
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The compiled form of StewieGetValue holds an opcode outside that range.

**The settings file**

### C8

- claim: The main settings file is nvse_stewie_tweaks.ini in the folder NVSE/Plugins under the game's Data folder.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The plugin reads its settings from a file of another name or place.

### C9

- claim: The plugin fills the file out when the game starts: every setting it knows and the file lacks is added with its default. A player never has to rebuild the file after an update.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/66347?tab=docs (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a start with an empty file, the file is still empty.

### C10

- claim: Every feature that is a choice is off by default.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A freshly filled-out file holds a switch in section Tweaks that is 1, apart from those the readme marks as on by default.

### C11

- claim: The readme marks a few switches as on by default, in brackets after the key; the extra console details switch is one.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A freshly filled-out file holds 0 for the extra console details switch.

### C12

- claim: The first letter of a key tells its type: b is a switch that is 0 or 1, i is a whole number, f is a number with a fraction, s is a text.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A key that starts with b accepts and uses a value other than 0 and 1.

### C13

- claim: A fifth prefix, u, is used for a colour value written in hexadecimal.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21; also read https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: No key of the file starts with u.

### C14

- claim: The section `Tweaks` holds one key per feature. Most are switches; a few are numbers that act as the feature itself, such as the highest character level, the perks per level and the condition of crafted items.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A feature's main key is found in a section other than Tweaks.

### C15

- claim: The options of a feature are kept in a section of their own, named after the feature in words with spaces, not after its key. The readme gives that section name with each feature.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The options of a feature are stored in section Tweaks next to its main key.

### C16

- claim: The same key name may occur in several option sections with a meaning local to each; a key is only identified by key and section together.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Every key name is unique across the whole file.

### C17

- claim: The section `Hotkeys` holds one key per configurable hotkey. The value is a DirectX scan code and 0 means not set. A few hotkeys have option sections of their own.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A hotkey value is read as something other than a DirectX scan code.

### C18

- claim: The section `INI` holds settings about the file itself: `bSortAlphabetically` sorts the file by name, `bPrependNewSettings` adds new settings at the top of their section instead of the bottom, and `bMultiINISupport` switches override files on.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Setting bSortAlphabetically to 1 leaves the file in its old order after a start.

### C19

- claim: One player's file also shows these keys in section `INI`: `bShowSubsettingPaths` (show section and key with an option in the menu), `bTweaksMenuAllowXMLHotReload` (read the menu's XML file stew_menu.xml again when the menu reopens) and `bTweaksMenuButton` (add the button to the settings menu).
- tag: documented
- source: https://gist.githubusercontent.com/simonLeary42/7806a9f7d5b6e854726c8171e217cbae/raw/nvse_stewie_tweaks.ini
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A file filled out by the current version lacks these three keys in section INI.

### C20

- claim: With `bMultiINISupport` on, INI files in the folder NVSE/Plugins/Tweaks/INIs under Data override values of the main file.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A value set in a file of that folder is ignored while the main file holds another.

### C21

- claim: The section `GameSettings` holds game settings by their own names with the values to give them. They are applied after all plugins have loaded, so they win over values from plugins.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A game setting written there keeps the value a plugin gave it.

### C22

- claim: Further INI files with a `GameSettings` section are read from a folder below NVSE/Plugins/Tweaks. The readme names that folder Settings; the GECK Wiki page names it Gamesettings.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=LStewieAl%27s_Tweaks (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Files in neither folder are read.

### C23

- claim: When the game setting `iLevelsPerPerk` is found at 0 the plugin warns and uses 1.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With that game setting at 0 the game runs with the plugin and gives no warning.

**The in-game menu**

### C24

- claim: The plugin adds an entry named Tweaks to the settings of the pause menu, where every feature can be switched and every option edited.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: No such entry exists with the plugin, JIP LN NVSE and User Interface Organizer installed.

### C25

- claim: A change to a main switch takes effect after the game is closed and started again.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A main switch changed in the menu acts at once.

### C26

- claim: Since version 10.00 most options take effect without a restart; an option that cannot is marked in the menu as needing one.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In version 10.00 every option still needs a restart.

**The script command**

### C27

- claim: The plugin has one documented script command, `StewieGetValue`, with the short form `StewVal`. It exists since version 9.60.
- tag: documented
- source: https://geckwiki.com/index.php?title=StewieGetValue
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/66347?tab=logs (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls it compiles with version 9.55 installed.

### C28

- claim: The command takes one string, made of the key, a colon, and the section name. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=StewieGetValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with the section before the key returns the setting's value.

### C29

- claim: The command returns the current value of that setting. For a text setting the result is a string; for a switch it is a number that is non-zero when the feature is on.
- tag: documented
- source: https://geckwiki.com/index.php?title=StewieGetValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call for a text setting returns a number, or the call for a switch that is on returns 0.

### C30

- claim: A main switch is asked for with the section name Tweaks, and an option with its own section name, spaces included.
- tag: documented
- source: https://geckwiki.com/index.php?title=StewieGetValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call that names an option's section in words with spaces finds nothing.

## Open questions

- The opcode of StewieGetValue within 0x2132 to 0x213F. The rebuild file records 0x2139 from another index; no saved page states it. A compiled script of a mod that calls it settles it (rung 2).
- What the other thirteen opcodes of the range are used for, if anything. The GECK Wiki lists only this one command for the plugin.
- What StewieGetValue returns for a key or section that does not exist, and whether names are matched without regard to case.
- The plugin's name and version number as the script extender reports them to a plugin-version query, and how a version such as 9.87 maps to that number. No saved page states either.
- The file name TweaksTTW.esm, which the rebuild file records from another index as something a Tale of Two Wastelands check looks for. No saved page read for this file mentions it.
- Whether an override INI may also add keys to section Tweaks, and in which order several override files are applied.
- Which folder name is right for the extra game-setting files.
