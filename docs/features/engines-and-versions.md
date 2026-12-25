# Engines, saved versions and stable points

Summary: save and restore versions of a Profile and mark a stable point (`raul profile versions`, `raul profile stable`); choose and update the engine program, update the LOOT rules, and keep Raul's add-ons (`raul-legacy engine`, `loot rules`, `addons`).

Five small features that keep a setup recoverable. `raul profile versions` saves a Profile as a named version and puts one
back. `raul profile stable` notes that a Profile runs well as it is, and goes back to there. `raul-legacy engine` manages the
engine program that runs the game. `raul-legacy loot rules` fetches the sorting rules. `raul-legacy addons` makes small Mods
of Raul's own for mods a Profile has.

## State

The versions and the stable point are in the new `raul`. `raul-legacy versions` and `raul-legacy stable` still exist and work
on the same files. Of the rest of this page the new `raul` has `raul engine status` and `raul engine use`, which choose the
engine of an Instance ([launch-and-run.md](launch-and-run.md)), `raul addons` ([pinned-tools.md](pinned-tools.md)) and
`raul sort rules` for the LOOT rules ([load-order-sorting.md](load-order-sorting.md)). It cannot install an engine yet.
The Stable engine channel offers no engine yet: the list of engines
tested with this release (`TESTED`) is empty, so only the Rolling channel (`latest`) finds one. The stability test that
records a stable point by itself needs the scene library and does not run in this build ([raul-commands.md](raul-commands.md)),
so for now you say yourself when a Profile runs well.

## How to use it

```sh
raul profile versions save "before the big update"
raul profile versions list                          # which one the Profile is on, and what changed since
raul profile versions update                        # the version it is on becomes what the Profile is now
raul profile versions discard                       # drops what changed since that version
raul profile versions revert "before the big update"
raul profile versions delete "before the big update"

raul profile stable record                          # it runs well as it is now
raul profile stable show                            # when that was, and every change since
raul profile stable revert                          # undoes those changes

raul-legacy engine status --instance ~/raul/inst
raul-legacy engine channel latest                 # stable or latest (rolling)
raul-legacy engine update                         # or --to <version>; rollback; remove <version>
raul-legacy loot rules update --instance ~/raul/inst                 # status
raul-legacy addons list --instance ~/raul/inst --profile Default     # apply [--dry-run]
```

The `raul` commands take `--instance <name>` and `--profile <name>`; without them they work on the current Instance and its
active Profile. One that changes something shows what it would do and asks `Go on? [y/N]`; `--yes` does not ask, and
`--dry-run` shows the plan and stops. `--json` prints the outcome as one document.

## What happens

- Engine: engines live in a folder of the data folder, one per version, with a pointer to the active and the previous
  one. `update` installs the newest engine the channel offers after checking it against the Instance; it runs from the
  next play. `update`, `rollback` and `remove` refuse while the game runs. An engine must serve the `raul-engine/1`
  contract and have the `describe`, `check` and `play` capabilities, or it is not offered. `--json` streams steps.
- Versions: a version is made only when you save it. It points at a pinned snapshot of the Profile's lists, INIs and
  `profile.json` (see [backups.md](backups.md)). `list` says which one the Profile is on and whether it changed since, by
  comparing the SHA-256 of each tracked file. `discard` and `revert` put a version's files back after a snapshot of the
  present state, and build the Staging tree again when there is one. The plan names each file that is put back, removed or
  brought back, and the Mods of the version that the Instance no longer has; the outcome names the snapshot that
  `raul backup restore` takes to bring the state before back. The Profile then still counts as on the version it went to, so
  save it as a new version; `update` would put it in the place of that one. `discard` and `revert` hold the Instance lock and
  refuse while the game runs. No version command is a change of the history, so `raul instance undo` does not take one back.
  The list is `<instance>/.raul/versions/<profile>.json`.
- `update` moves the version to the present state, and what it was before is gone for good. When the version has the setup
  that was recorded as stable and the Mods or plugins differ now, `update` refuses (exit 2) unless `--replace-stable` is given;
  the old snapshot then stays among the backups. `delete` refuses the version that the Profile is on.
- Stable point: `record` notes the newest change in the history that is not undone, and which Mods and plugins are on.
  `revert` undoes every change after it, newest first, with the same undo as `raul instance undo`. It refuses in plain words
  when there is no point, when the change it stands on was undone since or is no longer kept, or when a later change belongs
  to another Profile. `show` lists the changes that going back undoes, or says why it cannot be done. The file is
  `<instance>/.raul/stable-points.json`.
- A restored snapshot, `discard` and `versions revert` are no changes of the history. When only such a thing changed the setup
  since the stable point, `stable revert` has nothing to undo; it says so and refuses, and names where to look instead.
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
- Jobs: [`raul-jobs`](../../crates/raul-jobs/src/profile/) (`versions.rs`, `stable.rs`).
- Crates: [`raul-core`](../../crates/raul-core/) (`engine`, `versions`, `stable_point`, `pinned`), [`raul-drivers`](../../crates/raul-drivers/src/addons.rs),
  [`raul-cli-legacy`](../../crates/raul-cli-legacy/) (`engine.rs`, `versions.rs`, `stable.rs`, `loot.rs`, `addons.rs`), [`nvmod-backup`](../../crates/nvmod-backup/).
- Tests: `crates/raul-jobs/src/profile/kept_tests.rs`, `crates/raul-cli-legacy/tests/versions.rs`, `stable.rs`, `addons.rs`; unit tests in `engine.rs` and `raul-core`.
