# From the first picture to the first stretch of game that somebody can play

Status: decided by the owner on 2026-12-25, Task #466 of epic #203; two points are still
[provisional](#open-points). The decisions D1 to D42, S1 to S11 and P1 to P21 of the
[README](README.md#decisions) hold here. A type marked `today` exists in the code; every other name is a proposal. A number that is called an
aim is a choice of this engine and says nothing about the original game.

The engine reads plugins, steps a simulation, saves, joins players and draws a first picture. In
work are scripts (#436), sounds (#439), time and things (#440), the ground (#422), the sky (#451),
skins and animations (#456), menus (#457), and quests and conversations (#464). This page says how
they meet, what nobody has named yet, and in which Tasks the rest is built.

## The steps

| Step | A player can | How it is shown without files of the game |
| --- | --- | --- |
| 1. Walk | Walk with a body over hills and through a house. The ground, the walls and the stairs hold, cells come and go, the sky is above. | The example `first_walk`: code makes the world at the start, as in the [first picture](../features/engine-first-picture.md). A test without a screen walks a scripted way and compares the place and the hash on three systems. |
| 2. Meet | Walk up to a person who stands there, turns and answers, and choose an answer. | The same example with a made-up person and conversation. A test reads the conversation as plain text, through the second renderer of #457. |
| 3. Take and go on | Take a thing, see a quest reach its next stage, save, leave, and go on. | A made-up quest of three stages. A test compares a game that was saved and loaded with one that was not, hash by hash. |
| 4. Together | Do all of that with a second player on another machine. | Two windows on one machine. A test plays step 3 with two and with four players over a bad link and ends with equal hashes and no repair. |
| 5. Your own files | Start `raul play` on the player's own copy, stand in a place of the game and walk. | The same way on a made-up install of `cargo xtask synth`. Real files stay on the player's machine: the lab gives numbers and never a frame (copyright rule 1). |

```mermaid
flowchart LR
  S1[1. Walk] --> S2[2. Meet] --> S3[3. Take and go on] --> S4[4. Together]
  S1 --> S5[5. Your own files]
  O[Owner: ownership, capture machine #52] -.-> S5
```

Step 5 is last to end and not last to start. Most of its Tasks need only step 1 and run beside
steps 2 to 4. It finds what made-up worlds hide (size, turned objects, real shapes), so it should
start early.

**Left out of this stretch:** fights and damage, loose things that fall, falling bodies, the far
view, water, weather, voices and faces that speak, trade, levels, the menus from the game's own menu
files, the game's own beginning, swimming, and code mods inside the stretch. The engine maps of #69
to #72 list all of it; this page chooses from them.

## Moving and colliding

The simulation decides where a body is (D1), and gives the same on every machine: peers compare
hashes (D27, S7) and a replay compares exact bits. The picture is one tick behind and stands between
two ticks (D14). [PLAN.md](../PLAN.md) section 6 names Rapier. Three ways to use it or not:

| | A. Rapier whole: its bodies, its step, its controller for people | B. Its geometry only (`parry3d`), and a mover of our own | C. Geometry of our own on whole numbers |
| --- | --- | --- | --- |
| Gives at once | Slopes, steps and a hold of the ground for people; loose things and joints for later | Shapes, the first thing on a line, the first thing that a moving shape meets | Nothing |
| State that no store holds | The sets of bodies and shapes, a search tree that its step keeps up to date, what touched in the last step. Its guide asks for the same order of adding and removing on every machine | None. The solids of a cell are made from the cell, in the order of the ids. A body is a place, a speed and one flag | None |
| Save, join, repair | Its whole world would go into the save and the snapshot in its own form, which no page promises to keep between versions (against D35), and one shard cannot be set alone | Stores, like every other domain | Stores |
| Prediction for a guest | A second world that is stepped back and forth | One pure function, called again | The same |
| The same on every system | Promised with `enhanced-determinism` on machines that keep IEEE 754-2008, and not together with `simd8` | The same switch in `parry3d` (`libm`, no vector maths). Promised by no page of its own, so Task 1a measures it | By construction |
| Licence | Apache-2.0, which `deny.toml` allows | Apache-2.0 | Ours |
| Work | Least now, most at the first save, join and repair | One group for the mover | Months, for every pair of shapes |

**Decided: B** (P18, [ADR 0060](../adr/0060-bodies-move-by-our-own-rules.md)). A machine that loads a save, joins late or was repaired has another history
than the host. Under A it would add its bodies in another order, which is exactly what the guide of
Rapier rules out. Under B nothing has a history: the result of a tick follows from the stores
alone. B stays in the family that the plan chose, so Rapier can still step loose things later, on
the same shapes. Not compared: Avian needs Bevy, so it cannot be in
`nvsim`, and a library in C++ needs `unsafe`, which the root workspace forbids.

```mermaid
classDiagram
  direction LR
  class Solids {
    <<cache, never state>>
    +of(land, things by id) Solids
    +first_on_line(from, to) Option~Hit~
    +first_for_shape(shape, from, to) Option~Hit~
  }
  class Body {
    <<value of the store motion>>
    +speed: Vector
    +on_ground: bool
  }
  class Wish {
    <<value of the store wishes, nvsim-actors>>
    +walk: direction and share of full speed
    +face: angle about the up axis, and up or down
    +jump: bool
  }
  class Mover {
    <<pure function>>
    +step_body(place, body, wish, rules, solids) NewPlaceAndBody
  }
  class Around {
    <<trait of nvsim-physics, answered in nvsim-game>>
    +bodies() Iter~FormId~
    +wish(id: FormId) Wish
    +place(id: FormId) Position
    +moved(id: FormId, to: Position)
  }
  class SolidsCache {
    +get(cell) Solids
    +warm(cell, digest, solids)
  }
  Mover ..> Solids
  Around <.. Mover : system physics.move
  SolidsCache o-- Solids
```

- **Who owns what.** `nvsim-world` owns where a thing stands, as today. `nvsim-physics` owns only
  `motion`: the speed of a body and whether it stands on something. It writes a place through
  `move_reference`, the function that commands and scripts use (D13). It does not know what a
  person is: `Around` tells it who has a body and a wish, and a test answers with a list.
- **A cache may be late and never different.** `Solids` are no state: not hashed, not saved, not
  repaired. They follow from the forms and the places of one cell, in the order of the ids, and are
  made anew when a thing of the cell moves. The mover asks for them by a digest of what stands in
  the cell in this moment, so it never finds those from before a door opened. When they are missing
  in a tick, the tick makes them and is slow. It never goes on without them, so nobody falls
  through ground that is on its way.
- **Bodies are no solids.** The solids of a cell hold the land and things. People walk through each
  other until a later Task says otherwise.
- **A question about space knows no cell.** It asks the solids of every cell that the moving shape
  touches, attended or not, so a wall just behind the edge of a cell holds.
- **What the models give.** Models of Fallout 3 and New Vegas hold solid shapes beside what is
  drawn: boxes, capsules, convex hulls and meshes of triangles `[documented]` (collision settings
  of the Blender add-on of NifTools). `nvdata-nif` reads none of them, and #456 leaves them out.
  Until Task 5a a thing is as solid as the box around what is drawn of it. That box is a stand-in
  of ours. The land is solid by its heights, which #422 reads.
- **Numbers of a body** (height, width, speed, jump, pull of the ground, highest step, steepest
  slope) are not known for the original. They are settings of `nvsim-physics` with values of our
  own, each marked `[hypothesis]` with its observation request (B2).
- **Prediction.** Only the engine predicts, only the player's own body, and never into the
  simulation ([co-op.md](co-op.md#prediction)). It keeps the wishes that no stepped batch holds
  yet, by their `seq`. In every frame it takes its own body from the newest row and calls
  `step_body` once for each kept wish, with the same solids. That is at most `max_delay` calls,
  because a player has one wish for each tick, however many frames are drawn.
  When the row of a tick differs from what was shown for it, the view moves to the right place
  within a short time. Where a player looks never waits: the camera turns at once, and the angle
  travels in the wish.

## People

```mermaid
flowchart LR
  IN[A player: Steer, Use] --> W[(wishes)]
  AI[ai.decide: task and route] --> W
  DLG[A conversation: face who speaks] --> W
  W --> MV[physics.move]
  SOL[Solids of attended cells] --> MV
  MV --> POS[(positions)]
  MV --> MO[(motion)]
  POS & MO & W --> ROW[Row of a person]
  ROW --> MIR[nvengine-actors: mirror]
  MIR --> POSE[Pose, voice, lips: presentation]
  MIR --> VIEW[View of the own player]
```

A player and the game move a person in the same way: both write a **wish**, and one mover reads
it. So nothing in the mover, the picture or a session asks who steers. Only the mover turns a body
to where its wish faces. Until 2a gives a place its turn, the picture takes the angle from the wish.

| What | Store | Crate | Step |
| --- | --- | --- | --- |
| Where a person stands and how it is turned | `positions` (today) | `nvsim-world` | 1, turned in 2 |
| Which reference is the body of which player | `players`, a shard per player (D38) | `nvsim-actors` | 1 |
| What a person wants in this tick | `wishes` | `nvsim-actors` | 1 |
| Speed, and whether it stands on something | `motion` | `nvsim-physics` | 1 |
| Health, attributes and skills: a base and what changes it | `values`, by [actor-values](../../specs/actors/actor-values.md) | `nvsim-actors` | 2 |
| Who talks to whom, who leads, what is open | #464 | `nvsim-dialogue` | 2 |
| What a person holds | #440 | `nvsim-items` | 3 |
| The task of the moment and how far it is | `tasks` | `nvsim-ai` | 3 |
| The next points of the route over the ground for paths | `routes` | `nvsim-ai` | 3 |
| Animation, pose, where the head turns, lips, voice | none: presentation | `nvengine-actors`, `nvengine-audio` | 2 |

- **A player's body is a reference made in play**, by the command `Join`, for the first player as
  for the fourth. `Steer` and `Use` name no body: the simulation takes the body of the sender, so
  no player can steer another. A script that means "the player" gets the acting player (P9).
- **A placed person is a record kind of its own** `[documented]` (layout `achr` of
  `nvdata-records`). `nvsim-world` reads `REFR` only, so Task 2a adds it.
- **Use** is one command. `nvsim-actors` checks that the thing is within reach, and a table in
  `Parts` hands it on by the kind of thing: a thing that lies is taken (#440), a person is spoken
  to (#464). Each domain adds its own line in its own file.
- **What an animation asks for:** the row of a person (speed over the ground, on the ground or
  not, how it is turned) and the events of the tick (jumped, landed, used).
- **What an animation may never decide:** where a body is, when something happens, and whether it
  happened. A server without a picture has to give the same game. When a later rule needs a
  moment inside an animation, the simulation reads the time of that mark from the file as data
  when the game starts, and counts ticks itself. Nothing in steps 1 to 5 needs that.
- **Speaking.** Which line is said is state of the conversation. In step 2 a line stays until the
  leader goes on, which is a command. How long a line of the original holds a conversation is
  open (B5).

## Cells that come and go

```mermaid
flowchart TB
  P[Places of all players] --> AT[world.attend]
  AT --> ST[(attended cells: hashed and saved)]
  ST --> RUN[Scripts, people and the mover run there only]
  ST --> ROWS[Row: attended cells]
  ROWS --> WARM[Engine: makes solids on another thread]
  WARM --> CACHE[Solids cache]
  RUN --> CACHE
  CAM[Camera] --> SHOWN[Cells shown, as #422 chooses them]
```

Two sets, and they are not the same. The **shown** cells follow the camera and are presentation
(#422). The **attended** cells are where the simulation acts, and they follow from state alone:

- A cell is attended when it is within the ring of a player: a square of cells around the cell of
  the body, or the one room it is in. The side of the square is a setting that belongs to the save
  and to the session. A cell of the grid is 4096 units wide `[documented]` (claim C2 of
  [cell-world-land](../../specs/records/cell-world-land.md)). How many cells the original runs is
  open (B3). With several players the set is the union of their rings.
- **Only attended cells act.** The mover, people and the `GameMode` blocks run there. One public
  page limits that block to loaded objects `[documented]` (claim C9 of
  [language-script-types-and-blocks](../../specs/script/language-script-types-and-blocks.md)), and
  with real files anything else costs a tick for the whole game. Since #763 the block runs only for
  the references near a player.
- **What stays.** All forms, always. The state of every cell, attended or not: a cell that nobody
  attends keeps what it had and is not stepped, so its hash does not change and it costs nothing
  to compare. Solids and the picture of a cell go when it is far; both come back the same. The
  side of the square is in the save, so a loaded game attends the same cells. The set is saved only
  to know which arrivals were told already, so that the first tick after a load gives no event that
  the game without a load did not have.
- **Hashes and repair.** A shard is one store for one cell (S7). The cell of a moving thing follows
  from its place, which `Sharding::place` (today) already asks for, so a person who crosses an edge
  changes shard in the same tick on every machine. `wishes`, `motion` and `players` have no place
  of their own: they are cut by player, and for other people they are one shard until a
  measurement asks for more.
- **A new door for caches.** Solids of a cell take milliseconds to make, and the simulation has no
  threads. The engine reads from the rows which cells come near, makes their solids on another
  thread with the same pure function, and hands them in with `warm`. That is a way into the
  simulation that is no command, which D18 does not know yet (O1). It carries no state: the
  simulation would have made the same, the key is a digest of what the solids were made from, and
  tests compare both.

## One tick

The order is fixed by `Access` (today). The aims are those of the engine map of #70 for a machine
of six cores, 25 attended cells and 20 people, and those of rows 3 and 4 are new. All are
provisional until a bench has run.

| Order | Part | Owner | Aim |
| --- | --- | --- | --- |
| 1 | Commands apply: `Join`, `Steer`, `Use`, an answer in a conversation | each domain | |
| | `game.players`: who plays, for the quests and the things, before anything of the world | `nvsim-game` | |
| 2 | `time.advance` | #440 | |
| 3 | `world.attend` and `world.discover`: after the commands, so that a player who joined counts, and the places whose marks come near are found | `nvsim-world` | below 0.05 ms |
| 4 | `ai.decide`: tasks and routes become wishes; a set number of routes per tick, the rest waits | `nvsim-ai` | 0.5 ms |
| 5 | `script.game-mode`, alone, in attended cells | #436 | bounded there |
| 6 | `physics.move`: after everything that sets a wish or moves a thing | `nvsim-physics` | 0.8 ms for 50 bodies; a body at rest costs nothing |
| | `physics.fall`: whoever has fallen limp moves on. Who has no health left falls from the next tick on ([bodies-that-fall](bodies-that-fall.md)): `game.dies` looks for them at the end of every tick, also while the world rests | `nvsim-physics`, `nvsim-game` | 0.06 ms for one who falls, 0.6 ms for ten at once; a body at rest costs nothing |
| | `world.doors`: a door that only closes a wall opens and closes (#616), after the mover and before the quests | `nvsim-game` | not measured; no door is looked at where nobody walks and none waits, and the leaf of a door is worked out once in a step at most |
| 7 | Quests, conversations, the refill of containers | #464, #440 | |
| | Solids of a new cell: beside the tick, in it only when late | `nvsim-physics` | 20 ms on another thread |
| | The whole tick, 99 of 100 | | 6 ms, of it 2 ms for `nvsim-physics` |

**The world at rest.** While a conversation runs, the world rests for everybody, alone and in a
session, and every player is in the conversation (P21). A choice in it is a command and needs a
tick, so a pause cannot be a loop that stops. Rest follows from state: from the conversations that
are open or wait, and from the pause menu of a player who is alone, which is a command. So a save
holds them and no flag that could stay behind, and a conversation ends in the tick in which its
leader is gone, also when their link was lost. It counts at once: what runs later in the tick in
which a conversation begins rests already. Rows 2 to 6 obey it, and so does the
refill of containers in row 7. The commands of row 1, answers and what they change in quests go on.
When rest begins, every wish is cleared, and prediction stops: nobody walks on in the picture, and
nobody starts to walk by themselves when the world goes on. Other menus do not stop the time in a session
([co-op.md](co-op.md#what-is-shared-d38)).

## Starting a game

**Today.** Raul hands the engine a launch plan: data folders, archives, plugins, INIs, the saves
folder, the overwrite folder, setting overrides, the text encoding, the path of the ownership
record, the picks and a digest. `check` reads the plugins as a game would. `play` always ends with
exit code 3, because the engine cannot check ownership yet. Raul has no sign-in for a store either:
`raul account` holds the Nexus key.

```mermaid
sequenceDiagram
  participant R as Raul
  participant E as nvengine play
  participant S as Simulation
  R->>E: launch plan
  E->>E: plan fits the disk, record valid, something to draw with
  E-->>R: if not, the reason as an event and the exit code
  E->>S: start from the plugins
  E->>E: window, files of the plan, start screen
  E->>S: Join at the start place, or load a save
  S-->>E: rows of the player and of the attended cells
  E->>E: loading screen until the shown cells have ground
  E-->>R: event: playing
```

| Missing until a player stands in the world | Answer | Task |
| --- | --- | --- |
| The wiring: `nvengine-app` lists seven groups; files, sound, sky, menus and people wait for their line | One function builds a game from a plan or from a made-up world; the example and `play` both call it | 1h |
| The player's own body, and the first cell | `Join` with a place. The simulation waits for nothing; the picture shows a loading screen | 1c, 1d |
| A new game or a save: the contract names neither | The start screen of the engine: continue, new, load, settings, leave | 3d |
| Where a new game begins. That the original begins with a quest and its scripts is a `[hypothesis]`, and running it is far beyond this page | A setting that names a place (P20) | 5f |
| The ownership check in the engine, and the sign-in in Raul | Both are built beside the other steps (P19) | 5e, 5g |

| What is wrong | What the player reads | Ends with |
| --- | --- | --- |
| No valid ownership record | The ownership screen, which names `raul account login` | 3 (today) |
| The plan does not fit the disk | Which file or plugin is gone; `raul play` makes the plan anew | 4 (today) |
| Nothing to draw with | Which graphics system this machine needs | 1, with the reason |
| A damaged or missing plugin, model, texture or sound | The game starts with a placeholder; Raul's check and the run log list them (P6) | goes on |
| The start place is in no plugin | The start screen names it and offers a save | goes on |
| A save does not fit | The load report: what sleeps and what was left out (P7) | goes on |
| The machine cannot keep up | The game runs behind real time (S6) and says so | goes on |

## Building side by side

**Each side codes against a small thing that is there first.** The Task that owns it lands the
type with a fake before the rest, as a first small pull request.

| Between | The thing | Fake | Frees |
| --- | --- | --- | --- |
| The mover and who has a body | `Around` of `nvsim-physics` | A list of bodies | 1b beside 1c |
| `Join` and a reference made in play | The function of `nvsim-world` that a command uses today; 1d adds the space it is in | none needed | 1c beside 1d |
| The record of a placed person | Its layout and form, the first pull request of 2a | A person made by code | 2b beside 2a |
| Simulation and picture of a person | The row of a person | Rows written by hand into `Deltas` | 1f beside 1c |
| Use and what is used | The table of handlers in `Parts` | A handler that records | 2c before #440 and #464 are joined |
| Conversations and screens | The rows of #464 | Rows by hand, drawn as plain text | 2h beside 2d |
| Poses and files | The types of a skin and a track in `nvengine-assets` | A skin of one bone, made by code | 2f and 2g beside 2e |
| Prediction and mover | `step_body` | none needed | 4b right after 1b |
| `play` and ownership | `nvplay_ownership::validate` (today) | The test record that no release can hold | 5f beside 5e and 5g |

**Files that everybody wants, and how to stay out of them.**

| File | Rule |
| --- | --- |
| `crates/nvsim-game/`: `domains/`, `Cargo.toml`, the golden hashes | A domain is built and tested alone, against its own `Around`. Joining is a Task of its own, small, one at a time: 1e, 2d, 3a. The golden hashes become one file per scenario with one line per store, so a new domain adds lines and changes none |
| `engine/crates/nvengine-app/` | Only the last Task of a step edits it. Every engine crate leaves its line out, as #439 and #457 do |
| `crates/nvsim-world/src/position.rs`, `section.rs` | The Tasks in `nvsim-world` go one after the other: #422, 1d, 2a, 5h |
| `crates/nvsim-game/src/parts.rs` | A new table is one Task (2c). A line in a table is in the file of its domain |
| Screens | One file per screen in `engine/crates/nvengine-ui/src/screens/`, found by the build; no new crate and no new area |
| The made-up world | One file per place in `nvengine-testkit` (hills, house, person, quest); a step adds files |
| Lock files | One new dependency in the whole plan: `parry3d`, in 1a |
| `engine/crates/nvengine-render-wgpu/` | #451 holds it; 2f comes after it |
| `docs/features/INDEX.md` | Written by the last Task of a step |

**What a Task needs to build.** `R`: the root workspace only. It never compiles Bevy, and its
checks take minutes. `E`: the engine workspace, without a graphics card. `P`: it draws, and its
test needs a driver, which CI has on macOS and Windows only (#463). Of the 40 Tasks below, 20 are
`R`, 12 `E` and 8 `P`. On one machine of sixteen cores, run any number of `R`, at most three `E`,
and one `P`. A step keeps its `P` Tasks for its end, so the few macOS machines see one at a time.

## Tasks

Size: S is a Task of about a day, M a group of two or three parts, L a group of four or more. "Side
by side" counts the Tasks of a step that can be in work at one time: they share no path, and none
waits for more of another than its first small pull request.

Three Tasks in work stand in front of a step. When one is late, its step goes on with a stand-in:
flat ground made by code for #422, a conversation of two fixed lines for #464, and a world without
scripts for #436.

**Step 1, Walk: 8 Tasks, 5 side by side** (1a then 1b, 1c, 1d, 1f, 1g).

| # | Goal | Paths | Waits for | Size | Risk | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| 1a (#473) | `parry3d` comes in with its switch, and a test shows that 10,000 questions about space give one hash on three systems | `crates/nvsim-physics/` (first files), `Cargo.toml`, `Cargo.lock` | none | S | high: if it fails, way C | R |
| 1b (#473) | Solids of a cell from land and boxes; the mover (walk, slope, step, fall, jump), land first; `physics.move` over `Around`; a bench | `crates/nvsim-physics/`, `catalogue/nvengine/physics/` | 1a | L | medium | R |
| 1c (#474) | Players, bodies and wishes: `Join`, `Leave`, `Steer`, the row of a person, the save | `crates/nvsim-actors/` | none | M | low | R |
| 1d | Attended cells: store, system, row, events; a reference made in play is in a space | `crates/nvsim-world/src/` | #422 | M | medium | R |
| 1e | Join both: `domains/actors.rs`, `domains/physics.rs`, golden hashes per scenario and store | `crates/nvsim-game/` | 1b, 1c, 1d, #436 | S | medium | R |
| 1f | The mirror of bodies, the view of the own player, the actions to walk and look | `engine/crates/nvengine-actors/` | row of 1c | M | low | E |
| 1g | The made-up world to walk in, a scripted player, `DigestBackend` moves here | `engine/crates/nvengine-testkit/`, `engine/crates/nvengine-render/src/digest.rs` | #422 | M | low | E |
| 1h | The wiring of a game, the example `first_walk`, the test of a walk, the feature page | `engine/crates/nvengine-app/`, `engine/crates/nvengine-systest/`, `docs/features/` | 1e, 1f, 1g; it lists #439, #451 and #457 when they are in | M | medium | P |

**Step 2, Meet: 9 Tasks, 6 side by side** (2a, 2b, 2c, 2e, 2f, 2h).

| # | Goal | Paths | Waits for | Size | Risk | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| 2a | A reference turns, a placed person is a reference | `crates/nvsim-world/src/` | 1d | M | medium: the order of the turns is open (B1) | R |
| 2b | What a person is: the form of its record, and `values` by the spec | `crates/nvsim-actors/src/forms/`, `stores/values.rs`, `section.rs` | 1c | M | low | R |
| 2c | `Use`: the command, the reach, the table of handlers | `crates/nvsim-actors/src/commands/`, `crates/nvsim-game/src/parts.rs` | 1e | S | low | R |
| 2d | Join time, quests, conversations and conditions; using a person opens a conversation; the world at rest | `crates/nvsim-game/src/domains/`, `crates/nvsim-time/` | #464, #440, 2c | M | medium | R |
| 2e | Skins and animations as assets of the engine | `engine/crates/nvengine-assets/src/convert/` | #456 | M | medium | E |
| 2f | Skins in the scene and in the backend that draws | `engine/crates/nvengine-render/`, `engine/crates/nvengine-render-wgpu/` | #451, types of 2e | L | high | P |
| 2g | Poses: the animation that fits the row, and soft changes | `engine/crates/nvengine-actors/src/pose/` | 1f, 2e | M | medium | E |
| 2h | Screens: what can be used, the conversation, the pause | `engine/crates/nvengine-ui/src/screens/` | #457, rows of #464 | M | low | E |
| 2i | The example and the test of a person who answers | `engine/crates/nvengine-testkit/`, `engine/crates/nvengine-systest/`, `engine/crates/nvengine-app/` | 2d, 2f, 2g, 2h | S | low | P |

**Step 3, Take and go on: 7 Tasks, 5 side by side** (3a, 3b, 3d, 3e, 3f).

| # | Goal | Paths | Waits for | Size | Risk | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| 3a | Join things; using a thing that lies takes it | `crates/nvsim-game/src/domains/items.rs` | 2d | S | low | R |
| 3b | The few script functions that the made-up quest calls, each as a row with a public source and a body | `crates/nvsim-quests/src/functions/`, `crates/nvsim-items/src/functions/`, `crates/nvdata-script/` | #436, #440, #464 | M | medium | R |
| 3c | Scripts run in attended cells only; the script of a stage runs | `crates/nvsim-script/`, `crates/nvsim-game/src/domains/script.rs` | 1e, 3a, 3b | S | medium | R |
| 3d | Screens: what I hold, the journal, the lists of saves, the load report, the start | `engine/crates/nvengine-ui/src/screens/` | 2h | M | low | E |
| 3e | Saving while playing: a quick save, a save when Raul stops the game (P16), continue | `engine/crates/nvengine-loop/` | 1h | S | low | E |
| 3f | People who walk: tasks (stand, travel, patrol) and routes over the ground for paths. May slip behind step 5 and blocks nothing | `crates/nvsim-ai/` | 1e, 2b | L | high | R |
| 3g | The example and the test: take, the quest goes on, save, leave, go on | as 2i | 3c, 3d, 3e | S | low | P |

**Step 4, Together: 7 Tasks, 4 side by side** (4a, 4b, 4d, 4f).

| # | Goal | Paths | Waits for | Size | Risk | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| 4a | The engine runs a session: the host numbers commands and closes batches, a peer steps what it gets | `engine/crates/nvengine-loop/src/session/` | 1h | M | medium | E |
| 4b | Prediction of the own body | `engine/crates/nvengine-actors/src/predict/` | 1b, 1f | M | medium | E |
| 4c | Other players: `Presence` between ticks, their bodies in the picture | `engine/crates/nvengine-actors/src/others/` | 2g, 4a | S | low | E |
| 4d | The part of each player: shards by player, the character in the save of the session | `crates/nvsim-actors/src/sharding.rs`, `crates/nvsim-coop/` | 1e | M | medium | R |
| 4e | The test of a session: step 3 with two and four players over the made-up bad link of `nvsim-coop` (today), together and far apart, with the cost of a tick | `crates/nvsim-game/tests/`, `crates/nvsim-testkit/` | 3c, 4d | M | medium | R |
| 4f | Screens: host, join with a code, who leads, the votes | `engine/crates/nvengine-ui/src/screens/` | 3d | M | low | E |
| 4g | The example in two windows | as 2i | 4a to 4f | S | low | P |

**Step 5, Your own files: 9 Tasks, 4 side by side** (5a, 5c, 5e, 5g), beside steps 2 to 4.

| # | Goal | Paths | Waits for | Size | Risk | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| 5a | The solid shapes of a model: a spec from the public description, then the reader, its writer for tests and a fuzz target | `specs/nif/`, `crates/nvdata-nif/` | #456 | L | high | R |
| 5b | Solids from those shapes; the box stays for a model without any | `crates/nvsim-physics/src/solids/` | 1b, 5a | M | medium: which kinds meet is open (B4) | R |
| 5c | Measure real files through the lab, on the owner's machine: start, memory, the solids of a cell. It reads them as `check` does and starts no game; the tick is measured after 5e. Numbers only | `crates/nvdev-lab/` | 1e | M | high | R |
| 5d | What 5c finds. Today every store holds a value for every reference of every plugin, and the land of every cell is in memory | `crates/nvsim-core/`, `crates/nvsim-world/` | 5c | L | high | R |
| 5e | The engine checks the ownership record at every start and shows the ownership screen | `engine/crates/nvengine/`, `crates/nvplay-ownership/` | none | M | medium | E |
| 5f | `play` starts a game: window, files, start screen, start place, the failures above | `engine/crates/nvengine/`, `crates/nvplay-contract/` | 1h, 3d, 5e | M | medium | P |
| 5g | Sign-in for Steam and GOG in Raul. A group of its own, with its own design | `crates/raul-store-*/` | owner | L | high | R |
| 5h | Placed objects are turned as the observation says | `crates/nvsim-world/`, `engine/crates/nvengine-world/src/axes.rs` | B1, 2a | S | low | P |
| 5i | `raul play` on a made-up install that can be walked, end to end | `crates/nvdev-synth/`, `crates/nvdev-systest/` | 5f | M | low | P |

## Open points

The owner took four points on 2026-12-25: P18 (collisions), P19 (made-up worlds and real files),
P20 (where a new game begins) and P21 (the world rests in a conversation). Two are provisional and
can change without much work:

- **O1. `warm`, a way into the simulation for caches.** It is allowed for values that the
  simulation would have made itself, stands in the list of the check of D18, and tests compare both.
- **O2. The cost of players who are far apart.** Four players can attend four times the cells. 4e
  measures it; above the aim, the session makes the ring of each smaller for the cells that are
  attended from then on.

## For observation

Only the running game, or the player's files read as data, can answer these. Until then the code
has a value of ours, marked `[hypothesis]`. Those that need the running game wait for the capture
machine (#52).

- **B1. The order and the unit of the three turns of a placed object, and which way the axes
  point.** The requests exist: `placed-rotation-order`, `placed-rotation-unit`,
  `placed-axes-from-map-bounds`. Recommended first: without them step 5 shows a world of unturned
  things.
- **B2. A body:** speed of walking and running, height of a jump, the pull of the ground, the
  highest step, the steepest slope. One request each; they can share one recording.
- **B3. How many cells around the player act, and what acts in them.** Until then a square of five
  by five, as a setting.
- **B4. Which kinds of solid shape meet which.** Until then every shape of a thing that rests is
  solid for a body.
- **B5. How long a spoken line holds a conversation.** Until then a line stays until the leader
  goes on.
- **B6. Which record or setting names the place where a new game begins.** The player's files
  read as data may answer it (rung 2).

## Sources

- Rapier: [determinism](https://rapier.rs/docs/user_guides/rust/determinism),
  [character controller](https://rapier.rs/docs/user_guides/rust/character_controller),
  [serialization](https://rapier.rs/docs/user_guides/rust/serialization) and
  [scene queries](https://rapier.rs/docs/user_guides/rust/scene_queries), for version 0.36, read
  2026-12-25. `rapier3d` 0.36.1 of 2026-10-10 and `parry3d` 0.31.1 of 2026-09-18, both Apache-2.0,
  by crates.io. The [features of `parry3d`](https://docs.rs/crate/parry3d/latest/features) name
  what `enhanced-determinism` switches on. Not found: a page that promises equal results for
  `parry3d` alone, or one that says a loaded world of Rapier goes on like one never saved.
- Avian 0.8.0 depends on Bevy 0.20, by [docs.rs](https://docs.rs/crate/avian3d/latest).
- Solid shapes in models: [collision settings of the Blender add-on of
  NifTools](https://blender-niftools-addon.readthedocs.io/en/latest/user/features/collisions/collision_settings.html).
- The engine maps of #69 to #72 (not merged on this day), the READMEs of the crates named here,
  and the Tasks #422 to #464.
