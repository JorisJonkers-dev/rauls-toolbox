# Engine extension architecture

Status: draft for the owner's review, 2026-12-23, Task #114 of epic #113. The decisions D1 to
D22 are in the [README](README.md#decisions); the lessons L1 to L12 are in
[upstream-structure-2026-12-22.md](../research/upstream-structure-2026-12-22.md). A type marked
`today` exists in the code; every other name is a proposal.

## The one rule

**The simulation owns every value that a script, a save, a co-op peer or a test can observe.**
The engine owns only what exists between two frames: asset handles, GPU state, audio voices,
draw state. Bevy ECS holds a mirror of the simulation, written through one `Mirror` per domain
and by nothing else. (D1, D15, lesson L1)

Everything outside the simulation talks to it in three ways only:

| Direction | Way | Who uses it |
|---|---|---|
| In | **Commands**: typed requests to change state, checked and applied at one point in the tick (D8) | Player input, console, code mods, the DLL host bridge, co-op peers, the lab, the editor |
| Out | **Events** after the step, and **projections**: read-only views of forms and references (D8) | Engine mirror, code mods, scripts, co-op replication, UI, the lab |
| Inside the step | **Modifier hooks**: pure, ordered, budgeted value functions from a fixed catalogue (D9) | Code mods, extender rows that need it |

Script bodies run inside the step through the function table (seam 1) and reach the
simulation through capability traits (D11), not through commands. Their writes call the same
domain functions that apply commands, so there is one write path (D13).

The simulation steps at a fixed tick whose rate is a setting, and rendering interpolates between
two ticks (D14).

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
    SIM[nvsim-*: SimWorld, Schedule, systems, capability traits]
    CMD[nvsim-core: envelope, gate, event log, hook catalogue, ids]
    FT[nvsim-script: FunctionTable rows + bodies]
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
  SIM --> CMD
  SIM --> FT
  SIM --> DATA
  BR -- reads events + projections --> CMD
  BR -- input as Commands --> CMD
  APP --> BR & RND & CMH
  RND --> BR
  RAUL -- nvplay-contract --> PLAY
  APP --> PLAY
```

`nvsim-core` is a new crate: the mechanics that every `nvsim` crate shares (the command
envelope and its source, the gate, the event log, the hook catalogue, the ids of mods and of
forms made at run time). Each `nvsim-<domain>` crate owns its own command, event and hook
types; a generated enum joins them, one file per domain, found by the build as
[extension-points.md](../extension-points.md) describes (D12).

## Core types

```mermaid
classDiagram
  direction LR

  class SimWorld {
    +step(dt: SimTime, commands: CommandBatch) StepReport
    +subscribe(spec: ProjectionSpec) SubscriptionId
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
  }
  class Command {
    <<generated enum>>
    Actor(ActorCommand)
    Inventory(InventoryCommand)
    Quest(QuestCommand)
    World(WorldCommand)
    ModData(ModDataCommand)
    CreateForm(CreateFormCommand)
  }
  class CommandEnvelope {
    +source: CommandSource
    +tick: Tick
    +command: Command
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
    +check(env: &CommandEnvelope, grants: &Grants) Result~(), Refusal~
  }
  class Event {
    <<generated enum>>
    one variant per domain crate
  }
  class EventLog {
    +since(cursor: EventSeq) Iter~EventRecord~
  }
  class EventRecord {
    +tick: Tick
    +seq: EventSeq
    +cause: Option~EventSeq~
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
    +removed: Vec~FormKey~
  }
  class HookCatalogue {
    +register(hook: HookId, mod: ModId, f: HookFn)
    +apply~T~(hook: HookId, input: T) T
  }
  class HookId {
    <<generated enum>>
    one variant per modifiable rule, with its spec
  }
  class FormKey {
    +plugin: PluginName
    +local: u32
  }
  class RuntimeFormKey {
    +origin: FormOrigin
    +serial: u64
  }
  class FormOrigin {
    <<enum>>
    Engine
    Mod(ModId)
    Peer(PeerId)
  }
  class ModDataStore {
    +schema(mod: ModId, s: DataSchema)
    +get(mod: ModId, form: FormKey, key: DataKey) Option~Value~
    +apply(cmd: ModDataCommand)
  }
  class Replicated {
    <<trait>>
    +export_fields() Vec~Field~
    +shard_hashes() ShardHashes
    +apply_delta(d: Delta) ApplyReport
  }

  SimWorld *-- Schedule
  Schedule o-- SimSystem
  SimSystem --> Access
  SimWorld ..> CommandEnvelope : consumes
  CommandEnvelope --> Command
  CommandEnvelope --> CommandSource
  SimWorld ..> Gate : checks every envelope
  SimWorld --> EventLog : writes
  EventLog o-- EventRecord
  EventRecord --> Event
  SimWorld --> ProjectionSpec : subscriptions
  SimWorld ..> ProjectionDelta : answers
  SimWorld *-- HookCatalogue
  HookCatalogue --> HookId
  SimWorld *-- ModDataStore
  RuntimeFormKey --> FormOrigin
  SimWorld ..|> Replicated
```

Notes:

- `SimTime` is owned by the simulation and advances one fixed tick per step; the engine feeds
  wall time and the simulation decides how many ticks to run. Co-op and lab scenarios step
  the same way. (D14)
- `Access` lets the `nvsim` schedule, not Bevy's, order systems deterministically. (L11)
- `Gate` is the one place where permission is checked, whatever the source. (D8)
- `EventLog` is one list for all domains, in the order things happened. `seq` never repeats
  within a session; `cause` names the event that led to this one, when there is one. Readers
  keep their own position and filter by kind. (D17)
- `ProjectionDelta` is owned data: a row is a plain copy, and only rows that somebody subscribed
  to are built. After the first delivery only changes are sent. The engine, WASM and Luau mods,
  co-op and tests receive the same type. (D16)
- `RuntimeFormKey` gives forms created at run time a key that survives saves and replication.
  (L8)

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
    +spawn(row: &Row, ecs: &mut Commands) Entity
    +update(entity: Entity, old: &Row, new: &Row, ecs: &mut Commands)
    +remove(entity: Entity, ecs: &mut Commands)
  }
  class MirrorPlugin~M~ {
    <<Bevy plugin>>
    +build(app: &mut App)
  }
  class MirrorIndex~M~ {
    <<resource>>
    +entity(form: FormKey) Option~Entity~
    +rows(form: FormKey) previous and current Row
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
  MirrorPlugin *-- MirrorIndex
  MirrorPlugin ..> ProjectionDelta : applies
```

- The index keeps the previous and the current row, so rendering interpolates between two ticks
  without asking the simulation. (D14)
- A `Mirror` receives rows and the ECS, never the `SimWorld`, so it cannot change the simulation.
- When something does not fit the trait, it is a hand-written system that reads the same delta.
  It is named in the list of exceptions of the check below, with a reason.

### How the rule is enforced (D18)

| Part | Checked by |
| --- | --- |
| Outside `nvsim`, state changes only through commands | The compiler: `SimWorld` has no public access for writing except `step` and `load` |
| Only the crate that owns the loop calls `step` and `load` | `cargo xtask lint` |
| Every Bevy component and resource in an engine crate is marked `mirror` or `presentation` | `cargo xtask lint` |
| A type marked `mirror` is written only by its `Mirror` or a listed exception | `cargo xtask lint`, which looks for mutable queries of it |
| A type marked `presentation` really holds nothing that a script, save, peer or test can observe | Review, as a line in the checklist |

The lint reads the source text, so a mutable access hidden behind a type alias or a macro escapes
it. Review covers that too.

## Capability traits (D11)

Replaces `nvsim_script::Host::extension` (in the code today). One small trait per domain, owned
by the `nvsim` crate of that domain; a body or system asks for the traits it needs.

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
    +play(sound: FormKey, at: Option~FormKey~)
  }
  class NullUi
  class RecordingUi
  class EngineUi {
    <<engine bridge>>
  }
  Ui <|.. NullUi
  Ui <|.. RecordingUi
  Ui <|.. EngineUi
  class BodyCtx {
    +log: &mut dyn Log
    +world: &SimView
    +commands: &mut CommandSink
    +ui: Option~&mut dyn Ui~
    +sound: Option~&mut dyn Sound~
  }
  BodyCtx --> Log
  BodyCtx --> Ui
  BodyCtx --> Sound
