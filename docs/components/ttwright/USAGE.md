<!-- Ported-From: ttwright-rs@4316ba5e5df69375bc9e3ea06934f7064f448820 docs/USAGE.md -->
# Using ttwright

The [README](README.md) is the short version. This page has how the old Toolbox used ttwright, the supported TTW
versions, where to get the package, the commands and the downloads of the old repository. It came with the code from
the repository `ttwright-rs`; nothing is published from here yet. The program `ttwright` is gone: `raul ttw` does this now.

## Used from the old Toolbox

The **Tale of Two Wastelands** page of the old Toolbox walks through four steps: the sources (your Fallout 3 folder, the New Vegas
copy of the Instance and the TTW package you downloaded), the output folder and the space it needs, a review, and
the install with its progress. You can leave the page while it runs, cancel it, and continue a cancelled install
later. When it is done, it adds TTW to the Instance as one Mod.

<p align="center">
  <em>Picture, not carried into this repository: raul's TTW page, step 1 of 4: the Fallout 3 folder, New Vegas and the TTW package are set</em>
  <em>Picture, not carried into this repository: raul's TTW page while it installs, at 25 percent</em>
</p>

The same from the command line of this repository: `raul ttw install <package>`, with the game folders taken from the Instance and the
settings or given as flags. See [installing TTW](../../features/ttw-install.md).

## Supported TTW versions

| Package | Versions | Written against |
| --- | --- | --- |
| Tale of Two Wastelands | 3.3 and 3.4 | 3.4.0, the current public release |
| Other MPI packages | any version | |

A TTW package of another version is refused (`unsupported_version`, exit code 2) unless you pass
`--allow-unsupported-version`. Any package whose manifest uses something this build does not implement (an asset
operation, a location, variable or check type, an audio parameter or format, a post-installation command, a
manifest field) is refused before the package's files are written, with `unsupported_feature` naming it, for
example `asset_op:3`. `cargo run -p ttwright-contract --example contracts` lists the versions and every
supported feature; `raul ttw inspect` checks a package without installing it.

Implemented: copy from a game folder or archive, new files from the package, VCDIFF (xdelta3) patches, Ogg Vorbis
resampling, audio encoding to Ogg Vorbis, WAV and MP3, archive (BSA) writing, MD5, SHA-1 and CRC32 file checks,
free-space and path checks, the rename and delete post-installation commands, and the file times the manifest sets.

## Getting the package

