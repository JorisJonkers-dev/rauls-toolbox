# 0009: Raul is the only launcher we ship; engines are driven as programs

- Status: Accepted. Supersedes old ADR-0026 of `rauls-trusty-toolbox`.
- Date: 2026-12-13
- Plan: decisions 6 and 27; sections 8.5 and 8.9

## Context

Old ADR-0026 said the engine contract is defined in nv-rs, because the producer owns it, and
that the engine works with any launcher. Now this repository builds its own engine, and Raul
must drive three engines: the new one, nv-rs releases, and the original game.

## Decision

`nvplay-contract` in this repository is the single definition of the engine program protocol.
It has four modules with separate schemas: `protocol` (verbs, exit codes, the stop file),
`events` (the progress stream), `describe` (capabilities and the engine's settings schema) and
`plan` (the launch plan).

Raul never links an engine. It drives engines as programs through the contract, with one
adapter crate per engine: `raul-engine-nvengine` passes the plan natively; `raul-engine-nvrs`
and `raul-engine-original` translate the plan to what those programs expect and deploy files
with `nvmod-deploy`.

Raul is the only launcher this project ships. The engine ships no launcher UI. It speaks the
contract (`describe --json`, `check`, `play`, `scene`), shows its own in-game settings, and
shows an ownership screen when the check fails.

The engine still works with any launcher through a supported direct start,
`nvengine play --data <dir>`, which reads the standard `plugins.txt` and INI files. The
ownership record is still required.

## Consequences

- The new engine is the producer, so the contract follows "the producer owns the schema".
- The contract only grows. A reader accepts schema version N and N-1 and refuses N+1.
- The engine owns its settings schema and its crash reports, since it may run without Raul.
- The plan digest lets `check` detect a stale plan and lets co-op peers prove the same mod set.
- The engine never reads MO2 profiles and never sorts; Raul builds the plan.
- Adapters for other engines carry the translation cost, and a contract change may touch all
  three.

## Alternatives considered

- **Keep the contract in nv-rs** (old ADR-0026). Rejected: nv-rs is no longer the engine base.
- **Raul links the engine as a library.** Rejected: Raul's build would take Bevy's closure, and
  a crash in the engine would take Raul down.
- **The engine ships its own launcher.** Rejected by decision 6.
