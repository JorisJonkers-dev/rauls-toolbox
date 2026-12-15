# Engine feature map: first level

Date: 2026-12-15. Status: research note for Task #68. It fills the first level of the Engine track
from the plan and from general engine knowledge. It is not a spec: no row is a finding about the
game. The catalogue is `catalogue/nvengine/`: one group file per capability, so each follow-up Task
takes one capability and deepens its file.

## Tracks and words

Progress is shown in three tracks: **Raul**, **Engine** and **Foundations**.

- **Engine** (this note and `catalogue/nvengine/`): what the engine does with game data: draws it,
  simulates it, streams it, runs it.
- **Foundations** (the `nvdata` catalogue, not this note): shared code that both products use. It
  reads and writes file formats (meshes, textures, plugins, archives, saves), holds the collision data
  and loads the data (load order, the virtual file system, form ids, text tables, audio and video
  containers). The engine does not duplicate reading or parsing of any format. Each row below names
  the Foundations capability it depends on.
- **Raul**: the launcher and the tools around it (not listed here).

Words used here, as tally reads them: the catalogue has **capabilities** (tally's first id segment,
the top level), each with **feature sets** (group files) and **features** (items). "Area" keeps its
meaning in `areas.toml`: the part of the repository one change may touch.

## Method and sources

- Written from [docs/PLAN.md](../PLAN.md) (sections 1, 6, 7, 8.3 to 8.8, 14.4 and decisions 45, 47,
  52, 54, 66, 67) and from general engine knowledge. No public documentation page was fetched for
  this note, and no tier A, B or C project was opened: no code, no README, no release note.
- Nothing from the game, its editor, the Gamebryo engine, a decompiler, a translation or
  the decompilation project named in ports/sources.toml was read. No game file was opened. No row names a file format layout, an offset, an
  opcode or a field meaning.
- Tags (LEGAL.md rule 6, [research-method](../research-method.md)):
  - `[documented]`: a design decision of this repository, stated in the source named in the row. It
    says what the engine is planned to do, not what the game does.
  - `[hypothesis]`: general engine knowledge, not yet checked against a document or an observation.
    It needs rung 1 (documentation) or rung 3 (observation) before it is a game fact.
  - `[observed]` and `[analysed]`: none in this note.
- Every row has one tag and one source: a section of docs/PLAN.md, a rule of LEGAL.md, a document
  under docs/, or "general engine knowledge".

## Capabilities

The sixteen capabilities are the fifteen the Task lists plus Co-op, which the owner made its own
capability on PR #77 (`coop`). Feature ids are short nouns and appear once in their group file and once
in the tables below.

| Capability id | Title | Group file | Features |
| --- | --- | --- | --- |
| rendering | Rendering | rendering/features.toml | 8 |
| world_streaming | World and streaming | world_streaming/features.toml | 5 |
| distant_lod | Distant land and LOD | distant_lod/features.toml | 3 |
| physics | Collision and physics | physics/features.toml | 5 |
| animation | Animation | animation/features.toml | 4 |
| actors_ai | Actors and AI | actors_ai/features.toml | 4 |
| gameplay | Gameplay systems | gameplay/features.toml | 7 |
| coop | Co-op | coop/features.toml | 4 |
| ui_menus | UI and menus | ui_menus/features.toml | 6 |
| audio_video | Audio and video | audio_video/features.toml | 4 |
| scripting | Scripting and extenders | scripting/features.toml | 4 |
| saves | Saves | saves/features.toml | 2 |
| input | Input | input/features.toml | 3 |
| modding | Modding interface | modding/features.toml | 4 |
| platform | Platform | platform/features.toml | 6 |
| tools | Tools | tools/features.toml | 4 |

Total: 73 features, all with status `missing`, since no engine code exists yet.

## Features by capability

Columns: the feature id; what the engine does; tag; source; the Foundations capability it depends on
(`-` when none).

### Rendering

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| frame_drawing | Draws the scene every frame from the world state | documented | PLAN 8.7 | - |
| static_meshes | Draws static world meshes with their textures | hypothesis | general engine knowledge | meshes, textures |
| lighting | Lights the scene from engine lights, the sun and local lights | hypothesis | general engine knowledge | light records |
| sky_weather | Draws sky, clouds and weather; the sun follows game time | documented | PLAN 8.7 | weather and sky records |
| water | Draws water surfaces with reflection and refraction | hypothesis | general engine knowledge | water records |
| effects | Draws particles and visual effects | hypothesis | general engine knowledge | effect records |
| graphics_settings | Every graphics addition is a setting that starts off | documented | PLAN 8.7 | - |
| raytraced_backend | Optional Windows backend that draws through a third-party raytracing runtime | documented | PLAN 8.7 (Windows only) | meshes, textures |

