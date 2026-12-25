# Engines, saved versions and stable points

Summary: save and restore versions of a Profile and mark a stable point (`raul profile versions`, `raul profile stable`); get, change and remove versions of the engine nv-rs (`raul engine update`, `rollback`, `remove`, `channel`).

Five small features that keep a setup recoverable. `raul profile versions` saves a Profile as a named version and puts one
back. `raul profile stable` notes that a Profile runs well as it is, and goes back to there. `raul engine` gets a newer version
of the engine nv-rs, goes back to the one before and removes old ones. `raul sort rules` fetches the sorting rules. `raul
addons` makes small Mods of Raul's own for mods a Profile has.

## State

All of it is in the new `raul`. `raul-legacy versions`, `stable`, `engine`, `loot rules` and `addons` still exist and work on
the same files. `raul engine use` chooses the engine of an Instance ([launch-and-run.md](launch-and-run.md)); `raul addons`
has its page in [pinned-tools.md](pinned-tools.md) and `raul sort rules` in [load-order-sorting.md](load-order-sorting.md).
The stable channel offers no version of nv-rs yet: the list of versions tested with this release (`TESTED`) is empty, so only
the rolling channel finds one. A `raul` that was built from a checkout is offered none. The stability test that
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

raul engine status --check                          # the versions on this machine, and which one an update gets
raul engine channel rolling                         # or stable: which releases an update takes
raul engine update                                  # the newest one; --to <version> gets that one
raul engine rollback                                # the version before; again to come back
raul engine remove 0.27.0                           # deletes one that nothing uses
```

The `raul` commands take `--instance <name>` and `--profile <name>`; without them they work on the current Instance and its
active Profile. One that changes something shows what it would do and asks `Go on? [y/N]`; `--yes` does not ask, and
`--dry-run` shows the plan and stops. `--json` prints the outcome as one document.

## What happens

- Engine: the versions of nv-rs live in the folder `engine` of the data folder, one folder for each, with a pointer to the
  one that runs and the one before it. They are for the whole machine: every Instance that is played with nv-rs uses the one
  that runs, and the plan names those Instances. `raul engine use` says per Instance whether it is played with nv-rs at all.
- `raul engine update` reads the list of releases, and shows which version it would get. After a yes it downloads the
  archive, checks it against the `SHA256SUMS` of its release, unpacks it next to the others, asks it what it is (it must
  serve the `raul-engine/1` contract with `describe`, `check` and `play`), and lets it check the Instance of `--instance`,
  or the current one. Only then is it the one that runs, from the next start. When anything fails, nothing is installed and
  the version before still runs. A version that is on this machine already is checked and not downloaded.
- `raul engine rollback` swaps the version that runs with the one before it. `raul engine remove` deletes a version. The one
  that runs and the one that a rollback goes back to are kept: it refuses, and names the Instances that are played with it.
- `update`, `rollback` and `remove` refuse while a game or another command works on any of your Instances, because the
  versions are for all of them. `channel` changes a setting only and never waits.
- These four are for a person and not for the tool server; `raul engine status` is for both, without `--check`.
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

- The stable channel has no version until a release of Raul lists tested ones.
- The data folder must be found, or the commands on versions refuse (exit 2).
- Engine downloads use `curl` (7.67 or newer), over HTTPS only. When the network fails it is tried again three times, and a
  file that was cut off goes on where it ended.

## Where it lives

- Component page: [raul](../components/raul.md).
- Jobs: [`raul-jobs`](../../crates/raul-jobs/src/) (`profile/versions.rs`, `profile/stable.rs`, `engine/versions.rs`).
- Crates: [`raul-core`](../../crates/raul-core/) (`engine`, `versions`, `stable_point`, `pinned`), [`raul-drivers`](../../crates/raul-drivers/src/addons.rs),
  [`raul-cli-legacy`](../../crates/raul-cli-legacy/) (`engine.rs`, `versions.rs`, `stable.rs`, `loot.rs`, `addons.rs`), [`nvmod-backup`](../../crates/nvmod-backup/).
- Tests: `crates/raul-jobs/src/profile/kept_tests.rs`, `crates/raul-cli-legacy/tests/versions.rs`, `stable.rs`, `addons.rs`; unit tests in `engine.rs` and `raul-core`.
