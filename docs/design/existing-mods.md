# Existing mods: graphics, HUD and menus

Status: draft for the owner's review, 2026-12-26. The decisions D1 to D42, S1 to S11 and P1 to P39
hold here. P40 to P46 are provisional and stand in the [README](README.md#decisions) too. A type or a crate marked `today` exists in the code; every
other name is a proposal.

The owner asked on 2026-12-26 that the graphics mods and HUD mods that already exist work, the
all-in-one packs among them. [PLAN.md](../PLAN.md) section 18 promises that no mod list has to
change. This page says what each kind of mod needs from the engine, what of it is there, and what
has to be built, in which order. How the engine draws the files of a game is in
[original-places.md](original-places.md), and how it shows menu files in
[menus-like-the-original.md](menus-like-the-original.md). What is planned there is only named here.

## The rules

1. **A mod is used as it was downloaded.** Nobody has to change, unpack or convert it for this
   engine. A step that the mod asks for in the original game is not needed here when the engine can do
   without it.
2. **The file that wins is used**, for a texture, a model, a menu and a font alike, and one crate
   decides it (`nvdata-vfs`, `today`).
3. **What a file asks for and the engine does not do is named**, once, with the mod. A pack is never
   refused because of one file.
4. **A program inside a mod is not run in the engine** ([ADR 0042](../adr/0042-no-windows-plugin-loading-in-the-engine.md)).
   Its functions become rows of our table (D2), its effects become settings (D40), and what is left
   goes to the sandboxed host or to the original game
   ([ADR 0050](../adr/0050-plugin-dlls-in-a-sandboxed-host.md)).
5. **The menus of the game are the default, out of the file that wins** (P22, changed on 2026-12-27). So a mod that
   replaces a menu file or adds to it counts by itself. Our own menu is there where no file can be used. As long as
   the display is ours, what only adds pieces to it is drawn over ours (P41). With the setting `mods` a menu comes
   out of a file only when a mod has a part in it, and with `ours` every menu that the game has is ours, and only a
   menu that a mod adds comes out of its file.
6. **The original look comes first.** What a mod or this engine adds to it is an addition that can be
   switched off.
7. **Nothing of a mod is in this repository**: no file, no picture, no list of its files. Tests use
   made-up packs. Nobody reads the code of a mod to build its counterpart.

## How the claims are marked

A mark behind a tag names the page. `[documented]` means that the page itself was read. The site that
hosts most mods refuses automated readers, so nobody opened it
([source-archive.md](../source-archive.md)). What is known of it only from the results of a web search
has the mark LIST and is a `[hypothesis]` until its page is saved.

| Mark | Page |
| --- | --- |
| VNV | [Viva New Vegas](https://vivanewvegas.moddinglinked.com/), the pages on bug fixes, HUD, visuals, gameplay and utilities |
| WSG | [Wasteland Survival Guide](https://wastelandsurvivalguide.github.io/docs/intro), for Tale of Two Wastelands (TTW) |
| TBT | [The Best of Times](https://thebestoftimes.moddinglinked.com/fo3.html), for Fallout 3 and TTW |
| PERF | [Modding Linked, performance guide](https://performance.moddinglinked.com/falloutnv.html) |
| NVR | [The wiki of New Vegas Reloaded](https://dlpnd.github.io/nvr-wiki/docs/intro) |
| GECK | The GECK wiki, from the saved pages |
| LIST | Results of a web search on 2026-12-26. Dates and counts are rough |

`NV 95649` stands for `https://www.nexusmods.com/newvegas/mods/95649`, and `F3 12056` for
`https://www.nexusmods.com/fallout3/mods/12056`.

## What "AIO" stands for

"AIO" means "all in one": one download with many mods or parts in it. No mod with only that name was
found. These are the ones that people can mean:

| Pack | What is in it | How it works | Tag |
| --- | --- | --- | --- |
| **SALVO 2** (NV 95649) | New textures for nearly everything, for New Vegas and TTW, with its own installer. Calls itself all in one. Updated 2026-02-03, 54,800 downloads | Textures and models in archives | `[hypothesis]` LIST; WSG names it as the large guide for looks `[documented]` |
| **SALVO** (NV 89044) | The older one, replaced by SALVO 2 | The same | `[hypothesis]` LIST |
| **NMC's Texture Pack** (NV 43135, F3 12056) | The best known older pack: land, roads, buildings, in three sizes. No sky, water, people or weapons. NV updated 2020-11-18, F3 2020-05-06 | Loose textures | `[hypothesis]` LIST |
| **Charge's HD Texture Packs** (NV 66368) | "All in one" is in its name; in two and four times the size | Textures | `[hypothesis]` LIST |
| **Poco Bueno Texture Pack** (NV 42028) | All textures of one maker in one installer | Loose textures | `[hypothesis]` LIST |
| Pack for the game and its DLC (NV 86557) | Textures of 2K, made to go with Viva New Vegas | Textures | `[hypothesis]` LIST |
| Main Menu Redone, TTW, AIO (NV 76352) | The picture of the first screen; "AIO" is the name of the file | One picture in several sizes | `[documented]` WSG |
| **JAM, Just Assorted Mods** (NV 66666) | Interface: crosshair, hit marker, hit direction, objectives, loot menu, weapon wheel, and sprint and slow motion. Updated 2024-06-07 | Plugin, scripts, extender functions, pieces of menu files | `[documented]` VNV, WSG; date LIST |
| **One HUD, oHUD** (NV 44757) | Interface: three older HUD mods in one | The same | `[hypothesis]` LIST |
| Unified HUD Project | Interface: joins the menu files of older HUD mods; UIO does that now | Menu files | `[hypothesis]` LIST |
| Weapons and animations | TheZomX Weapons All In One (NV 88335) and others. No graphics pack in the sense of this page | Plugin, models | `[hypothesis]` LIST |

So for graphics the word most likely means the large texture packs: SALVO 2, Charge's, Poco Bueno and
NMC's. For the HUD it means JAM or oHUD. Q1 asks the owner. The packages below cover both.

## The ways in which a mod works

"By design" means that nothing about it is special. "Needs" names the package of this page (E), or the
group or ticket that has it already.

| # | Way | Example | In this engine | What is missing |
| --- | --- | --- | --- | --- |
| W1 | Loose files that replace others | NMC's, NVMIM | By design: `nvdata-vfs`, `nvengine-assets`, `today` | The picture shows the colours only. Directions, gloss, glow and surroundings are read and not drawn (second half of #556). Some kinds of texture: E2. Large packs in memory: E3 |
| W2 | Files in archives | SALVO 2 | Read, `today` (`nvdata-bsa`) | The archive that loads first wins `[documented]` GECK, and those of the game load first. A pack turns that round with an empty file `<archive>.override` beside its archive, which JIP LN reads `[documented]` GECK, page "BSA Files". Our general rule does not know that file: E1 |
| W3 | Records in a plugin: weathers, light of rooms, image spaces, grass, texture sets | Nevada Skies, Atmospheric Lighting Tweaks | By design: the record that wins is the form | What the records mean on the screen: V1 to V4, V6, V9 |
| W4 | A whole new set of menu files | Vanilla UI Plus, DarNified UI, MTUI | The files are read `today`; drawing them is #555 | Which tile is which part of a menu (`menu-bound-traits`), the menus one by one (M9 to M14) |
| W5 | Pieces that are added to menu files of others | JAM, oHUD, everything on UIO | Built for the menus that are drawn out of files; row `mod_menus` | Extra operators: E4. How they stand beside our display: E5 |
| W6 | Fonts and their lines in the settings files | Vanilla Fonts Revisited, Vanilla UI Plus | Planned as M5 | Nobody published the layout of a font file (`menu-font-file-layout`). The numbers of fonts beyond eight: E6 |
| W7 | Scripts with functions of an extender | JAM, MCM | Rows of the function table, D2 and [ADR 0012](../adr/0012-extender-interfaces-are-implemented-natively.md) | Most rows have no body. For menus: E6 |
| W8 | Text files that an extender runs as scripts | aWRP, B42 Weapon Inertia | A spec exists ([jip-script-runner](../../specs/script/jip-script-runner.md)) | Everything else: E7 |
| W9 | Folders of animations for one weapon or person | New Vegas Animation Overhaul | A spec exists ([animation-folders](../../specs/knvse/animation-folders.md)); all rows missing | E8 |
| W10 | A DLL of the extender that only adds functions | JohnnyGuitar | Rows of ours. For what nobody built: the sandboxed host | The host does not exist (`modding/dll_host.toml`) |
| W11 | A DLL of the extender that changes how the game draws or shows menus | Vanilla Plus Terrain, yUI, ELMO | **Never as it is**: it changes a program that is not there | A counterpart of ours, and a word of Raul: E9, E10 |
| W12 | Shader files | Parallax Shaders, Vanilla Plus Tonemapper | **Never**: the shader files of the game are not read (D40) | As W11 |
| W13 | A DLL in front of the graphics driver | ENB, ReShade, DXVK | **Never**: this engine has no Direct3D 9 | As W11 |
| W14 | A changed game program | 4GB Patcher | **Not needed**: the engine is a 64-bit program of its own | A word of Raul: E9 |

**How UIO joins.** Each mod leaves a small text file in one folder. A line of it names a piece and the
menu into which it goes, perhaps with a tile of that menu, and the line under it says when: always, or
when a file, a plugin or another menu mod is there `[observed]` C69 and C70 of
[menu-files](../../specs/menus/menu-files.md). At the start of the game UIO puts all pieces into their
menus and takes out what is not there or is there twice `[hypothesis]` LIST; which of two pieces counts
and at which end they go in is C71. It also adds operators that the game does not have `[hypothesis]` LIST,
until its page is saved; none was found in the lists that were read. The wiki tells makers of mods to
leave menu files out of archives `[documented]` GECK, so most of these files are probably loose
`[hypothesis]`.

**Built since #729**: the engine reads these text files itself and joins the pieces, see
[the feature page](../features/hud-and-menu-mods.md). Missing are what scripts do to a menu (E6) and the
pages of the configuration menu (M15).

## The mods that people use

By group. The column "Way" uses the numbers of the table above. "Not known" means that no page that was
read gives a date or a count.

### Textures and models

| Mod | Last update, users | Way | Tag |
| --- | --- | --- | --- |
| The packs of the table on "AIO" | there | W1, W2 | there |
| New Vegas Mesh Improvement Mod (NV 74295), skinned mesh improvement mod (NV 82042), MAC-TEN (NV 83815), ITEM (NV 85622) | not known | W1: repaired models | `[documented]` VNV |
| Weapon Textures from Heaven (NV 69837) | not known | W1 | `[documented]` WSG |
| aWRP (NV 82558): new textures for weapons by scripts that put other models in | not known | W1, W8 | `[documented]` WSG |
| Caffeine NVR (NV 92111): textures and models for the physically based light of New Vegas Reloaded | not known | W1, needs W13 for its look | `[hypothesis]` LIST |
| Base Object Swapper (NV 83934): exchanges placed things by text files | not known | W10 with data files | `[hypothesis]` LIST |

### Weather, light and sky

| Mod | Last update, users | Way | Tag |
| --- | --- | --- | --- |
| Nevada Skies (NV 35998) | 2021-06; 4.9 million downloads by one listing | W3, W7, with MCM | `[hypothesis]` LIST |
| Desert Natural Weathers, TTW (NV 75437) | not known | W1, W3 | `[documented]` WSG |
| Sunshine On My Shoulders (NV 96215) | about 1,200 endorsements | W3, W7, with its own settings file | `[documented]` VNV; count LIST |
| Atmospheric Lighting Tweaks (NV 79378) | not known | W3: image spaces and light templates | `[documented]` VNV, WSG |
| True Weathers (F3 26122) | not known | W3 | `[documented]` TBT |
| Cloud Upgrade (NV 79612), MoonlightNVSE (NV 77683), Vanilla Plus Tonemapper (NV 91500), Vanilla Plus Particles (NV 94073) | not known | W11, W12 | `[documented]` VNV |
| 3D Rain (NV 79652) | not known | W1: another model of rain | `[documented]` VNV |

### Grass, trees and far land

| Mod | Last update, users | Way | Tag |
| --- | --- | --- | --- |
| Wasteland Flora and Terrain Overhaul (NV 39856) | 2026-10-23; about 72,700 endorsements | W1, W3 | `[hypothesis]` LIST |
| Simply Upscaled Grass (NV 79716) | not known | W1 | `[documented]` WSG |
| Models and textures for far land: Much Needed LOD (NV 64805), TTW Fallout 3 LOD (NV 90327) and others, with what a tool makes from them | not known | W1; Raul's own tool makes far land too | `[documented]` WSG |
| Noise pictures for far land (NV 92875) | not known | W1 | `[documented]` VNV |
| LOD Fixes and Improvements (NV 84171) | not known | W11 | `[documented]` VNV |

### Bodies, faces and animations

| Mod | Last update, users | Way | Tag |
| --- | --- | --- | --- |
| Type 4 body (NV 66903) | not known | W1 | `[documented]` WSG |
| Simple Character Expansions (NV 87763); Two Wastelands Redesigned (NV 73667), which WSG names instead of the older Fallout Character Overhaul | not known | W1, W3 | `[documented]` VNV, WSG |
| NV Compatibility Skeleton (NV 68776): the bones that several mods add, in one skeleton | not known | W1 | `[documented]` VNV |
| New Vegas Animation Overhaul, Guns (NV 86354) and Melee (NV 88830); Enhanced Locomotion (NV 88446); Anniversary Anim Pack (NV 70158) | not known | W1, W9 | use `[documented]` WSG; way `[hypothesis]` LIST |
| B42 Weapon Inertia (NV 64335), B42 Optics (NV 81641) | not known | W1, W7, W8 | `[documented]` VNV for what they do |

### HUD and menus

| Mod | Last update, users | Way | Tag |
| --- | --- | --- | --- |
| **Vanilla UI Plus**, New Vegas and Fallout 3, 9.48 ([page](https://www.moddb.com/mods/vanilla-ui-plus)) | 2023-03-26; about 1.2 million downloads | W4, W6 | use `[documented]` VNV, WSG, TBT; numbers LIST |
| DarNified UI; today the unofficial one (NV 93955) | 2026-09-23; 435 endorsements | W4, W6. Not together with Vanilla UI Plus | `[hypothesis]` LIST |
| MTUI | 2010; about 5 million downloads | W4 | `[hypothesis]` LIST |
| Clean Vanilla HUD (NV 70001) | not known | W1: pictures only, with patches for the two above | `[documented]` VNV, WSG |
| Vanilla Fonts Revisited (NV 85136) | not known | W6 | `[documented]` WSG |
| **UIO** (NV 57174, F3 20867): joins the pieces of all HUD mods | 2021-08; F3 2014-12 | W11 for joining, W5 for the mods on it | use `[documented]` VNV; dates LIST |
| **MCM** (NV 42507) and MCM Extender (NV 93642): settings of mods | not known | W5, W7, W11 | `[documented]` VNV, [our spec](../../specs/mcm/menu-protocol.md) |
| **JAM**, oHUD | above | W5, W7 | above |
| MAPMO (NV 74365): first screen and pause | not known | W4 or W5, W7 | use `[documented]` WSG; way `[hypothesis]` |
| ELMO (NV 94708): messages; yUI (NV 74357) and ySI (NV 74358): lists with icons; Modern Minimap (NV 90574); UI Improvements (NV 96240) | not known | W11 with W5 | use `[documented]` WSG, VNV; way `[hypothesis]` |

Fallout 3 has fewer of these: Vanilla UI Plus, UIO, a loot menu (F3 24347) and Visual Objectives
(F3 25322) `[hypothesis]` LIST. In TTW the engine is New Vegas, so a mod of Fallout 3 with a plugin,
models or animations does not fit unless somebody converted it `[documented]` WSG. Raul will say so
when a mod is of the other game (#560).

## Mods that change the original program

None of these can work as it is. Raul says so without blame, with what the player has instead. The
sentence begins with the name of the mod and ends with where the setting is. The last column is what Raul
says once the counterpart is there. "Built in" is said only when the row of the catalogue is done; until then
Raul says that it is planned.

| Mod | What the player gets from it | Our counterpart | What Raul says |
| --- | --- | --- | --- |
| **ENB** (`d3d9.dll`, `enbseries.ini` beside the game) `[hypothesis]` LIST | Shading in corners, glow, depth of field, other colours | The effects of the engine as settings (E10) | Works only with the original game. This engine has its own effects. Start this Profile with the original game to see it |
| **New Vegas Reloaded**, an extender plugin | Shadows, shading in corners, glow, fog with light in it, physically based light, height on surfaces, wet ground, water, smoother edges `[documented]` NVR | Light, fog and water of V1 to V6; shadows are planned in the catalogue (`rendering/shadows.toml`); E10 and E11 for the rest | The same. The textures that came with it are used |
| **ReShade** | Filters over the finished picture | E10 | The same |
| **DXVK** (NV 79299) | Speed and fewer faults on newer cards `[hypothesis]` LIST | Not needed: the engine speaks to the modern interface itself | Not needed here, and it does no harm |
| **Shader Loader** (NV 87814) with loose shaders `[documented]` VNV | The way in for the next rows | None | Not needed. Names the mods whose shaders are not used |
| Parallax Shaders for ground and things (NV 92708, NV 89445) `[hypothesis]` LIST | Stones and bricks with depth | E11 | The height maps are used when the addition is on |
| Vanilla Plus Terrain (NV 92519) | Gloss on the ground, fog by the pixel, 24 lamps on the ground where the game has 3 `[documented]` VNV | V1: all three, without a limit of that kind | Built in |
| Vanilla Plus Tonemapper, High Resolution Bloom (NV 77933) | Bright spots do not turn white; finer glow `[documented]` WSG | V4, in the size of the screen; the tones as a setting (E10) | Built in, or a setting |
| MoonlightNVSE, Cloud Upgrade | The moon gives the light; clouds that move `[documented]` VNV, WSG | The real sky and V3. A sky with one picture all around needs a test (O4) | Built in |
| Vanilla Plus Particles, High Resolution Water Fog (NV 78400) | Smoke without a hard edge at a wall; edges of water without steps `[documented]` VNV | V8b, V6 | Built in |
| External Emittance Fix (NV 80443), Alpha Rendering Tweaks (NV 80316), Viewmodel Shading Fix (NV 84781) | Faults of the original are gone `[documented]` VNV | A fault that is not built needs no repair. Each is a test | Not needed |
| **UIO** and the program part of **MCM** and MCM Extender | Pieces of several mods in one menu; pages of settings | E4 and M15 | Built in |
| yUI, ELMO, Modern Minimap, UI Improvements | Icons, sorting, messages with settings, a map in the corner | Our own menus and display (#594, M9, M10) have sorting, icons and messages as they are built | Does not work here. Names what our menus have of it |
| kNVSE | Animations for single weapons and persons | E8 | Built in |
| 4GB Patcher (NV 62552), Mod Limit Fix, NVTF, NVAC | Memory, more plugins, smooth time, fewer crashes `[documented]` VNV, PERF | The engine has no such limit ([ADR 0049](../adr/0049-no-fixed-limit-on-plugins-and-mods.md)) | Not needed here |
| lStewieAl's Tweaks (NV 66347) | Many small rules, each with a switch | Options of ours, one by one ([tweaks](../../specs/rebuilds/tweaks.md)) | Which of the switches that are on have a counterpart |

## Files inside such packs

What our readers do with them `today`. The last column is the package, or none.

| Kind of file | Reader | Read? | Missing |
| --- | --- | --- | --- |
| Textures DXT1, DXT3, DXT5, and plain ones of 16, 24 and 32 bits | `nvdata-dds` | Yes, with all levels | none |
| Two-channel textures (ATI2, BC5) | `nvdata-dds` | Yes. They have no gloss and no third number of the direction | The shader must work the third one out: E2 |
| BC7 in the newer header | `nvdata-dds` | The largest level only, so it flickers in the distance | All levels: E2 |
| Other kinds in the newer header, one-channel ones (BC4), signed ones, those with grey or alpha alone | `nvdata-dds` | Refused, and named | E2 |
| Sides up to 16,384 pixels, one file up to 512 MiB | `nvdata-dds`, `nvengine-assets` | Yes | What does not fit in the card: E3 |
| Sides that are no multiple of four | `nvengine-assets` | Yes, unpacked, so they take four to eight times the memory | E3 |
| Six sides for the surroundings | `nvengine-assets` | Yes with the older header | The newer one: E2 |
| Directions with the gloss in the alpha | `nvdata-nif`, `nvengine-assets` | In the material of a part | Drawing: #556 |
| Glow, height, surroundings, their mask, skin, hair | `nvdata-nif`, `nvengine-assets` | In the material of a part | Drawing: #556; height: E11 |
| Height in the alpha of the colours of the ground, for Parallax Shaders `[hypothesis]` LIST | `nvdata-dds` | The number is read and means nothing yet | E11 |
| Metal and roughness for New Vegas Reloaded. Its wiki does not say in which file they are `[documented]` NVR | none | No | E11, after O3 |
| Textures that slide, turn or change with the time | `nvdata-nif` | In the material of a part | Drawing: #556 |
| Textures that show a row of pictures | `nvdata-nif` | Left out, and named | V8a (#590) |
| Particles in models | `nvdata-nif` | Left out, and named | V8a (#590), V8b |
| Models with cut-out shapes, strips and segments | `nvdata-nif` | Yes | none |
| More bones in a skeleton | `nvdata-nif`, `nvengine-assets` | Yes, up to 1,024 | none |
| Marks in animations that only kNVSE knows ([text-keys](../../specs/knvse/text-keys.md)) | `nvdata-nif` | Read as text, nobody acts on them | E8 |
| Pictures for menus, several in one file | `nvengine-ui-bevy` | With #555 | none |
| Operators in menu files that UIO adds `[hypothesis]` LIST | `nvdata-menu`, `nvsim-menu` | Read, and skipped when worked out | E4 |
| Menu files | `nvdata-menu` | Up to 2 MiB, 20,000 parts and 1,000 files in one | E12 counts whether a real mod is larger |
| Fonts | none | No | M5, E6 |
| Files of trees and faces | `nvdata-tree`, `nvdata-face` | In part | V13, #504 |
| Archives of the older or newer version (103, 105) | `nvdata-bsa` | Refused, and named | none: the original does not read them `[hypothesis]` |

## Our display and menus beside a HUD mod

The setting `ui.menu-files` has the values `game`, `mods` and `ours` (#555, #727). With `game`, the default since
2026-12-27, a menu comes out of the file that wins, that of the game or that of a mod. With `mods` it does so only
when a mod replaces that file or adds to it, and is ours else. Ticket #594 gave our own menus their modern look.

Both rules are right for a mod that brings a whole menu. They are not enough here. The rows 1 and 2 are about the
display for as long as it is ours, and about every menu with `mods`:

| # | Case | What goes wrong with the plain rule | What this page proposes |
| --- | --- | --- | --- |
| 1 | A mod adds one small thing to the display, such as a crosshair or a marker | The whole display turns into that of the game's file | **Added tiles over ours** (P41): the file is worked out, but only the tiles that mods added are drawn, over our display, at the places that the file gives them |
| 2 | An added thing moves or hides a part of the original, as oHUD does `[hypothesis]` LIST | Our part stays where it is, and the two overlap | The bindings carry back: when a mod hides or moves a bound tile, our part with the same meaning is hidden or moved. What is not bound is named |
| 3 | A mod needs its menu file and a function of the extender together | The file is shown and stays empty | The menu says which functions are missing. When a needed part has no value, ours is shown (P25) |
| 4 | A mod replaces the pictures only | Nothing changes, because ours has other pictures | It counts with `game`. Raul says so to a player who chose another value |
| 5 | A mod brings fonts, or lines for the settings file | A text in our letters is wider than the place in the file | A menu out of a file uses the fonts that the files name (P30). Ours keeps its own letters |
| 6 | Two mods replace the same menu file | One wins and the other is gone, which is so in the original too | Raul's view of conflicts shows it `today` |
| 7 | A script asks whether the fonts of DarNified UI are in use, to choose one. MCM has a trait for that `[documented]` [menu-protocol](../../specs/mcm/menu-protocol.md) | Our own display has other letters | The answer goes by the files, also when ours is shown, because the script speaks to the file |
| 8 | A controller, a screen reader, large letters, several players | A file knows nothing of them | The parts stay those of our menu, only their places come from the file (#555) |
| 9 | A menu of the mod itself, such as the loot menu of JAM | There is none of ours | It is always shown from its file, also with `ours`. Without it the mod would be broken |

How the display is built follows from this. It is not one picture but a list of parts with a name each:
health, action points, compass, ammunition, crosshair, target, messages, objectives, sneaking,
radiation, companions. Each can be ours, hidden, or that of a mod. M9 gets that list.

```mermaid
flowchart TD
  A[A menu is opened] --> B{ui.menu-files}
  B -- ours --> O[Our own menu]
  B -- game --> F[The file that wins]
  B -- mods --> C{What do mods bring?}
  C -- the whole file --> F
  C -- only added pieces --> P[Our own menu, with the added tiles over it, and without what they hide or at the place to which they move it]
  C -- nothing --> O
  F -- damaged, or a needed part is missing --> E{Is there one of ours?}
  E -- yes --> O
  E -- no --> N[No menu. Raul names the mod and the reason]
```

## Work packages

What other pages already plan is not repeated: the picture of surfaces is the second half of #556,
light, sky and water are V1 to V14, the menus are M4 to M15 with #555 and #594. Sizes: S is up to 500
lines, M up to 2,000, L more. Each package adds its rows to `catalogue/nvengine/` and its page or
section in `docs/features/`.

| # | Goal | Paths | Waits for | Size | How a test shows it |
| --- | --- | --- | --- | --- | --- |
| E1 | Archives of a pack win as their maker meant: the `.override` file turns the order round, except for the few models that the wiki names as read only from the archives of the settings file. The engine and Raul's view of conflicts use the same rule | `crates/nvdata-vfs/`; then `crates/nvmod-conflicts/` as its own change | none; P40 | S | Two made-up archives with one path, with and without the file, in both orders. The engine and the view name the same winner |
| E2 | Every kind of texture that a pack can hold: BC7 with all levels, BC4, the newer header for the older kinds, six sides in it, grey and alpha alone. The third number of a direction for two-channel ones. Spec, reader, converter | `specs/dds/`, `crates/nvdata-dds/`, `engine/crates/nvengine-assets/src/convert/` | #556 for the shader part | M | A made-up texture of each kind comes back with its levels and its colours. A bad one is refused with its kind. Fuzz seeds for each |
| E3 | Large packs stay within the memory of the card: a limit in the settings, smaller levels first, the largest only for what is near, and a line in the log when textures are held back | `engine/crates/nvengine-assets/`, `crates/nvdata-dds/` for single levels | #556; the row `platform.work.card_memory` asks for it | L | A made-up place with 4 GiB of textures under a limit of 1 GiB: the sum stays below it, near things are sharp, and nothing is loaded twice in a circle |
| E4 | Pieces of several mods in one menu: the list of pieces that mods leave in the folder of UIO, references to files that are not there, doubles, the extra operators. This is the first part of M15. Should the page of UIO stay closed, a list of pieces in a form of our own comes first, and the one of UIO is read later | `specs/menus/`, `crates/nvdata-menu/`, `crates/nvsim-menu/` | the page of UIO (below); #555 | M | Three made-up mods add to one menu in every order. One names a file that is missing, one is there twice. The result is the same menu, with one line for each fault |
| E5 | Added tiles over our own display, and the display as a list of parts that can be hidden or moved. Which part of ours stands for which tile of the original file is one table. It begins with what the public pages on the menu files name, and O5 adds to it | `engine/crates/nvengine-ui/`, `engine/crates/nvengine-ui-bevy/`, `docs/features/engine-menus.md` | #555, #594, E4, first part of M9; P41, P42 | L | A made-up mod adds a crosshair: our display stays, the crosshair is there, the original's is not. Another hides the compass: ours is gone. Pictures of both, in both looks |
| E6 | The functions that HUD mods call: put a file or a text into a menu, read and set traits, fonts by number up to 89. In the order of the count of E12 | `crates/nvdata-script/`, `engine/crates/nvengine-extenders/src/functions/` | E4; M5 for fonts; P28 | L | For each function a made-up script and the tiles after it. A missing one is named once with the mod |
| E7 | Text files that run as scripts at the start of the game, at loading and at saving | `crates/nvsim-script/` | rows of the functions they call | M | A made-up file for each event runs once at its time, in the order of the spec. A file that is too long or wrong costs only itself |
| E8 | Animations for single weapons and persons, also from archives, and which mod wins | `specs/knvse/`, `crates/nvsim-actors/`, `engine/crates/nvengine-actors/` | #504; the requests `knvse-override-folder-names` and `knvse-override-precedence` | L | A table of made-up folders: person, weapon and slot in, winning file out |
| E9 | Raul says of each mod how it stands with this engine: works, works in part, built in, not needed, only with the original game. It looks for DLLs of the graphics driver beside the game, for extender plugins, for shader files. The list of known plugins gets a column for this engine beside the one for nv-rs | `crates/nvmod-catalog/`, `crates/nvmod-doctor/`, `docs/features/doctor.md` | none; P43 | M | Made-up folders with files of those names and no content: each gives its verdict, an unknown one gives "not known", and nobody opens the network |
| E10 | The effects of the engine as presets that a mod or a player can bring, in place of those of ENB: glow, shading in corners, depth of field, tones, sharpness, light in fog. Off at first | `engine/crates/nvengine-render/`, `engine/crates/nvengine-settings/`, `catalogue/nvengine/rendering/` | V1, V4; P44 | L | A preset with a value outside its range is refused with its name. With all of them off the picture is the same to the last bit |
| E11 | Height on things and on the ground from the maps of mods, as an addition. Then, by the answer to Q2, metal and roughness | `specs/nif/surfaces.md`, `engine/crates/nvengine-render-wgpu/` | #556, V1; O2, O3; P45 | M | A made-up wall and a made-up ground, seen from the side: the shift against numbers worked out by hand. Without a map nothing changes |
| E12 | A count over a real list of mods: how many textures of which kind and size, which menu files are replaced or added to, which functions are called and lack a body. Numbers and names of functions only, on the owner's machine. The first half of `raul compat static` for looks and menus | `crates/nvdev-systest/`, `docs/features/game-data-lane.md` | #582; E4 for the pieces of menus | M | The same table from made-up mods, equal on every system. No text and no path of a mod is in it |

### The order

1. **At once**, because nothing holds them: E1, E9, and the reader part of E2.
2. **With the picture of surfaces** (#556): the rest of E2, then E3. After these the large packs look
   as their makers meant.
3. **With the menus** (#555, #594, M9): E4, E5, E6 with M5. After these JAM, oHUD and Vanilla UI Plus
   can be tried.
4. **Then** E7 and E8, for the lists of today.
5. **Last**, as additions: E10, E11.

E12 runs after each step and says which is next. No step counts as done before one real mod of its kind
was tried on the owner's machine.

## Provisional choices

The recommended answer is the choice until the owner says otherwise.

| # | Question | Recommended | Alternatives |
| --- | --- | --- | --- |
| P40 | Whether the `.override` file counts without JIP LN in the list | Yes, always. The maker put it there for that, and this engine stands in for JIP LN | Only when the plugin is installed |
| P41 | What a small addition to the display does while the display is ours | Our display stays, and the added tiles are drawn over it. A part of ours is hidden or moved when the mod hides or moves the tile that it is bound to | The whole display comes out of the file, as #555 does today |
| P42 | Whether the choice between ours and the files is one or one for each menu | One for all, and an exception for each menu behind it | One only |
| P43 | What happens at the start with a mod that cannot work | The game starts. Raul says it once for a Profile, before the first start, and lists it afterwards | Ask every time; refuse |
| P44 | Whether settings of an ENB preset are read | No. Its numbers belong to another program. We offer presets of our own | Read those with a clear meaning |
| P45 | Whether height is on when a mod brings the maps | On when a mod for it is installed, else off | Always off at first |
| P46 | Whether a menu mod may take away what our menu can do more, such as the controller | No: the missing part stands beside the file, as #555 does | The file is always shown alone |

## Questions only for the owner

- **Q1. Which "AIO" is meant?** Recommended: the texture packs, with SALVO 2 for New Vegas and TTW and
  NMC's for Fallout 3 as the two that must work first, and JAM with Vanilla UI Plus for the HUD.
- **Q2. How far does this engine go toward the look of New Vegas Reloaded?** Recommended: first the
  original look, then height (E11), and metal and roughness only when a pack says openly how its files
  are laid out.

## For observation

On the owner's machine, with the original game. Each becomes a request in `specs/observations/` when its
package starts.

| # | Question | Needed for |
| --- | --- | --- |
| O1 | Whether an `.override` file lets a pack win over an archive of the game itself, and not only over other mods. `archive-same-file-winner` asks for the plain order | E1 |
| O2 | Which of the textures of the ground has the height for Parallax Shaders | E11 |
| O3 | How packs for New Vegas Reloaded lay out roughness, by their own description | E11 |
| O4 | Whether a sky with one picture all around has more than the four layers of clouds that V3 draws | V3 |
| O5 | Which menu files, tiles and traits a real HUD mod touches, as counts and names of traits | E5, E12 |

## Pages to save

These sites refuse automated readers. A search result was all that could be used. The cells are those of
[source-archive.md](../source-archive.md#how-a-session-asks-for-a-page).

| Page | Address | Save into | Tabs or file | Needed for | Why |
| --- | --- | --- | --- | --- | --- |
| UIO - User Interface Organizer | `https://www.nexusmods.com/newvegas/mods/57174` | `nexusmods-com/` | description, documentation, changelog | E4 | How a mod names its piece, and the extra operators. Asked for by M15 too |
| JAM - Just Assorted Mods; One HUD | `https://www.nexusmods.com/newvegas/mods/66666`, `https://www.nexusmods.com/newvegas/mods/44757` | `nexusmods-com/` | description, changelog | E5, E6 | What they add to the display and what they require |
| SALVO 2; NMC's Texture Pack for both games | `https://www.nexusmods.com/newvegas/mods/95649`, `https://www.nexusmods.com/newvegas/mods/43135`, `https://www.nexusmods.com/fallout3/mods/12056` | `nexusmods-com/` | description, changelog | E1 to E3 | Archives or loose files, kinds and sizes of textures |
| Vanilla UI Plus | `https://www.moddb.com/mods/vanilla-ui-plus` | `moddb-com/` | description, the guide for installing | E5, E6 | Fonts, lines in the settings files |
| Parallax Shaders for things and for ground; Shader Loader; Vanilla Plus Terrain | `https://www.nexusmods.com/newvegas/mods/89445`, `https://www.nexusmods.com/newvegas/mods/92708`, `https://www.nexusmods.com/newvegas/mods/87814`, `https://www.nexusmods.com/newvegas/mods/92519` | `nexusmods-com/` | description | E9, E11 | Where the height is, and what a model must say |
| Caffeine NVR | `https://www.nexusmods.com/newvegas/mods/92111` | `nexusmods-com/` | description | E11 | How its files are laid out |
| Nevada Skies; Wasteland Flora and Terrain Overhaul | `https://www.nexusmods.com/newvegas/mods/35998`, `https://www.nexusmods.com/newvegas/mods/39856` | `nexusmods-com/` | description | V2, V9 | What they need of the extender |

## Sources

- Viva New Vegas, The Best of Times and the Wasteland Survival Guide, from the saved pages of
  2026-11-21. Read again on 2026-12-26: the pages of the first on HUD, visuals and far land, the
  essentials of the second, and the performance guide of Modding Linked.
- The wiki of New Vegas Reloaded, read 2026-12-26: introduction, installation, questions, and the
  shaders PBR, POM and Terrain.
- The GECK wiki, from the saved pages of 2026-11-21: BSA Files, DDS, GetTextureSetFlag, SetFontFile,
  InjectUIXML, AddTileFromTemplate, AttachUIXML, Packing Assets in BSA Tutorial.
- Results of a web search on 2026-12-26, for everything with the mark LIST.
- Our own code at `bc09d23a` and the branch of #555; the specs under `specs/dds/`, `specs/nif/`,
  `specs/menus/`, `specs/mcm/`, `specs/knvse/` and `specs/script/`.
- Not read: any file or code of a mod, of an extender or of another engine. Refused and not fetched:
  the pages of the mods themselves, ModDB, and the live GECK wiki.
