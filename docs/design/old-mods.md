# Old mods: the kinds, the functions and the order

Status: answered by the owner on 2026-12-26 except A9, issue #631. The decisions of the
[README](README.md#decisions) hold. The owner has answered A1 to A8, and A9 is open. Graphics, HUD and
menu mods are on [existing-mods.md](existing-mods.md), new mods on [making-mods.md](making-mods.md).
`today`: it exists.

## In short

- **Fourteen kinds of mods.** Records, files, patches of a load order and installers work by design. Nine
  kinds wait for the script function table. A DLL that changes the original program never works as it is.
- **The table is small.** Of 3,034 documented functions, 2,182 names of them in the registers of the four
  large extenders, we have 255 rows, 83 with a body, **and none with an opcode**
  ([every function](../../crates/nvdata-script/EVERY-FUNCTION.md)). A compiled script names a
  function by its opcode only, so today no script of a real mod reaches any row.
- **The language comes before the functions.** Lists, texts, user functions, loops and events: a mod that
  uses them does not run at all, and a row cannot state them yet.
- **The text of the extended language is documented; its compiled bytes are on no page that was read.**
  A plugin has a place for the script text, so a compiler of ours can run a script from its text (A4).
- **The order is counted.** A program reads the scripts of an installed mod list, counts for each function
  how many mods call it, and pairs names with opcodes on the way. Until then the order of the families holds.
- **One row serves both extenders and both games.** It names its origins; the body asks which game is played.
- **A missing function stops one block of one script** and is named with its mod, in Raul before the start (A1).
- **All four of our mod lists are Tale of Two Wastelands**, and no page that was read lists the commands of
  its plugin (A9).
- **Fourteen packages.** R1 is the whole list of names, R2 the count, R3 the opcodes.

## How the claims are marked

A mark behind a tag names the source. What a mod does inside, written without a mark, is a
`[hypothesis]`: the site that hosts most mods refuses automated readers, so its pages were not opened.

| Mark | Source |
| --- | --- |
| REG | Our registers [specs/script/register-*.md](../../specs/script/), built from the GECK wiki pages saved on 2026-11-21 |
| COV | [specs/coverage/README.md](../../specs/coverage/README.md), refreshed 2026-12-25: saved pages for each plugin |
| F3 | [specs/fallout3/script-functions.md](../../specs/fallout3/script-functions.md), claims C1 to C16, each with its page |
| GECK | A page of `https://geckwiki.com/index.php?title=…`; the title is given. Read as the saved copy behind a spec of this repository |
| VNV | [Viva New Vegas, utilities](https://vivanewvegas.moddinglinked.com/utilities.html), read 2026-12-26 |
| TBT | [The Best of Times, Fallout 3](https://thebestoftimes.moddinglinked.com/fo3.html), read 2026-12-26 |
| WB | [Wrye Bash, advanced readme](https://wrye-bash.github.io/docs/Wrye%20Bash%20Advanced%20Readme.html), first third read 2026-12-26 |
| LISTS | A name from `crates/raul-modlist/lists/*.toml`. It says that the mod is in a list of ours, and nothing about how it works |

## The kinds of mods

"By design" means that nothing about the kind is special. Counts of rows are from
[FUNCTIONS.md](../../crates/nvdata-script/FUNCTIONS.md).

| # | Kind | Examples that people know | What it needs of us | State today | What is missing | Can it ever work |
| --- | --- | --- | --- | --- | --- | --- |
| K1 | Plain records and files | Navmesh Overhaul, the two Interior Optimization Projects, Placement Fixes TTW (LISTS) | Read plugins and archives; the record that wins is the form | `nvdata-esm`, `nvdata-records`, `nvdata-vfs`, `today`; catalogue `modding/data_mods` partial | The systems that the records feed | Yes, by design |
| K2 | Scripts of the editor: object, quest, effect and result scripts | Every quest mod; Ammo Script Fixes (LISTS) | The decoder, the interpreter, the blocks, the functions of the game with their opcodes | `nvdata-script` decodes, `nvsim-script` runs scripts of a tick, a stage and a line; 22 rows of the game, 16 bodies | Opcodes (R3). Most functions of the game: their category page is not saved, so nobody knows their number. `nvsim-script` names no effect scripts | Yes |
| K3 | Scripts of xNVSE: user functions, lambdas, arrays, strings, events, `Call` | Just Assorted Mods, the B42 mods, Quick Select (LISTS) `[hypothesis]` | The extended language in the compiler and the interpreter; values that are lists and texts; handlers | 33 spec files with 1,033 claims (COV); 132 rows, no body; catalogue `scripting/extended_language` and `extender_events` all missing | Everything that runs: R4 to R8 | Yes: the language is documented as text |
| K4 | Plugin DLLs that add functions | JIP LN, JohnnyGuitar, ShowOff, SUP, AnhNVSE, TTW NVSE (LISTS); ITR, hNVSE (VNV) | A row and a body for each function; the DLL is not loaded | 101 rows, 67 bodies, all 67 about light and weather | The rows, in the counted order (R14). For the tail: the host | Yes, as rows; see [DLL plugins](#dll-plugins) |
| K5 | Plugin DLLs that change the program | NVTF, Mod Limit Fix, lStewieAl's Tweaks, yUI, Vanilla Plus Terrain (LISTS, VNV) | Nothing to load. A counterpart, or nothing | Raul's catalogue knows 50 DLLs (`nvmod-catalog`, `today`) | A column for this engine and the word of Raul: package E9 of [existing-mods.md](existing-mods.md) | **Never as they are** |
| K6 | Script files that need no plugin | The five mods with "ESPless" in their name, B42 Inertia, Scope Aim Tweaks (LISTS) | **A compiler**: these files are text. Then the events at which they run | A spec ([jip-script-runner](../../specs/script/jip-script-runner.md)); the compiler does not exist | R5, R6; then package E7 of [existing-mods.md](existing-mods.md) | Yes |
| K7 | Settings menus | The Mod Configuration Menu, MCM Extender, the "Custom INI" files (LISTS) | The commands of the menu plugin; a page of ours for each mod (P27) | 4 spec files (`specs/mcm/`); catalogue `modding/settings_of_mods` partial | R12 | Yes, drawn by our menus |
| K8 | Animation | kNVSE, New Vegas Animation Overhaul, Anniversary Anim Pack (LISTS) | Folder rules, JSON files, the functions of kNVSE | 4 spec files with 154 claims; no row | Package E8 of [existing-mods.md](existing-mods.md) | Yes |
| K9 | Frameworks driven by INI or JSON files | KEYWORDS, ITEM, ySI, the INI of Tweaks (LISTS) | For each framework a reader, and a rule of ours behind each key | `nvdata-ini` `today`; the 624 keys of Tweaks are registered (COV) | The pages of most frameworks are not saved. One spec for each | The documented ones yes. One whose only description is its DLL: no |
| K10 | Patches of a load order: bashed patch, merged patch, merged plugins, patches written by a program | Wrye Flash, the merged patch of the plugin editor; "VNV LOD Guide Plugins Merge" (LISTS) | Nothing: the result is a plugin (K1). Merging to stay under a limit is not needed ([ADR 0049](../adr/0049-no-fixed-limit-on-plugins-and-mods.md)) | By design | A builder of ours, later (A7) | Yes |
| K11 | Installers | FOMOD; the package of TTW; BAIN folders (WB); installers that are a program | Raul reads the installer and asks the player | FOMOD and the package of TTW work `today` (`nvmod-install`, `ttwright-core`) | BAIN folders. A script inside an installer is never run | FOMOD yes. A program: only as a tool that the player starts (D41) |
| K12 | Total conversions and Tale of Two Wastelands | TTW, and all four lists of ours | Both games in one ([two-games.md](two-games.md)); the commands of the plugin of TTW | Raul builds TTW `today`; catalogue `total_conversion` missing; the rebuild file of the plugin is a stub | The command list (A9) | Yes |
| K13 | Fallout 3's own | FOSE, Command Extender, ButcherPete FOSE, Tweaks for Fallout 3 (TBT); the large overhauls such as FWE and MMM `[hypothesis]` | The same rows, marked for the game; the version questions of FOSE | 11 spec files with 148 claims (`specs/fallout3/`) | R13. The pages of the overhauls are not saved | Yes |
| K14 | Graphics, HUD and menus | See [existing-mods.md](existing-mods.md) | | | Packages E1 to E12 there | By kind |

In the list `beautiful`, 123 of 332 entries bring a plugin file; in `essentials`, 10 of 48 (LISTS). So
most entries of a modern list are files, DLLs and settings, not records.

## The families of functions

The wiki files each function under a family. Over the four registers there are more than a hundred
family names. This page joins them into fourteen; the join is ours and stands as data in
[families.toml](../../crates/nvdata-script/families.toml). A function
counts once, under the first family of its page (REG).

| Order | Family | What it is for | xNVSE | JIP LN | JohnnyGuitar | ShowOff | Sum | `needs` | Trait today |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1 | Arrays, strings, maths, bits | The values of the extended language | 163 | 28 | 13 | 19 | 223 | `script`; none for maths | no |
| 2 | Script, user functions, events | Call a function of a mod, hear what happened, wait | 55 | 34 | 21 | 13 | 123 | `script`, the event log | no |
| 3 | Files, INI, plugins, settings | "Which extender, which plugins, which settings": the first lines of most mods | 57 | 41 | 15 | 20 | 133 | `forms`, `files`, `settings`, `time` | no |
| 4 | Mod data in the save | Values that a mod hangs on a form or keeps for itself | 0 | 14 | 0 | 9 | 23 | `mod_data` | no; the store is there (`nvsim-moddata`) |
| 5 | UI, menus, HUD, messages | Read and set tiles, add pieces, show messages | 15 | 60 | 42 | 6 | 123 | `ui` | messages only |
| 6 | Input: keys, controller, hotkeys | A key of a mod | 30 | 37 | 1 | 0 | 68 | `input` | no |
| 7 | Inventory, items, lists, recipes | What somebody holds, and what things are | 49 | 109 | 26 | 14 | 198 | `inventory`, `forms` | yes |
| 8 | Actors, their values, perks, factions, AI | People and creatures | 51 | 224 | 37 | 46 | 358 | `actors` | no |
| 9 | References, cells, worldspaces, movement | Where things are | 17 | 154 | 39 | 4 | 214 | `world` | yes |
| 10 | Weapons, armour, ammunition, projectiles | The numbers of things that fight | 98 | 107 | 19 | 17 | 241 | `forms`, `actors` | no |
| 11 | Effects, quests, dialogue | | 8 | 46 | 17 | 7 | 78 | `quests`, `actors` | quests |
| 12 | Sound, music, radio | | 0 | 27 | 33 | 2 | 62 | `sound` | plays only |
| 13 | Weather, light, water, textures, grass | What is seen | 0 | 74 | 27 | 2 | 103 | `light`, `world` | light |
| 14 | Not sorted on the wiki | "Miscellaneous", no family, pages that need care | 57 | 95 | 69 | 14 | 235 | by the page | |
| | **All** | | 600 | 1,050 | 359 | 173 | 2,182 | | |

The registers have 2,182 names for 2,179 functions: xNVSE has two pages in two spellings each
(`GetNumericINISetting`, `GetWeaponRumbleWaveLength`), and `HasEffectShader` is in two registers. The list of
[every function](../../crates/nvdata-script/EVERY-FUNCTION.md) has each function once, and four more of xNVSE
that share one page (`GetDoorTeleportX` and its companions). So it counts 602 for xNVSE.

The 3,034 of that list are 2,183 of the four large extenders, 264 of the game, 532 of the smaller plugins in
the table below, 29 of kNVSE, 10 that only JIP PP LN has, 9 of the Mod Configuration Menu, 5 that only FOSE
has, and one each of Clear Command and lStewieAl's Tweaks. Command Extender and ButcherPete FOSE add none:
an extender of New Vegas has each of their functions too.

Beside these:

| Source | Count | State |
| --- | --- | --- |
| The game itself | Not known. A condition can name 250 functions in New Vegas and 236 in Fallout 3 (F3, C1); scripts can call more. 264 are listed: those 250 of New Vegas, and 14 that a page of the wiki shows | 22 rows; the category page is wanted |
| Events | 94 saved pages (COV) | 38 with a claim |
| kNVSE | 54 saved pages, 31 names with a claim (COV); 29 are functions | no row |
| The Mod Configuration Menu | 16 saved pages (COV); 9 are functions | no row |
| FOSE | 188 functions by its own documentation; the wiki labels 207, all of them also in NVSE (F3, C4, C5) | rows of xNVSE serve them. Five of its functions are not in NVSE: three tell its version, and `con_SetCameraFOV` and `GetArmorAR` |
| Command Extender and ButcherPete FOSE | 167 and 132, 297 different ones (F3, C7) | New Vegas has each from its extender or a plugin |
| SUP, itr-nvse, 1111, CacheUI, AnhNVSE, ppNVSE, Vheyes, ewmb, VanillaPlugin+, hNVSE, PostalOut, Climate Control | 183, 175, 65, 54, 46, 45, 21, 15, 5, 2, 2, 1: 614 saved pages, functions and events together (COV). 532 are functions, 71 are events, and 11 are neither, among them all of VanillaPlugin+ | two with a claim; the names are on the list |
| JIP PP LN | 24 functions by the labels of the saved pages, 14 of them also in JIP LN | no row of its own |
| The plugin of TTW | Not known: 256 opcodes are set aside for it (GECK, "NVSE Opcode Base") | stub |

### Why this order

The order above is a `[hypothesis]` until the count has run. It follows what must be there before
anything else can be seen to work:

1. **Families 1 and 2 are the language.** A script that keeps a list, builds a text or calls a function
   of its own mod cannot run one line without them. They are 346 names, 218 of them of xNVSE, and most
   are functions of values only: no capability, simple to test.
2. **Family 3 is asked first.** With it a mod asks for the extender and its plugins by version, and for
   other plugins by name (GECK, "GetNVSEVersion", "IsPluginInstalled", "GetPluginVersion",
   "GetModIndex"). That most mods ask before they do anything is for the count to show.
3. **Families 4 to 6 carry the frameworks**: settings menus, the HUD mods, every mod with a key.
4. **Families 7 to 11 are the bulk**, and here only the count can say which hundred of 1,089 names come
   first.
5. **Families 12 and 13 are for the ear and the eye.** The 67 bodies of extender functions that exist are
   here, built for the first picture.

### How the order is found

A program reads the mods of an Instance as data (rung 2 of the source ladder). It records names and
numbers and nothing of a script. It reads four places:

| Place | What is read | What it gives |
| --- | --- | --- |
| Compiled scripts in plugins | Each call by its opcode. The range of an opcode names the plugin it belongs to: 0x1400 to 0x1FFF is xNVSE, 0x3800 to 0x38FF the plugin of TTW (GECK, "NVSE Opcode Base") | Calls for each plugin, even where no name is known |
| The script text that a plugin keeps beside the bytes ([bytecode](../../specs/script/bytecode.md)) | Function names, in the order of the calls. The name at a place is paired with the opcode at the same place | **The opcode of a name**, and the name of each call. This is the open request [xnvse-function-opcodes](../../specs/observations/xnvse-function-opcodes.md) |
| Conditions in records | The number of the function. The numbers are documented (F3, C1) | Calls of functions of the game from perks, dialogue and packages |
| Text files of the script runner and of user functions | Names, by the words of the text | Calls of mods without a plugin |

A DLL is never read. For each function the program gives:

- **mods**: how many different mods call it. This is the weight. A hundred calls in one mod count once.
- **sites**: how many calls there are. It breaks ties.
- **state**: no row, a row, a body.

A family ticket is next when the sum of `mods` over its functions without a body is the highest. Inside
the ticket come the functions that a list calls, then the rest of their kind, because the rest costs
little once the first are there. A function that only a framework calls weighs as many mods as need the
framework.

**What the count changes:** the order of the tickets of #625; the verdict of a mod in Raul ("works",
"works in part" with the names that are missing); which opcodes enter the rows; and whether A4 can be
taken as recommended. It runs first over our four lists on the owner's machine, then on any Instance.

## Two extenders, two games

| What differs | The fact | How one row serves |
| --- | --- | --- |
| The same function in FOSE and NVSE | All 207 functions that the wiki labels FOSE are labelled NVSE too (F3, C5) | One row with `origins = ["fose", "xnvse"]`. Today a row has one origin: R4 |
| Functions of NVSE alone | 394 by the same labels (F3, C6) | The row lacks `fose`. A mod made for Fallout 3 never calls it, so nothing has to refuse it |
| Plugins of FOSE that New Vegas has in another place | Command Extender and ButcherPete (F3, C7) | The row of the New Vegas plugin gets the second origin |
| Which extender is there | `GetNVSEVersion` and its two companions (GECK, "GetNVSEVersion"); FOSE has three of its own, and they are not in NVSE (F3, C5) | Rows of their own. The game that is played decides which answer a number. For both games in one it is NVSE |
| The opcode | The ranges are documented. The page of the commands of FOSE states the opcode of each of its 188 functions (`https://fose.silverlock.org/fose_command_doc.html`, read 2026-12-26). No page that was read states one of NVSE or of a plugin. Whether FOSE and NVSE give one function the same opcode is not known `[hypothesis]` (F3, C15 for the game itself) | `opcode` may be stated for each origin. The count finds it for each game |
| Two names for one function | Pages give a short name beside the long one (GECK, for example "AuxiliaryVariableGetFloat") | `alias`, as today. R4 makes it a list |
| A second function with "Alt" or "Ex" in its name | It has its own page and its own parameters (REG) | Its own row. The bodies may share code |
| One name in two plugins | Seen once in the registers: `HasEffectShader`, in xNVSE and in JIP LN. `Catalogue::problems()` would name it | One row for a name. The origin is the plugin whose page states it |
| The version that added a function | The pages name it, from 4 up to 6.4.9 for xNVSE ([rebuild file](../../specs/rebuilds/xnvse.md)) | `since`, for each origin. We answer with one version for each plugin, so every row with a body is there |
| Behaviour that changed between versions | The spec files `jip-versions-*` and `jip-version-changes` list it | The newest documented behaviour is built. No setting for the older |
| An answer that differs between the games | `GetWeaponType` has one more value in New Vegas; `MenuMode` knows ten more menus; five names of statistics exist only in Fallout 3; some names of values differ (F3, C8 to C14) | One row. The body asks the rules of the game that is played ([two-games.md](two-games.md)) |
| More than 255 plugins, and ids wider than 32 bits | The documented interface assumes neither ([rebuild file](../../specs/rebuilds/xnvse.md), notes) | [ADR 0049](../adr/0049-no-fixed-limit-on-plugins-and-mods.md). The questions stay open in `xnvse-identity-and-load-order` |
| Keys | Numbers of keys are scan codes of DirectX on every system ([ADR 0050](../adr/0050-plugin-dlls-in-a-sandboxed-host.md)) | The capability `input` translates |

## When a function is missing

Three things can be missing, and the table tells them apart: there is **no row** (nobody wrote the
function down), a **row without an opcode** (no compiled script can name it), or a **row without a
body**.

| Who | What they get | Where |
| --- | --- | --- |
| The script | The block stops at that statement for this run. What it did before stays done, and it runs again at its next turn. Other scripts go on. This is built (`Ran::stop`); A1 asks whether it stays | `nvsim-script`, `today` |
| The player, before the start | For each mod: how many of the functions it calls are missing, and their names. One line when nothing is missing. Never a window in the game | Raul's check, with the count (R2, R10) |
| The player, while playing | Nothing on the screen. A record at the first, the tenth and the hundredth time, with the mod, the script, the function and its origin | The interpreter names the function so `today`; the mod, the origin and the way into the run log of a game are R10 |
| The author of a mod | `raul compat static <mod>`: every function the mod calls, with its state and its public page. In the console of the game, the same list for the running game | R2, R10 |
| A mod that asks first | The version of the extender or plugin, as [ADR 0048](../adr/0048-third-party-code.md) point 5 says (A2). A question about one function is answered truly for that row | R9 |

**How somebody adds a function.** There are two ways.

1. **In this repository**: a row from the public page of the function, a body in the crate of its
   domain, a test with a made-up script, and the word `built`. The skill `add-script-function` has the
   steps, and [extension-points.md](../extension-points.md) the rules. The page of a missing function in
   Raul links there.
2. **As a new mod** (A8): a code mod offers the body for a row that has none. A script then calls it as
   if we had built it. This serves functions of values and functions that read. It cannot serve a
   function that writes and returns a value at once (D23).

## DLL plugins

A plugin DLL uses the interface of the extender (A), patches the program (B), or reads the memory of the
program (C) ([ADR 0050](../adr/0050-plugin-dlls-in-a-sandboxed-host.md)). What a named DLL does is a
`[hypothesis]` from its public description until the count of the ADR has run on the owner's machine.
No DLL is read to find out how it works.

| Class | What the DLL does | Examples | Our answer |
| --- | --- | --- | --- |
| **Replaced by rows** | It adds functions and events for scripts. Most also do B or C inside, which is why they are rebuilt and not hosted | JIP LN, JohnnyGuitar, ShowOff, SUP, AnhNVSE, ITR, the plugins of the Mod Configuration Menu, of TTW and of kNVSE | Rows of ours. The DLL is not loaded, and a row of ours always wins (ADR 0050, point 3). What such a DLL changes beside its functions is a rule of ours, one at a time (P40 is one) |
| **May run in the host** | Only A: it adds commands through the interface, and nobody rebuilt it | Not known before the count. Likely the small plugins of the tail | The host, off until a Profile names the DLL. Refused in a session at first (D33) |
| **Never, and not needed** | It repairs a limit or a fault of the original program | NVTF, Mod Limit Fix, the 4GB Patcher, zlib Updated, Combat Lag Fix, VATS Lag Fix, ActorCause Save Bloat Fix, the crash logger, Engine Optimizations | Raul says "not needed here". A fault that this engine could share becomes a test |
| **Never, a counterpart of ours** | It changes how the game draws, shows menus, or plays | Vanilla Plus Terrain, Shader Loader, Depth Resolve, MoonlightNVSE, yUI, Modern Minimap, Improved Console, lStewieAl's Tweaks | A setting or a feature of ours, named by Raul. The table is in [existing-mods.md](existing-mods.md) |

Three limits of the host that the ADR does not spell out:

- **A DLL that talks to another DLL.** Plugins send each other messages through the interface. When the
  other one is rows of ours, the bridge has to answer in its place. Which messages exist is on no page
  that was read: wanted.
- **A DLL whose commands scripts call every frame** crosses a process for each call. The verdict has to
  say so.
- **The interface itself has no saved documentation page.** The headers of the extender are code and are
  not a source ([rebuild file](../../specs/rebuilds/xnvse.md)). Until a page is found, the host cannot be
  specified.

## Packages

Each fits one builder and one pull request. "Lines" is a guess of added lines. Tests use made-up plugins
and scripts from the testkits; none needs the game.

| # | Goal | Crates and paths | Needs first | Lines | Afterwards | Test without the game |
| --- | --- | --- | --- | ---: | --- | --- |
| R1 | **The whole list** (#625, part 1): every documented name with its origin, family, page and state. Registers for the twelve smaller plugins and for the events. The join into fourteen families as data | `specs/script/`, `crates/nvdata-script/` (a folder of names, a second written page) | #575 | 4,000, mostly data | Anybody looks up a function and sees whether it works. The progress page has a bar for each extender | Every name once; every name with a page; a row always has a name in the list |
| R2 | **The count** (#625, part 3, and the request `xnvse-function-opcodes` as a program): calls for each function over an Instance, from the four places | `crates/nvdata-script/` (pairing of text and bytes, no input or output), `crates/nvdev-systest/`, `docs/features/game-data-lane.md` | R1; #582 | 2,500 | The owner knows which family is next, and how many scripts keep a text that fits their bytes | A made-up plugin that calls three functions, one without a body. A script whose text does not fit its bytes is counted as such and pairs nothing |
| R3 | **Opcodes in the rows**, from the result of R2 over our lists, with `opcode_source = "observation:…"` | `crates/nvdata-script/catalogue/`, `specs/observations/` | R2 run by the owner | 1,500, data | Compiled scripts of real mods reach the bodies that exist | No opcode twice; every opcode inside the range of its origin |
| R4 | **A row can say more**: lists, maps, text variables, an expression as a parameter, a function as a value, the values of a format text; several origins, `since`, several aliases | `crates/nvdata-script/` | none | 2,500 | The rows of families 1 and 2 can be written | Group files with each new word; a wrong one names its line; fuzz seeds |
| R5 | **The compiler, plain language**: script text to the same `Program` that the decoder gives | `crates/nvdata-script-compile/` (new) | a ledger entry if it is a port | 5,000 | The console, and the base for R6 | Made-up scripts: compiled, then decoded text is equal; each error names its line |
| R6 | **The compiler, extended language**: expressions, loops, lists and texts, user functions, functions written in place | the same crate | R4, R5 | 5,000 | Text files of mods can be read (K6); A4 can be tried | One made-up script for each claim of the language specs |
| R7 | **Lists and texts as values of the simulation**: owned by a mod, saved in a section (D35), in the hash, cleaned up; the bodies of family 1 | `crates/nvsim-script/`, the domain crate that owns the store | R4 | 6,000; split after the store if larger | A script keeps a list over a save | Each function against the examples of its spec; save, load, equal; two runs give the same hash |
| R8 | **User functions, `Call`, events and timers**: handlers in the simulation, fed from the event log (D17); waiting counted in ticks | `crates/nvsim-script/`, `crates/nvsim-core/` | R6 or the bytes (A4), R7 | 5,000 | A mod hears that something happened | A made-up handler for each event that a domain sends today; a timer over a save |
| R9 | **Who is there**: the version questions of both extenders, plugins by name, places in the load order beyond 255, the settings files | `crates/nvdata-script/`, `engine/crates/nvengine-extenders/` | R3; A2 | 3,000 | A mod that asks first goes on | A made-up load order of 300 plugins; each question against its spec |
| R10 | **A missing function from end to end**: the record with mod and origin, the list in Raul's check and in the console, the page that says how to add one | `crates/nvsim-script/`, `crates/nvmod-doctor/`, `docs/features/` | R2 | 2,000 | A player reads before the start what a mod lacks | A made-up mod with one missing function: one line in Raul, three records for a hundred calls |
| R11 | **Mod data in the save**: the values on forms of family 4, on the store that code mods use | `crates/nvsim-moddata/`, rows | R4 | 2,500 | Old and new mods share values | Set, save, load, read; a removed mod's values sleep (D30) |
| R12 | **Settings menus of mods**: the commands of the menu plugin and its INI storage, shown as pages of ours | `crates/nvsim-menu/`, `engine/crates/nvengine-ui/` | R8, R9; M15 | 4,000 | The settings of old mods are in the pause menu | A made-up mod with each kind of option; values in its file |
| R13 | **Fallout 3**: origins and differing answers from `specs/fallout3/`; the version questions of FOSE | rows, the bodies that differ | R4, R9 | 2,000 | A mod of Fallout 3 gets the answers of its game | Each of C8 to C14 with both games |
| R14 | **A family**, in the counted order, one ticket each: rows, bodies, tests. A family above 6,000 lines is cut at its page families | the crate of its domain | R3; its capability | up to 6,000 | The mods that wait for it | One made-up script for each function |

**Order.** R1, then R2 and R4 beside each other, then R3: after these four a real script reaches a body
for the first time. Then R10, so that every later step can be read off in Raul. Then R5, R6, R7, R8 and
R9: after these a mod of the extended language runs. R11 to R13 follow in any order, and R14 goes on
beside all of them. The count of the DLLs (ADR 0050, "settled by the spike") is the owner's to run and
needs no code of ours.

## Choices for the owner

The owner answered A1 to A8 on 2026-12-26, each as recommended. They are P54 to P61 of the
[README](README.md#decisions-about-old-and-new-mods). Only A9 is still open.

| # | Question | Decision (A9: recommended) | What speaks against it | Change later |
| --- | --- | --- | --- | --- |
| A1 | What a script gets from a function without a body | **The block stops for this run**, as built. A value that nobody knows is not used, so a script cannot take, give or set by a wrong number, and the save stays right | A mod shows nothing because of one small function. What stands before the missing call is done again at every run, so a counter there goes on counting: R10 names such a script first. The catalogue row `missing_function` wants "going on inside the script" | Easy in code, one place. But a save keeps what scripts wrote meanwhile |
| A2 | From when an extender or plugin says that it is there | From its first body, with the version of the documentation it was built from. Raul says what is missing | A mod believes more than is true and takes no way round. The other answer, "there only when everything this Profile calls is built", makes many mods refuse to work | Easy: one value for each plugin |
| A3 | Whether a player can give us their count | Yes, as a file that the player writes and attaches by hand: names and numbers. Nothing is ever sent by itself | Fewer counts than with sending | Easy |
| A4 | How a script of the extended language runs | **From its text**, compiled by us, when the plugin holds a text that fits; plain scripts from their bytes. Decide for good when R2 has counted how many scripts keep such a text | Two ways into one interpreter. A plugin without text waits until somebody has observed the compiled form. Our compiler must decide every edge as the original does | Middle: both give the same `Program` |
| A5 | When the host for DLLs is built | After the rows that our lists need, and after the count of the ADR | A plugin that nobody rebuilt stays unusable longer | Easy: it is an order |
| A6 | Values that an extender keeps beside a save of the original | Not read at first. Ours are in a section of our save. The layout of that file is on no page | A save of the original loses the lists and texts of its mods | Easy to add |
| A7 | Bashed and merged patches | Used as they are. Later Raul builds one of ours from the tags that the sorting list holds. The engine itself never merges records | Players on Linux and macOS have no easy builder until then | Easy |
| A8 | Whether a code mod may give the body for a row that has none | Yes, marked as a stand-in, and ours wins when it comes | Two behaviours for one name. A mod list then depends on a stand-in. What a stand-in writes is there in the next tick (D23), so a script that reads it back in the same run sees the old value: `check` says so for each row that writes | Middle: mods would rely on it |
| A9 | The functions of the plugin of TTW | The owner asks its makers for the list of commands as a public page. All four lists need it | It depends on others | None needed |

A1 changes a catalogue row, and A8 widens D10; both are here for that reason.

## Wanted pages

| Page | For |
| --- | --- |
| GECK wiki: the category pages of the functions of the game, of console commands and of game settings | The number of functions of the game; R1 |
| A page like the one of FOSE that states the opcodes of the functions of NVSE. Its old site has a certificate that is not its own, so it was not read | R3 |
| The plugin interface of xNVSE as documentation, not as headers | The host |
| The command list of the plugin of TTW | K12, A9 |
| The page of UIO | Package E4 of [existing-mods.md](existing-mods.md) |
| The pages of KEYWORDS, ITEM, ySI and the B42 mods | K9 |
| The pages of the large overhauls of Fallout 3 and of New Vegas | Which functions they call, before a count |
| Wrye Bash: the sections on tags and on the patchers (the rest of WB), and the page of its version for these games | A7 |
| A page that states the compiled form of the expressions of xNVSE, and one that states the layout of its save file | A4, A6. Without a page: an observation request each |

For observation: what the original does with a call whose plugin is not installed (A1), and whether one
function has the same opcode in FOSE and NVSE.