### World and streaming

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| world_cells | Arranges worldspaces and cells into the playable world | documented | PLAN 8.3 (nvsim-world) | plugins (cell records) |
| object_placement | Places each world object at its position, rotation and scale | hypothesis | general engine knowledge | plugins (placed references) |
| cell_streaming | Loads and unloads cells around the player within a frame budget | documented | PLAN 8.3 | archives, plugins |
| background_loading | Keeps frames steady while cells load in the background | hypothesis | general engine knowledge | archives, file reads |
| world_state | Keeps changed world objects across cell unloads | hypothesis | general engine knowledge | - |

### Distant land and LOD

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| distant_terrain | Draws terrain and distant objects beyond the loaded cells | hypothesis | general engine knowledge | terrain data |
| lod_models | Shows distant objects with their pre-made simpler versions | documented | PLAN 8.8 (lodwright generates them) | LOD meshes and textures |
| lod_selection | Picks the LOD level from the distance to the camera | hypothesis | general engine knowledge | - |

LOD generation is not an engine feature. It writes mesh and texture data, so it belongs to the
Foundations and Raul tracks (lodwright).

### Collision and physics

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| collision | Simulates collision against the world's collision data | documented | PLAN 8.3 (nvsim-physics) | collision data |
| character_movement | Walking, running, stepping and slopes for the player and actors | hypothesis | general engine knowledge | collision data |
| physics_bodies | Dynamic objects that fall, slide and push | hypothesis | general engine knowledge | collision data |
| ragdoll | Death and knockdown bodies driven by physics | hypothesis | general engine knowledge | skeleton data |
| spatial_queries | Ray and shape queries for sight, picking and projectiles | hypothesis | general engine knowledge | collision data |

### Animation

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| skinning | Deforms skinned characters with bone palettes | documented | PLAN 8.7 | skeleton and mesh data |
| animation_playback | Plays animation sequences on actors | hypothesis | general engine knowledge | animation data |
| animation_blending | Blends between sequences and layers | hypothesis | general engine knowledge | - |
| animation_events | Fires timed events that trigger sound, effects or hits | hypothesis | general engine knowledge | animation data |

### Actors and AI

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| actors | Gives actors their stats, races and factions | documented | PLAN 8.3 (nvsim-actors) | actor records |
| ai_packages | Runs AI packages and daily schedules | documented | PLAN 8.3 (nvsim-ai) | AI records |
| navigation | Paths actors across the world | hypothesis | general engine knowledge | navigation data |
| perception | Sight, hearing and detection of the player and other actors | hypothesis | general engine knowledge | - |

### Gameplay systems

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| game_time | Game clock and calendar that other systems read | documented | PLAN 8.3 (nvsim-time) | - |
| inventory | Items, containers, equipping and weight | documented | PLAN 8.3 (nvsim-inventory) | item records |
| combat | Damage, hit results and death | documented | PLAN 8.3 (nvsim-combat) | - |
| quests | Quests with stages and objectives | documented | PLAN 8.3 (nvsim-quests) | quest records |
| dialogue | Dialogue topics and responses | documented | PLAN 8.3 (nvsim-dialogue) | dialogue records, text |
| leveling | Experience, level-up and perks | hypothesis | named as a future system in PLAN 8.3 | - |
| factions | Faction standing and reputation changes | hypothesis | named as a future system in PLAN 8.3 | - |

### Co-op

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| sessions | Players join and leave a shared session, directly or through a lobby code | documented | PLAN 8.3 (nvsim-net) and 8.8 (co-op) | - |
| state_sync | Keeps the players' shared story in step: quests, kills, loot and dialogue | documented | PLAN 8.8 (sync) | - |
| relay | Relays encrypted traffic between players who cannot reach each other directly | documented | PLAN 8.8 (nvengine-relay) | - |
| lobby | Pairs players by code through a lobby server with no database or disk | documented | PLAN 8.8 (nvengine-lobby) | - |

### UI and menus

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| menus | Menus as a headless tile tree that the screen draws | documented | PLAN 8.3 (nvsim-menu) | - |
| hud | On-screen health, ammunition, compass and messages | hypothesis | general engine knowledge | - |
| ui_drawing | UI is drawn on the raster path, not the raytraced one | documented | PLAN 8.7 | - |
| on_screen_text | On-screen text comes from the player's own data at run time, never from the engine | documented | LEGAL.md rule 6 | text tables |
| settings_screens | The engine's settings screen and the ownership screen | documented | PLAN 8.5 | - |
| terminals | In-game terminals and Pip-Boy screens | hypothesis | general engine knowledge | terminal data |

