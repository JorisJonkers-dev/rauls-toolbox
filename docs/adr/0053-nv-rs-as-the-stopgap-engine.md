# 0053: The owner's nv-rs fork is the stopgap engine, in its own repository

- Status: Accepted
- Date: 2026-12-14
- Plan: sections 5 (tiers), 8.5 (launcher model), 8.9 (old ADR 0026); decision 69
- Related: [LEGAL.md](../../LEGAL.md) rules 2, 3 and 11, [research-method.md](../research-method.md)
  ("Who may read what", "Exposure"), [ADR 0048](0048-third-party-code.md),
  [stopgap-engine.md](../stopgap-engine.md)
- Refines: the superseded idea "nv-rs fork as the engine base" in plan section 3. It stays
  superseded: the fork is not the base of `nvengine`. It is a second engine that players and
  developers use until `nvengine` can replace it.

## Context

`nvengine` is written clean-room and will take a long time to play the game. Raul, the mod
tools, the launch plan, the development lab and the parity work all need a running engine
now. The owner's fork of nv-rs (`JorisJonkers-dev/nv-rs`, tracking `slaterain/nv-rs`) plays
the game today.

nv-rs holds code translated from the game's program. Its own `LEGAL.md` says its licence
does not cover that code. This repository is public and clean-room: no such code may enter
it (rule 3), and a session that writes engine code here may never have read it (rule 11).

## Decision

1. **Placeholder, not base.** The fork is the stopgap engine: the engine Raul starts until
   `nvengine` covers a profile's needs. It is named as a stopgap everywhere it appears, and
   [stopgap-engine.md](../stopgap-engine.md) is its one page of truth here.
2. **Its code stays in its own repository.** No mirror, no submodule, no vendored copy, no
   patch file of nv-rs code in this repository. What lives here: the adapter crate
   `raul-engine-nvrs`, the pinned version of the stopgap, recipes to install or build it,
   conformance tests of the contract, and the documentation.
3. **One contract.** Raul drives the stopgap as a program through `nvplay-contract`, exactly
   as it drives `nvengine`. Where the fork does not speak the contract yet, the fork is
   changed (in the fork), and until then the adapter translates. The adapter holds no game
   logic.
4. **Clean crates flow one way, into the stopgap.** As crates here mature (file formats,
   file precedence, load order, form ids, saves, the script VM, later simulation systems),
   the fork replaces its own code with them, as git dependencies on this repository. Each
   replacement removes translated code from the stopgap. `nvengine` grows on the same
   crates. Nothing flows back into this repository from the fork, except original,
   non-translated code that passes the upstream scan and gets a ledger entry, as for any
   mixed source.
5. **A scoreboard per system.** One table lists every system with its state: translated in
   the stopgap; clean crate in the stopgap; done in `nvengine` with its parity score. It is
   the plan of the replacement and the measure of how much stopgap is left.
6. **Two sides.** Work inside the fork is stopgap-side work. A session or person on that
   side may write, in this repository, the adapter, the recipes, the conformance tests and
   questions for the research side. They may not write `nvengine`, `nvsim` or `nvdata`
   code for systems whose translation they have read. A clean-side session never opens the
   fork's `crates/` or `research/`. Agent profiles and hooks enforce both; a session states
   its side at the start of its work.
7. **Upstream.** The fork tracks `slaterain/nv-rs` by scheduled sync. The scout's digest
   names what changed and which original pieces are worth porting here. Fixes that are not
   translated code go back upstream when the owner asks.
8. **Licence, stated plainly.** This repository is GPL-3.0-only and holds none of the
   fork's code. The fork keeps its own licence and its own `LEGAL.md`. Raul downloads the
   stopgap from the fork's releases at the player's request; this project's own releases do
   not contain it. The fork may depend on this repository's crates under the GPL.
9. **The end.** The stopgap is removed from Raul's engine list when the scoreboard shows
   `nvengine` covering every system a vanilla play-through needs and the compatibility gates
   pass without it. Until then no feature of Raul may depend on something only the stopgap
   can do without an entry in the scoreboard that says how `nvengine` will do it.

## Consequences

- The plan's three engine adapters stay: `raul-engine-nvengine`, `raul-engine-nvrs`,
  `raul-engine-original`. The second one now carries the main load for a long time and is
  built first.
- Old toolbox code that linked nv-rs crates (`raul-engine` with `fork-api` and `fork-play`,
  and the scene commands with `fork-scene`) is not seeded. Their functions are reached
  through the contract: the fork exposes them as verbs of its program.
- The development lab's `SceneEnv` driver is the stopgap's driver. The stopgap is the second
  oracle of the parity work, next to the original game.
- Kernel crates get a second consumer early, which is a real test of their interfaces, and a
  duty: a breaking change here needs a matching change in the fork, tracked by the pin.

## Honest limits

- The wall protects this repository's code and history. It does not make the stopgap itself
  free of risk: the fork distributes a program built from translated code, and that risk
  sits with the fork. Offering it from Raul is a link to it, by the player's choice. This
  needs the same legal review as the rest of [LEGAL.md](../../LEGAL.md) before a public release.
- A crate that flows into the fork is read by stopgap-side people next to translated code.
  That exposes them, not the crate: the crate is written and reviewed on the clean side
  only, and changes proposed from the stopgap side come as issues, not as code.
- Behaviour learned by running the stopgap is not observation of the game. It is a lead
  (rung 4 of the source ladder), confirmed against documentation or the original game before
  it becomes a `[documented]` or `[observed]` claim.

## Alternatives considered

- **A submodule that is never built by default.** One checkout gives everything, but the
  public repository would point at translated code, decision 3 would be reversed, and one
  mistaken read would expose a build session.
- **A private companion repository for glue.** Not needed while the adapter can stay free of
  nv-rs code; it can be added later without changing this decision.
- **Two engines with no shared internals.** The simplest wall, but the stopgap would never
  get cleaner, and the kernel crates would have one consumer only.
