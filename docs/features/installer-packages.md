# Installer packages

Summary: install an MPI package with `ttwright`, in a safe order, with a check before the first write and a marker for an unfinished install.

## What it is

`ttwright` installs an installer package (an MPI file, the format of the Tale of Two Wastelands installer) into a
destination folder: it copies, patches and converts files from game copies and from the package, builds archives
and runs the post-installation steps. In Raul it is the **Tale of Two Wastelands** page; `raul-legacy ttw` is the same
from the command line. `ttwright` never writes outside the destination.

## State

The `raul` commands on this page are in `raul-legacy`, the old Toolbox command line, until it and `raul` merge.

Built. The order in which assets run, the check before the first write, and the marker of an install that did not
finish are described below; they are new in this version.

## How to use it

```sh
# Install
ttwright install --mpi TTW.mpi --fo3 <Fallout 3 folder> --fnv <New Vegas folder> --dest <output folder>

# Read and check everything, write nothing (the same checks as an install)
ttwright install --dry-run --mpi TTW.mpi --fo3 ... --fnv ... --dest <output folder>

# Continue an install that was cancelled, interrupted or that failed
ttwright install --resume --mpi TTW.mpi --fo3 ... --fnv ... --dest <output folder>

# Does the destination hold an install that did not finish?
ttwright verify --dest <output folder> [--json]
```

`verify` without `--dest` checks game copies, as before (`--fo3`, `--fnv`, `--oblivion`). With `--dest` it checks
the destination only, reads no package and writes nothing: it exits 0 when no unfinished install is in the
folder, and exits 1 with the error code `install_incomplete` when one is. `--json` prints a `ttwright-result`
document.

## What happens

**The order of assets.** A manifest lists its assets without an order. Two assets depend on each other when one
reads a file the other makes: the target of one (its location and path) is the source of the other. Paths are
compared without regard to case, with `\` and `/` the same. An asset that reads what another makes runs after it,
whatever their order in the manifest; two assets that make the same file run in manifest order, so the later one
wins; an asset that patches a file in place follows the asset that made it. Assets that depend on nothing run
together, as before. The assets are run in steps: every asset of a step is independent of the others in it, and a
step starts when the one before it is finished. A manifest in which assets need each other in a circle is refused
with the error code `asset_cycle`, naming the circle, and nothing is written. The files an archive is built from
are handed over with the last step; nothing reads out of an archive that is being written.

**Before the first write.** The install stops, with nothing written, when:

- the manifest uses something this build does not implement (`unsupported_feature`, naming it);
- a check of the manifest fails: a game file with the wrong checksum, too little space, a path that must not
  exist (`check_failed`);
- an asset names an operation, a location or a package file that is not there, a source file that is not there and
  that no other asset makes, or a path that leaves its folder (`..`), is absolute or is empty
  (`asset_failed`, with a line for each such asset, at most ten in the message and twenty in the result);
- assets need each other's files in a circle (`asset_cycle`).

`--dry-run` runs all of this. In a dry run a file that an earlier step would have made is not there to be read, and
is not reported as missing.

**After the first write.** The install keeps a journal, `.ttwright-journal.json`, in the destination. It is written
before the first asset and removed only when the whole install, post-installation steps included, is done. A
destination that holds it holds an install that did not finish. When an asset fails, the assets of the same step
still finish, the later steps do not start, the post-installation steps do not run, and no archive is built. The
files written so far stay. The journal records which assets and archives are done and how the install stopped
(`asset_failed`, `archive_failed` or `cancelled`), and the error message says to run it again with `--resume`.

**To go on.** Fix the cause and run the same command with `--resume`. It skips the loose files and archives that are
done and finishes the rest. It refuses a journal of another package or other game copies (`resume_mismatch`).
**To start again**, delete the destination folder and install into an empty one; running without `--resume` starts
afresh and ignores the journal, but files that are already there stay and a check that wants a path to be empty
can refuse the install.

## Limits and known faults

- An install is not all-or-nothing: a failure after the first write leaves the files written so far. The journal
  and `verify --dest` make that visible, and `--resume` finishes it. A copy through a staging folder was not
  chosen, because a package can hold tens of gigabytes.
- A source inside a game archive is checked before the first write only when the archive can be opened; one that
  cannot be told is found when the asset runs.
- The journal is written to disk about every five seconds while assets finish, so after a crash the last few
  seconds of finished assets are done again on `--resume`.
- Dependencies are by file path inside one location. Two locations that point at the same folder are not seen as
  one.

## Where it lives

[Component page](../components/ttwright.md), [usage](../components/ttwright/USAGE.md). Crates: `ttwright-core`
(`src/schedule.rs`, the order), `ttwright-api` (`src/app/asset_check.rs`, `src/app/install_runner.rs`,
`src/app/journal.rs`), `ttwright-contract` (the error codes), `ttwright-cli` (`verify --dest`). Tests:
`crates/nvdev-systest/tests/ttwright_synthetic.rs`, `crates/ttwright-api/src/app/install_runner_order_tests.rs`.
