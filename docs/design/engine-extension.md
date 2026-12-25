# Engine extension architecture

Status: draft for the owner's review, 2026-12-23, Task #114 of epic #113. The decisions D1 to D33
are in the [README](README.md#decisions); the lessons L1 to L12 are in
[upstream-structure-2026-12-22.md](../research/upstream-structure-2026-12-22.md). A type marked
`today` exists in the code; every other name is a proposal.

## The one rule

**The simulation owns every value that a script, a save, a co-op peer or a test can observe.** The
engine owns only what exists between two frames: asset handles, GPU state, audio voices, draw
state. Bevy ECS holds a mirror of the simulation, written through one `Mirror` per domain and by
nothing else. (D1, D15, lesson L1)

Everything outside the simulation talks to it in three ways only:

| Direction | Way | Who uses it |
|---|---|---|
| In | **Commands**: typed requests to change state, checked and applied at one point in the tick (D8) | Player input, console, code mods, the DLL host bridge, co-op peers, the lab, the editor |
| Out | **Events** after the step, and **projections**: read-only views of forms and references (D8) | Engine mirror, code mods, scripts, co-op replication, UI, the lab |
| Inside the step | **Modifier hooks**: pure, ordered, budgeted value functions from a fixed catalogue (D9) | Code mods, extender rows that need it |

Script bodies run inside the step through the function table (seam 1) and reach the simulation
through capability traits (D11), not through commands. Their writes call the same domain functions
that apply commands, so there is one write path (D13). Commands are for writers outside the step.

The simulation steps at a fixed tick whose rate is a setting, and rendering interpolates between
two ticks (D14). A new game makes 60 ticks per second, and a frame makes at most 5 of them (S6).

## Layers

```mermaid
flowchart TB
  subgraph RT["Runtime extension"]
    DM[Data mods: plugins, archives, loose files]
    CM[Code mods: WASM / Luau]
    DLL[Extender plugin DLLs]
  end
  subgraph ENG["engine/ workspace"]
    APP[nvengine-app: plugin groups]
    BR[Bridge crates: one Mirror per domain]
    RND[nvengine-render: RenderBackend seam]
    CMH[nvengine-codemod: host, permissions, budgets]
    DLH[nvengine-dllhost: separate process]
  end
  subgraph ROOT["root workspace, headless"]
    GAME[nvsim-game: joins the domains, registrations only]
    SIM[nvsim-*: one crate per domain, its systems and stores]
    COOP[nvsim-coop, nvsim-net: order, hashes, repair]
    SAVE[nvsim-save: the engine's save format]
    CMD[nvsim-core: SimWorld, SimLoop, Schedule, stores, gate, event log, hook catalogue, ids]
    FT[nvsim-script: FunctionTable rows + bodies, capability traits]
    DATA[nvdata-*: readers, VFS, resolve, FormId/FormKey]
    PLAY[nvplay-contract: LaunchPlan, describe]
  end
  RAUL[Raul: drives the engine as a program]

  DM --> DATA
  CM --> CMH
  DLL --> DLH
  DLH -- dllhost-proto --> CMH
  CMH -- Commands / hook results --> CMD
  CMD -- Events / Projections --> CMH
  GAME --> SIM
  GAME --> CMD
  SIM --> CMD
  COOP -- ordered commands, repairs --> CMD
  CMD --> SAVE
  SIM --> SAVE
  GAME --> SAVE
  SAVE --> DATA
  SIM --> FT
  SIM --> DATA
  BR -- reads events + projections --> CMD
  BR -- input as Commands --> CMD
  APP --> BR & RND & CMH
  RND --> BR
  RAUL -- nvplay-contract --> PLAY
  APP --> PLAY
```

`nvsim-core` is a new crate: the mechanics that every `nvsim` crate shares (the command envelope
and its source, permissions and the gate, the event log, the hook catalogue, the stores, the
schedule, the world and its loop, the ids of mods and of forms made at run time). It stays generic:
`SimWorld` and `SimLoop` take the command and the event of a game as parameters and name no domain.
Each `nvsim-<domain>` crate owns its own command, event and hook types (D12).

`nvsim-game` joins them (S1). Every domain crate depends on `nvsim-core`, so the joined `Command`
and `Event` cannot live there. `nvsim-game` has one file per domain, found by the build as
[extension-points.md](../extension-points.md) describes, and holds registrations only: the joined
enums, the stores and systems of each domain, and the function that hands a command to its domain.
It holds no rule. `CreateForm` and `FormDef` are joined there in the same way, because their
variants belong to domains too (S11).

## Core types

```mermaid
classDiagram
  direction LR

  class SimLoop {
    +advance(wall: Duration) Vec~StepReport~
    +queue(env: CommandEnvelope)
  }
  class SimWorld {
    +step(commands: CommandBatch) StepReport
    +repair(shard: ShardSnapshot) RepairReport
    +shard_hashes() ShardHashes
    +subscribe(spec: ProjectionSpec) (SubscriptionId, EventSeq)
    +project(id: SubscriptionId) ProjectionDelta
    +events() &EventLog
    +save(w: SaveWriter)
    +load(r: SaveReader)
  }
  class Schedule {
    +add(system: Box~dyn SimSystem~)
    +order() Vec~SystemId~
  }
  class SimSystem {
    <<trait>>
    +id() SystemId
    +access() Access
    +run(ctx: SystemCtx)
  }
  class Access {
    +reads: Vec~StoreId~
    +writes: Vec~StoreId~
    +hooks: Vec~HookId~
    +runs_scripts: bool
  }
  class Command {
    <<generated enum, nvsim-game>>
    Actor(ActorCommand)
    Inventory(InventoryCommand)
    Quest(QuestCommand)
    World(WorldCommand)
    ModData(ModDataCommand)
    CreateForm(CreateFormCommand)
  }
  class CommandEnvelope {
    +source: CommandSource
    +seq: u64
    +tick: Tick
    +command: Command
  }
  class CommandBatch {
    +tick: Tick
    +ordered: Vec~CommandEnvelope~
  }
  class Origin {
    <<enum>>
    Command(CommandSource, seq)
    Script(FormId)
    System(SystemId)
  }
  class CommandSource {
    <<enum>>
    Input
    Console
    CodeMod(ModId)
    DllHost(ModId)
    Peer(PeerId)
    Lab
    Editor
  }
  class Gate {
    <<trait>>
    +check(env: &CommandEnvelope) Result~(), Refusal~
  }
  class Grants {
    +of(source: CommandSource) GrantSet
  }
  class Event {
    <<generated enum, nvsim-game>>
    one variant per domain crate
  }
  class EventLog {
    +since(cursor: EventSeq) Result~Iter~EventRecord~, Expired~
  }
  class EventRecord {
    +tick: Tick
    +seq: EventSeq
    +cause: Option~EventSeq~
    +origin: Origin
    +event: Event
  }
  class ProjectionSpec {
    +kind: ProjectionKind
    +scope: Scope
  }
  class ProjectionDelta {
    <<owned data>>
    +tick: Tick
    +added: Vec~Row~
    +changed: Vec~Row~
    +removed: Vec~FormId~
    +full: bool
  }
  class HookCatalogue {
    +register(hook: HookId, mod: ModId, f: HookFn)
    +apply~T~(hook: HookId, input: T) HookResult~T~
  }
  class HookId {
    <<generated enum>>
    one variant per modifiable rule, with its spec
  }
  class FormId {
    <<today, 64 bits, one session>>
    plugin slot and local id, slot 255 for run time
  }
  class StableKey {
    <<enum, saves and network>>
    Plugin(FormKey)
    RunTime(LocalId)
  }
  class FormKey {
    <<today>>
    +plugin: PluginKey
    +local: LocalId
  }
  class RunTimeForms {
    +next: LocalId
    +creator(id: FormId) Creator
  }
  class Creator {
    <<enum>>
    Engine
    Mod(ModId)
    Player(PeerId)
  }
  class ModDataStore {
    +schema(mod: ModId, s: DataSchema)
    +get(mod: ModId, form: Option~FormId~, key: DataKey) Option~Value~
    +apply(cmd: ModDataCommand)
  }

  SimWorld *-- Schedule
  Schedule o-- SimSystem
  SimSystem --> Access
  SimLoop *-- SimWorld
  SimWorld ..> CommandBatch : consumes
  CommandBatch o-- CommandEnvelope
  CommandEnvelope --> Command
  CommandEnvelope --> CommandSource
  SimWorld ..> Gate : checks every envelope
  Gate <|.. Grants
  EventRecord --> Origin
  SimWorld --> EventLog : writes
  EventLog o-- EventRecord
  EventRecord --> Event
  SimWorld --> ProjectionSpec : subscriptions
  SimWorld ..> ProjectionDelta : answers
  SimWorld *-- HookCatalogue
  HookCatalogue --> HookId
  SimWorld *-- ModDataStore
  StableKey --> FormKey
  StableKey ..> FormId : resolved at load
  SimWorld *-- RunTimeForms
  RunTimeForms --> Creator
```

Notes:

- The length of a tick is fixed inside the simulation. `SimLoop` turns wall time into a number of
  ticks and is the only caller of `step`, `load` and `repair`. The engine, a headless server and
  the lab each own a `SimLoop`, so all of them step the same way. (D14)
- `seq` counts the commands of one source. A batch has one fixed order: commands of
  players first, then of mods in the order of the mods, then the rest, and `seq` within one source.
  In a session the host makes that order. An envelope that arrives twice is dropped.
- `Access` lets the `nvsim` schedule, not Bevy's, order systems deterministically. A system that
  may run a script or a hook runs alone, because nobody can say beforehand what that touches. (L11)
- `Gate` is the one place where permission is checked, whatever the source. `Permission` and
  `Grants` live in `nvsim-core`. The grants are the gate of a game, so nobody can ask without them. A refusal goes to the sender and to the run log, not to the event
  log, where other mods could read it. (D8)
- Every command gets exactly one answer (S10): `Applied { tick, created }`, with the tick in which
  it was applied and the id of the form it made, when it made one; `Refused`, with the reason; or
  `Dropped`, when its source sent more in one tick than its limit allows.
- `Origin` travels with every write into the domain functions and ends up on the event, so a change
  by a script can be told from one by a player or a mod. (D13)
- `FormId` names every form and reference inside a session, from a plugin or made at run time, as
  [ADR 0049](../adr/0049-no-fixed-limit-on-plugins-and-mods.md) decides. Saves and the network use
  `StableKey`, because a place in the load order can change.
- A hook that fails passes its input on unchanged, and `HookResult` says so.
- `EventLog` is one list for all domains, in the order things happened. `seq` never repeats within
  a session; `cause` names the event that led to this one, when there is one. Readers keep their
  own position and filter by kind. The log keeps a fixed number of ticks; a reader that fell
  further behind gets `Expired` and subscribes again. (D17)
- `ProjectionDelta` is owned data: a row is a plain copy, and only rows that somebody subscribed to
  are built. The first delivery, and the first after a load, is `full`; after that only changes are
  sent. `subscribe` returns the position in the event log that the first delivery matches. The
  engine, WASM and Luau mods, co-op and tests receive the same type. (D16)
- `RunTimeForms` hands out the ids of forms made at run time and remembers who made each one. The
  ids have 24 bits, so an id is used again only after a load, when nothing in the save refers to
  it. An id is given when the command is applied or the script runs, never earlier, so every
  machine gives the same one. The counter and the list of free ids are part of the hashed state,
  which finds a machine where they differ, and of the snapshot for a player who joins; only the
  load of a save frees ids, and joining does not. When no id is left, creating a form is refused
  like any other command. (L8)
- A save is made only at the end of a tick, after its events were delivered. Its section `core`
  holds the tick rate, the tick, the inbox (the last `seq` of every source and the commands already
  waiting) and the number of the next event, so that no position in the event log of before a load
  is taken for one after it (S5). After a load every subscription starts again.

## Co-op: every peer runs, the host corrects (D27)

```mermaid
sequenceDiagram
  participant P as Peer
  participant H as Host
  P->>H: own commands
  H->>H: check, put in order for tick N+k
  H-->>P: CommandBatch for tick N+k
  Note over P,H: both step the same batch
  H-->>P: shard hashes, every few ticks
  P->>P: compare with own hashes
  P->>H: ask for the shards that differ, as they are after tick F
  P->>P: step up to F, then wait
  H-->>P: ShardSnapshot after F
  P->>P: repair, catch up, then the changed rows reach the mirror
```

- The aim is that equal batches give equal results; the hashes catch what does not. Values are
  rounded before hashing, so a last-bit difference in a float is not a repair. The hash is SHA-256,
  and a field that is rounded states its step next to the field (S7).
- `repair` writes state and emits no gameplay event. What the original event led to is already part
  of the repaired state, so scripts and mods do not run a second time. It writes through the
  stores like everything else, so their marks show it to readers, to the next hash and to a save.
- A repair never comes too late. The peer asks for the state after a tick F that is a little ahead,
  goes on until it has stepped F, and waits there. The host answers when it has stepped F itself.
  The peer sets the shards, then steps several ticks in one frame until it has caught up. So a
  repair never undoes newer commands, and only the peer that drifted waits, for about the time a
  message takes. When the host was already past F, its answer names the later tick, and the peer
  steps to that one first.
- A value at the edge of a rounding step can cause a repair that was not needed. That costs a
  little bandwidth and changes nothing else.
- Every peer has an event log of its own. It is not sent, and nothing may compare `seq` between
  peers.
- A peer shows its own movement and actions at once and takes them back when the host disagrees.
  That prediction lives in the engine, is kept by the `seq` of the command it belongs to, and never
  writes to the simulation. The host answers every command with accepted or refused.
- The detail, such as the size of a shard and how often hashes are sent, belongs to the co-op page.

## The engine mirror (D15)

Each domain implements one small trait. One generic plugin runs it: it subscribes, applies the
delta and keeps the index from form to entity.

```mermaid
classDiagram
  direction LR
  class Mirror {
    <<trait>>
    +Row: owned projection row
    +spec() ProjectionSpec
    +components() ComponentSet
    +parents() Vec~MirrorId~
    +spawn(row: &Row, index: &MirrorIndices, out: &mut MirrorWriter~Self~) Entity
    +update(entity: Entity, old: &Row, new: &Row, index: &MirrorIndices, out: &mut MirrorWriter~Self~)
    +remove(entity: Entity, out: &mut MirrorWriter~Self~)
  }
  class MirrorPlugin~M~ {
    <<Bevy plugin>>
    +build(app: &mut App)
  }
  class MirrorIndices {
    <<resource, one for all mirrors>>
    +entity(key: FormId) Option~Entity~
  }
  class RowHistory~M~ {
    <<resource>>
    +previous(key: FormId) Option~Row~
    +current(key: FormId) Option~Row~
  }
  class ActorMirror
  class ItemMirror
  class DoorMirror
  class ProjectionDelta {
    <<owned data>>
  }
  Mirror <|.. ActorMirror
  Mirror <|.. ItemMirror
  Mirror <|.. DoorMirror
  MirrorPlugin --> Mirror : runs
  MirrorPlugin --> MirrorIndices
  MirrorPlugin *-- RowHistory
  MirrorPlugin ..> ProjectionDelta : applies
```

- When one frame holds several ticks, `MirrorPlugin` applies the deltas of all of them, the oldest
  first, before anything is drawn. So it never falls behind.
- All mirrors share one index, so an item can find the entity of the actor that holds it. Each tick
  the removals of all mirrors are applied first, children before parents, then the additions,
  parents before children, then the changes. `parents` gives that order.
- `RowHistory` keeps the previous and the current row, so rendering interpolates between two ticks
  without asking the simulation. (D14)
- A `Mirror` receives rows and a `MirrorWriter`, never the `SimWorld`, so it cannot change the
  simulation. The writer takes only the components that `components` names.
- When something does not fit the trait, it is a hand-written system that reads the same delta. It
  is named in the list of exceptions of the check below, with a reason.

### How the rule is enforced (D18)

| Part | Checked by |
| --- | --- |
| Outside `nvsim`, state changes only through commands | The compiler: `SimWorld` has no public access for writing except `step`, `load` and `repair` |
| Only `SimLoop` calls `step`, `load` and `repair` | `cargo xtask lint` |
| Every Bevy component and resource in an engine crate is marked `mirror` or `presentation`, with the line `// state: mirror` or `// state: presentation` directly above the type (S9) | `cargo xtask lint` |
| A type marked `mirror` is written only by its `Mirror` or a listed exception | `cargo xtask lint`, which looks for mutable queries of it and for inserting or removing it through `Commands` |
| A type marked `presentation` really holds nothing that a script, save, peer or test can observe | Review, as a line in the checklist |

The lint reads the source text, which is why the mark is a comment line and not an attribute. A
mutable access hidden behind a type alias or a macro escapes it. Review covers that too.

## Capability traits (D11)

Replaces `nvsim_script::Host::extension` (in the code today). One small trait per domain; a body or
system asks for the traits it needs.

The traits live in `nvsim-script`, one file each, and the crate of a domain implements its own
(S2). `BodyCtx` names all of them and the domain crates register their bodies in `nvsim-script`, so
a trait in the crate of its domain would make a circle.

```mermaid
classDiagram
  class Host {
    <<trait, today>>
    +log(line)
    +extension(TypeId) Option~dyn Any~
  }
  class Log {
    <<trait>>
    +log(line: &str)
  }
  class Ui {
    <<trait>>
    +show_message(id: MessageId, args: Values)
  }
  class Sound {
    <<trait>>
    +play(sound: FormKey, at: Option~FormId~)
  }
  class ActorOps {
    <<trait>>
    the domain functions that also apply commands
  }
  class NullUi
  class RecordingUi
  class EventUi {
    <<the one bridge: writes an event>>
  }
  Ui <|.. NullUi
  Ui <|.. RecordingUi
  Ui <|.. EventUi
  class BodyCtx {
    +log: &mut dyn Log
    +origin: Origin
    +acting: Option~PlayerId~
    +world: &SimView
    +actors: Option~&mut dyn ActorOps~
    +ui: Option~&mut dyn Ui~
    +sound: Option~&mut dyn Sound~
  }
  BodyCtx --> ActorOps
  BodyCtx --> Log
  BodyCtx --> Ui
  BodyCtx --> Sound
```

Rule: every capability trait has a null fake, a recording fake (in the family testkit) and exactly
one bridge. A row of the function table names the capabilities its body needs, so a missing
capability is found when the table is built, not at the call. (L2, L3)

The one bridge of `Ui` and of `Sound` puts an event in the event log, and the engine reads it there
(S3). So it lives in the simulation and needs no engine, and a headless server and a test have the
same bridge as the game. [engine-side.md](engine-side.md#audio-and-video) says what the engine
does with the event.

The engine bridge of `Log` writes to the run log with the script or mod as a field; see
[logging.md](logging.md).

## Code mods

The manifest, the runtimes, permissions, budgets, saved data and versions are on their own page,
[code-mods.md](code-mods.md).

## One tick

```mermaid
sequenceDiagram
  participant E as Engine or headless server
  participant S as SimWorld
  participant G as Gate
  participant M as CodeModHost
  E->>S: SimLoop steps with the batch for this tick
  S->>G: check each envelope
  G-->>S: accepted, or refused with a reason to the sender
  S->>S: apply commands, then run systems in schedule order
  S->>M: modifier hooks during systems (budgeted)
  M-->>S: hook results
  S-->>E: StepReport, event log, projection deltas
  E->>M: deliver subscribed events and deltas
  M-->>E: commands for the next tick
  E->>E: MirrorPlugin applies the deltas to the ECS
```

Commands that mods send in tick N apply at the start of tick N+1, so every peer and every replay
applies the same commands at the same point. In a session they pass through the host first, which
puts them in order; the tick is then N+k, where k covers the delay of the network.

## Open questions

None on this page. Q-D to Q-G were answered as D15 to D18, and the points that the first code
needed as S1 to S3, S9 and S10. Logging has its own page,
[logging.md](logging.md).