```

Rule: every capability trait has a null fake, a recording fake (in the family testkit) and
exactly one engine bridge. A row of the function table names the capabilities its body needs,
so a missing capability is found when the table is built, not at the call. (L2, L3)

The engine bridge of `Log` writes to the run log with the script or mod as a field; see
[logging.md](logging.md).

## Code mods

```mermaid
classDiagram
  class ModManifest {
    +id: ModId
    +version: Version
    +license: SpdxExpr
    +runtime: RuntimeKind
    +requires: Vec~InterfaceReq~
    +depends: Vec~ModDependency~
    +permissions: Vec~Permission~
    +subscriptions: Vec~EventKind~
    +projections: Vec~ProjectionSpec~
    +hooks: Vec~HookId~
    +data_schemas: Vec~DataSchema~
    +functions: Vec~FunctionRow~
    +budget: Option~Budget~
  }
  class InterfaceReq {
    +package: PackageName
    +version: VersionReq
  }
  class ModRuntime {
    <<trait, today>>
    +load(manifest, program) ModInstance
  }
  class ModInstance {
    <<trait, today>>
    +on_events(events: &[EventRecord], changes: &[ProjectionDelta]) Vec~Command~
    +on_hook(hook: HookId, input: Value) Value
    +call_function(row: FunctionId, args: Values) Value
    +save_state() Bytes
    +load_state(bytes: Bytes)
  }
  class CodeModHost {
    <<today>>
    +load(manifest, program)
    +deliver(events) Vec~CommandEnvelope~
  }
  class WasmRuntime
  class LuauRuntime
  class DllHostBridge {
    <<adapter over dllhost-proto>>
  }
  ModRuntime <|.. WasmRuntime
  ModRuntime <|.. LuauRuntime
  CodeModHost --> ModRuntime
  CodeModHost --> ModManifest
  ModRuntime ..> ModInstance : creates
  ModManifest --> InterfaceReq
  DllHostBridge ..> CodeModHost : registers rows, sends commands
```

- The WIT interface is one package per capability (`nvengine:actors@x.y`, `nvengine:inventory@x.y`,
  …) and one guest world; a manifest names the versions it needs. (D11)
- Function rows that a mod declares join the function table under the mod's origin; WIT
  bindings for engine rows are generated from the table. (D2, D10)
- A mod's state is saved as one section of the engine save, keyed by mod id and version. (D10)

## One tick

```mermaid
sequenceDiagram
  participant E as Engine (Bevy)
  participant S as SimWorld
  participant G as Gate
  participant M as CodeModHost
  E->>S: step(dt, commands from input, console, peers)
  S->>G: check each envelope
  G-->>S: accepted / refused (refusals become events)
  S->>S: apply commands, then run systems in schedule order
  S->>M: modifier hooks during systems (budgeted)
  M-->>S: hook results
  S-->>E: StepReport, event log, projection deltas
  E->>M: deliver subscribed events and deltas
  M-->>E: commands for the next tick
  E->>E: MirrorPlugin applies the deltas to the ECS
```

Commands that mods send in tick N apply at the start of tick N+1, so every peer and every replay
applies the same commands at the same point.

## Open questions

None on this page. Q-D to Q-G were answered as D15 to D18. Logging has its
own page, [logging.md](logging.md).
