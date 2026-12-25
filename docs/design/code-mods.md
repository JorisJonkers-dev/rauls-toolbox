# Code mods

Status: draft for the owner's review, 2026-12-23, Task #114 of epic #113. Decisions D9 to D11 and
D23 to D33 are in the [README](README.md#decisions). The core types it uses (`Command`,
`EventRecord`, `ProjectionDelta`, `FormId`) are in
[engine-extension.md](engine-extension.md#core-types). A type marked `today` exists in the code,
though a member shown on it may be new; every other name is a proposal.

## The rules

1. **A mod reads at once and writes later.** A call that only reads is answered in the call.
   Anything that changes the game becomes a command, checked by the gate and applied at the next
   tick (D23).
2. **A mod remembers nothing by itself.** What must last goes into the mod data store of the
   simulation (D28). The mod's own memory is scratch space, cleared at the start of every tick on
   every machine (P1).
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
    <<nvsim-core>>
    +of(source: CommandSource) GrantSet
  }
  class GrantSet {
    +program: Option~Digest~
    +permissions: Vec~Permission~
    +covers(m: &ModManifest) Result~(), Vec~Permission~~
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
    +data(key: DataKey, form: Option~FormId~) Option~Value~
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
  writes returns a ticket, and the wrapper's return type says so. The next delivery to the mod
  holds the answer to each of its tickets: applied, with the tick and the id of the form when one
  was made, refused with the reason, or dropped over a limit (`Applied { tick, created }`,
  `Refused`, `Dropped`, S10). Only the mod that made the call gets it. Until
  then the mod still sees the old value. A row that does both, or that is not sorted yet, cannot be
  called by a mod.
- A write that depends on a value carries its condition: "take 80 if at least 80 is there". The
  condition is checked when the command is applied, so two calls in one tick cannot both spend the
  same money. The answers say which one was refused.
- The host checks the number and types of the arguments, and that the mod has the permission the
  row names.

A mod's own rows (D10) follow the same rule: called by a script, such a row may read and return a
value. What it changes becomes commands of that mod for the next tick, checked with the mod's
permissions and not with those of the script. The script does not see that change in the same tick
either. The manifest says which rows scripts may call. Scripts come with plugins and may change
anything already, so there is no permission of a script to add to that of the mod.

A row of a mod that is missing or disabled stays in the table. It answers with the empty value of
its type and a line in the run log, and the script goes on.

A mod may also call the rows of another mod, when its manifest names that mod under `depends`
(D32). Such a call only reads, whatever the called row does otherwise. Both mods need the
permission for what is read, so a mod cannot borrow the rights of another. The call counts against
the budget of the mod that started it, and has a limit on nesting. This is how library mods work.

A hook may only read. A call to a row that writes is refused there, so a hook has no effect but its
value.

## Menus (D39)

A mod sends a description made of parts that the engine offers, and the engine draws it. A button
names one of the commands or rows that the manifest declares. Pressing it sends that command with
the mod as its source, so the gate checks it like any other. A menu of a mod never produces player
input, and a button for something the mod may not do is refused when the mod is loaded.

## Permissions (D24)

- A permission is `<capability>.<read|write|show|run>`, such as `actors.read` or `inventory.write`.
  None contains another: `actors.write` does not give `actors.read`. `run` allows to start what
  the capability names.
  Hooks, event subscriptions and projections need one too, because a hook changes the game without
  a command.
- Raul shows groups in plain words, such as "changes characters" or "shows windows". The engine
  checks the fine permissions.
- A grant belongs to one mod and one program digest. An update that asks for nothing new gets a new
  grant without a question; one that asks for more is not loaded until the player agrees. Today's
  `Policy.grant` is one list for all mods and has to go.
- In a session the host's grants count for the gameplay mods. Raul shows a player who joins what
  those mods may do; joining means agreeing (P2).

## Budgets and failure (D26)

- Each mod has a limit per call and a limit for all its calls in one tick, so many small calls
  cannot add up to a slow frame. Limits also cover memory, commands, calls to the host, nesting of
  mod rows that call each other, and the rows in one delivery. What does not fit in a delivery is
  sent in the next one, with a mark that more follows.
- Steps of work, memory, commands and calls are counted apart, because one number cannot stand for
  all of them. A built-in function of a runtime that can do much work in one step, such as
  repeating a text, is charged by its result.
- Units never depend on time, so the same call costs the same on every machine. Whether Luau can
  count this way has to be tried before that runtime is built.
- Luau starts with an empty environment plus a list of allowed functions: nothing that reads files,
  the clock or the system, and nothing that loads code.
- When a call fails, its commands are dropped, the mod's memory is cleared, and the mod goes on
  from the mod data store. Its events are not delivered again. The next delivery says that events
  are missing, so that the mod can read the current state, and the run log names the ticks. A
  failed hook passes its input through unchanged.
- After a set number of failures within a set number of ticks, the mod is disabled for the session
  and the player is told. Mods that depend on it are disabled too. Its data stays.
- `log` never counts as a failure. A line over the limit is dropped and counted
  ([logging.md](logging.md)).

## Data that lasts (D10, D28, D30)

- The store is keyed by mod id. Each mod's section states its schema version; the mod's own version
  is recorded for information only.
- When the schema is newer than the section, the host calls `migrate` once, before the first tick,
  on a copy. `from` can be any older schema, also one that is two or more behind, because a player
  may skip versions of a mod. If it fails, the mod is not loaded and the old section stays as it
  was. A mod whose schema is older than the section is not loaded either.
- Raul keeps the previous version of a mod until the new one has loaded and migrated in a game, and
  offers to go back to it when that fails.
- The section also records where the mod came from. When another mod turns up under the same id,
  the player is asked before it gets the data.
- When a mod is missing, its section and the forms it created stay in the save and are not placed
  in the world. They come back with the mod. The load screen names them, and Raul offers a clean-up
  that removes them for good. The clean-up is a command like any other: it names what is still in
  use, such as an item someone carries, and in a session only the host can start it. Until then
  something that refers to a sleeping form finds a missing form, as with a removed plugin.
- A display mod keeps its settings, such as the place of a window, in a store per player outside
  the simulation, the save and the session (P3). This is the one exception to rule 2.

## Versions (D25)

- One WIT package per capability, each with its own version, and one guest world (D11).
- The host runs the current and the previous major version of each package; an adapter in
  `nvengine-codemod` turns the previous one into the current one. Within a major version, only
  additions are allowed.
- Today's `mod.wit` is one sample package with one version. It is split when the first real
  capability is added.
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
- A peer runs the hooks and rows of gameplay mods, because the step needs their values. It does not
  deliver events to them, and commands that a row returns there are ignored. Only the host's copy
  gets events, and its commands, also those that change mod data, reach everybody in the one
  ordered batch. So an event that happened on one machine by mistake never starts a mod.
- The data of each gameplay mod is part of the hashed state and is repaired like the rest.
- Only the host decides that a mod is disabled. It says so in the batch, with the tick from which
  it counts. Until then a call that fails only on a peer is treated as a failed call there.
- Every value that crosses the border of a mod has a type from its row, hook or schema. The host
  refuses NaN and turns `-0.0` into `0.0`, also for values in commands and in mod data. Both
  runtimes use one maths library shipped with the engine, not the system's.
- A mod with only `read` and `show` permissions, and no hook, is a display mod. It may differ per
  player and is not in the list of the session (D31). A gameplay mod cannot depend on a display
  mod. The host sees which display mods the others use and can turn them off for the session,
  because one that only reads can still show more than a player should know.
- A profile with plugin DLLs cannot join or host a session for now, because their answers can
  differ per machine. Raul names the mods that prevent it (D33).
- A difference that still slips through is found by comparing hashes and repaired
  ([engine-extension.md](engine-extension.md#co-op-every-peer-runs-the-host-corrects-d27)).

## The DLL host

Plugin DLLs ([ADR 0050](../adr/0050-plugin-dlls-in-a-sandboxed-host.md)) reach the engine through
`DllHostBridge`, which registers rows and sends commands like a mod. The engine sets a deadline for
each answer. When it passes, the DLL's rows are removed for the session and answer `HostTimeout`,
so a hung DLL costs one wait and not one per call. The clock a DLL sees is the time of the tick.

## Tests

- One suite runs the same test mod in every runtime, and compares commands, hook values and cost.
- A fake runtime traps in each entry point in turn; the suite checks the commands dropped, the data
  kept and the pass-through value.
- For each package, a mod built against the previous major version is kept as a test.
- A mod that relies on its memory is found by a mode that clears the memory before every call.
- A save survives removing a mod, playing on, saving and adding the mod again.
- Loading, migrating and granting are tested with an update that asks for more, and with data that
  is two schemas old.

## Open questions

None. Q-S to Q-U were answered as D31 to D33.
