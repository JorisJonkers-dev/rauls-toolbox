# Coverage of the behaviour specs

What the saved public documentation holds, what the spec files already say, and in which order the rest should be written. This is an inventory: counts, names, titles and addresses only. It records no behaviour; what a page says is for the spec session that writes the claim ([specs/README.md](../README.md)).

**Refreshed 2027-01-02. The spec side (spec files, claims per tag, observation files) is counted in the tree that this file is committed with; when a later commit changes `specs/`, those counts are old.** The page side is explained under "How the counts are made".

First written 2026-12-14 from the owner's source folder (see [docs/source-archive.md](../../docs/source-archive.md)) and the spec files of this repository. Rebuilding it needs the folder and a script; the method is below, so it can be redone after the next batch of pages or the next spec.

## How the counts are made

- **Pages saved**: files in the site folders of the source folder, not the manifests. A manifest row without a file is not counted; the manifest of `fomod-docs/` lists 78 pages the folder does not hold. Files that only differ in case or in a space for an underscore are one page.
- **Page group**: each saved page is in exactly one row, so the rows add up. A GECK Wiki page goes to the extender whose register file lists its name ([register files](../script/)); otherwise to the family category the manifests give it; the Nexus mod pages, the GitHub pages and the wiki articles go to the extender or tool they describe. The views after the main table cut across the rows and add up to nothing.
- **Names in a register**: the function names of the register files under `specs/script/` (xNVSE, JIP LN, JohnnyGuitar, ShowOff). The register of Tweaks keys is counted as names of the Tweaks row.
- **With a claim**: the one rule of the rebuild files. An item counts when a spec file of that extender, other than a register file or a version file, has a claim whose text mentions the name as a word, not as a pointer (a mention inside a bracket, or after a word such as "see", "unlike", "not" or "with", is a pointer). For a page that is not a function (a guide page, an article, a mod page) the item counts when the address of its saved copy is the `source` or the `method` of a claim in any non-register, non-version spec file. For the names of the four registers the item also counts when its own reference page is the `source` or the `method` of a claim of a spec file of that extender, which is how the rebuild files count them now. The recount below shows the names the word match alone misses.
- **Without any spec**: the items minus those with a claim. Pages that were saved but are never opened (source and header files, repository listings of extender projects) are neither counted as items nor listed.
- **State**: `complete` when nothing is without a spec; `partial` when some items have a claim; `register only` when a register exists and no claim does; `not started` when none has; `not saved` when the folder holds no page.
- **The lists** under `specs/coverage/` are the to-do lists: one table per row that is not complete, sorted by family and name, each item with the saved date and the address the manifest records. Names and titles only.
- **Spec files and claims**: a spec file is a Markdown file of a system folder of `specs/` that holds at least one claim (a heading `### C<n>` with a `tag` line); `README.md` files, `_templates/`, `coverage/`, `observations/`, `analysis-requests/` and `rebuilds/` are not spec files. A claim is counted once under the tag on its own `tag` line. No claim carries the tag `refuted`: the four tags of [specs/README.md](../README.md) have no such tag, so that column is 0 by definition; an observation that finds a source wrong says so in its result and the claim keeps one of the four tags.
- **Observation files**: the files of `specs/observations/` other than its README, counted by the `status` line of their front matter (`open`, `done`).
- **163 or 172 spec files**: 163 was the number in the middle of December, by the rule above. 172 was an over-count: it added the nine rebuild files of `specs/rebuilds/`, which are written in the same form and hold no claim, so they are not spec files. (The map before this one counted ten there, because it took the README of that folder along.) On 24 December it was 171: the same 163 and eight new files, the six of the first systems, [records/placed-reference.md](../records/placed-reference.md) and [records/record-winner.md](../records/record-winner.md). That 171 is close to 172 is chance. The number now is 183, with three new files since the last refresh: [script/showoff-events-1.md](../script/showoff-events-1.md), [script/showoff-events-2.md](../script/showoff-events-2.md) and [script/base-game-functions.md](../script/base-game-functions.md).
- **The refresh of 2027-01-02**: three new spec files in `script/`: [showoff-events-1.md](../script/showoff-events-1.md) and [showoff-events-2.md](../script/showoff-events-2.md) cover the 28 ShowOff event pages, and [base-game-functions.md](../script/base-game-functions.md) covers the 4 base game function pages. The to-do lists `events.md` and `base-game-functions.md` are empty and removed; the Events row and the Base game script functions row are now complete. The old count had listed the 28 ShowOff event pages twice, once under each of the two family names the manifests give them (`Event Handlers (NVSE, JIP and the base game)` and `ShowOff events (no register entry)`, one address), so the Events row showed 94 pages saved and 56 without a spec where 66 unique pages and 28 without were meant; the row, the totals and the views now count each page once. The pages saved were not looked at again and are carried.
- **The refresh of 2026-12-25**: recounted are the spec files and claims, the observation files, the hypotheses, the open questions, and which listed page a claim cites. The pages saved were not looked at again and are carried. Five of the new spec files came between the two refreshes without a count here; they are in it now, but only those of the systems above have a list with their pages.
- **The refresh of 2026-12-24**: recounted are the spec files and claims, the observation files, the hypotheses, the open questions, and which listed page a claim cites. The fuller folder was not opened. Its pages were recounted from the list of its files that the older archive keeps (`manifests/SNAPSHOT.tsv`, made before the batch of 2026-12-14): 3427 files in the site folders, less nine names that differ in case or in a space, less four lists in `tools-docs/`, plus the 21 Nexus pages and the one GECK Wiki page of that batch that were new, give 3436, the number of the map. A page saved after 2026-12-14 is not seen. Function pages of an extender that a spec cites for a fact about the original game stay on the list of their group, by the rule for names.
- **The refresh of 2026-12-15**: the fuller folder was not named in the brief of this refresh, so the pages saved per group, the names in a register and the table of the older archive against the source folder are carried from the map of 2026-12-14. What is recounted: the items cited by a claim (the address of each listed item against the `source` and `method` lines of every non-register spec file), the spec files and claims per group and tag, the observation files per status, the older archive by file name (listing only), and the groups of the new specs. Rows whose spec files did not change since the map of 2026-12-14 keep their counts; `git diff` of `specs/` between the two commits shows no change in them.
- The script that builds all of this reads the manifests (`*-SAVED.txt`, `TOFETCH-DOCS-SAVED.txt`, `tools-docs/TOOLS-DOCS-SAVED.txt`, `nexus-collections/COLLECTIONS-SAVED.txt`), the file names of the site folders and the spec files. It opens no saved page. It is not kept in the repository: `xtask` is not touched by this change, and `docs/` has no place for tooling of this kind.

## The map

### The base game, script language and events

| Group | Unit counted | Pages saved | Names in a register | With a claim | Without any spec | Spec files | State | To do |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| Base game script functions (GECK Wiki, no extender) | function pages | 4 | - | 4 | 0 | 1 | complete | - |
| Script language, tutorials and modding techniques (GECK Wiki) | page titles | 84 | - | 46 | 38 | 22 | partial | [list](script-language.md), [specs](script-language-specs.md), [first systems](simulation-specs.md) |
| Engine reference tables (GECK Wiki, differences from Fallout 3) | page titles | 6 | - | 3 | 3 | 3 | partial | [list](engine-reference.md), [first systems](simulation-specs.md) |
| Events (GECK Wiki, no plugin family of their own) | event pages | 66 | - | 66 | 0 | 4 | complete | - |
| GECK Wiki hub and redirect pages | page titles | 15 | - | 6 | 9 | 6 | partial | [list](hub-pages.md) |

### Script extenders and their companions

| Group | Unit counted | Pages saved | Names in a register | With a claim | Without any spec | Spec files | State | To do |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| xNVSE | function names and page titles | 660 | 600 | 632 | 24 | 36 (+2 register) | partial | [list](xnvse.md) |
| JIP LN NVSE | function names and page titles | 1062 | 1050 | 1050 | 13 | 36 (+3 register) | partial | [list](jip-ln.md) |
| JohnnyGuitar NVSE | function names | 362 | 359 | 360 | 2 | 11 (+2 register) | partial | [list](johnnyguitar.md) |
| ShowOff xNVSE | function names and page titles | 176 | 173 | 173 | 3 | 8 (+1 register) | partial | [list](showoff.md) |
| kNVSE | function names and page titles | 54 | - | 31 | 3 | 4 | partial | [list](knvse.md) |
| Mod Configuration Menu and MCM Extender | function names and page titles | 16 | - | 12 | 4 | 4 | partial | [list](mcm.md) |
| lStewieAl's Tweaks and Engine Optimizations | INI keys and page titles | 11 | - | 592 | 43 | 22 (+6 register) | partial | [list](tweaks.md) |

