# Preparing the mods of a Profile

Summary: prepare the mods of a Profile, the merged `Data` folder that the game sees, with `raul profile stage`.

Makes the merged `Data` folder of a Profile: the base game's files and then the enabled mods from the lowest priority
to the highest, as hard links where the file system allows it and copies elsewhere. The game never sees the mod
folders, only this one. This folder is the prepared mods.

## State

Built. Incremental runs, a lock against a second run, a manifest and the Doctor's findings about the prepared mods exist. Only the
manifest write changed in this pass; the rest is described only as far as read in `nvmod-deploy`.

## How to use it

```sh
raul profile stage                          # the active Profile of the current Instance
raul profile stage --profile Default --full # --copy never links, --full prepares everything again, --json
```

The command shows how many files there will be and asks `Go on? [y/N]`; `--yes` does not ask and `--dry-run` shows
the plan and stops. When a mod gained or lost a file between the plan and the yes, the command refuses with "the plan is
out of date" and prepares nothing.

## What happens

- The prepared mods are in `staging/<profile>/data/` with lowercased paths, and their manifest is `staging/<profile>.json`.
- The new preparation replaces the old one only when it is complete. When a step fails, what was started is removed and the old
  one stays (exit 4); a profile or base `Data` folder that cannot be read refuses (exit 2).
- Without `--full` a run changes only what differs from the last one, when the manifest allows it (same layout, same way
  of preparing, a record for every file). The report says `full` or `incremental`.
- Which file wins a path is decided by `nvdata-vfs`, the same view the conflict view shows: a later mod over an earlier one, the picks of the Profile over priority, a generated mod (the far view) over both, and Overwrite over all. A generated mod's own archives hold their paths against the loose files of the other mods, so those loose files are not among the prepared mods. A path the VFS refuses (absolute, a `..` part, a control character) is left out with the finding `stage.path-refused`.
- Files of mods that collide after lowercasing are reported by mod.
- The manifest is written through a temporary file with a unique name, flushed and renamed. Before this change the
  temporary name was fixed (`json.tmp`), so two runs could write the same file. A crash leaves the old manifest.
- Plugin file times follow `loadorder.txt` when the profile has a list; the Doctor says when they no longer do.

## Limits and known faults

- The game executable is not among the prepared mods.
- The behaviour of the lock between two runs and of the sweep is not described here yet.

## Where it lives

- Crate: [`nvmod-deploy`](../../crates/nvmod-deploy/), the `raul` command in
  [`raul-jobs`](../../crates/raul-jobs/src/profile.rs),
  the job in `nvmod-api`. Component: [nvmod](../components/nvmod.md).
- Tests: unit tests in the crate, `crates/nvmod-deploy/tests/`, the unit tests of the job, and
  `crates/raul-jobs/src/mod_manager_tests.rs`.
