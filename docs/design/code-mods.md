# Code mods

Status: draft for the owner's review, 2026-12-23, Task #114 of epic #113. Decisions D9 to D11 and
D23 to D33 are in the [README](README.md#decisions). The core types it uses (`Command`,
`EventRecord`, `ProjectionDelta`, `SimKey`) are in [engine-extension.md](engine-extension.md#core-types).
A type marked `today` exists in the code, though a member shown on it may be new; every other
name is a proposal.

## The rules

1. **A mod reads at once and writes later.** A call that only reads is answered in the call.
   Anything that changes the game becomes a command, checked by the gate and applied at the next
   tick (D23).
2. **A mod remembers nothing by itself.** What must last goes into the mod data store of the
   simulation. The mod's own memory is scratch space that the host may clear between calls (D28).
3. **A mod has only what its manifest names and the player granted.** No files, no network, no
   clock (D24).
4. **A failing mod costs one call, not the game** (D26).

## Types

```mermaid
classDiagram
  direction LR
  class ModManifest {
    <<today>>
    +id: ModId
    +version: Version
    +license: SpdxExpr
    +runtime: RuntimeKind
    +requires: Vec~InterfaceReq~
    +depends: Vec~ModDependency~
    +permissions: Vec~Permission~
    +subscriptions: Vec~EventSpec~
    +projections: Vec~ProjectionSpec~
    +hooks: Vec~HookId~
    +data: Vec~DataSchema~
    +functions: Vec~FunctionRow~
    +budget: Option~Budget~
  }
  class InterfaceReq {
    +package: PackageName
    +version: VersionReq
  }
  class EventSpec {
    +kind: EventKind
    +scope: Scope
  }
  class Grants {
    +of(mod: ModId) GrantSet
    +covers(m: &ModManifest) Result~(), Vec~Permission~~
  }
  class GrantSet {
    +program: Digest
    +permissions: Vec~Permission~
  }
  class CodeModHost {
    <<today>>
    +load(manifest, program) Result~(), LoadError~
    +deliver(events, changes) Vec~CommandEnvelope~
    +run_hook(hook: HookId, input: Value) HookResult
    +call_row(row: FunctionId, args: Values) Result~Value, CallError~
  }
  class ModRuntime {
    <<trait, today>>
    +load(manifest, program) ModInstance
  }
  class ModInstance {
    <<trait, today>>
    +on_events(events, changes) Vec~Command~
    +on_hook(hook: HookId, input: Value) Value
    +call_function(row: FunctionId, args: Values) Value
    +migrate(from: SchemaVersion, old: Values) Values
  }
  class HostCalls {
    <<trait, today>>
    +call(row: FunctionId, args: Values) Result~Value, CallError~
    +data(key: DataKey, form: Option~SimKey~) Option~Value~
    +log(line: &str)
  }
  class ModStatus {
    <<enum>>
    Running
    Failed(count, last: Trap)
    Disabled(reason)
  }
  class TickBudget {
    +per_call: Budget
    +per_tick: Budget
    +max_commands: u32
    +max_host_calls: u32
    +max_nesting: u8
  }
  class WasmRuntime
  class LuauRuntime
  ModRuntime <|.. WasmRuntime
  ModRuntime <|.. LuauRuntime
  ModRuntime ..> ModInstance : creates
  CodeModHost --> ModRuntime
  CodeModHost o-- ModManifest
  CodeModHost --> Grants
  CodeModHost --> ModStatus : per mod
  CodeModHost --> TickBudget : per mod
  Grants o-- GrantSet
  ModManifest --> InterfaceReq
  ModManifest --> EventSpec
  ModInstance ..> HostCalls : calls back
```

## Calling the function table (D29)

The WIT interface has one function for all rows: `call(row, arguments)`. The SDK holds a typed
wrapper for each row, generated from the table, so an author writes an ordinary function call.

- A new row changes the table and the SDK, never the version of the interface.
- Row, hook and event ids cross the border as numbers with a catalogue beside them, not as WIT
  enums: adding a case to a WIT enum breaks every mod built before it.
- Every row states whether it reads or writes. A row that reads is answered at once. A row that
  writes returns only "queued", and the wrapper's return type says so. A row that does both, or
  that is not sorted yet, cannot be called by a mod.
- The host checks the number and types of the arguments, and that the mod has the permission the
  row names.

A mod's own rows (D10) follow the same rule: called by a script, such a row may read and return a
value. What it changes becomes commands of that mod for the next tick, checked with the mod's
permissions and not with those of the script.

A mod may also call the rows of another mod, when its manifest names that mod under `depends` (D32).
Such a call only reads, counts against the budget of the mod that started it, and has a limit on
nesting. This is how library mods work.

## Permissions (D24)

- A permission is `<capability>.<read|write|show>`, such as `actors.read` or `inventory.write`.
  Hooks, event subscriptions and projections need one too, because a hook changes the game without
  a command.
- Raul shows groups in plain words, such as "changes characters" or "shows windows". The engine
  checks the fine permissions.
- A grant belongs to one mod and one program digest. An update that asks for nothing new gets a
  new grant without a question; one that asks for more is not loaded until the player agrees.
  Today's `Policy.grant` is one list for all mods and has to go.

## Budgets and failure (D26)

- Each mod has a limit per call and a limit for all its calls in one tick, so many small calls
  cannot add up to a slow frame. Limits also cover memory, commands, calls to the host, nesting of
  mod rows that call each other, and the rows in one delivery. What does not fit in a delivery is
  sent in the next one, with a mark that more follows.
- Units never depend on time, so the same call costs the same on every machine. Whether Luau can
  count this way has to be tried before that runtime is built.
- When a call fails, its commands are dropped, the mod's memory is cleared, and the mod goes on
  from the mod data store. A failed hook passes its input through unchanged.
- After a set number of failures within a set number of ticks, the mod is disabled for the session
  and the player is told. Its rows then answer `ModDisabled`, and mods that depend on it are
  disabled too. Its data stays.
- `log` never counts as a failure. A line over the limit is dropped and counted
  ([logging.md](logging.md)).

## Data that lasts (D10, D28, D30)

- The store is keyed by mod id. Each mod's section states its schema version; the mod's own
  version is recorded for information only.
- When the schema is newer than the section, the host calls `migrate` once, before the first tick,
  on a copy. If it fails, the mod is not loaded and the old section stays as it was.
- When a mod is missing, its section and the forms it created stay in the save and are not placed
  in the world. They come back with the mod. The load screen names them, and Raul offers a
  clean-up that removes them for good.
- The serial numbers of forms made at run time come from one counter in the engine's own section,
  so a mod that returns cannot reuse a number.

## Versions (D25)

- One WIT package per capability, each with its own version, and one guest world (D11).
- The host runs the current and the previous major version of each package; an adapter in
  `nvengine-codemod` turns the previous one into the current one. Within a major version, only
  additions are allowed.
- Before 1.0 anything may break. Today's rule, where a version 0.x runs only mods built for the
  same x, stays until then.

## Order

Mods run in the order of their dependencies; mods that do not depend on each other run in profile
order. The same order holds for events, hooks and commands. Today's host sorts by id, which has to
change. A circle of dependencies is refused when the profile is built.

## In co-op (D27)

Every peer runs the simulation and the mods, and the host corrects the peers. For mods this means:

- The session fixes the list of gameplay mods, their program digests, their order and their
  budgets. A peer that differs is refused when joining, with the difference named.
- The host puts the commands of all mods and players in one order and checks them once. The copy
  of a mod on a peer computes hooks and rows; the commands it returns there are ignored, because
  the host's copy sends the same ones.
- Only the host decides that a mod is disabled, and it does so at a stated tick.
- Values that enter or leave a hook are typed by the hook's spec. The host refuses NaN and turns
  `-0.0` into `0.0`. Both runtimes use one maths library shipped with the engine, not the system's.
- A mod with only `read` and `show` permissions, and no hook, is a display mod. It may differ per
  player and is not in the list of the session (D31). What it stores, such as the place of a
  window, is kept per player and stays out of the hashes and out of what the host sends.
- A profile with plugin DLLs cannot join or host a session for now, because their answers can
  differ per machine. Raul names the mods that prevent it (D33).
- A difference that still slips through is found by comparing hashes and repaired
  ([engine-extension.md](engine-extension.md#co-op-every-peer-runs-the-host-corrects-d27)).

## The DLL host

Plugin DLLs ([ADR 0050](../adr/0050-plugin-dlls-in-a-sandboxed-host.md)) reach the engine through
`DllHostBridge`, which registers rows and sends commands like a mod. The engine sets a deadline
for each answer. When it passes, the DLL's rows are removed for the session and answer
`HostTimeout`, so a hung DLL costs one wait and not one per call. The clock a DLL sees is the time
of the tick.

## Tests

- One suite runs the same test mod in every runtime, and compares commands, hook values and cost.
- A fake runtime traps in each entry point in turn; the suite checks the commands dropped, the data
  kept and the pass-through value.
- For each package, a mod built against the previous major version is kept as a test.
- A save survives removing a mod, playing on, saving and adding the mod again.
- Loading, migrating and granting are tested with an update that asks for more.

## Open questions

None. Q-S to Q-U were answered as D31 to D33.