You need your own Fallout 3 and Fallout: New Vegas, and the TTW package from its publisher:
[mod.pub](https://mod.pub/ttw/133/files) (an account is needed). Extract the download; the `.mpi` file is inside.
No game files and no package are in this repository or its releases.

## Command line

```sh
# Install into the current Instance, or into a folder of its own
raul ttw install /path/to/TTW.mpi
raul ttw install /path/to/TTW.mpi --fallout3 /path/to/Fallout3 --new-vegas /path/to/FalloutNV --folder /path/to/output

# Bind a source location declared by the package (repeat for more locations)
raul ttw install /path/to/other.mpi --folder /path/to/output \
  --location "TEXTURE SOURCE=/path/to/downloaded/textures"

# Continue an install that was cancelled (Ctrl+C) or interrupted, with the options that it began with
raul ttw install /path/to/TTW.mpi --folder /path/to/output --resume

# Check a package and the game copies without writing anything
raul ttw inspect /path/to/TTW.mpi
raul ttw install /path/to/TTW.mpi --dry-run

# Does a folder hold an install that did not finish? (exit 3 when it does, and when a game copy is missing)
raul ttw verify --folder /path/to/output

# Every file of the package, for a look at its parts
raul ttw extract /path/to/TTW.mpi /path/to/unpacked
```

Where the game copies come from is on [the feature page](../../features/ttw-install.md#how-to-use-it).

An MPI manifest declares its source folders in `Locations` (an array per profile, each entry with a `Name`, a `Type`
and a `Value`). Most point at a game copy through a variable such as `%FO3DATA%`. A package may also declare a
location with a value ttwright cannot fill itself (an unrecognised variable token, or no value at all): that
location is bindable. `raul ttw inspect` lists those declared source locations and marks each needed or
optional. On install, repeat `--location NAME=PATH` for every required location. Names are matched exactly, apart
from ASCII case, and must name a source location the package declares: a game location cannot be bound. An unbound
required location stops the install before any of the package's files are written with `location_path_missing`,
naming the location. Bound folders (and archives) are read only, and a folder inside the destination or containing it is
refused. ttwright writes only inside the destination, redirecting anything the manifest aimed outside it.

### Driven by another program

A program links `ttwright-api`: an install returns one `ttwright-result` document when it ends, also when it fails, and
reports `ttwright-events` while it runs. It never looks for game copies: pass every one the package needs, or it stops with
`game_path_missing`.

| Status | Meaning |
| --- | --- |
| `success` | installed |
| `failed` | see `error.code` |
| `unsupported` | `unsupported_feature` or `unsupported_version`; no files were installed |
| `cancelled` | cancelled; a call with `resume` continues |

`raul ttw install` ends with 0 when it is installed, 2 when something is missing or not supported, 3 for a damaged package
or a game copy that is not the expected one, 4 when it failed or was stopped, and 5 for a wrong command line.

The error codes are stable: `usage`, `mpi_not_found`, `mpi_invalid`, `not_a_package`, `manifest_missing`, `manifest_invalid`,
`unsupported_feature`, `unsupported_version`, `game_path_missing`, `location_path_missing`, `game_not_found`, `check_failed`,
`asset_failed`, `asset_cycle`, `archive_failed`, `post_command_failed`, `resume_mismatch`, `cancelled`, `install_incomplete`, `io`, `internal`.

ttwright never writes outside the destination. A file the manifest meant for a place outside it (the real TTW
package's first assets go to `FNV Root`) is put under `<destination>/_ttwright_game_root/` with its relative path
instead. The result lists them in `redirected` (up to 100: `step`, `location`, `target`, `written_to`) and counts them
in `redirected_total`, also on a dry run. A check on the final path
(`..` and symbolic links resolved) guards every write, delete, rename and file time.

The schemas are in [`crates/ttwright-contract/schemas/`](../../../crates/ttwright-contract/schemas).
Every document carries an integer `schema_version`; the example `contracts` of `ttwright-contract` lists the versions this
build speaks.

### Order of assets

The assets of a manifest have no order of their own. Assets that do not depend on each other run together; an
asset that reads a file another asset makes (the target of one is the source of the other, compared without regard
to case) runs after it, and two assets that make the same file run in manifest order. Assets that need each other's
files in a circle are refused with `asset_cycle` before any is written. See
[the feature page](../../features/installer-packages.md).

### Before the first write

Before the first asset is written the install checks, also on `--dry-run`: the features of the manifest, the
manifest's own checks (checksums, free space, paths that must not exist) and the assets: an operation, a location or a
package file that is not there, a source file that is not there and that no other asset makes, a path that leaves its
folder, is absolute or is empty. Each fault of an asset is a line of the result (`asset_failed`, at most twenty
lines), and nothing is written. A source inside a game archive is checked only when the archive can be opened.

### Resume

An install keeps a journal, `.ttwright-journal.json`, in the destination. It is written before the first asset and
names how the install stopped (`asset_failed`, `archive_failed` or `cancelled`), and a failed or cancelled or
interrupted install leaves it; so a destination that holds it holds an install that did not finish, and
`raul ttw verify --folder <folder>` says so (exit code 3). `--resume` skips every loose file
already written and every archive already written, and refuses a journal of another package or other game copies
(`resume_mismatch`). A finished install removes the journal. An install is not all-or-nothing: the files written
before a failure stay. See [the feature page](../../features/installer-packages.md).

### Packages of the old repository

The repository `ttwright-rs` published the `ttwright` program as OCI packages on ghcr.io:

`ghcr.io/jorisjonkers-dev/ttwright-rs:<version>-<target>`

where `<version>` is the release tag without the leading `v` and `<target>` is one of
`x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` or `universal-apple-darwin`. Each package is a `tar.gz`
(Linux and macOS) or `zip` (Windows) archive containing the binary and `LICENSE`.

Verify a package with:

```sh
gh attestation verify oci://ghcr.io/jorisjonkers-dev/ttwright-rs:<version>-<target> --repo JorisJonkers-dev/ttwright-rs
```

To republish an existing tag, for example after the package was renamed, run the release workflow by hand on `main` with the tag and `publish` set: `gh workflow run release.yml -R JorisJonkers-dev/ttwright-rs --ref main -f tag=vX.Y.Z -f publish=true`. The run builds the binaries of that tag, uploads the assets to its GitHub release and pushes the packages again; it tells no one. Without `publish=true` it is a dry run that pushes nothing.

## Feature catalogue

`catalogue/ttwright/` lists the MPI manifest features an install supports (`install.features`). The implemented items
must be exactly the features that the example `contracts` of `ttwright-contract` prints (`crates/ttwright-contract/src/supports.rs`): a pull
request that adds a feature adds its item in the same pull request, or `cargo xtask catalogue check` fails.

Tests say which features they prove, with the typed ids that the `build.rs` of `ttwright-testkit` writes from the
catalogue:

```rust
use ttwright_testkit::{covers, ids};

#[test]
fn a_patch_applies_in_memory_and_on_disk() {
    covers(&[ids::install::features::ASSET_OP_2]);
    // ...
}
```

An id the catalogue does not have does not compile. Tag only what the test runs and checks; more than ten ids in one
test needs a `// covers-table: <reason>` comment. How the check and the reports work is the same for every product: see
[docs/testing.md](../../testing.md#feature-catalogues) and [feature catalogues](../../features/feature-catalogues.md).
