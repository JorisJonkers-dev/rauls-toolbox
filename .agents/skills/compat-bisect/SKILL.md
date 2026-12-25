---
name: compat-bisect
description: Run the mod-compatibility gates for a mod list and bisect a failure down to one mod. For the compat tester role.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Compatibility bisect

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: compat tester.

## When to use

- On the nightly round.
- When a mod list that passed now fails.

## Steps

1. Run the static gate: `raul compat static <list>`. It needs no play session.
2. If it passes, run the play gate through the lab: `cargo xtask lab mod smoke <list>`. It installs into a side Instance, never the owner's own.
3. On a failure, halve the list and rerun until one mod, or one pair, remains.
4. Read the failing run: `cargo xtask lab logs summary <run_id>`.
5. File one Bug per failing mod with the mod's name and public page, the gate, and the first error line. Do not attach the mod or any of its files.
6. Record the verdict for the mod's compatibility page.

## Rules

- Mods are never redistributed, in whole or in part.
- A mod's behaviour is reimplemented only with its author's written permission. Proposing that is a Decision issue, not a Bug.

## Done when

- The failure is reduced to the smallest list that still fails.
- The owner's own Instance is unchanged.
- The issue names the mod and holds none of its content.

## Not available yet

- Not available yet: `raul compat` arrives in phase 7 as a stub; `cargo xtask lab mod smoke` arrives with lab phase L4.
