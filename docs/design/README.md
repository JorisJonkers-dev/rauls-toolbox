# Design

How the engine and the tools become pluggable, moddable and extensible, drawn as class and
interface diagrams before the code exists. The work is tracked by epic #113.

A page here describes the **target** shape: types, traits, contracts and the flows between
them. What exists today is described in [architecture.md](../architecture.md) and
[extension-points.md](../extension-points.md); a page here says where it departs from them. When
the owner confirms a page, the decisions on it that pass the test in
[adr/README.md](../adr/README.md) become ADRs, and the two older pages are brought in line.

## Pages

| Page | Holds |
| --- | --- |
| [engine-extension.md](engine-extension.md) | The one rule on state ownership; commands, events, projections and modifier hooks; the core types of the simulation; capability traits; co-op; the engine mirror; one tick |
| [code-mods.md](code-mods.md) | The manifest, calls, permissions, budgets, saved data and versions of code mods |
| [logging.md](logging.md) | The JSON run log: the record, filtering when writing, and the query language for reading |
| [data-and-identity.md](data-and-identity.md) | From plugin records to forms, every kind of id and where it is used, and saves |
| [co-op.md](co-op.md) | Ticks, hashes and repair, prediction, joining and leaving, and what players share |
| [engine-side.md](engine-side.md) | Bevy plugins, rendering, assets, input, menus, sound and settings |
| [raul-and-tools.md](raul-and-tools.md) | Jobs, fetching, engine adapters, mod sites, and tools described as data |
| [contracts.md](contracts.md) | The version rule for every contract, and one permission model for every guest |
| [first-playable.md](first-playable.md) | The way from the first picture to a stretch of game that somebody can play: moving and colliding, people, cells that come and go, starting a game, and the Tasks |
| [menus-like-the-original.md](menus-like-the-original.md) | Menus that look and work like those of New Vegas and Fallout 3: from the player's own menu files, and as modern menus of our own; loading screens, films, fonts and free pictures; the groups of work |
| [sign-in.md](sign-in.md) | Signing in to Steam or GOG: what a player does, what is kept, what goes wrong, and the choices for the owner |
| [existing-mods.md](existing-mods.md) | The mods for graphics, HUD and menus that people already use: by which means each works, what of that the engine does, what "AIO" means, how a HUD mod stands beside our own display, what Raul says of mods that cannot work, and the packages of work |
| [graphics.md](graphics.md) | Everything that makes the picture more beautiful than the original: two looks, Original and Beautiful, four steps of quality, every feature with its row, its cost, its setting and its package, and the order of the thirteen packages |
| [wind-and-plants.md](wind-and-plants.md) | Everything that moves in the wind, and plants with a shape made from the flat pictures of the player's files: one wind, what moves and how it is known, the settings, the costs, and the packages N1 to N6 |
| [bodies-that-fall.md](bodies-that-fall.md) | Who dies falls limp: what the simulation owns and what each machine draws, the joints from the skeleton files, the solver with its sources, when a body rests, and the choices for the owner |
| [old-mods.md](old-mods.md) | The kinds of old mods, the families of script functions and their counted order, what a missing function does, plugin DLLs, and the packages R1 to R14 |
| [making-mods.md](making-mods.md) | New mods: who makes mods elsewhere, languages in the game and outside, one generator from the function table, old and new together, the kit, the licence question, and the packages W1 to W16 |

Lessons from the structure of other projects are in
[research/upstream-structure-2026-12-22.md](../research/upstream-structure-2026-12-22.md).

## How diagrams are kept

- Mermaid in Markdown, so that GitHub renders them and a review sees the diff as text.
- One page per area of the design; a page holds its own diagrams.
- A type name that exists in the code is marked `today`; a member shown on it may still be new.
  Every other name is a proposal and may change until its Task builds it.
- A diagram shows the public shape only: types, traits, fields that matter for the design and
  the relations between them. Private helpers stay out.

## Decisions

Design decisions of epic #113, taken by the owner on 2026-12-22 (D1 to D14)
and 2026-12-23 (D15 to D42). They are numbered D1, D2 and
so on, separately from the decision numbers of [PLAN.md](../PLAN.md) section 3.

