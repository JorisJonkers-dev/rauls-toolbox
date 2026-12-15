# 0013: The code-mod SDK and its WIT interface are GPL-3.0

- Status: Accepted
- Date: 2026-12-13
- Plan: decision 26; section 8.8

## Context

The engine hosts code mods: Wasmtime components behind a versioned WIT interface, and Luau,
with permissions and budgets. Mod authors build against a guest SDK, `nvengine-modsdk`, the
one crate this project publishes. The SDK's licence decides which licences code mods can use.

## Decision

The SDK and the WIT interface are licensed GPL-3.0. A code mod built with them must use a
GPL-3.0-compatible licence. The SDK README and the templates say so.

## Consequences

- Code mods are open source. Their fixes and ideas can flow back into the engine and into each
  other.
- A mod author who wants a closed or non-commercial-only licence cannot use the SDK.
- The seed (NVForever's host and WIT, tier A) is GPL-3.0-or-later, so no licence change is
  needed to take it.
- `nvengine-modsdk` has its own semantic version and minimum Rust version, because authors
  depend on it from outside the repository.
- Templates and examples live outside the workspaces.
- This concerns code mods only. Plugins and assets are data, loaded from the player's files,
  and carry whatever terms their authors chose.

## Alternatives considered

- **A permissive SDK (MIT or Apache-2.0)**, so that mods may be closed. Rejected by the owner.
- **GPL with a linking exception for mods.** Rejected: it would allow closed mods through the
  exception.
