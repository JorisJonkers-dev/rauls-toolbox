# Engines, saved versions and stable points

Summary: choose and update the engine program, save and restore versions of a Profile, mark a stable point, update the LOOT rules, and keep Raul's add-ons (`raul-legacy engine`, `versions`, `stable`, `loot rules`, `addons`).

Five small features that keep a setup recoverable. `raul-legacy engine` manages the engine program that runs the game.
`raul-legacy versions` saves a Profile as a named version and puts one back. `raul-legacy stable` notes the last setup that passed a
stability test and goes back to it. `raul-legacy loot rules` fetches the sorting rules. `raul-legacy addons` makes small Mods of
Raul's own for mods a Profile has.

## State

The `raul` commands on this page are in `raul-legacy`, the old Toolbox command line, until it and `raul` merge.

Built in the old Toolbox command line (`raul-legacy`). Of these the new `raul` program has `raul engine status` and
`raul engine use`, which choose the engine of an Instance ([launch-and-run.md](launch-and-run.md)), and `raul addons`
([pinned-tools.md](pinned-tools.md)). It cannot install an engine yet.
The Stable engine channel offers no engine yet: the list of engines
tested with this release (`TESTED`) is empty, so only the Rolling channel (`latest`) finds one. The stability test that
records a stable point needs the scene library and does not run in this build ([raul-commands.md](raul-commands.md)).

## How to use it

```sh
raul-legacy engine status --instance ~/raul/inst
raul-legacy engine channel latest                 # stable or latest (rolling)
raul-legacy engine update                         # or --to <version>; rollback; remove <version>
raul-legacy versions save "before the big update" --instance ~/raul/inst --profile Default
raul-legacy versions list --instance ~/raul/inst --profile Default
raul-legacy versions revert "before the big update" --instance ~/raul/inst --profile Default
raul-legacy stable record --instance ~/raul/inst --profile Default   # show; revert
raul-legacy loot rules update --instance ~/raul/inst                 # status
raul-legacy addons list --instance ~/raul/inst --profile Default     # apply [--dry-run]
```

## What happens

- Engine: engines live in a folder of the data folder, one per version, with a pointer to the active and the previous
  one. `update` installs the newest engine the channel offers after checking it against the Instance; it runs from the
  next play. `update`, `rollback` and `remove` refuse while the game runs. An engine must serve the `raul-engine/1`
  contract and have the `describe`, `check` and `play` capabilities, or it is not offered. `--json` streams steps.
- Versions: a version is made only when you save it. It points at a pinned snapshot of the Profile's lists, INIs and
  `profile.json` (see [backups.md](backups.md)). `list` says which one the Profile is on and whether it changed since, by
  comparing the SHA-256 of each tracked file. `discard` and `revert` put a version's files back after a snapshot of the
  present state; `--dry-run` says what would be dropped. They hold the Instance lock and refuse while the game runs.
  The list is `<instance>/.raul/versions/<profile>.json`.
- Stable point: `record` notes the newest journal entry still in force. `revert` undoes every entry after it, newest first,
  with the same undo as `nvmod rollback`. It refuses in plain words when there is no point, when the entry it stands on was
  undone since, or when a later entry belongs to another Profile. `show` says whether there is a point and how many changes
  going back undoes. The file is `<instance>/.raul/stable-points.json`.
- LOOT rules: `update` fetches the masterlist pinned by Raul, checks its checksum, counts its messages and records the
  count and how many are new; `status` reports the record. This is the masterlist that [setup-pipeline.md](setup-pipeline.md)
  and [load-order-sorting.md](load-order-sorting.md) need.
- Add-ons: the list is data. A Profile whose Load order has an add-on's trigger plugin active gets the add-on's Mod, enabled,
  just above the Mod that holds it, and its plugin right after the trigger. The Mod is made on your machine from numbers and
  from your copy of the trigger plugin; it carries a marker and is made again only when the add-on's version or the
  trigger plugin changed. A Profile without the trigger is not touched, and a Mod you turned off or removed stays so.
  `raul-legacy setup` applies add-ons at its end; `raul-legacy run` (the `nvmod run` command, forwarded) checks them before the game starts.
- Exit codes follow the other commands: 2 refused, 4 failed, 5 usage error.

## Limits and known faults

- The Stable channel has no engine until a release lists tested ones.
- The data folder must be found, or `engine` fails (exit 4).
- Engine downloads use `curl` (7.67 or newer), over HTTPS only. When the network fails it is tried again three times, and a
  file that was cut off goes on where it ended.

## Where it lives

- Component page: [raul](../components/raul.md).
- Crates: [`raul-core`](../../crates/raul-core/) (`engine`, `versions`, `stable_point`, `pinned`), [`raul-drivers`](../../crates/raul-drivers/src/addons.rs),
  [`raul-cli-legacy`](../../crates/raul-cli-legacy/) (`engine.rs`, `versions.rs`, `stable.rs`, `loot.rs`, `addons.rs`), [`nvmod-backup`](../../crates/nvmod-backup/).
- Tests: `crates/raul-cli-legacy/tests/versions.rs`, `stable.rs`, `addons.rs`; unit tests in `engine.rs` and `raul-core`.
