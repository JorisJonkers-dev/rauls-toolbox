# Contracts: versions and permissions

Status: draft for the owner's review, 2026-12-23, Task #121 of epic #113. Decisions D24, D25, D35
and D42 are in the [README](README.md#decisions). A type marked `today` exists in the code; every
other name is a proposal.

A **contract** is anything that a program outside its own crate reads, or that is read again after
an update: a document, a protocol, a file format of ours, the mod interface. A type that only
crates of one build share is not a contract and has no version.

## The version rule (D42)

1. Every contract has one whole number of its own, its major version, called `schema_version` in a
   document.
2. Within a version only additions are allowed: a new optional field, a new kind of event. A reader
   ignores a field it does not know, and skips an event kind it does not know.
3. Anything else is a new version: removing or renaming a field, changing a type, a unit or the
   meaning, making an optional field required, or adding a value to a list that readers must
   understand completely.
4. A reader accepts the current version and the one before it. `nvbase-schema` decides this today,
   and every contract crate asks it.
5. A writer writes the current version. The exception is a talk between two running programs: both
   sides list what they speak, and then both use the highest common version. When that version
   cannot say something the player asked for, the conversion returns `CannotExpress` with the
   field, and the feature is shown as not available. Nothing is dropped in silence.
6. A version that nobody can read any more is refused with both numbers and with what to update.

```mermaid
classDiagram
  direction LR
  class Contract {
    <<trait, nvbase-schema>>
    +NAME: str
    +CURRENT: u32
    +POLICY: ReadPolicy
  }
  class ReadPolicy {
    <<enum>>
    CurrentAndPrevious
    AllSince(u32)
    ExactlyCurrent
  }
  class Compatibility {
    <<enum, today>>
    Current
    Previous
  }
  class Unsupported {
    <<today>>
    +found: u32
    +supported: u32
  }
  class Offer {
    +contract: str
    +versions: Vec~u32~
  }
  class Negotiation {
    +highest_common(ours: &Offer, theirs: &Offer) Option~u32~
    +downgrade(doc, to: u32) Result~Json, CannotExpress~
  }
  Contract --> ReadPolicy
  Contract ..> Compatibility : check gives
  Contract ..> Unsupported : or refuses
  Negotiation ..> Offer
```

## The contracts

| Contract | Owner | Read by | Policy |
| --- | --- | --- | --- |
| Launch plan, `describe`, check report | `nvplay-contract` | Engines, Raul | Current and previous |
| Mod interface, one version per capability | `nvengine-modsdk` | Code mods | Current and previous (D25) |
| Mod manifest | `nvengine-codemod` | The engine, Raul | Current and previous |
| Data of a mod | The mod | The engine, through `migrate` | Decided by the mod |
| Save sections | Each `nvsim` crate | The engine | All since 1.0 (D35) |
| Co-op protocol | `nvsim-coop` | Peers | Exactly the current one |
| Job requests and outcomes, `--json` | The crate of the job | The window, the tool server, scripts | No promise: they follow the program, also for scripts. The window and the tool server come with the same version of Raul ([ADR 0056](../adr/0056-one-interface-raul.md) point 7) |
| Run log | `nvdiag-contract` | `raul logs`, the lab, bug reports | Current and previous |
| Benchmark, stability and bundle documents | `nvdiag-contract` | Raul, the lab | Current and previous |
| Instance, profile, picks, locks, journals | `nvmod-core` and the crate of each file | Raul | All since 1.0 (P13) |
| Tool files | `raul-job` | Raul | Current and previous |
| Events and results of lodwright and ttwright | Their contract crates | Raul | Current and previous |
| Test control | `nvdev-testctl-proto` | The lab | Exactly the current one |

- **Files of the player are like saves.** An Instance that was not opened for a year has to open.
  So the files that hold a player's setup are upgraded from every version since 1.0, one step at a
  time (P13). All files of one Instance are upgraded together: into new files beside the old ones,
  then swapped, with the old ones kept until the first run that works. An upgrade that was
  interrupted is undone at the next start. An open journal is finished by the old rules first.
- **Peers and the lab need the same version**, since both sides are updated together and a
  difference would only hide a fault.
- Before 1.0 a contract may change in any release. The release notes say so.

## What keeps the rule

| Check | Finds |
| --- | --- |
| A JSON schema for each document, made from the type and committed | A change that nobody intended: the diff shows it |
| An example per version, kept for as long as the version is read | A reader that no longer reads what it promises |
| `cargo xtask contracts --base <rev>` | A committed schema that changed in a way that needs a new version, without one |
| A run of every example that is still promised through each step to the newest reader | A field that is lost on the way, or a step that broke later |

The third check compares the two schemas by the list in point 3 above, and the interface of code
mods in the same way from its WIT files. `xtask/contracts.toml` names the contracts; a committed
schema that it neither names nor leaves out, with a reason, fails the check, and so does a file that
it cannot read at all. The job Guard runs it on every pull request. The first two checks exist for some contracts and are extended to the rest.

| Point | How the check reads it |
| --- | --- |
| New version | A higher `.vN` in the file name; without one, a higher number in the Rust constant that the list names. For WIT the package: a new major, before 1.0 a new minor |
| Allowed within a version | A new optional field, a new entry of an open list, a new type, a new function that no mod has to offer. Everything else needs a new version, also what the check cannot compare |
| Open list | Named in `open` of its contract, such as the kinds of an event stream. Every other list is read completely |
| Unit | The check sees that a known word for a unit (milliseconds, bytes, percent, …) is gone from a description. Another wording of a unit and any change of meaning are left to the review |
| Change list | Every difference needs a new line that holds `<file name>#<place>` in backticks, in the file that the contract names |
| Before 1.0 | A change that needs a version may keep it when its line says `breaks readers`. The check prints such changes. `before_1_0` in the list ends this |

The check compares schemas and not the code that reads them. A new optional field is allowed also
where the reader refuses unknown fields; the check says so where the schema shows it.

## One permission model

Four kinds of guest act on the player's behalf: code mods, plugin DLLs, external tools and agents
that use the tool server. All four follow the same steps.

```mermaid
flowchart LR
  ASK[Asks: manifest, tool file or job set] --> SHOW[Shown to the player in groups]
  SHOW --> GRANT[(Grant: who, which program, what)]
  GRANT --> GATE{Gate at each use}
  GATE -- allowed --> DO[Done, with its origin]
  GATE -- not allowed --> NO[Refused, with the reason, in the run log]
```

```mermaid
classDiagram
  direction LR
  class Principal {
    <<enum>>
    CodeMod(ModId)
    PluginDll(ModId)
    Tool(ToolId)
    Agent(ClientName)
  }
  class Permission {
    +capability: Capability
    +level: Read, Write, Show or Run
  }
  class Grant {
    +to: Principal
    +program: Option~Digest~
    +permissions: Vec~Permission~
    +given: Timestamp
  }
  class GrantStore {
    <<per user of the computer, by profile>>
    +of(p: &Principal) Option~Grant~
    +give(g: Grant)
    +withdraw(p: &Principal)
  }
  class PermissionGroup {
    +title and explanation
    +covers: Vec~Permission~
  }
  Grant --> Principal
  Grant o-- Permission
  GrantStore o-- Grant
  PermissionGroup o-- Permission
```

| Guest | What limits it | What a permission means there |
| --- | --- | --- |
| Code mod | The sandbox and the gate | Enforced: it cannot do anything else |
| Plugin DLL | The separate process and the bridge | Enforced for the game. What the process does on the computer is limited as [ADR 0050](../adr/0050-plugin-dlls-in-a-sandboxed-host.md) says |
| External tool | Nothing after its start | A question before the start, and no promise |
| Agent | The jobs that the tool server offers | Enforced: other jobs do not exist for it |

- The text the player sees says which of these it is. "Can only" is used where it is enforced, and
  "is meant to" where it is not.
- A grant counts for one profile, so a test profile does not open a door in another one. It is
  stored with the user's own settings and never inside the profile, so a profile that is shared
  brings no grants along.
- In a session the host's grants for gameplay mods count (P2). They are part of the rules that a
  newcomer accepts and of every snapshot, so every machine asks the same grants. A peer's own store
  decides on display mods only.
- A grant can be withdrawn at any time. It counts from the next start of the game or of the tool,
  and at once for agents.
- Nothing is granted by a file that comes with a mod, a list or a profile someone else made. Those
  can only ask.

## Order of work

1. `ReadPolicy` in `nvbase-schema`, and the table above checked against the code.
2. Examples and schemas for the contracts that lack them.
3. `cargo xtask contracts`.
4. `Permission` and `Grant` with the first real capability of the mod interface.

## Open questions

None that blocks.
