# Installing Tale of Two Wastelands

Summary: install an MPI package such as Tale of Two Wastelands from the player's own game copies with `raul ttw`.

`ttwright` reads an installer package (an `.mpi` file) and the player's own copies of the games it names, and writes the
result into one destination folder. `raul ttw install` runs it inside Raul and adds the output to an Instance as one Mod.
The package and the games are the player's; none is in this repository. For the package format see
[installer-packages.md](installer-packages.md).

## State

Built. `raul ttw` has the commands `install`, `inspect`, `extract` and `verify`. The older ways, `raul-legacy ttw` and the
standalone `ttwright` program, still work and go in a later change. The window page is not described here.

## How to use it

```sh
raul ttw verify                                                 # are the two game copies there, did an install stop halfway
raul ttw inspect ~/Downloads/made-up-package.mpi                # title, version, needs, and whether Raul installs it
raul ttw install ~/Downloads/made-up-package.mpi --dry-run      # what it will do; writes nothing
raul ttw install ~/Downloads/made-up-package.mpi                # shows the same, asks, and installs
raul ttw install ~/Downloads/made-up-package.mpi --resume       # goes on after a stop or a failure
raul ttw extract ~/Downloads/made-up-package.mpi ~/unpacked     # every file of the package, for a look at its parts
```

`install` works on the current Instance; `--instance` names another one and `--profile` a Profile. It takes the game of
the Instance as Fallout: New Vegas, and the one copy of Fallout 3 that `raul game find` finds. When there is none or more
than one, it says so and `--fallout3` names the folder; `--new-vegas` names another copy of the other game.

The older commands:

```sh
ttwright inspect --mpi ~/Downloads/made-up-package.mpi          # title, version, supported or not; writes nothing
ttwright install --mpi ~/Downloads/made-up-package.mpi --fo3 ~/Games/fo3-copy --fnv /path/to/nv-copy --dest ~/out --dry-run
raul-legacy config set ttw.package ~/Downloads/made-up-package.mpi
raul-legacy ttw --instance ~/raul/inst --profile Default --fallout3 ~/Games/fo3-copy
raul-legacy ttw --instance ~/raul/inst --resume                  # after a cancel or a stop
```

The other `ttwright` commands are `extract` (unpack a package), `verify` and `detect` (game copies), `logs` (recent
install logs), `contracts` and `schema` (the JSON documents).

| Old | New |
| --- | --- |
| `raul-legacy ttw`, `ttwright install` | `raul ttw install`; there is no way yet to install into a plain folder without an Instance |
| `raul config set ttw.package` | name the package on the command line |
| `ttwright inspect`, `ttwright extract` | `raul ttw inspect`, `raul ttw extract` |
| `ttwright verify` | `raul ttw verify` |
| `ttwright detect` | `raul game find` |
| `ttwright logs` | `raul logs` |

## What happens

- `raul ttw install` first shows a plan: the title and the version of the package, the two game copies, the Mod and the
  Profile, and what becomes of an earlier install that stopped. A yes starts it. When something of that changed in between,
  the plan is refused and nothing is done.
- It refuses with exit 2, before anything is written: an Instance or a Profile that is not known, a game copy that is
  missing, a Mod of that name already in the Instance, a file that is no package, and a package that needs something Raul
  does not have (`raul ttw inspect` says what). Exit 3 is a damaged package or a game copy that is not the expected one, and
  exit 4 a failed or stopped install.
- `raul ttw verify` reads only names. It ends with exit 3 when a main file of a game is missing, no copy can be chosen, or
  an install stopped halfway. Whether the files of a game are the expected ones is checked by the package itself, before it
  installs anything.
- `raul ttw extract` makes a new folder and leaves none behind when it stops early.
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
- The package goes into memory when its unpacked files fit into the free memory and 4 GB are left for the work. Otherwise it
  is unpacked into the work folder first, which needs that much more space on the disk and is slower. The log says so.
- A damaged package is refused before anything is installed. The message names the package, the file in it that cannot be
  unpacked, and what is wrong. A file of it that unpacks to more than 1 GB counts as damaged. A download that did not
  finish or a disk that fails looks like this: download the package again.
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
  [`raul-jobs`](../../crates/raul-jobs/src/ttw.rs), [`raul-drivers`](../../crates/raul-drivers/src/ttw.rs), [`raul-cli-legacy`](../../crates/raul-cli-legacy/src/ttw.rs).
- Tests: `crates/raul-jobs/src/ttw/tests.rs`, `crates/raul-cli-legacy/tests/ttw.rs`, the unit tests of `raul-drivers`, and the tests of the `ttwright` crates.
  The features it supports are in [`catalogue/ttwright/`](../../catalogue/ttwright/).
