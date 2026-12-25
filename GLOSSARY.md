# Glossary

The project's words, one meaning each. Use them as defined, in code, documents and issues.
A word listed under "Not" is avoided, because it means something else here or nothing precise.

## Products and structure

**Raul**: the player-facing product: mod manager and launcher. Also the name of its program.
Not: "the toolbox" (that is the repository), "the launcher" (Raul does more than launch).

**The engine**: the clean-room game engine built in this repository. It has no name yet; its
crates carry the placeholder prefix `nvengine`.
Not: "Platinum" (an earlier working name), "the port", "the remake".

**Original game**: Fallout: New Vegas as its publisher ships it, unmodified.
Not: "vanilla" (that describes a mod list, not a program), "the oracle" (a role, see below).

**Family**: a group of crates that share one name prefix and one set of dependency rules, for
example the `nvdata` family.

**Component**: a set of crates that share a name prefix, such as `nvmod-*` or `raul` and
`raul-*` ([ADR 0047](docs/adr/0047-flat-crates-folder.md)). It is not a folder: every crate is
one folder under `crates/`, named like its package. What belongs to the component and is not
a crate (catalogue, fuzz workspace, notices, overview) is found by the component's name.
Not: "module", "package", "group".

**Area**: a set of paths with one owner group, listed in `areas.toml`. A change stays inside
one area. Most areas are one component.
Not: "module".

**Contract**: a versioned document that one program produces and another reads. Its producer
owns its schema.

**Launch plan**: the contract Raul hands an engine: which data folders, archives and plugins to
load, in which order, with which settings.

**Ownership record**: the document that says a store account owns the game and which data
folder that covers. The engine refuses to start without a valid one.

**Instance**, **Profile**: as in Mod Organizer 2. An Instance is one managed set of mods for
one game install; a Profile is one selection and order of those mods.