| # | Question | Decision |
| --- | --- | --- |
| D1 | Who owns the state of the simulation | `nvsim` owns every value a script, a save, a co-op peer or a test can observe. Bevy ECS holds a mirror of it as derived views. |
| D2 | The surface that mods call | The script function table is the core catalogue of callable functions, and the bindings of the code-mod interface are generated from it. A small typed layer adds events, form queries and per-mod saved state. |
| D3 | Tiers of extension | Native extension means contributing to this repository: plugin groups are built in. Run-time extension means code mods (WASM, Luau), data mods and the sandboxed DLL host ([ADR 0050](../adr/0050-plugin-dlls-in-a-sandboxed-host.md)). No native plugin libraries. |
| D4 | Where the design lives | Here, as Mermaid in Markdown, under epic #113 with one Task per page; decisions become ADRs. |
| D5 | How other projects are studied | The owner runs a structural outline tool over the upstream cache; only its output (names, types and relations) enters a session. |
| D6 | Which projects are studied | Tier A (NVForever, mojave-native, NVRE), the format crates of openfnv, tier B (ByroRedux, fnv-rewritten, reroaded, cairn), and the original crates of nv-rs, the nv-rs fork and fnv-coop. Only files the upstream scan marks clear or review; files holding a marker string are skipped unread. |
| D7 | What of that study is kept | The generated diagrams stay private, outside the repository. A research note records the lessons with their source; no code is copied. |
| D8 | How the outside changes the simulation | One `Command` type for every writer outside the simulation: player input, console, code mods, the DLL host, co-op peers, the lab and the editor. One gate checks permission; commands apply at one point in the tick. Reads go through events and read-only projections. |
| D9 | How mods change values inside a rule | A small, fixed, versioned catalogue of pure modifier hooks (a value in, a value out), applied in load order and budgeted. A hook is added with the spec of the rule it modifies. Everything else is an event after the step. |
| D10 | Data and functions that mods declare | Both, namespaced by mod id: typed data on forms and references (saved with the mod's state, replicated when the mod says so), and new script functions as rows of the function table under the mod's origin. Both are versioned in the manifest. |
| D11 | The shape of seams | Small capability traits per domain replace `Host::extension`. Each has a null fake, a recording fake and exactly one engine bridge. The code-mod interface is one WIT package per capability, each with its own version, and one guest world. |
| D12 | Where command, event and hook types live | `nvsim-core` holds the mechanics: the envelope, the source, the gate, the event log, the hook catalogue and the ids. Each `nvsim-<domain>` crate owns its own command, event and hook types; a generated enum joins them, one file per domain, found by the build. |
| D13 | How script bodies write | Script bodies keep synchronous access inside the step through capability traits. Their writes call the same domain functions as the command applier, so there is one write path and one permission check. |
| D14 | How the simulation steps | At a fixed tick, whose rate is a setting; rendering interpolates. A behaviour that a spec records as depending on the frame is modelled explicitly. |
| D15 | How the engine follows the simulation | One small `Mirror` trait, implemented once per domain and run by one generic plugin. What does not fit is a hand-written system over the same data, listed as an exception. |
| D16 | What readers of the simulation receive | Owned snapshots, built only for what was subscribed to, and after the first delivery only the changes. The same types serve the engine, mods, co-op and tests. |
| D17 | How events are stored | One ordered log for all domains, with a sequence number. Readers filter by kind. |
| D18 | How D1 is enforced | An `xtask` check for what a tool can see (writes outside commands, unmarked Bevy state), and a review rule for whether a mark is true. |
| D19 | The form of log files | JSON, with advanced options to parse and filter them. The proposal is in [logging.md](logging.md). |
| D20 | How the engine writes its log | The crates that are a program of their own link `nvdiag-log`: `nvengine-app` and, with P4, the DLL host. Other engine crates use the `tracing` macros. [ADR 0046](../adr/0046-one-component-for-diagnostics.md) was amended for it. |
| D21 | How a log is filtered when read | One small query language of our own, shared by `raul logs`, the log window, the lab and the support bundle. Matching records can be printed as JSON for other tools. |
| D22 | What a release build logs by default | `info` and above in the file. The last seconds of `debug` stay in memory and are written on an error or a crash. |
| D23 | How a code mod reads and writes | Functions of the table that only read are answered at once. A function that changes something becomes a command for the next tick. |
| D24 | Permissions of code mods | Fine permissions per capability in the manifest, shown to the player as a few plain groups. Raul asks again only when an update wants more. No files and no network. |
| D25 | How long old mods keep running | The current and the previous major version of each capability. Before 1.0 anything may break. |
| D26 | What happens when a mod fails | The failed call is dropped and the mod goes on from its last good state. Repeated failures disable it for the session. Its saved data is kept. |
| D27 | Who simulates in co-op | Every peer runs the simulation and the mods. The host orders and checks commands, compares hashes and repairs what drifted. |
| D28 | Where a mod keeps lasting state | Only in the mod data store of the simulation. The mod's own memory may be cleared between calls. |
| D29 | How mods call the function table | One generic call in the interface, with typed wrappers in the SDK generated from the table. |
| D30 | What happens to a removed mod's things | Its forms and data stay in the save, asleep, and return with the mod. Raul offers a clean-up. |
| D31 | Different mods in one co-op session | Allowed for mods that only read and show. Gameplay mods must match. |
| D32 | Mods that call each other | A mod may call the reading functions of a mod it declares as a dependency, with a limit on nesting. |
| D33 | Plugin DLLs in co-op | Refused at first; Raul names the mods that prevent co-op. Support can be added per DLL later. |
| D34 | Forms a code mod may create while the game runs | A fixed list that grows: items, effects, spells, perks, messages and lists first. A new kind comes with a spec and tests. Places and quests come from plugin files. |
| D35 | How saves stay readable | Each part of the simulation owns a section with its own version and upgrades from any version since 1.0. An unknown section is kept untouched. |
| D36 | When the host of a co-op session leaves | The session ends. Every peer can save the last state the host confirmed and host again from it. |
| D37 | Joining a running session | Allowed, from a snapshot in the save format plus the commands since then. |
| D38 | What players share in co-op | The world, quests and companions are shared. Each player has an inventory, level and skills of their own. |
| D39 | Menus of code mods | A mod describes them from ready parts, and the engine draws them. Menu files of data mods work separately. |
| D40 | Rendering by mods | Data and presets: meshes, textures, materials and the parameters of effects the engine offers. Own shaders can become a separate capability later. |
| D41 | Add-ons for Raul | External tools are described in a data file that anyone can share, and Raul asks before the first start. Mod sites and engines are built into this repository. |
| D42 | Versions of public contracts | One rule: a number per contract, additions only within a major version, and readers accept the current and the previous major. Saves are the exception (D35). |

## Decisions for the first code of the engine

Eleven points that the pages left open and the first code of the simulation needs (Task #205).
The owner took all of them on 2026-12-24. They are numbered S1 to S11, and each is written out on
the page it belongs to.

| # | Question | Decision | Where |
| --- | --- | --- | --- |
| S1 | Which crate joins the domains | `nvsim-core` stays generic: `SimWorld` and `SimLoop` know neither the command nor the event of a game. A new crate `nvsim-game` joins the domains, one file per domain, found by the build. It holds registrations only, no rules. This says where the generated enums of D12 live. | [engine-extension.md](engine-extension.md#layers) |
| S2 | Where capability traits live | In `nvsim-script`, one file each. The crate of a domain implements its own. This changes D11, which put each trait in the crate of its domain. | [engine-extension.md](engine-extension.md#capability-traits-d11) |
| S3 | How sound and messages leave a script | Through the event log. The one bridge of `Ui` and of `Sound` writes an event, and it needs no engine. | [engine-extension.md](engine-extension.md#capability-traits-d11), [engine-side.md](engine-side.md#audio-and-video) |
| S4 | The role of `nvsim-save` | A domain crate over bytes. `SaveStore` is a seam, and the engine implements it on `nvbase-files`. | [data-and-identity.md](data-and-identity.md#saves) |
| S5 | What the save lacked | A section `core` with the tick rate, the tick, the inbox and the number of the next event. | [data-and-identity.md](data-and-identity.md#saves) |
| S6 | The tick rate when a game starts | 60 per second, and at most 5 ticks in one frame. A new rate counts from the next load. The rate is a choice of this engine and no claim about a game. | [engine-side.md](engine-side.md#settings) |
| S7 | Which hash, and rounding | SHA-256 of `nvbase-digest` per shard, until a measurement says it is too slow. A field that is rounded states its step next to the field. Replays in tests compare the exact bits. | [co-op.md](co-op.md#shards-and-repair) |
| S8 | The bytes of a section | Little-endian values, and a length before every list and text, written by `SectionWriter`. No new dependency. | [data-and-identity.md](data-and-identity.md#saves) |
| S9 | How a Bevy type is marked for D18 | The line `// state: mirror` or `// state: presentation` directly above the type, because the lint reads text. | [engine-extension.md](engine-extension.md#how-the-rule-is-enforced-d18) |
| S10 | Answers to a command | `Applied { tick, created }`, `Refused` with the reason, or `Dropped`. | [engine-extension.md](engine-extension.md#core-types) |
| S11 | `CreateForm` and `FormDef` | Their variants belong to domains, so they are joined like commands, in `nvsim-game`. | [data-and-identity.md](data-and-identity.md#forms-and-state) |

## Decisions that were provisional

Taken while the owner was away, and answered by the owner on 2026-12-24. All of them stand, except
P9, which the owner changed. They keep their numbers, because the pages refer to them. P17 followed
from the new P9; the owner confirmed it the same day and added the votes.

| # | Question | Decision | Alternatives |
| --- | --- | --- | --- |
| P1 | When a mod's own memory is cleared | At the start of every tick, on every machine, so that no mod can come to rely on it and peers cannot differ by it. Whether this is cheap enough for Luau has to be measured. | Only after a failure; before every call |
| P2 | Whose permissions count in co-op | The host's, for gameplay mods. A player sees them before joining, and joining means agreeing. | Each player's own, which would make peers differ |
| P3 | Where display mods keep settings | In a store per player, outside the simulation, the save and the session. This is an exception to D28. | In the mod data store, left out of the hashes |
| P4 | Which engine crates link the log writer | Every crate that is a program of its own: `nvengine-app` and the DLL host. This widens D20, which names `nvengine-app` only. | The DLL host sends its lines to the engine, and loses them when it crashes |
| P5 | Debug records and crashes that run no code | The records in memory are also written to one small file every 2 seconds, and that file is deleted after a clean end. This widens D22, which keeps them in memory only. | Lose them when the system kills the program or a graphics driver fails |
| P6 | A record that cannot be converted | The game goes on without that form, and names the plugin and the record in the log and in Raul's check | Refuse to start |
| P7 | A damaged section of a save | The player may load without it when that domain can start empty. A save whose quests are damaged is refused. The damaged bytes are kept. | Always refuse the whole save |
| P8 | When a difference between a peer and the host is repaired | After the second comparison that differs, so that rounding does not start a repair | At once |
| P9 | Who "the player" is for a quest script in co-op | Quests are shared. Every player can complete objectives and trigger quest events, and every player receives the full rewards, unique items included. Whoever starts a conversation leads it, and the others are in it (P21). What a script takes, and the harm it does, falls on the player whose action led to it. | Only the player whose action led to it, for rewards as well; the host's character |
| P10 | How many players a session takes at first | Four, and more when a measured session stays in the budget | Six from the start |
| P11 | How far Bevy's renderer is hidden | Its render graph stays inside the wgpu backend, and everything else sees `SceneFrame` only | Let other crates add render passes |
| P12 | Whether an agent that uses Raul's tool server can start external tools | No. The tool server does not offer those jobs. | Offer them after the player agreed once |
| P13 | Exceptions to the version rule of D42, besides saves | Every Instance since 1.0 opens. The co-op protocol and the test control need the same version on both sides. | Current and previous version only |
| P14 | Quest items in co-op | They belong to the group: every inventory shows them. This is an exception to D38. | They stay with one player, who can leave with them |
| P15 | What is masked on standard error | Clear secrets only. Folders and file names stay readable for the person at the screen. | Everything that is masked in the file |
| P16 | How long a game may take to save after Raul stops it | Half a minute, then it is ended | Wait until the player decides |
| P17 | Edges of shared quests: a script while no player acted, or the one who acted has left; a conversation without a leader; what the others can do in a conversation | Its conditions, costs and harm are worked out for each player by themselves; the stage comes once, as soon as one of them fulfils its condition, and every player gets the reward of P9 one time. The first player who answers leads; when the leader leaves or dies, the conversation ends without a choice. Everyone sees who leads and can vote for an answer; the leader decides. | It applies to nobody; the conversation waits until the leader is back; another player takes over |

Four more, taken by the owner on 2026-12-25 with the page on the first stretch that can be played:

| # | Question | Decision | Alternatives |
| --- | --- | --- | --- |
| P18 | How bodies meet the ground, walls and steps | Rules of our own over the geometry of `parry3d`, so that no state is hidden from the save, the hash and the repair. [ADR 0060](../adr/0060-bodies-move-by-our-own-rules.md) | Rapier with its own bodies and step; geometry of our own as well |
| P19 | Made-up worlds or the player's own files first | Both beside each other. Made-up worlds are examples; the ownership check and the sign-in are built meanwhile, and `play` stays refused without the record that only the sign-in gives. | Either of them first |
| P20 | Where a new game with real files begins, until scripts can run its own beginning | At a place that a setting names, and the start screen says that this is a walk | A list of places; the game's own first quest |
| P21 | What the world does during a conversation | It rests, always, alone and in co-op, and every player is in the conversation. Nobody may be killed in one that was forced on them. This changes the watching of P9 and P17. | It goes on in co-op; a setting |

Two more, taken by the owner on 2026-12-25 for the menus, the first of them changed by the owner a day
later, and seven that came with the page
[menus-like-the-original.md](menus-like-the-original.md) and are provisional. In each provisional row the
recommended choice is the decision, and the others stand beside it.

| # | Question | Decision | Alternatives |
| --- | --- | --- | --- |
| P22 | How the menus of the engine look and work (changed on 2026-12-26 and again on 2026-12-27) | **The menus of the player's own game are what a player sees**, for New Vegas and for Fallout 3: their files, their pictures, their letters, and the colour that the player chose. The owner on 2026-12-27: "We also want to get closer to the UI of fallout again, and UIO and all of these many improvements." Whatever file wins is used, so a menu that a mod brings is that of the mod. **Our own modern menus** are there for every menu that has no file, whose file is refused (P25), or that the engine cannot fill yet. What only adds pieces to the display is drawn over ours for as long as the display is ours (P41). The setting `ui.menu-files` says `game` (this), `mods` (ours, and a menu of a file only where a mod brings it) or `ours` (always our own, except for a menu that only a mod has). Nothing of the game is in the repository. The window of Raul stays as it is. | Our own modern menus first, and a file only where a mod brings it (the decision of 2026-12-26); our own menus only |
| P23 | The first screen, loading screens, films and letters | From the player's files first, and only where there are none from pictures and fonts that everybody may use, each with its maker named, found through a list in a data file. The engine plays the films of the player's folder and those of mods. | Fills and one font only |
| P24 | Which game's look counts (provisional) | That of the game that is played. For both games in one, the look of New Vegas. A setting chooses another look. A menu out of a file looks as its file says. | Always one look; the player chooses at the first start |
| P25 | A menu file that is damaged, missing, without a needed part, or one that the engine cannot fill yet (provisional) | Our own menu is shown, or none when only the mod has such a menu, and the run log and Raul's check name the file, the mod and the reason. The game goes on. A menu that waits for the engine is listed as such, and is not counted as done. | Refuse to start; take the file that loses in the order of the mods |
| P26 | An option of the original settings that the engine does not have yet (provisional) | It stays in its place, greyed, and says so. | Leave it out; show only what works |
| P27 | Where the settings go that the original lacks (provisional) | On the page of the original that the first word of the setting belongs to, after the options of the original; the rest on pages of ours after the four, one for the session and one for the engine. A setting of a mod is always on the page of that mod. | All of them on one page of ours; a menu of ours beside that of the game |
| P28 | What a script reads from a menu in a session (provisional, and needed only for menus of mods) | The tiles are presentation, neither saved nor hashed. A script that only shows runs on the machine of its player, as a display mod does (D31). A script that reads a tile and then changes the game is answered from the tiles of the acting player, sent with that player's commands. | Work out the tiles of every player inside the simulation; refuse such mods in a session, as plugin DLLs (D33) |
| P29 | How the films of the game are played (provisional) | First read which version the player's films have. Then a decoder in Rust: a published crate when its licence and origin hold, otherwise a port of the two decoders of FFmpeg, reviewed piece by piece. Films of ours are slide films and need no decoder. | Link the libraries of FFmpeg; start a program of the player |
| P30 | Which letters a menu from a file has (provisional) | The fonts of the game, from the player's files. A letter that such a font does not have comes from the free font that stands for it. Above a screen height of 1440 a free font with the widths of the game's letters, so that the letters are sharp and the lines break as before; a setting chooses. | Always the fonts of the game; always the free ones |

Nine that came with [original-places.md](original-places.md), seven with [existing-mods.md](existing-mods.md) and seven
with [graphics.md](graphics.md), all of them provisional. The pages say why.

| # | Question | Decision | Alternatives |
| --- | --- | --- | --- |
| P31 | What the switch of the sky shows when it is off and a game is played | The sky of the original, from the files of the game. The plain sky stays for made-up worlds and tests | The plain sky, as today |
| P32 | What the weather of the game does under the real sky | It gives clouds, fog, wind, what falls, sounds, image spaces and the colours of the light, in step with the real sun. Sun, moon and stars of the game are not drawn | The real sky lights with its own colours; or the colours follow the clock of the game |
| P33 | What a script is told of day, night and moon | What the climate of the game says, whatever the sky shows, so that no setting of the picture changes the game | What the almanac says, for every player |
| P34 | How particles are worked out | A rule of ours on the processor, as a function of file, seed and age | A crate from outside that works on the graphics card |
| P35 | Trees of a tree file, until they can be grown | Two crossed flat pictures in the size of the record | Nothing in their place; or a tree that is only like the real one |
| P36 | Where a new part of the backend lives | In a crate of its own that reads the scene and the small crate of the seam. It makes P11 wider: "the wgpu backend" is then that crate and its parts, and still nothing else sees Bevy's renderer | In a folder of the one backend crate, as P11 reads today |
| P37 | How the engine gets records that only look | As forms and rows of a crate of the simulation, in no store, hash or save | A second way from the record table to the engine |
| P38 | Shadows from lamps | Only from a spot that its record marks for it. From others as an addition: off, and on in the look `Beautiful` for a number of lamps | From every lamp |
| P39 | Whose weather a script sets, with several players | That of the whole worldspace of the player for whom the script runs | That of every worldspace; or only that of this player's region |
| P40 | Whether the `.override` file counts without JIP LN in the list | Yes, always. The maker put it there for that, and this engine stands in for JIP LN | Only when the plugin is installed |
| P41 | What a small addition to the display does with `auto` | Our display stays, and the added tiles are drawn over it. A part of ours is hidden or moved when the mod hides or moves the tile that it is bound to | The whole display comes out of the file, as #555 does today |
| P42 | Whether the choice between ours and the files is one or one for each menu | One for all, and an exception for each menu behind it | One only |
| P43 | What happens at the start with a mod that cannot work | The game starts. Raul says it once for a Profile, before the first start, and lists it afterwards | Ask every time; refuse |
| P44 | Whether settings of an ENB preset are read | No. Its numbers belong to another program. We offer presets of our own | Read those with a clear meaning |
| P45 | Whether height is on when a mod brings the maps | On when a mod for it is installed, else off | Always off at first |
| P46 | Whether a menu mod may take away what our menu can do more, such as the controller | No, with `auto`: the missing part stands beside the file, as #555 does. Whoever chooses `files` sees the file alone | The file is always shown alone |
| P47 | Which look a new installation has | `Original`, and the first screen asks once, with both pictures. It is one constant, so it is the easiest to change | `Beautiful` from the start, which changes rule 6 of original-places.md and PLAN 8.7 as the real sky did |
| P48 | Whether a look is one setting or two | Two: the look, and the step of quality | One list from "original, low" to "beautiful, very high" |
| P49 | The budget of `Beautiful` on the card of the middle class | 13.3 ms at `High`, 8.3 ms at `Low` and `Medium` by a smaller inner picture | 8.3 ms always, with fewer additions; 16.6 ms |
| P50 | The upscalers of NVIDIA and Intel | Not built. Their kits are closed programs, and whether a program under the GPL may load them is for the legal review (#51). The upscaler of ours works on every card | Build them as an optional feature that a release leaves out |
| P51 | Where the additions through the camera live | In folders of one crate, `nvengine-wgpu-screen`, found by the build | A crate for each, with five more lines in `areas.toml` |
| P52 | Light that comes back from surfaces | First the sky on every wall and glow that lights (G12). A pass in screen space only after a trial has shown that it holds still | Build it at once; wait for the traced way |
| P53 | When the traced picture gets a package | When Bevy's traced lighting takes lamps, or when the owner wants RTX Remix first | Now, as a trial with the sun alone |

## Decisions about old and new mods

Eighteen, taken by the owner on 2026-12-26 with [old-mods.md](old-mods.md) (P54 to P61) and
[making-mods.md](making-mods.md) (P62 to P71). Each is what the page had recommended. A9 of the first
page is still open.

| # | Question | Decision | Alternatives |
| --- | --- | --- | --- |
| P54 | What a script gets from a function without a body (A1 of old-mods.md) | The block stops for this run, as built, so no save is written by a wrong number | The script goes on inside with an empty value, as the catalogue row `missing_function` has it |
| P55 | From when an extender says that it is there (A2) | From its first body, with the version of the documentation that it was built from. Raul says what is missing | Only when everything that this Profile calls is built |
| P56 | Whether a player can give us their count of calls (A3) | Yes, as a file that they write and attach by hand. Nothing is ever sent by itself | Not at all; or sent when the player agrees once |
| P57 | How a script of the extended language runs (A4) | From its text, compiled by us, when the plugin holds a text that fits. Plain scripts run from their bytes. Decided for good after the count of package R2 | Both from their bytes, after somebody has observed the compiled form |
| P58 | When the host for plugin DLLs is built (A5) | After the functions that our lists need, and after the count of ADR 0050 | Sooner, beside the functions |
| P59 | Values that an extender keeps beside a save of the original (A6) | Not read at first | Read as soon as a page or an observation says how they lie |
| P60 | Bashed and merged patches (A7) | Used as they are. Later Raul builds one of ours from the tags of the sorting list | The engine merges records itself |
| P61 | Whether a code mod may give the body for a function that has none (A8) | Yes, marked as a stand-in, and ours wins when it comes | No: only the engine gives bodies |
| P62 | How Luau runs (B1 of making-mods.md) | In the engine, when the trials T1 and T2 pass. Otherwise as an interpreter in a component | In a component from the start |
| P63 | Who brings the interpreter of a text language (B2) | The engine, pinned by its digest, fetched by Raul at first need | Each mod brings its own |
| P64 | Python (B3) | Outside the game first, as a library over our readers. Inside only when T3 or T4 fits the limits | In the game from the start |
| P65 | Ruby (B4) | After Python's way inside is proven, with mruby | Beside Python; or not at all |
| P66 | Names of functions in a language (B5) | By one rule from the old name. An object layer later, as a library mod | An object layer from the start |
| P67 | The result of a user function that a mod calls (B6) | It comes with the answer to the ticket, which adds a value to `Applied` of S10 | No result, and the old script sends an event |
| P68 | Whether a mod can stand in for the scripts of a plugin, `[[replaces]]` (B7) | Yes | No: an author ships two downloads |
| P69 | The values of old scripts (B8) | In the mod data store, shared by `shares` | In a store of their own that no mod reads |
| P70 | Limits for an interpreter in a component (B9) | A second set of limits and a fixed factor for each language, both measured. P1 stays | The same limits for all, and so no Python inside |
| P71 | The licence of a mod that is only text (B10) | The same rule for every language, a GPL-compatible licence in the manifest, as a rule of the project | Any licence for a mod that holds nothing of ours, when the legal review says so |
