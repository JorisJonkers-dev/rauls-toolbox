# 0012: Script-extender interfaces are implemented natively; no DLLs are loaded

- Status: Accepted, with an open part (DLL-plugin mods on macOS and Linux)
- Date: 2026-12-13
- Plan: decisions 5 and 17; sections 8.8 and 18

## Context

All old mods must keep working (decision 5). Many depend on script extenders: xNVSE, JIP LN,
JohnnyGuitar, ShowOff, kNVSE and others. Those are 32-bit Windows DLLs that patch the original
program. A native 64-bit engine on three platforms cannot load them.

## Decision

The documented interfaces of the script extenders are implemented natively, as more rows of
the engine's script function table. No extender DLL is loaded.

- The sources are the extenders' public documentation and observation of behaviour. Their code
  is not copied unless its licence allows.
- Function bodies that are pure simulation live in the `nvsim` crate of their domain.
  `nvengine-extenders` holds the registration and the bodies that need the client.
- Other NVSE plugin DLLs are not loaded. Popular ones are reimplemented natively, only with the
  author's written permission (rule 9). Otherwise Raul runs that profile on the original game.
- Executable patches are not needed in a 64-bit engine; their fixes become built-in options.
- Graphics injectors cannot hook the engine. Engine options and the Remix backend replace them,
  or the profile runs on the original game.

## Consequences

- A script that calls an extender function works without the extender installed.
- Reference lists of functions come only from public documentation, never from decompiled code
  or debug symbols (rule 6).
- The engine starts from zero on each extender. Progress per extender is a bar on the site.
- A compatibility corpus turns "all old mods" into a number: a static gate per mod and a
  nightly play gate.
- The original-game fallback exists on Windows only. Mods that need DLL plugins or injectors
  have no fallback on macOS and Linux. That is a gap against decision 5 and an open decision.

## Alternatives considered

- **Load the DLLs** through an x86 interpreter or a compatibility layer. Not chosen. Whether to
  continue the fork's plugin interpreter is open and needs a scan first.
- **Port the extenders' code.** Rejected in general: xNVSE has no licence, and built-in extender
  crates in the sources were translated.
- **Drop mods that need extenders.** Rejected by decision 5.
