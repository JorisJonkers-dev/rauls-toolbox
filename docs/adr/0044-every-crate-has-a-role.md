# 0044: Every crate has a role, and roles depend inward

- Status: Accepted
- Date: 2026-12-14
- Plan: section 8.2; decision 61

## Context

The plan sorts crates into families and gives each component the layer words `-core`, `-api`,
`-contract`, `-cli` and `-testkit`. That says which product area may link which. It does not
say where input and output may happen, and nothing checked it: a format reader could open
files, a job crate could link a store client, and a command line could reach an adapter
directly. The crates that come from the earlier repositories were each built their own way.
The owner asked for one architecture across all crates.

## Decision

Every crate names one role in its manifest: `domain`, `contract`, `service`, `adapter`,
`driver`, `app`, `testkit` or `support`. [architecture.md](../architecture.md) defines them.

- Roles depend inward only. A driver never links an adapter; only an app wires the two.
- `domain` and `contract` crates do no input and output. A `service` does it only in the edge
  files its manifest names.
- `domain`, `contract` and `service` crates never depend on a package that binds an outside
  system, a user interface or an async runtime.
- A trait that the inside owns and the outside implements is called a seam. The word port is
  taken: a Port is a piece taken from a source.
- `cargo xtask deps` checks roles, direction and outside packages. `cargo xtask lint` checks
  purity.
- A crate that arrives through the ledger carries `role = "seeded"` until a Task sorts it.
  Seeded crates are outside the rules and are listed as warnings.
- The engine's Bevy crates are adapters. Inside them the structure is Bevy's own: plugin
  groups and systems. The simulation in `nvsim` is the engine's domain.

## Consequences

- The rules that matter most are testable without a disk, a network or a GPU.
- A new store, engine, window or tool server is one new crate and one line of wiring.
- The purity check reads source text for known marks. It can miss an unusual call and it stops
  at a file's test module. It is a tripwire, not a proof.
- Small services keep their input and output in an edge file instead of a second crate, so the
  rule does not multiply crates without callers.
- Seeded crates are debt that is visible and counted, not hidden.

## Alternatives considered

- **Family rules only.** They are already there and do not cover input and output.
- **Full layering as four crates per component, always.** Clean on paper; it breaks the rule
  that a crate needs a caller, and it slows the build.
- **Layers as modules with no check.** Nothing would keep them.
- **Entity, aggregate and repository naming throughout.** It fits the mod manager's instances
  and profiles; it does not fit format readers or an ECS engine. The names are left to each
  crate; the direction and the purity are what is shared.