### Other plugin families of the GECK Wiki

| Group | Unit counted | Pages saved | Names in a register | With a claim | Without any spec | Spec files | State | To do |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| SUP NVSE Plugin | function names and event pages | 183 | - | 0 | 183 | 0 | not started | [list](sup.md) |
| itr-nvse | function names and event pages | 175 | - | 0 | 175 | 0 | not started | [list](itr-nvse.md) |
| 1111 NVSE Plugin | function names and event pages | 65 | - | 0 | 65 | 0 | not started | [list](1111.md) |
| AnhNVSE | function names and event pages | 46 | - | 0 | 46 | 0 | not started | [list](anhnvse.md) |
| CacheUI Plugin | function names and event pages | 54 | - | 0 | 54 | 0 | not started | [list](cacheui.md) |
| ppNVSE | function names and event pages | 45 | - | 2 | 43 | 1 | partial | [list](ppnvse.md) |
| Vheyes-nvse | function names and event pages | 21 | - | 0 | 21 | 0 | not started | [list](vheyes-nvse.md) |
| ewmb NVSE | function names and event pages | 15 | - | 0 | 15 | 0 | not started | [list](ewmb.md) |
| VanillaPlugin+ | function names and event pages | 5 | - | 0 | 5 | 0 | not started | [list](vanillaplugin-plus.md) |
| hNVSE | function names and event pages | 2 | - | 0 | 2 | 0 | not started | [list](hnvse.md) |
| PostalOut NVSE | function names and event pages | 2 | - | 0 | 2 | 0 | not started | [list](postalout.md) |
| Climate Control NVSE | function names and event pages | 1 | - | 0 | 1 | 0 | not started | [list](climate-control.md) |
| Clear Command NVSE | function names and event pages | 1 | - | 1 | 0 | 1 | complete | - |

### Tools, fixes and installers

| Group | Unit counted | Pages saved | Names in a register | With a claim | Without any spec | Spec files | State | To do |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| GECK Extender and Hot Reload | page titles | 4 | - | 0 | 4 | 0 | not started | [list](geck-extender.md) |
| Engine bug pages and fix plugins | page titles | 24 | - | 15 | 9 | 12 | partial | [list](engine-fixes.md) |
| FOMOD documents | page titles | 26 | - | 0 | 26 | 0 | not started | [list](fomod.md) |
| LOD documents (xLODGen, Nexus wiki) | page titles | 6 | - | 3 | 3 | 2 | partial | [list](lod.md) |
| LOOT documents and masterlist | page titles | 22 | - | 0 | 22 | 0 | not started | [list](loot.md) |
| Mod Organizer 2 documents | page titles | 95 | - | 0 | 95 | 0 | not started | [list](mo2.md) |

### File formats

| Group | Unit counted | Pages saved | Names in a register | With a claim | Without any spec | Spec files | State | To do |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| File formats (UESP, GECK Wiki data files) | page titles | 14 | - | 13 | 1 | 9 | partial | [list](file-formats.md), specs: [container and records](plugin-container-and-records.md), [archives](archives.md), [textures](textures.md), [LOD settings](lod-settings.md) |
| UI and menu XML pages (own pages only; the function pages are in their extender rows) | page titles | 0 | - | 0 | 0 | 0 | not saved | - |

### Guides and mod sets

| Group | Unit counted | Pages saved | Names in a register | With a claim | Without any spec | Spec files | State | To do |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| Viva New Vegas guide | page titles | 18 | - | 0 | 18 | 0 | not started | [list](viva-new-vegas.md) |
| Wasteland Survival Guide | page titles | 33 | - | 0 | 33 | 0 | not started | [list](wasteland-survival-guide.md) |
| The Best of Times guide | page titles | 11 | - | 0 | 11 | 0 | not started | [list](best-of-times.md) |
| Portmod package documents | page titles | 17 | - | 1 | 16 | 1 | partial | [list](portmod-docs.md) |
| Fallout Wiki articles | page titles | 7 | - | 1 | 6 | 1 | partial | [list](fallout-wiki.md) |

### Totals

| Pages saved | Of them never opened | Items counted | With a claim | Without any spec |
| ---: | ---: | ---: | ---: | ---: |
| 3408 | 24 | 4009 | 3011 | **998** |

Pages saved are the files of the source folder (14 folders); items are the names and page titles to specify. The two differ by the pages never opened, by the register names with no file (1, see below) and by the INI keys of the Tweaks register (624), which are names without a page.

Notes on single rows:

- The folder holds no category page of the base game functions, no page that lists console commands and no page that lists game settings. Their count is therefore unknown: `Base game script functions` counts only the function pages of the engine-differences category, and the console and settings views below count what the extender registers hold. The owner is asked for those category pages (see "Pages the owner is asked to save").
- `xNVSE`: 42 of its 660 pages are the NVSE language and tutorial pages of the GECK Wiki category `NVSE`; the register covers the function pages.
- `Events`: 28 pages of the ShowOff plugin are events without a register entry and sit here, not in the ShowOff row; the pages of the other plugins' events sit in their family rows.
- `kNVSE`: 20 pages saved from its repository (listings, tree and blob pages) and the xNVSE row's 4 source and header files are never opened.
- Two function pages of the GECK Wiki exist in the manifests under two spellings that differ only in case (GetNumericINISetting, GetWeaponRumbleWaveLength); on the disk of the source folder one file holds each, and the older archive holds both. They are one page each here.
- `Nexus collections`: see its own section; the manifests carry no category field, so no category count is possible.

## The specs by system

Spec files and claims per system folder of `specs/`, counted by the rule above. "Before" is the refresh of 2026-12-15, "now" the tree this file is committed with. The tags are the tags now. The rebuild files (9) and the register of last-resort requests hold no claim and are not counted.

| System | Spec files before | Spec files now | Claims before | Claims now | documented | observed | analysed | hypothesis | refuted | Lists |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Actor values, tasks, factions, noticing (actors) | 0 | 4 | 0 | 129 | 109 | 0 | 0 | 20 | 0 | [specs](simulation-specs.md) |
| Hit damage (combat) | 0 | 1 | 0 | 46 | 37 | 0 | 0 | 9 | 0 | [specs](simulation-specs.md) |
| Quests (quests) | 0 | 1 | 0 | 28 | 26 | 0 | 0 | 2 | 0 | [specs](simulation-specs.md) |
| What Fallout 3 does otherwise (fallout3), added on 2026-12-26 and not in the total | 0 | 11 | 0 | 148 | 122 | 0 | 0 | 26 | 0 | [specs](fallout3.md) |
| Conditions and dialogue (dialogue) | 0 | 1 | 0 | 35 | 28 | 0 | 0 | 7 | 0 | [specs](simulation-specs.md) |
| Leveled lists, zones and stacks (inventory) | 0 | 2 | 0 | 32 | 21 | 0 | 0 | 11 | 0 | [specs](simulation-specs.md) |
| Time, cell reset, ownership, ground for paths (world) | 0 | 2 | 0 | 63 | 51 | 0 | 0 | 12 | 0 | [specs](simulation-specs.md) |
| Plugin container and records (esm, records) | 8 | 12 | 103 | 168 | 120 | 17 | 0 | 31 | 0 | [specs](plugin-container-and-records.md) |
| Compressed data (inflate) | 1 | 1 | 8 | 8 | 5 | 2 | 0 | 1 | 0 | [specs](plugin-container-and-records.md) |
| Archives (bsa) | 1 | 1 | 23 | 28 | 24 | 4 | 0 | 0 | 0 | [specs](archives.md) |
| Textures (dds) | 1 | 1 | 9 | 13 | 9 | 2 | 0 | 2 | 0 | [specs](textures.md) |
| Skins and animations (nif) | 0 | 1 | 0 | 37 | 26 | 0 | 0 | 11 | 0 | - |
| LOD settings (lod) | 1 | 1 | 3 | 5 | 3 | 2 | 0 | 0 | 0 | [specs](lod-settings.md) |
| Script language (script/language-*) | 3 | 3 | 65 | 65 | 64 | 1 | 0 | 0 | 0 | [specs](script-language-specs.md) |
| Script bytecode (script/bytecode) | 1 | 1 | 12 | 12 | 0 | 0 | 0 | 12 | 0 | - |
| Rows of script functions (script/function-*) | 0 | 1 | 0 | 7 | 0 | 0 | 0 | 7 | 0 | - |
| Registers (script/register-*) | 8 | 8 | 248 | 248 | 248 | 0 | 0 | 0 | 0 | - |
| xNVSE (script/xnvse-*) | 33 | 33 | 1033 | 1033 | 1033 | 0 | 0 | 0 | 0 | [list](xnvse.md) |
| JIP LN NVSE (script/jip-*) | 41 | 41 | 761 | 761 | 761 | 0 | 0 | 0 | 0 | [list](jip-ln.md) |
| JohnnyGuitar NVSE (script/johnnyguitar-*) | 12 | 12 | 202 | 202 | 202 | 0 | 0 | 0 | 0 | [list](johnnyguitar.md) |
| ShowOff xNVSE (script/showoff-*) | 7 | 9 | 128 | 157 | 157 | 0 | 0 | 0 | 0 | [list](showoff.md) |
| Base game functions (script/base-game-*) | 0 | 1 | 0 | 6 | 6 | 0 | 0 | 0 | 0 | - |
| kNVSE (knvse) | 4 | 4 | 154 | 154 | 154 | 0 | 0 | 0 | 0 | [list](knvse.md) |
| Mod Configuration Menu (mcm) | 4 | 4 | 126 | 126 | 124 | 0 | 0 | 2 | 0 | [list](mcm.md) |
| lStewieAl's Tweaks (tweaks) | 27 | 27 | 958 | 958 | 958 | 0 | 0 | 0 | 0 | [list](tweaks.md) |
| Faults of the original program (original-faults) | 11 | 11 | 273 | 273 | 272 | 0 | 0 | 1 | 0 | [list](engine-fixes.md) |
| **Total** | 163 | 183 | 4106 | 4594 | 4438 | 28 | 0 | 128 | 0 | |

