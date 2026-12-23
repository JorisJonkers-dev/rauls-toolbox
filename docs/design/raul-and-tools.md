# Raul and the tools

Status: draft for the owner's review, 2026-12-23, Task #120 of epic #113. Decision D41 is in the
[README](README.md#decisions); provisional ones start with P. A type marked `today` exists in the
code; every other name is a proposal.

## The rules

1. **A feature is a job.** The command line, the window, the tool server for agents and a script
   all run the same `Job` ([ADR 0056](../adr/0056-one-interface-raul.md)). None of them holds a
   rule of its own.
2. **One seam per kind of outside thing.** Fetching a file, reporting progress and starting a
   program each have one trait for all products.
3. **Raul drives programs, not libraries, where the thing is a program**: engines and external
   tools run as processes, behind a contract with a version.
4. **Data can be added by anyone, code by contributing** (D41).

## Layers

```mermaid
flowchart TB
  CLI[raul: command line] & GUI[Desktop window] & MCP[Tool server] --> REG[Job registry]
  REG --> JOBS[Jobs: raul-jobs, nvmod-api, loot-api, lodwright-api, ttwright-api, nvdiag-api]
  JOBS --> ENG[EngineAdapter]
  JOBS --> SITE[ModSite]
  JOBS --> TOOL[ToolRunner]
  JOBS --> STORE[GameStore]
  ENG & SITE & TOOL & STORE --> FET[Fetcher] & PROC[nvbase-process]
  ENG --> NV[nvengine] & RS[nv-rs] & OG[Original game]
  TOOL --> TF[Tool files: data]
```

## Jobs

```mermaid
classDiagram
  direction LR
  class Job {
    <<trait, today>>
    +spec() JobSpec
    +run(request, progress, cancel) Outcome
    +plan(request, progress, cancel) Outcome
    +apply(plan, progress, cancel) Outcome
  }
  class JobSpec {
    <<today>>
    +name
    +params and schemas
    +changes: bool
    +faces: Faces
  }
  class Registry {
    <<today>>
    +jobs() Iter~Job~
    +find(name) Option~Job~
  }
  class ProgressSink {
    <<trait, today, nvbase-jobs>>
    +report(event: &Event)
    +part(part: Part)
  }
  class CancelToken {
    <<today>>
  }
  class Face {
    <<command line, window, tool server>>
  }
  Registry o-- Job
  Job --> JobSpec
  Job ..> ProgressSink
  Job ..> CancelToken
  Face --> Registry
```

- **Adding a feature to every front end** is one job in the crate of its product and one
  registration line in that crate. The command, its help, the form in the window and the tool for
  agents follow from `JobSpec`.
- A job that changes something has a plan that can be shown first and is applied unchanged.
- A job gives its result when it ends. One that goes on until it is stopped, such as following a
  log, gives parts of its result to the sink, as text and as one line of JSON.
- The four older progress traits (`raul-core`, `nvmod-api`, `lodwright-api`, `ttwright-api`) end in
  `ProgressSink`. Each is first an adapter over it and is then removed with its last caller.

## Fetching

Four traits fetch something today: `Fetcher` in `raul-core` (twice), `Fetcher` in `nvmod-tools` and
`Fetch` in the self-update. They differ in where the bytes go, in the limit on size, and in their
errors.

```mermaid
classDiagram
  direction LR
  class Fetcher {
    <<trait, nvbase-fetch>>
    +fetch(req: &FetchRequest, into: &mut TempFile, progress, cancel) Result~FetchDone, FetchError~
  }
  class FetchRequest {
    +url: Url
    +max_bytes: u64
    +resume: Option~ResumePoint~ bytes and validator
    +headers: Vec~Header~ with secrets
  }
  class FetchDone {
    +bytes: u64
    +sha256: Digest
  }
  class FetchError {
    <<enum>>
    Offline
    Refused(status)
    TooLarge
    CutOff(ResumePoint)
    Changed
    Stopped
    Io
  }
  class CurlFetcher {
    <<adapter>>
  }
  class ScriptedFetcher {
    <<testkit>>
  }
  class TempFile {
    +accept(pin: Expected, place: &Path) Result~(), Mismatch~
    +keep() for a later try
    removes itself unless accepted or kept
  }
  Fetcher <|.. CurlFetcher
  Fetcher <|.. ScriptedFetcher
  Fetcher ..> FetchRequest
  Fetcher ..> FetchDone
  Fetcher ..> FetchError
  Fetcher ..> TempFile
  TempFile ..> FetchDone
```

A download goes into a temporary file that only gets its real name when it is accepted, and removes
itself in every other case but one: a download with fewer bytes than announced is `CutOff`, and
then the caller may keep the file and try again from there. `ResumePoint` holds the number of bytes
and the validator that the server sent, such as its `ETag`. When the server's file has another one,
the download starts again. When no length was announced and there is no pinned digest, the archive
is opened as a test before it is accepted. The size limit is part of the request and not optional,
the digest is always computed, and only the adapter knows how the bytes come. What may be fetched,
and from where, stays with the caller.

## Engines

```mermaid
classDiagram
  direction LR
  class EngineAdapter {
    <<trait>>
    +id() EngineId
    +describe() Result~EngineInfo, EngineError~
    +check(plan: &LaunchPlan) Result~CheckReport, EngineError~
    +play(plan: &LaunchPlan) Result~Running, EngineError~
    +install(channel: Channel) Result~Installed, EngineError~
  }
  class EngineInfo {
    +version
    +verbs and protocol versions
    +limits: plugins, archives
    +settings: SettingsSchema
    +platforms
  }
  class LaunchPlan {
    <<today, nvplay-contract>>
  }
  class NvengineAdapter
  class NvRsAdapter
  class OriginalAdapter {
    <<Windows>>
  }
  class FakeEngine {
    <<testkit>>
  }
  EngineAdapter <|.. NvengineAdapter
  EngineAdapter <|.. NvRsAdapter
  EngineAdapter <|.. OriginalAdapter
  EngineAdapter <|.. FakeEngine
  EngineAdapter ..> EngineInfo
  EngineAdapter ..> LaunchPlan
```

- An engine that speaks `nvplay-contract` gets the plan as it is. The other adapters translate it,
  and that is all they do: no rule about mods or load order is in an adapter.
- Raul asks `EngineInfo` and never compares names of engines. A feature that an engine lacks is
  shown as not available, with the reason from the engine.
- One set of tests runs on every adapter, with a fake program in the place of the engine.

## Mod sites and game stores

```mermaid
classDiagram
  direction LR
  class ModSite {
    <<trait>>
    +id() SiteId
    +abilities() SiteAbilities
    +mod_info(r: &ModRef) Result~ModInfo, SiteError~
    +files(r: &ModRef) Result~Vec~FileInfo~, SiteError~
    +link(f: &FileRef, auth: Option~DownloadAuth~) Result~FetchRequest, SiteError~
    +find_by_hash(md5: &Md5) Result~Vec~FileRef~, SiteError~
  }
  class NexusSite
  class DirectLinkSite {
    <<a link the player gives>>
  }
  class LocalFolderSite
  class GameStore {
    <<trait>>
    +sign_in() Result~Account, StoreError~
    +find_install() Vec~Install~
    +owns(game: GameId) Result~Ownership, StoreError~
  }
  class KeyStore {
    <<trait, today, nvbase-keys>>
  }
  ModSite <|.. NexusSite
  ModSite <|.. DirectLinkSite
  ModSite <|.. LocalFolderSite
  NexusSite --> KeyStore
  GameStore --> KeyStore
```

- A site answers questions and gives a `FetchRequest`; it does not download. So limits, resuming,
  checksums and progress are the same for every site.
- `SiteAbilities` says whether a site can search by hash, needs the player to press a button on its
  page, or limits the number of requests. Raul keeps to that limit.
- **Mods are never redistributed** (rule 9 of the plan). A site is only added when its terms allow
  a program to download with the player's own account.
- Adding a site is an adapter in this repository with the common test set.

## External tools

A tool is described in one TOML file (D41). The pinned tools of today (`tools.lock.toml`) stay as
they are: that file says which bytes are trusted, and the tool file says how to use them.

```toml
schema = 1
id = "my-helper"
name = "My helper"
page = "https://example.org/my-helper"

[find]
pinned = "my-helper"          # an entry of the lock file, or:
names = ["my-helper", "my-helper.exe"]

[[run]]
id = "clean"
title = "Clean a plugin"
args = ["--clean", "--", "{plugin}"]
needs = ["plugin"]            # Raul asks for these
writes = ["overwrite"]        # where new files go
timeout_s = 600
platforms = ["linux", "windows"]
```

```mermaid
classDiagram
  direction LR
  class ToolFile {
    <<data, schema 1>>
    +id: ToolId
    +find: FindRule
    +runs: Vec~RunDef~
  }
  class RunDef {
    +args: Vec~Template~
    +needs: Vec~InputKind~
    +writes: WritePlace
  }
  class ToolRegistry {
    +built_in and player files
    +problems() Vec~ToolProblem~
  }
  class ToolTrust {
    +asked(tool: ToolId, file: Digest, program: Digest) bool
  }
  class ToolRunner {
    +run(r: &RunDef, inputs, progress, cancel) Outcome
  }
  class ToolJob {
    <<a Job made from a RunDef>>
  }
  ToolRegistry o-- ToolFile
  ToolFile *-- RunDef
  ToolJob ..> RunDef
  ToolJob --> ToolRunner
  ToolRunner --> ToolTrust
```

- Each `run` becomes a job, so it shows up in the command line and the window. The tool server for
  agents does not offer it, because the player has to agree to a program that Raul did not check
  (P12).
- Arguments are a list, never a shell line. A placeholder fills one argument, whatever characters
  its value has. It must be part of a longer argument, such as `--file={plugin}`, or come after
  `--`. Elsewhere a value that starts with `-` is refused, because the program would take it for an
  option.
- Where it can, Raul starts exactly what it checked: the program is copied into the store of tools
  by its digest, and that copy runs. A program that only works from its own folder is started
  there, with its digest checked just before, and the question says that it can change in between.
- Raul asks before the first start and again when the tool file or the program changed.
  `ToolRunner` compares both digests at every start. The question shows the full path of the
  program, every argument with its values filled in, and the folder where its files are meant to
  go.
- `names` is looked up in the tools folder of the Instance only, never in `PATH`. Anything else the
  player picks by hand. A player's file with the id of a built-in tool is refused and listed under
  `problems`. Programs that run other code, such as a shell or an interpreter, get a warning of
  their own in the question.
- On Windows and Linux the tool sees the game folder with the profile's mods in place, as it does
  today, and new files end up in the folder that `writes` names. That is where Raul puts them. It
  does not stop the tool from writing elsewhere.
- A tool is not sandboxed. The question says so in plain words.

## Other things players can add

| Thing | Form | Where |
| --- | --- | --- |
| Rules for sorting | Metadata files of the loot format | The player's rules |
| Rules for conflicts and asset picks | Data in the profile | [ADR 0054](../adr/0054-asset-groups-and-picks.md) |
| Mod lists | A list file with names, versions and hashes, never the mods | `raul-modlist` |
| Doctor checks | Code, a contribution | `nvmod-doctor` |

## Order of work

1. `nvbase-fetch` with the trait, the adapter and the scripted fake; then one caller at a time.
2. The progress traits, one product at a time.
3. `EngineAdapter` over what `raul-core` has now (`Net` and `Probe`), then the second and third
   engine.
4. `ModSite` over `NexusApi`; then the direct link and the local folder.
5. Tool files.

Each step is a Task of its own and changes no behaviour before step 5.

## Open questions

None that blocks. P12 waits for the owner.