### Audio and video

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| audio_mixing | Plays and mixes sound effects, voices and music | documented | PLAN decision 45 | audio data |
| positional_audio | Places sounds in 3D relative to the listener | hypothesis | general engine knowledge | - |
| music | Changes music with location and combat | hypothesis | general engine knowledge | music data |
| video | Plays cinematic videos | documented | PLAN section 8 layout (nvengine-video) | video data |

Audio and video decoding of the game's formats is a Foundations capability, not listed here.

### Scripting and extenders

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| script_vm | Runs compiled script bytecode headless, over a host trait | documented | PLAN 8.8 | script bytecode model |
| script_compiler | Compiles script source to bytecode, also for the console | documented | PLAN 8.8; provenance check before any port | script source format |
| script_functions | A table of script functions that scripts call into the engine | documented | PLAN 8.8 | - |
| extender_functions | Native implementation of the documented extender functions | documented | PLAN 8.8 and decision 54 | - |

### Saves

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| profile_folder | Keeps saves in the folder of the active profile | documented | PLAN 8.5 | save format |
| save_state | Saves and restores the game state: world, actors, quests and time | hypothesis | general engine knowledge | save format |

### Input

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| keyboard_mouse | Keyboard and mouse input | documented | PLAN section 8 layout (nvengine-input) | - |
| gamepad | Game controller input | hypothesis | general engine knowledge | - |
| rebinding | Players rebind controls | hypothesis | general engine knowledge | - |

### Modding interface

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| code_mods | Code mods run in a headless host with permissions and budgets | documented | PLAN 8.8 | - |
| code_mod_sdk | A published guest SDK under GPL-3.0 | documented | PLAN 8.8 | - |
| extender_host | Runs plugin DLLs in a sandbox; each DLL gets a verdict | documented | PLAN decision 67 | - |
| setting_overrides | Applies setting overrides from the launch plan | documented | PLAN 8.5 | INI files |

Load order, the virtual file system, form ids and plugin records are Foundations, not engine features.

### Platform

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| native_builds | Runs natively on Windows, macOS and Linux, without Wine or Proton | documented | PLAN sections 1 and 6 | - |
| ownership | Checks the player's ownership at each start; valid 30 days offline | documented | PLAN section 7, decision 52 | - |
| launch_plan | Starts from a launch plan and answers checks on it | documented | PLAN 8.5 | - |
| crash_reports | Writes crash reports and offers safe-mode start after a crash | documented | PLAN 8.5 | - |
| job_scheduling | Runs background jobs within a frame budget | hypothesis | general engine knowledge | - |
| run_log | Run log with redaction and retention | documented | PLAN 8.3 (logging) | - |

### Tools

| Feature id | What the engine does | Tag | Source | Foundations |
| --- | --- | --- | --- | --- |
| test_control | Test-control channel for the lab, the project's own protocol | documented | PLAN 14.4, decision 47 | - |
| observation_capture | Records observations of the original game for the lab | documented | docs/research-method.md, rung 3 | - |
| console | In-game console that runs script commands | documented | PLAN 8.8 | script compiler |
| editor | Level and record editor, later | documented | PLAN 8.8 (later, based on NVRE) | record writing |

The data inspector (dump and verify of files) is a Foundations and Raul tool, not an engine feature.

## Foundations dependencies to confirm

These are listed in the Foundations catalogue, not here: meshes and textures, plugins and their
records, archives, the load order and the virtual file system, form ids, text tables, audio, music and
video containers, save format, collision data, skeleton and animation data, LOD meshes and textures,
and the data inspector. A row that names one depends on it; the Foundations track must hold it before
the engine feature is built.

## Open questions

1. **Co-op** is the sixteenth capability (`coop`), made so by the owner on PR #77. Its features
   are sessions, state sync, relay and lobby; transport is not a separate feature.
2. **Names are provisional.** The owner is revisiting names and the feature split. Each feature id
   appears once in its group file and once in the tables above, so a rename touches two places.
3. **General-knowledge rows.** Every `[hypothesis]` row needs a document (rung 1) or an observation
   (rung 3) before it is a game fact. The follow-up Tasks choose the source per capability.
4. **Video.** Which container and codec the game's video uses is not sourced here. Decoder choices
   (ByroRedux's decoder, FFmpeg under LGPL) are leads for the Foundations track only; their licence
   and provenance need the scan before anything is taken.
5. **Script compiler.** `script_compiler` is planned, but its port needs the provenance check named
   in the source list before any code is taken.
6. **Leveling and factions** are named as future systems in the plan without a spec. Their behaviour
   is not sourced.
7. **Gamepad and rebinding** are not in the plan. They are general knowledge only.
8. **Editor** is planned for later and has no spec.