## Observation requests

The 96 files of [specs/observations/](../observations/README.md), by status. Nine are `done` (all nine were run on 2026-12-14 against the data files of the owner's roots); 87 are `open`, not run yet; none is refuted. Each is cited by the claims of its spec file. Nine more were run on 2026-12-27 against both games. They are in the table of those that are done and not in these counts; `script-block-codes` was one of the 87. On 2027-01-01 `plugin-form-id-several-masters` was run and is `done`, `lod-settings-field-layout` was run and is `refuted`, and `lod-settings-numbers` was added as `done`.

| Status | Files |
| --- | ---: |
| done | 9 |
| open | 87 |
| refuted | 0 |

### Done

| Observation | Spec file | Question | First sentence of the result |
| --- | --- | --- | --- |
| [archive-layout-and-compression](../observations/archive-layout-and-compression.md) | [bsa/archive-layout](../bsa/archive-layout.md) | Does an archive of the two games follow the layout of version 104 on the archive page, which flag says that files are compressed by default, does bit ... (quoted in full in the file) | Supported in the main, with one claim that the data cannot decide. |
| [archive-name-hash-prose](../observations/archive-name-hash-prose.md) | [bsa/archive-layout](../bsa/archive-layout.md) | Does the preparation of a name described on the archive page (lower case, backslash, no separator at the ends of a folder path, the file name alone with its extension) give, with the crate's own hash function, the hash that every archive stores, and are the records stored in rising order? | Supported. |
| [lod-settings-files](../observations/lod-settings-files.md) | [lod/lod-settings-file](../lod/lod-settings-file.md) | Does the data of New Vegas or Fallout 3 hold a settings file for distant terrain of the 16-byte layout and the extension lod that Skyrim uses? | Supported for the extension and the size, not for the fields. |
| [lod-settings-numbers](../observations/lod-settings-numbers.md) | [lod/lod-settings-file](../lod/lod-settings-file.md) | Which rules do the width, the levels and the last number of the 24-byte settings files of both games follow? | Supported. |
| [plugin-container-headers](../observations/plugin-container-headers.md) | [esm/container](../esm/container.md) | How many bytes are the record header and the group header of the plugins of New Vegas and Fallout 3, in which order are their fields, which group types occur and how is a group label read, and do the subrecords of every record tile its data? | Supported. |
| [plugin-form-id-byte-order](../observations/plugin-form-id-byte-order.md) | [records/cell-world-land-oblivion](../records/cell-world-land-oblivion.md) | Are the form ids in the texture fields of LAND records, and in the reference fields of placed references, worlds and land textures, stored low byte first (little-endian) or high byte first, as the land page of the Oblivion editor says for some of its fields? | Supported, and the big-endian reading of the land page is refuted for these games. |
| [plugin-form-id-several-masters](../observations/plugin-form-id-several-masters.md) | [esm/form-ids](../esm/form-ids.md) | In a plugin with two or more masters, does each top byte below the number of masters name the master at that position of the list, and does 00 name the first master only? | Supported. |
| [plugin-form-id-top-byte](../observations/plugin-form-id-top-byte.md) | [esm/form-ids](../esm/form-ids.md) | Is the top byte of a form id in a plugin an index into the plugin's own list of masters, with the number of masters naming the plugin itself, and does a plugin follow this for every record? | Supported with exceptions that stay unexplained. |
| [plugin-record-compression](../observations/plugin-record-compression.md) | [inflate/zlib-streams](../inflate/zlib-streams.md) | Does every compressed record of the plugins hold an inflated size and a zlib stream that inflates to exactly that size, which header bytes do the streams have, and does the Adler-32 at the end always match? | Supported. |
| [compiled-script-layout](../observations/compiled-script-layout.md) | [script/bytecode](../script/bytecode.md) | Do the claims C1 to C9 of the bytecode page read every compiled script of both games to its end, and does what they read say the same as the text of the script? | Supported. |
| [fallout3-function-list](../observations/fallout3-function-list.md) | [fallout3/script-functions](../fallout3/script-functions.md) | Which function numbers occur in the compiled scripts of the files of Fallout 3, how often, and which of them does no compiled script of New Vegas use? | Supported. |
| [game-function-numbers](../observations/game-function-numbers.md) | [fallout3/script-functions](../fallout3/script-functions.md) | Which 16-bit number stands for each function of the game in a compiled script, is it the same in both games, how is it related to the number of the same function in a condition, and which parameters do the calls have? | Supported. |
| [script-block-codes](../observations/script-block-codes.md) | [script/language-script-types-and-blocks](../script/language-script-types-and-blocks.md) | Which 16-bit code does the `Begin` statement of each block type carry in the compiled scripts of the game, and is it 0 for GameMode? | Supported, but for one pair. |
| [script-empty-parameter-list](../observations/script-empty-parameter-list.md) | [script/bytecode](../script/bytecode.md) | A compiled call can have no list of parameters, or a list with a count of 0. Which of the two does a call have whose text gives no parameter? | Supported. |
| [script-message-values](../observations/script-message-values.md) | [script/bytecode](../script/bytecode.md) | What does a call of `ShowMessage` have behind its message, and how do the values of the message stand there? | Supported. |
| [script-operator-order](../observations/script-operator-order.md) | [script/language-expressions-and-calls](../script/language-expressions-and-calls.md) | In which order does the plain language work out `&&` and `\|\|`, and two operators of one rank, where the text has no brackets? | Half of it is wrong. |
| [script-reference-list-order](../observations/script-reference-list-order.md) | [script/bytecode](../script/bytecode.md) | A compiled script has a list of the forms and the `ref` variables that it names, and its bytes name them by their place there. In which order are they? | The hypothesis is wrong for one script of seven, and the second rule holds: the list begins with the forms and `ref` variables on which a **statement** calls something (`Lever.Activate`, not `if Lever.GetDisabled`), and the others follow in the order of the text. |
| [script-words-as-they-are](../observations/script-words-as-they-are.md) | [script/language-expressions-and-calls](../script/language-expressions-and-calls.md) | Does the plain language take a text without quotation marks, a word of a list between them, a name that begins with a digit, and a variable that a result script declares? | Supported. |
| [script-variables-and-layout-sets](../observations/script-variables-and-layout-sets.md) | [records/layouts](../records/layouts.md) | Which type values do script variables and globals hold in the data, do the layouts of the two games differ in the record types the layouts page names, and does every fully decoded record encode back to its bytes? | Supported for the parts counted. |
| [texture-headers-and-formats](../observations/texture-headers-and-formats.md) | [dds/texture-formats](../dds/texture-formats.md) | Which pixel formats and header variants do the textures of the two games use, do block-compressed textures follow the 4 by 4 block rules, which have a full mip chain, and how many are cube maps? | Supported. |

### Open: questions left for the running game

The requests of 24 and 25 December stand in the lists of their groups: [the first systems of the simulation](simulation-specs.md#observation-files) (37), [records and form ids](plugin-container-and-records.md#observation-files) (15), [archives](archives.md#observation-files) (3), [LOD settings](lod-settings.md#observation-files) (2) and [the script language](script-language-specs.md#observation-files) (3). The other 29 are these, without `script-block-codes`, which is done since.

| Observation | Spec file | Question |
| --- | --- | --- |
| [fault-ini-value-length](../observations/fault-ini-value-length.md) | [original-faults/crash-guard](../original-faults/crash-guard.md) | Does the unmodified original read the whole value of sArchiveList when that value is longer than 255 characters? |
| [fault-nonpersistent-actor-spawn](../observations/fault-nonpersistent-actor-spawn.md) | [original-faults/unofficial-patch-nvse](../original-faults/unofficial-patch-nvse.md) | Is a non-persistent actor of the original present on the first load of its cell, absent on the second and present on the third? |
| [fault-open-file-count](../observations/fault-open-file-count.md) | [original-faults/file-handle-limit](../original-faults/file-handle-limit.md) | How many file handles does the unmodified original hold open for each loaded plugin, and at what number of plugins do files start failing to open? |
| [fault-removeallitems-unequip](../observations/fault-removeallitems-unequip.md) | [original-faults/engine-bugs-open](../original-faults/engine-bugs-open.md) | Does the original run an item's unequip script block, and remove the effects the item applied, when RemoveAllItems or RemoveAllTypedItems takes a worn item away? |
| [fault-vats-chance-delay](../observations/fault-vats-chance-delay.md) | [original-faults/vats-lag](../original-faults/vats-lag.md) | How long after V.A.T.S. opens do hit chances appear in the unmodified original, and in which cases is the wait about 2 seconds? |
| [knvse-command-opcodes](../observations/knvse-command-opcodes.md) | [knvse/commands-sequences](../knvse/commands-sequences.md) | Which opcode in the range ... (quoted in full in the file) |
| [knvse-override-folder-names](../observations/knvse-override-folder-names.md) | [knvse/animation-folders](../knvse/animation-folders.md) | What are the two view folders inside an override folder called, and how are form folders spelled (leading zeros, letter case)? |
| [knvse-override-precedence](../observations/knvse-override-precedence.md) | [knvse/animation-folders](../knvse/animation-folders.md) | When a form folder, a plugin-wide folder, a JSON entry for the form, a global JSON entry and a script override all give a file for the same anim group of the same weapon, in what order are they preferred? |
| [mcm-command-opcodes](../observations/mcm-command-opcodes.md) | [mcm/commands](../mcm/commands.md) | Which of the opcodes ... (quoted in full in the file) |
| [mcm-ini-number-format](../observations/mcm-ini-number-format.md) | [mcm/ini-storage](../mcm/ini-storage.md) | In what text form does the original plugin store a number, and what does a read return for a missing file, a missing key, and a key that holds text? |
| [menu-quest-marks](../observations/menu-quest-marks.md) | [menus/wrist-computer](../menus/wrist-computer.md) | How does the menu file of the game mark the quest that is followed, darken the quests that are done or have failed and the objectives that are done, and which template makes the rows of the list of objectives? |
| [nif-angle-order](../observations/nif-angle-order.md) | [nif/skins-and-animations](../nif/skins-and-animations.md) | In which order does the game apply the three angles of kind 4, and which way do the four numbers of a turn go? |
| [nif-key-curve-ends](../observations/nif-key-curve-ends.md) | [nif/skins-and-animations](../nif/skins-and-animations.md) | How does the game correct the tangents of keys of kind 3 for uneven times, and what are they at the first and the last key? |
| [nif-key-tangents](../observations/nif-key-tangents.md) | [nif/skins-and-animations](../nif/skins-and-animations.md) | Is the first stored tangent of a key of kind 2 the one of the piece after the key, and is it a change over the whole piece? |
| [nif-skin-partition-numbers](../observations/nif-skin-partition-numbers.md) | [nif/skins-and-animations](../nif/skins-and-animations.md) | Do the corners of a partition count its own vertices, and does the list of body parts have one entry for each partition, in the same order? |
| [nif-skin-vertex-place](../observations/nif-skin-vertex-place.md) | [nif/skins-and-animations](../nif/skins-and-animations.md) | Does a skinned vertex go through the transform of each of its bones and then through the place of that bone, with the results added by weight? |
| [nif-spline-degree](../observations/nif-spline-degree.md) | [nif/skins-and-animations](../nif/skins-and-animations.md) | Is the degree of the B-splines in animation files 3? |
| [nif-track-without-value](../observations/nif-track-without-value.md) | [nif/skins-and-animations](../nif/skins-and-animations.md) | Where does a node go before the first key, after the last key, and when its track has neither keys nor a value for the move? |
| [nif-turn-between-keys](../observations/nif-turn-between-keys.md) | [nif/skins-and-animations](../nif/skins-and-animations.md) | Does a turn between two keys go the shorter way at an even speed, for kinds 1 and 2 alike, and does kind 3 run on the curve of that kind (spec C30)? |
| [quest-list-order](../observations/quest-list-order.md) | [menus/wrist-computer](../menus/wrist-computer.md) | In which order do the quests stand within the running ones and within the ones that are done or have failed, in the list on the page of the quests of the wrist computer? |
| [quest-script-delay](../observations/quest-script-delay.md) | [script/language-script-types-and-blocks](../script/language-script-types-and-blocks.md) | When exactly does the first run of a quest script fall after the quest starts, is the delay counted in game time or in real time, how does it go on after a stop, after a delay changed in play, and after the world has rested, what does a negative delay do, and in which order do the scripts of several quests run in one tick? |
| [script-arithmetic-edges](../observations/script-arithmetic-edges.md) | [script/language-expressions-and-calls](../script/language-expressions-and-calls.md) | What does a script of the original store for calculations whose result no page states: with a zero, with a fraction where a whole number is expected, below zero, and with a form? |
| [script-order-in-a-frame](../observations/script-order-in-a-frame.md) | [script/language-script-types-and-blocks](../script/language-script-types-and-blocks.md) | In which order do the scripts of several references run within one frame, and does a run that ends early, by a `return` or by a statement that fails, end the block, the script for this frame, or the script for good? |
| [tweaks-command-opcode-and-version-checks](../observations/tweaks-command-opcode-and-version-checks.md) | [tweaks/identity-and-settings-model](../tweaks/identity-and-settings-model.md) | Which opcode in ... (quoted in full in the file) |
| [tweaks-fresh-settings-file](../observations/tweaks-fresh-settings-file.md) | [tweaks/identity-and-settings-model](../tweaks/identity-and-settings-model.md) | When the original plugin starts with no settings file, which sections and keys does it write, with which values, and in which order? |
| [tweaks-local-map-cell-colours](../observations/tweaks-local-map-cell-colours.md) | [tweaks/settings-hud-1](../tweaks/settings-hud-1.md) | With bLocalMapRespawnedCellIndicator on, does the local map colour the cells white that the player has visited, or those the player has not? |
| [xnvse-event-handler-first-and-last](../observations/xnvse-event-handler-first-and-last.md) | [script/xnvse-events-1](../script/xnvse-events-1.md) | Which other handlers of the same event make IsEventHandlerFirst return 0 for a handler, and which make IsEventHandlerLast do so: those with a greater priority, a smaller one, or an equal one? |
| [xnvse-function-opcodes](../observations/xnvse-function-opcodes.md) | [script/register-xnvse-1](../script/register-xnvse-1.md) | Which opcode in ... (quoted in full in the file) |
| [xnvse-templated-tile-paths](../observations/xnvse-templated-tile-paths.md) | [script/xnvse-ui](../script/xnvse-ui.md) | For a menu whose list entries are made from a template, which tile does a trait path with a numbered segment reach through GetUIFloat, and which through GetUIFloatAlt? |

## What observation settled on 2026-12-14

Taken from the files and from `git log` (commit `86f6d4f`, "tag the claims the owner's data files confirm as observed and add the observed facts", after `1808c09` recorded the nine observation files). The old tag is the tag in the tree of `1808c09`.

### Claims raised from hypothesis to observed (8)

| Claim | Spec file | Old tag | New tag | Observation file |
| --- | --- | --- | --- | --- |
| C16 | [esm/container-oblivion-page.md](../esm/container-oblivion-page.md) | hypothesis | observed | [plugin-container-headers](../observations/plugin-container-headers.md) |
| C1 | [esm/container.md](../esm/container.md) | hypothesis | observed | [plugin-container-headers](../observations/plugin-container-headers.md) |
| C4 | [esm/container.md](../esm/container.md) | hypothesis | observed | [plugin-record-compression](../observations/plugin-record-compression.md) |
| C5 | [esm/container.md](../esm/container.md) | hypothesis | observed | [plugin-container-headers](../observations/plugin-container-headers.md) |
| C6 | [esm/container.md](../esm/container.md) | hypothesis | observed | [plugin-container-headers](../observations/plugin-container-headers.md) |
| C6 | [inflate/zlib-streams.md](../inflate/zlib-streams.md) | hypothesis | observed | [archive-layout-and-compression](../observations/archive-layout-and-compression.md) |
| C7 | [inflate/zlib-streams.md](../inflate/zlib-streams.md) | hypothesis | observed | [plugin-record-compression](../observations/plugin-record-compression.md) |
| C3 | [lod/lod-settings-file.md](../lod/lod-settings-file.md) | hypothesis | observed | [lod-settings-files](../observations/lod-settings-files.md) |

### Claims added as observed in the same commit (17)

| Claim | Spec file | Old tag | New tag | Observation file |
| --- | --- | --- | --- | --- |
| C20 | [bsa/archive-layout.md](../bsa/archive-layout.md) | none (new claim) | observed | [archive-layout-and-compression](../observations/archive-layout-and-compression.md) |
| C21 | [bsa/archive-layout.md](../bsa/archive-layout.md) | none (new claim) | observed | [archive-layout-and-compression](../observations/archive-layout-and-compression.md) |
| C22 | [bsa/archive-layout.md](../bsa/archive-layout.md) | none (new claim) | observed | [archive-layout-and-compression](../observations/archive-layout-and-compression.md) |
| C23 | [bsa/archive-layout.md](../bsa/archive-layout.md) | none (new claim) | observed | [archive-name-hash-prose](../observations/archive-name-hash-prose.md) |
| C8 | [dds/texture-formats.md](../dds/texture-formats.md) | none (new claim) | observed | [texture-headers-and-formats](../observations/texture-headers-and-formats.md) |
| C9 | [dds/texture-formats.md](../dds/texture-formats.md) | none (new claim) | observed | [texture-headers-and-formats](../observations/texture-headers-and-formats.md) |
| C8 | [esm/container.md](../esm/container.md) | none (new claim) | observed | [plugin-container-headers](../observations/plugin-container-headers.md) |
| C9 | [esm/container.md](../esm/container.md) | none (new claim) | observed | [plugin-form-id-top-byte](../observations/plugin-form-id-top-byte.md) |
| C17 | [esm/form-ids.md](../esm/form-ids.md) | none (new claim) | observed | [plugin-form-id-top-byte](../observations/plugin-form-id-top-byte.md) |
| C18 | [esm/form-ids.md](../esm/form-ids.md) | none (new claim) | observed | [plugin-form-id-byte-order](../observations/plugin-form-id-byte-order.md) |
| C13 | [esm/group-hierarchy.md](../esm/group-hierarchy.md) | none (new claim) | observed | [plugin-container-headers](../observations/plugin-container-headers.md) |
| C8 | [esm/header-record.md](../esm/header-record.md) | none (new claim) | observed | [plugin-container-headers](../observations/plugin-container-headers.md) |
| C19 | [records/cell-world-land-oblivion.md](../records/cell-world-land-oblivion.md) | none (new claim) | observed | [plugin-form-id-byte-order](../observations/plugin-form-id-byte-order.md) |
| C13 | [records/layouts.md](../records/layouts.md) | none (new claim) | observed | [plugin-form-id-byte-order](../observations/plugin-form-id-byte-order.md) |
| C14 | [records/layouts.md](../records/layouts.md) | none (new claim) | observed | [script-variables-and-layout-sets](../observations/script-variables-and-layout-sets.md) |
| C15 | [records/layouts.md](../records/layouts.md) | none (new claim) | observed | [script-variables-and-layout-sets](../observations/script-variables-and-layout-sets.md) |
| C19 | [script/language-variables-and-values.md](../script/language-variables-and-values.md) | none (new claim) | observed | [script-variables-and-layout-sets](../observations/script-variables-and-layout-sets.md) |

8 raised and 17 added made the 25 observed claims of that day. One came later, in [records/cell-world-land.md](../records/cell-world-land.md), so there are 26 now.

## Still hypothesis

Claims tagged hypothesis, per group (31 at the refresh of 2026-12-15, 71 at that of 2026-12-24, 128 now). The ids are the claim ids of the file.

| Group | Hypothesis | Spec file: claim ids |
| --- | ---: | --- |
| First systems of the simulation | 61 | [actors/actor-values.md](../actors/actor-values.md): C17, C21, C34, C38; [actors/factions.md](../actors/factions.md): C9, C10, C13, C15, C29; [actors/noticing.md](../actors/noticing.md): C6, C17, C18, C24; [actors/tasks-of-a-person.md](../actors/tasks-of-a-person.md): C3, C4, C5, C9, C21, C22, C30; [combat/hit-damage.md](../combat/hit-damage.md): C9, C12, C21, C26, C28, C34, C36, C42, C46; [dialogue/conditions-and-topics.md](../dialogue/conditions-and-topics.md): C4, C11, C12, C21, C24, C27, C28; [inventory/leveled-lists.md](../inventory/leveled-lists.md): C8, C10, C11, C12, C13, C14, C18, C20; [inventory/stacks.md](../inventory/stacks.md): C3, C6, C7; [quests/stages-and-objectives.md](../quests/stages-and-objectives.md): C19, C24; [world/ground-for-paths.md](../world/ground-for-paths.md): C4, C5, C15, C19, C26, C28; [world/time-and-cell-reset.md](../world/time-and-cell-reset.md): C16, C20, C25, C28, C32, C33 |
| Plugin container and records | 31 | [esm/container.md](../esm/container.md): C2, C3; [records/cell-world-land.md](../records/cell-world-land.md): C3, C6, C21, C26, C27; [records/layouts.md](../records/layouts.md): C1, C2, C3, C4, C5, C6, C7, C8, C9, C10, C11, C12, C20; [records/placed-reference.md](../records/placed-reference.md): C5, C12, C9, C10, C11; [records/sound.md](../records/sound.md): C2, C4, C5, C7, C8, C9 |
| Textures | 2 | [dds/texture-formats.md](../dds/texture-formats.md): C12, C13 |
| Skins and animations | 11 | [nif/skins-and-animations.md](../nif/skins-and-animations.md): C6, C9, C12, C21, C25, C27, C29, C30, C31, C32, C37 |
| Compressed data (inflate) | 1 | [inflate/zlib-streams.md](../inflate/zlib-streams.md): C8 |
| Mod Configuration Menu | 2 | [mcm/commands.md](../mcm/commands.md): C19, C20 |
| Faults of the original program | 1 | [original-faults/actorcause-save-growth.md](../original-faults/actorcause-save-growth.md): C15 |
| Script bytecode | 12 | [script/bytecode.md](../script/bytecode.md): C1, C2, C3, C4, C5, C6, C7, C8, C9, C10, C11, C12 |
| Rows of script functions | 7 | [script/function-rows.md](../script/function-rows.md): C1, C2, C3, C4, C5, C6, C7 |
| **Total** | 128 | |

Groups with none: archives, LOD settings, script language, xNVSE, JIP LN NVSE, JohnnyGuitar NVSE, ShowOff xNVSE, kNVSE, Tweaks.

## Open contradictions

Two statements that a spec file keeps side by side and does not settle, by file and by the number of the bullet under "Open questions" (the spec files give those bullets no ids), quoted by their opening words. The full text and the claims it touches are in the file; the group files list every open question.

| Group | Where |
| --- | --- |
| Plugin container and records | [esm/form-ids.md](../esm/form-ids.md) Q1 ("One section of the page says that ...") |
| Archives | [bsa/archive-layout.md](../bsa/archive-layout.md) Q2 ("The page on version 103 says in ..."); [bsa/archive-layout.md](../bsa/archive-layout.md) Q3 ("The page on version 103 says that ..."); claims C24 and C26 on the order of archives, asked in Q9 |
| Script language | [script/language-expressions-and-calls.md](../script/language-expressions-and-calls.md) Q1 ("One page says an int is usually ..."); [script/language-script-types-and-blocks.md](../script/language-script-types-and-blocks.md) Q2 ("One page says an object script runs ..."); [script/language-variables-and-values.md](../script/language-variables-and-values.md) Q2 ("The page on ref variables compares references ...") |
| xNVSE | [script/xnvse-events-1.md](../script/xnvse-events-1.md) C40 (inside the claim) |
| Tweaks | [tweaks/settings-hud-1.md](../tweaks/settings-hud-1.md) C43 (inside the claim, as [the rebuild file](../rebuilds/tweaks.md) says) |
| First systems of the simulation | Pairs of claims, named in [their list](simulation-specs.md#open-contradictions): the lowest value of Charisma, the load that is too much, the condition of a weapon, the numbers of the parts of the body, the last stage of a quest (two), the start of the three days of a cell, and a mark of a task |

Settled by documentation on 2026-12-24: [esm/form-ids.md](../esm/form-ids.md) Q2 by claim C19, [script/xnvse-scripts-and-variables.md](../script/xnvse-scripts-and-variables.md) C32 and [tweaks/settings-combat-2.md](../tweaks/settings-combat-2.md) C27.

Settled by observation and no longer open: [records/cell-world-land-oblivion.md](../records/cell-world-land-oblivion.md) Q1 ("The land page calls the form ids ..."), by claim C19 and [plugin-form-id-byte-order](../observations/plugin-form-id-byte-order.md).

Open questions in all spec files: 700 bullets. Of these, by group as far as they were counted by group: first systems of the simulation 98, plugin container and records and compressed data 46, archives 9, textures 4, skins and animations 9, LOD settings 3, script language 22, rows of script functions 6, ShowOff xNVSE 33, base game functions 5.

## The register recount

Counted for the refresh of 2026-12-15. No spec file of an extender has gained or lost a claim since, so the counts are carried.

The rebuild files state how many names of a register no spec file covers. Recounted by the rule above:

| Register | Names | With a claim (word or cited page) | Left now | Left stated in the rebuild file |
| --- | ---: | ---: | ---: | --- |
| xNVSE | 600 | 600 | 0 | no count stated |
| JIP LN NVSE | 1050 | 1050 | 0 | 0 |
| JohnnyGuitar NVSE | 359 | 359 | 0 | 0 |
| ShowOff xNVSE | 173 | 173 | 0 | 0 |

The rebuild files now state 0 for JIP LN, JohnnyGuitar and ShowOff. Names the word match alone misses but the cited reference page catches (so the two rules differ on them):

- xNVSE, 4 names: `ForEach`, `GetNumericIniSetting`, `GetWeaponRumbleWavelength`, `SetRepairList`
- JIP LN NVSE, 13 names: `AddRecipeCondition`, `Facos`, `Fasin`, `Fatan`, `Fatan2`, `Fcos`, `Fsin`, `Fsqrt`, `Ftan`, `GetProjectileRefImpactMaterial`, `GetStringHash`, `SetBodyPartDataRagdoll`, `SetSoundSourceFile`
- JohnnyGuitar NVSE, 1 names: `SetCasinoChip`
- ShowOff xNVSE, 3 names: `GetActorFadeState`, `SetProjectileTracerChanceOverride`, `SpawnTracingProjectile`

## Views across the rows

Counted by title and family over every saved page; the pages are already in the rows above, so these do not add to the totals.

| View | Pages | With a claim | Without any spec | Largest rows |
| --- | ---: | ---: | ---: | --- |
| Console commands | 28 | 26 | 2 | xNVSE 25, Vheyes-nvse 1, JIP LN NVSE 1, itr-nvse 1 |
| Game settings and INI setting functions | 41 | 35 | 6 | JIP LN NVSE 12, xNVSE 11, ShowOff xNVSE 9, SUP NVSE Plugin 5, Mod Configuration Menu and MCM Extender 2, JohnnyGuitar NVSE 1 |
| UI and menu XML: tiles, traits, UI components, HUD, menus | 247 | 135 | 112 | JIP LN NVSE 56, JohnnyGuitar NVSE 51, SUP NVSE Plugin 50, CacheUI Plugin 41, xNVSE 19, itr-nvse 12 |
| Events and event handlers | 213 | 140 | 73 | Events 66, itr-nvse 55, JIP LN NVSE 40, JohnnyGuitar NVSE 23, 1111 NVSE Plugin 11, xNVSE 10 |
| AI packages | 23 | 22 | 1 | xNVSE 15, JIP LN NVSE 4, Events 3, Script language, tutorials and modding techniques 1 |
| Quests, dialogue and topics | 89 | 43 | 46 | itr-nvse 20, JohnnyGuitar NVSE 17, SUP NVSE Plugin 16, JIP LN NVSE 10, xNVSE 10, ShowOff xNVSE 6 |
| File format and archive pages (UESP, data files, NIF, BSA, DDS, plugin headers) | 49 | 33 | 16 | JIP LN NVSE 16, File formats 14, SUP NVSE Plugin 11, Script language, tutorials and modding techniques 5, ShowOff xNVSE 2, JohnnyGuitar NVSE 1 |

The File formats row moved from 0 to 13 pages with a claim, and the view with it (13 of its 14 pages are in the view). The other views are carried from the map of 2026-12-14: of the 18 script language pages newly cited, none has a file format title, and one (Quest scripts) may also sit in the quest view, which is then stale by one. The refresh of 2026-12-24 carries the views too: 21 more titles are cited, of which five belong to the quest view and three (one page, saved three times) are about LOD.

The menu XML format itself (tile traits, template files, the files that mods merge into menus) has no saved page of its own; the UI pages above are the script functions and tutorials that touch tiles. The player's own XML files are rung 2 of the source ladder and are not part of this folder.

## Nexus collections

| Collection | Address id | Revision | Mods | Files | Size |
| --- | --- | --- | ---: | ---: | --- |
| VeryLastKiss's New New Vegas | jscbqj | 133 | 855 | 852 | 34.85 GB |
| Gopher's New Vegas Remaster | hss8nv | 5 | 102 | 100 | 9.59 GB |
| New Vegas Essentials | taip2i | 24 | 43 | 43 | 401.1 MB |

Each collection has a JSON manifest and a Markdown table of its mods (mod id, name, file id, version, optional flag, size, game). No manifest carries a category field per mod, so the categories of the mods cannot be counted from them; they were not guessed from names. No spec file cites a collection, so the group is not started.

## Pages the owner is asked to save

The folder holds no category page for the groups below, so their size is unknown. The titles follow the address pattern of the saved category page (`https://geckwiki.com/index.php?title=Category:Functions_(kNVSE)`); nothing was fetched and the exact titles are unverified.

| Wanted page | Address | Why |
| --- | --- | --- |
| GECK Wiki, Category:Functions (the base game functions, no extender) | https://geckwiki.com/index.php?title=Category:Functions | Counts the base game function pages; only 4 are saved |
| GECK Wiki, the console commands category | https://geckwiki.com/index.php?title=Category:Console_Commands | Counts the console commands; only the page `Console` and the extender variants are saved |
| GECK Wiki, the game settings category | https://geckwiki.com/index.php?title=Category:Game_Settings | Counts the game setting pages; only the page `Settings` and the setting functions are saved |

Checked again on 2026-12-15 by listing the file names of the older archive (`geckwiki/`): none of the three category pages is there, so all three stay on the list. The older archive was listed by name only; the fuller folder was not available to this refresh, so a page saved there since 2026-12-14 is not seen.

Pages that the specs of the first systems ask for. All of them are linked from saved pages of the GECK Wiki, and the addresses are those of the links; nothing was fetched. The first column gives the order in which they would help.

| # | Wanted page | Address | Settles |
| ---: | --- | --- | --- |
| 1 | Weapon Damage Formula | https://geckwiki.com/index.php?title=Weapon_Damage_Formula | The factors of skill and condition in [combat/hit-damage](../combat/hit-damage.md) |
| 2 | Condition | https://geckwiki.com/index.php?title=Condition | How AND and OR are grouped, in [dialogue/conditions-and-topics](../dialogue/conditions-and-topics.md); 316 saved links point to it |
| 3 | LeveledItem, LeveledCharacter and LeveledCreature | https://geckwiki.com/index.php?title=LeveledItem | The drawing and the difficulties, in [inventory/leveled-lists](../inventory/leveled-lists.md) |
| 4 | Encounter Zone | https://geckwiki.com/index.php?title=Encounter_Zone | Which level counts where, and what a reset does to it |
| 5 | Quest Data Tab and Quest Stages Tab | https://geckwiki.com/index.php?title=Quest_Data_Tab | Priority and conditions of a quest, and the marks of a stage, in [quests/stages-and-objectives](../quests/stages-and-objectives.md) |
| 6 | StartQuest, StopQuest, CompleteQuest and SetStage | https://geckwiki.com/index.php?title=SetStage | What each does to a quest that runs or is over |
| 7 | IHoursToRespawnCell and ResetInterior | https://geckwiki.com/index.php?title=IHoursToRespawnCell | When a cell expires and what comes back, in [world/time-and-cell-reset](../world/time-and-cell-reset.md) |
| 8 | Critical Hit Chance Formula | https://geckwiki.com/index.php?title=Critical_Hit_Chance_Formula | The critical chance |
| 9 | Derived Skill Settings and the pages of the single settings | https://geckwiki.com/index.php?title=Derived_Skill_Settings | The formulas in [actors/actor-values](../actors/actor-values.md) |
| 10 | Actor Value Codes | https://geckwiki.com/index.php?title=Actor_Value_Codes | The numbers of the actor values |
| 11 | Perk Entry Point | https://geckwiki.com/index.php?title=Perk_Entry_Point | The order of two perks at one entry point |
| 12 | AI Package, Package and the pages of the kinds of package | https://geckwiki.com/index.php?title=AI_Package | Which package an actor follows: the hypotheses of [actors/tasks-of-a-person](../actors/tasks-of-a-person.md) |
| 13 | Category:NavMesh and Finalize Cell NavMeshes | https://geckwiki.com/index.php?title=Category:NavMesh | What the parts of a mesh count, in [world/ground-for-paths](../world/ground-for-paths.md) |
| 14 | AI Data Tab, GetShouldAttack and GetFactionRelation | https://geckwiki.com/index.php?title=AI_Data_Tab | Who attacks whom, in [actors/factions](../actors/factions.md) |
| 15 | Category:Detection, GetDetectionLevel and FDetectionViewCone | https://geckwiki.com/index.php?title=Category:Detection | What the detection value is made of, in [actors/noticing](../actors/noticing.md) |
| 16 | Faction, Reputation and GetReputationThreshold | https://geckwiki.com/index.php?title=Reputation | The steps of fame and infamy, in [actors/factions](../actors/factions.md) |

Pages that claims rest on and that are not saved in the older archive; the fuller folder was not opened. They were read from the live site on 2026-12-24 and 2026-12-25 and not saved, so a claim that cites one can be checked only as long as the page stays as it is. They are wanted as saved copies; nothing was downloaded for this list.

| Wanted copy | Pages | Cited by |
| --- | --- | --- |
| fopdoc, records of New Vegas (34 pages under https://tes5edit.github.io/fopdoc/FalloutNV/Records/) | ACBS, ACHR, AIDT, AMEF, CELL, CLMT, COED, CONT, CREA, CTDA, DEHY, DIAL, ECZN, FACT, IDLM, INFO, Item, LIGH, LVLC, LVLI, LVLN, MGEF, NAVI, NAVM, NPC_, PACK, PERK, QUST, RACE, REFR, REPU, SNAM (CREA, NPC_), WEAP, XNAM (FACT, RACE) | The [first systems](simulation-specs.md#pages-cited) |
| fopdoc, the other pages (6) | [Conventions](https://tes5edit.github.io/fopdoc/Conventions.html), [DATA of ACHR and ACRE](https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/DATA%20(ACHR,%20ACRE).html), [REFR](https://tes5edit.github.io/fopdoc/Fallout3/Records/REFR.html), [WRLD](https://tes5edit.github.io/fopdoc/Fallout3/Records/WRLD.html), [Records](https://tes5edit.github.io/fopdoc/Fallout3/Records.html), [TES4](https://tes5edit.github.io/fopdoc/Fallout3/Records/TES4.html) | [Records and form ids](plugin-container-and-records.md#pages-cited) |
| The manual of the publisher (PDF, pages 16 to 18) | [the manual](https://store.steampowered.com/manual/22380) | [actors/factions](../actors/factions.md) and [actors/noticing](../actors/noticing.md) |
| Tome of xEdit (4 chapters) | [chapter 10, FAQ](https://tes5edit.github.io/docs/10-fo3edit-faq.html), [chapter 2, overview](https://tes5edit.github.io/docs/2-overview.html), [chapter 5, conflicts](https://tes5edit.github.io/docs/5-conflict-detection-and-resolution.html), [chapter 7, cleaning](https://tes5edit.github.io/docs/7-mod-cleaning-and-error-checking.html) | [Records and form ids](plugin-container-and-records.md#pages-cited); [records/record-winner.md](../records/record-winner.md) rests on them |

Two pages of the GECK Wiki are saved, but cited without the number of their revision: String Formatting and ReadArrayFromFile (saved 2026-11-21, cited by [esm/form-ids.md](../esm/form-ids.md) and by files of the extenders). The saved copies name it: 37983 and 33803.

Pages that the open questions of the spec files of 14 and 15 December ask for. The spec files give no address for them, and none is invented here.

| Wanted page | Named in | Why |
| --- | --- | --- |
| A public page that states the arithmetic of the 64-bit archive name hash in prose | [bsa/archive-layout.md](../bsa/archive-layout.md) Q1 | The saved hash page gives it only as program listings, which the research method does not accept as documentation |
| A public page on the LOD settings file of Fallout 3 or New Vegas | [lod/lod-settings-file.md](../lod/lod-settings-file.md) Q3 | The saved page covers Skyrim; the observation [lod-settings-files](../observations/lod-settings-files.md) read the files of the two games and left their layout open |

## Wanted pages now resolved

Wanted rows of `specs/rebuilds/*.md` against the manifests of the source folder (`TOFETCH-DOCS-SAVED.txt` and the others):

| Wanted row | Named in | Address | Now | File and date saved |
| --- | --- | --- | --- | --- |
| kNVSE documentation site | [knvse.md](../rebuilds/knvse.md) | https://korri123.github.io/kNVSE/ | still missing | - |
| Psycho, design notes (README only) | [small-fixes.md](../rebuilds/small-fixes.md) | https://github.com/acidpointer/psycho | still missing | - |
| NVTF - New Vegas Tick Fix: mod page; the row asks for the INI file the mod ships | [small-fixes.md](../rebuilds/small-fixes.md) | https://www.nexusmods.com/newvegas/mods/66537 | page saved; the file it names is not | nexusmods-com/NVTF.html (2026-11-21) |
| Combat Lag Fix: description and changelog | [small-fixes.md](../rebuilds/small-fixes.md) | https://www.nexusmods.com/newvegas/mods/71973 | still missing | - |
| GECK Wiki, TTW (command list of the plugin) | [ttw-plugin.md](../rebuilds/ttw-plugin.md) | https://geckwiki.com/index.php?title=TTW | still missing | - |
| Stewie Tweaks INIs (ModdingLinked) | [tweaks.md](../rebuilds/tweaks.md) | https://github.com/ModdingLinked/Stewie-Tweaks-INIs | still missing | - |
| A third party's needs list for Tweaks (an issue of an upstream project) | [tweaks.md](../rebuilds/tweaks.md) | https://github.com/slaterain/nv-rs/issues/1085 | still missing | - |

The older archive's wanted table (`TO-FETCH.md`) is empty; its twelve "Saved" rows are all in the source folder, the batch dated 2026-12-14:

| # | Page | Files in the source folder |
| ---: | --- | --- |
| 1 | MCM Guide v6 (modder guide shipped as a file) | nexusmods-com/MCM Guide v6.txt (2026-12-14) |
| 2 | Nexus forum thread "Making your own menu with MCM" | nexusmods-com/Nexus_forums_Making_your_own_menu_with_MCM.html (2026-12-14) |
| 3 | MCM mod page again (docs tab is a duplicate) | nexusmods-com/MCM.html (2026-12-14); nexusmods-com/MCM_DOCS.html (2026-12-14) |
| 4 | VATS Lag Fix | nexusmods-com/VATS_Lag_Fix.html (2026-12-14); nexusmods-com/VATS_Lag_Fix_LOGS.html (2026-12-14); nexusmods-com/VATS_Lag_Fix_POSTS.html (2026-12-14) |
| 5 | ActorCause Save Bloat Fix | nexusmods-com/ActorCause_Save_Bloat_Fix.html (2026-12-14); nexusmods-com/ActorCause_Save_Bloat_Fix_LOGS.html (2026-12-14); nexusmods-com/ActorCause_Save_Bloat_Fix_POSTS.html (2026-12-14) |
| 6 | ActorCause Save Bloat Fix for Fallout 4 | nexusmods-com/ActorCause_Save_Bloat_Fix_Fallout_4.html (2026-12-14) |
| 7 | ActorCause Save Debloater | nexusmods-com/ActorCause_Save_Debloater.html (2026-12-14); nexusmods-com/ActorCause_Save_Debloater_POSTS.html (2026-12-14) |
| 8 | kNVSE documentation tab | nexusmods-com/kNVSE_DOCS.html (2026-12-14) |
| 9 | GECK Wiki pages on kNVSE animation folders (category, Engine Bugs, BSA packing) | geckwiki/Category Functions (kNVSE).html (2026-12-14); geckwiki/Engine Bugs (Fallout New Vegas).html (2026-12-14); geckwiki/Packing Assets in BSA Tutorial.html (2026-12-14) |
| 10 | YUP (Yukichigai Unofficial Patch) | nexusmods-com/YUP.html (2026-12-14); nexusmods-com/YUP_DOCS.html (2026-12-14); nexusmods-com/YUP_LOGS.html (2026-12-14) |
| 11 | Unofficial Patch NVSE Plus | nexusmods-com/Unofficial_Patch_NVSE_Plus.html (2026-12-14); nexusmods-com/Unofficial_Patch_NVSE_Plus_DOCS.html (2026-12-14); nexusmods-com/Unofficial_Patch_NVSE_Plus_LOGS.html (2026-12-14) |
| 12 | lStewieAl's Engine Optimizations | nexusmods-com/lStewieAl_Engine_Optimizations.html (2026-12-14); nexusmods-com/lStewieAl_Engine_Optimizations_LOGS.html (2026-12-14) |

Still missing: kNVSE documentation site; Psycho, design notes (README only); Combat Lag Fix: description and changelog; GECK Wiki, TTW (command list of the plugin); Stewie Tweaks INIs (ModdingLinked); A third party's needs list for Tweaks (an issue of an upstream project). The rebuild files keep these rows as they are.

Older archive against the source folder (converted pages against saved files, names compared without case or file suffix):

| Site | Older archive | Source folder | Only in the older | Only in the source folder |
| --- | ---: | ---: | ---: | ---: |
| best-of-times | 10 | 11 | 0 | 1 |
| fallout-wiki | 7 | 7 | 0 | 0 |
| fomod-docs | 18 | 22 | 0 | 4 |
| geckwiki | 3054 | 3096 | 2 | 44 |
| github | 16 | 42 | 0 | 26 |
| nexusmods-com | 52 | 54 | 0 | 2 |
| nexusmods-wiki | 2 | 4 | 0 | 2 |
| portmod-docs | 16 | 17 | 0 | 1 |
| tools-docs | 86 | 121 | 0 | 35 |
| uesp | 10 | 11 | 0 | 1 |
| viva-new-vegas | 13 | 18 | 0 | 5 |
| wasteland-survival-guide | 31 | 33 | 0 | 2 |

Recounted on 2026-12-24 from the list of files of the source folder; two rows were one short (fomod-docs and viva-new-vegas). The older archive has the 52 Nexus pages and the last GECK Wiki page in a change that is not merged; without it, it holds 33 and 3053.

Only in the older archive: geckwiki: getnumericinisetting-2, getweaponrumblewavelength-2. The two GECK Wiki entries are the second spellings of names that differ in case (see the notes above); the older archive keeps both. The older archive converts files to Markdown and leaves out pages with no text; the source folder keeps every file as saved.

## Order of work

The remaining groups, by what the engine and the toolbox need first. Sources of the order: `docs/PLAN.md` sections 8.6 to 8.8, `docs/port-map.md` section 3 (order of work), the scoreboard of `docs/stopgap-engine.md`. Sizes are items without a spec unless stated.

| # | Group | Size | Why here |
| ---: | --- | --- | --- |
| 1 | File formats and the plugin container | 14 pages saved, 13 cited by a claim now, 1 left (the GRUP page of UESP) | Kernel formats and resolution come before simulation (port-map section 3, ports 2, 3, 6 and 11; plan section 8.6 for the VFS and the archive order). The container spec exists; the UESP record and archive pages feed the record families, the DDS size limit and the archive precedence cases. |
| 2 | Script language, tutorials and modding techniques | 84 language pages, 46 cited by a claim now, 38 left | The script VM (port-map section 3, ports 4, 7 and 8; plan section 8.8 "Scripting") runs vanilla quests and dialogue and needs the language rules and the base function table before any extender row; the stopgap scoreboard rows "Script bytecode and catalogue", "Script compiler" and "Script VM" are all open. The 4 base-game function pages and the 66 event pages are now covered. |
| 3 | The other systems of the simulation: barter, repair, hardcore needs, how somebody fights | no count: their pages are function pages in the extender rows | The first systems have a spec each ([list](simulation-specs.md)), and so have the tasks of people, the ground for paths, factions and noticing. No saved page says which task of his list a person takes, so page 12 of the wanted list is still wanted, and the request [actor-task-choice](../observations/actor-task-choice.md) asks the game. |
| 4 | UI and menu XML | 247 function and tutorial pages across the extender rows (112 without a spec); no page of the menu XML format itself is saved | Port-map section 3, port 10 (`nvdata-menu`) needs a menu spec first, and the Mod Configuration Menu rebuild builds its pages from tiles and traits; the stopgap scoreboard row "Menu XML" is open. |
| 5 | xNVSE, remaining names | 24 items without a claim of 656 | Its register has no name left; what remains is pages that are not functions (the NVSE language and tutorial pages, GitHub wiki pages). Finishing it closes the extender base that the other rows call (plan section 8.8, decision 17). |
| 6 | Mod Configuration Menu, kNVSE and Tweaks, remaining names | 50 items without a claim | Small and nearly done; these three are the rebuilds the owner ships first (specs/rebuilds), and their last gaps are named in their to-do lists. |
| 7 | JIP LN, JohnnyGuitar and ShowOff, what is left | register names left: 0, 0 and 0; other items without a claim (Nexus, GitHub and concept pages): 18 | The registers are covered; what remains is pages that are not functions, plus the second reads the spec files wait for (plan section 8.8, decision 17). Small, so it follows the groups above. The ShowOff events are now covered. |
| 8 | FOMOD, LOOT, MO2 and LOD documents | 146 pages | The toolbox side: ttwright and the installers (FOMOD), loot-rs behind `nvmod-sort`, the conflict viewer, and lodwright (plan section 8.8 "TTW, LOD, LOOT" and section 8.6); none of it blocks the engine. |
| 9 | Engine bug pages and fix plugins | 13 items without a claim of 28 | Partly done (specs/original-faults); each remaining fault is judged for whether the engine shares it, so it follows the engine work (specs/rebuilds/small-fixes.md). |
| 10 | Other plugin families, guides, Portmod, Fallout Wiki and the collections | 612 function and event pages of other plugin families, 86 guide and article pages | Written when a mod list in the compatibility work (plan section 18) names the plugin; the guides carry mod sets, load order advice and INI settings for the compatibility verdicts, not engine behaviour. |

## To-do lists

- [Script language, tutorials and modding techniques (GECK Wiki)](script-language.md): 38
- [Engine reference tables (GECK Wiki, differences from Fallout 3)](engine-reference.md): 3
- [xNVSE](xnvse.md): 24
- [JIP LN NVSE](jip-ln.md): 13
- [JohnnyGuitar NVSE](johnnyguitar.md): 2
- [ShowOff xNVSE](showoff.md): 3
- [kNVSE](knvse.md): 3
- [Mod Configuration Menu and MCM Extender](mcm.md): 4
- [lStewieAl's Tweaks and Engine Optimizations](tweaks.md): 43
- [SUP NVSE Plugin](sup.md): 183
- [itr-nvse](itr-nvse.md): 175
- [1111 NVSE Plugin](1111.md): 65
- [AnhNVSE](anhnvse.md): 46
- [CacheUI Plugin](cacheui.md): 54
- [ppNVSE](ppnvse.md): 43
- [Vheyes-nvse](vheyes-nvse.md): 21
- [ewmb NVSE](ewmb.md): 15
- [VanillaPlugin+](vanillaplugin-plus.md): 5
- [hNVSE](hnvse.md): 2
- [PostalOut NVSE](postalout.md): 2
- [Climate Control NVSE](climate-control.md): 1
- [GECK Extender and Hot Reload](geck-extender.md): 4
- [Engine bug pages and fix plugins](engine-fixes.md): 9
- [File formats (UESP, GECK Wiki data files)](file-formats.md): 1
- [FOMOD documents](fomod.md): 26
- [LOD documents (xLODGen, Nexus wiki)](lod.md): 3
- [LOOT documents and masterlist](loot.md): 22
- [Mod Organizer 2 documents](mo2.md): 95
- [Viva New Vegas guide](viva-new-vegas.md): 18
- [Wasteland Survival Guide](wasteland-survival-guide.md): 33
- [The Best of Times guide](best-of-times.md): 11
- [Portmod package documents](portmod-docs.md): 16
- [Fallout Wiki articles](fallout-wiki.md): 6
- [GECK Wiki hub and redirect pages](hub-pages.md): 9

Spec groups of the data formats (pages cited, observation files, open contradictions, open questions, hypothesis claims):

- [Plugin container and records](plugin-container-and-records.md)
- [Archives](archives.md)
- [Textures](textures.md)
- [LOD settings](lod-settings.md)
- [Script language](script-language-specs.md)
