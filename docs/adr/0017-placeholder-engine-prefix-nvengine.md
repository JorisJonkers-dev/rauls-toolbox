# 0017: The engine's crates use the placeholder prefix `nvengine`

- Status: Accepted; the part that was open (the engine's name) is closed: on 2026-12-13 the owner kept `nvengine` as the name (plan decision 59)
- Date: 2026-12-13
- Plan: decisions 31 and 59

## Context

The engine has no name. The plan first used the working name "Platinum" as crate prefix,
folder name and in an environment variable. A prefix has to exist from the first skeleton, and
a rename touches every engine crate.

## Decision

Until the engine is named, its crates use the neutral placeholder prefix `nvengine`. The
binary is `nvengine` and the game-data variable is `NVENGINE_GAME_DATA`.

The placeholder appears in as few places as possible: crate names, the adapter crate
`raul-engine-nvengine`, and the variable. Documents say "the engine".

## Consequences

- No brand-like word is in the tree before a name has been chosen and checked.
- `nvengine` fits the `nv*` family names and reads as a description, not a name.
- A rename is still owed once the name is decided, and it still touches every engine crate. It
  is cheapest before engine code is seeded.
- `nvengine` was not checked on crates.io. Only `nvengine-modsdk` would be published, and it
  will be renamed first.

## Alternatives considered

- **Keep `platinum`** as the working name. Rejected by the owner: a common, brand-like word in
  every crate name before it is decided.
- **Decide the name now.** Not possible: the owner has no name yet.

## Note of 2026-12-13: the placeholder became the name

The owner was shown candidate names ([research note](../research/technical-decisions-2026-12-13.md),
section 10) and chose to keep `nvengine`. No rename follows. The prefix, the folder `engine/`
and the environment variables stay as they are. The mod SDK is `nvengine-modsdk`; that name is
the only one to reserve on crates.io, on the day the SDK is first published.