**Asset group**: a named set of mod files of one kind of thing in the game world, such as
roads or rocks. Every mod file is in exactly one asset group, decided by rules that are data
([ADR 0054](docs/adr/0054-asset-groups-and-picks.md)).
Not: "category" (that is a mod site's label for a whole mod), "type" (that is a file format).

**Pick**: a choice in a Profile that one mod wins one asset group, whatever the priority order
says. Not: "override" (a record replacing a record), "patch" (a mod made to join two mods).

## Provenance

**Source**: another project that work may be taken from, listed in `ports/sources.toml`.
Not: "upstream" as a noun for a specific project (say which source).

**Tier**: what may happen with a source's code: Home, A, B, Mixed or C. "Tier" always means
this.
Not: "tier" for tests (see Test level) or for who may take a Task (see Lane).

**Scan result**: what the upstream scan says about one file of a source: clear, review or
excluded.

**Role**: what a crate is for in the architecture: domain, contract, service, adapter, driver,
app, testkit or support. A crate that came through the ledger and is not sorted yet is seeded.
Not: "layer" for this (the layer words `-core`, `-api`, `-contract` name crates of a component).

**Seam**: a trait that the inside owns and the outside implements.
Not: "port" for this (see Port), "interface" without saying which.

**Adapter**: a crate that implements a seam by binding one outside system.

**Edge file**: a file of a service that may do input and output.

**Port**: one piece of work taken from a source. Its **kind** is direct, adapted,
reimplementation, spec or reference.
Not: "import" for the act of copying (an Import is an issue type), "vendoring", "mirror".

**Ledger**: the record of every port, one file per piece, under `ports/ledger/`.

**Translated code**: code written by translating the original game's program, function by
function. It never enters this repository.

**Marker**: a string that a source uses to label translated code. The scan refuses any file that
contains one.

**Build side**: the people and agents who write code here. They see specs, public
documentation, clear upstream code and the running original game from the outside.

**Analysis side**: the people and agents who study the original program with decompilers, in a
separate private workspace, only while an approved analysis request is open. They write
plain-language answers and never code for this repository.

**Spec**: a plain-language description of how one part of the game behaves, where every claim
carries a tag: `[documented]`, `[observed]`, `[analysed]` or `[hypothesis]`.

**Source ladder**: the fixed order in which knowledge of the game's behaviour may be sought:
public documentation, the player's data files read as data, observation of the running game,
clear upstream code as a lead, and static analysis as the last resort.

**Rung**: one step of the source ladder, numbered 1 to 5.

**Observation**: measuring the running original game from the outside: inputs in, values out.
No debugger and no look inside the program.

**Observation request**: the file that states one hypothesis, its probe and its result, under
`specs/observations/`.

**Probe**: the scripted scenario that puts one question to the running game.

**Capture**: the private record of the values a probe measured. It holds numbers, flags, ids,
orderings and timings, never text or asset bytes, and it never leaves the machine.

**Lead**: a behaviour read from another project's code. It enters as a hypothesis.

**Analysis request**: the written request to answer one question by static analysis. Only the
owner approves it.

**Analysis register**: the folder `specs/analysis-requests/`, which keeps every analysis
request whatever its outcome.

**Exposed**: said of a person who has read decompiled, disassembled or translated game code,
analysis notes, or leaked source or symbols for a system. They write no engine code for that
system.

## Testing

**Test level**: how much a test needs in order to run, T0 to T4: T0 unit, T1 crate
integration, T2 engine integration, T3 game-data integration, T4 platform and GPU.
Not: "test tier".

**Testkit**: the one crate per family that generates synthetic fixtures from code.

**Fixture**: a test input generated by a testkit. Never a file copied from the game or a mod.

**Mutation twin**: a test that fails when its feature is broken on purpose.

**Oracle**: a program whose behaviour is taken as the reference in a comparison. The original
game is the first oracle; nv-rs releases are a second one.

**Recording**: state captured from an oracle while it runs a scenario. Recordings are private.

**Scenario**: a scripted sequence of steps that can run in an oracle and in the engine.

**Parity**: how closely the engine's behaviour matches a recording, as a score.

**Holdout**: a scenario whose failure details are hidden from agents, so that a fix cannot be
tuned to the test.

**Golden frame**: a reference image rendered from game data, kept in the private lab store and
never published.

**Lab**: the development test bench (`cargo xtask lab`) that runs tests, benchmarks and comparisons
on a developer's machine.

## Progress

What a reader of the progress pages sees, from the top down
([ADR 0057](docs/adr/0057-progress-tracks-capabilities-and-stages.md)). A reader never sees a file,
crate or function name.

**Track**: the first level. There are three: Raul, Engine and Foundations (the readers of the
game's files that the other two build on). Project tooling is not a track.
Not: "product", "component".

**Capability**: the second level: a job a player does with Raul, such as "Sort load order", a
part of the Engine, such as "Collision and physics", or a kind of data in Foundations, such as
"Archives".
Not: "area" (that is a set of paths with one owner group), nor the name of a tool.

**Feature set**: the third level: the features of a capability that belong together. In a
catalogue it is one group file.

**Feature**: the last level: one thing a player can do, with a title that starts with a verb. In
a catalogue it is one item with an id that never changes.

**Stage**: how far a feature is. Each feature is in exactly one of four:

- **Not built**: nothing to use yet. A feature that is put off is counted here and marked "later".
  So is one whose goal is reached in another way, and one that works only in the old program `raul-legacy`.
- **Built**: a player can use it in `raul` or its window, and no test proves it yet. For the
  Engine and Foundations: the code is there.
- **Tested**: a test names it, and has not passed on all three systems yet.
- **Proven on Linux, Windows and macOS**: a test that names it passed on all three.

"n of m" counts the features that are Built or further, of all that are needed.
Not: "covered", "tagged" or "implemented" on a page for readers; those are tally's own states.

## Work

**Task**: the unit of work someone can take: one area, about a day.

**Lane**: who may take a Task: `agent`, `human-only` or `needs-owner`.
Not: "tier".

**Claim**: the record that one person or agent is working on a Task, with an expiry.

**Import**: an issue that proposes taking work from a source.

**Catalogue**: the list of features of one product, with a status and the tests that cover each,
read by tally. One catalogue feeds one track.

**Owner**: the person who decides for this project and merges what needs a decision.
