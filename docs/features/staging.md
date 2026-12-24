# Staging a profile

Summary: build the merged `Data` folder of a Profile with `raul profile stage`.

Builds the merged `Data` folder of a Profile: the base game's files and then the enabled Mods from the lowest priority
to the highest, as hard links where the file system allows it and copies elsewhere. The game never sees the Mods
folders, only this tree.

## State

Built. Incremental runs, a lock against a second run, a manifest and the Doctor's findings about the tree exist. Only the
manifest write changed in this pass; the rest is described only as far as read in `nvmod-deploy`.

## How to use it

```sh
raul profile stage                          # the active Profile of the current Instance
raul profile stage --profile Default --full # --copy never links, --full builds all again, --json
```

The command shows how many files the tree will have and asks `Go on? [y/N]`; `--yes` does not ask and `--dry-run` shows
the plan and stops. When a Mod gained or lost a file between the plan and the yes, the command refuses with "the plan is
out of date" and builds nothing. The older command `nvmod stage --instance <dir>` still exists and follows the same rules.

## What happens

- The tree is `staging/<profile>/data/` with lowercased paths, and its manifest is `staging/<profile>.json`.
- A new tree replaces the old one only when it is complete. When a step fails, what was started is removed and the old
  tree stays (exit 4); a profile or base `Data` folder that cannot be read refuses (exit 2).
- Without `--full` a run changes only what differs from the last one, when the manifest allows it (same layout, same way
  of building, a record for every file). The report says `full` or `incremental`.
- Which file wins a path is decided by `nvdata-vfs`, the same view the conflict view shows: a later Mod over an earlier one, the picks of the Profile over priority, a generated Mod (the far view) over both, and Overwrite over all. A generated Mod's own archives hold their paths against the loose files of the other Mods, so those loose files stay out of the tree. A path the VFS refuses (absolute, a `..` part, a control character) is left out with the finding `stage.path-refused`.
- Files of Mods that collide after lowercasing are reported by Mod.
- The manifest is written through a temporary file with a unique name, flushed and renamed. Before this change the
  temporary name was fixed (`json.tmp`), so two runs could write the same file. A crash leaves the old manifest.
- Plugin file times follow `loadorder.txt` when the profile has a list; the Doctor says when they no longer do.

## Limits and known faults

- The game executable is not part of the tree.
- The behaviour of the lock between two runs and of the sweep is not described here yet.

## Where it lives

- Crate: [`nvmod-deploy`](../../crates/nvmod-deploy/), the `raul` command in
  [`raul-jobs`](../../crates/raul-jobs/src/profile.rs), the older one in [`nvmod-cli`](../../crates/nvmod-cli/src/stage.rs),
  the job in `nvmod-api`. Component: [nvmod](../components/nvmod.md).
- Tests: unit tests in the crate, `crates/nvmod-deploy/tests/`, the unit tests of the job, and the system tests of
  `nvmod-cli`.
