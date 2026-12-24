# Installing Tale of Two Wastelands

Summary: install an MPI package such as Tale of Two Wastelands from the player's own game copies with `raul-legacy ttw` or `ttwright`.

`ttwright` reads an installer package (an `.mpi` file) and the player's own copies of the games it names, and writes the
result into one destination folder. `raul-legacy ttw` runs it inside Raul and adds the output to an Instance as one Mod. The
package and the games are the player's; none is in this repository. For the package format see
[installer-packages.md](installer-packages.md).

## State

The `raul` commands on this page are in `raul-legacy`, the old Toolbox command line, until it and `raul` merge.

Built. `raul-legacy ttw` (old Toolbox command line `raul-legacy ttw`) and the standalone `ttwright` program both work. Resume,
dry run and the JSON streams exist. The window page is not described here.

## How to use it

```sh
ttwright inspect --mpi ~/Downloads/made-up-package.mpi          # title, version, supported or not; writes nothing
ttwright install --mpi ~/Downloads/made-up-package.mpi --fo3 ~/Games/fo3-copy --fnv /path/to/nv-copy --dest ~/out --dry-run
raul-legacy config set ttw.package ~/Downloads/made-up-package.mpi
raul-legacy ttw --instance ~/raul/inst --profile Default --fallout3 ~/Games/fo3-copy
raul-legacy ttw --instance ~/raul/inst --resume                  # after a cancel or a stop
```

The other `ttwright` commands are `extract` (unpack a package), `verify` and `detect` (game copies), `logs` (recent
install logs), `contracts` and `schema` (the JSON documents).

## What happens

- `raul-legacy ttw` takes the game folders and the package from its flags, then from `raul-legacy config`. The package may be the
  `.mpi` or the downloaded archive that holds it; an archive is unpacked into `<instance>/.raul/ttw/package` first, after
  a free-space check (the unpacked size plus about 40 GiB for the install; the dry run needs only the first part).
- The output is written under `<instance>/.raul/ttw` and then added as the Mod `Tale of Two Wastelands`, with its plugins
  enabled in the Profile. On success the work folder is removed.
- Refused with exit 2 and nothing written: no Instance, a missing Profile, a missing game folder or package, a Mod of that name
  already in the Instance, or a package or feature `ttwright` does not support. Exit 4 is a
  failed or cancelled run (the timeout counts as a cancel; default three hours, `--timeout-secs`).
- A cancelled or failed run keeps its work folder and says so; the same command with `--resume` continues. A journal in
  the destination (`.ttwright-journal.json`) lets `ttwright` skip files and archives already written; it refuses a journal of
  another package or other game copies (`resume_mismatch`). A failed step of adding the Mod is rolled back.
- An archive is written only when every file that goes into it was made. When one fails, the archive counts as failed and
  `--resume` makes it again.
- A file that a game archive does not hold fails, with the name of the file and of the archive.
- A damaged package is refused before anything is installed. The message names the package, the file in it that cannot be
  unpacked, and what is wrong. A download that did not finish or a disk that fails looks like this: download the package
  again.
- A damaged archive of a game fails the files that come from it, with the name of the archive. Let the store verify the
  files of the game, make a new copy, and run again with `--resume`.
- The checks and the steps at the end of a package find a file whatever the case of its name, as on Windows.
- `ttwright` writes only inside `--dest`. A file the manifest aims outside it goes under `_ttwright_game_root/` and is
  listed in the result.
- Package versions 3.3 and 3.4 of the TTW package are supported; another version is refused with `unsupported_version`
  (exit 3) unless `--allow-unsupported-version` is given. `ttwright contracts --json` lists the supported features.
- `ttwright install --json` prints one result document on stdout and event lines on stderr, and never looks for game
  copies; without `--json` it looks in Steam libraries unless `--no-detect`. Its exit codes: 0 success, 1 failed,
  2 usage, 3 unsupported, 4 cancelled. `raul-legacy ttw --json` prints `raul-events` lines and a `raul-ttw-result` document.
- A source location the package declares but cannot fill is bound with `--location NAME=PATH`; an unbound required one stops
  the install before any file is written.

## Limits and known faults

- The package itself must be downloaded by the player from its publisher.
- Only the manifest features listed by `ttwright contracts --json` are implemented; any other is refused before writing.
- Raul keeps the older error codes `tool_missing`, `tool_unverifiable` and `contract_refused` only for old result documents.

## Where it lives

- Component pages: [ttwright](../components/ttwright.md), [raul](../components/raul.md); usage notes in
  [ttwright USAGE](../components/ttwright/USAGE.md).
- Crates: [`ttwright-cli`](../../crates/ttwright-cli/), [`ttwright-api`](../../crates/ttwright-api/),
  [`ttwright-core`](../../crates/ttwright-core/), [`ttwright-media`](../../crates/ttwright-media/),
  [`raul-drivers`](../../crates/raul-drivers/src/ttw.rs), [`raul-cli-legacy`](../../crates/raul-cli-legacy/src/ttw.rs).
- Tests: `crates/raul-cli-legacy/tests/ttw.rs`, the unit tests of `raul-drivers`, and the tests of the `ttwright` crates.
  The features it supports are in [`catalogue/ttwright/`](../../catalogue/ttwright/).
