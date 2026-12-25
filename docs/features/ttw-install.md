# Installing Tale of Two Wastelands

Summary: install an MPI package such as Tale of Two Wastelands from the player's own game copies with `raul ttw`.

An installer package (an `.mpi` file) makes new game files out of the player's own copies of the games it names. `raul ttw
install` adds these files to an Instance as one Mod, or writes them into a folder. The package and the games are the
player's; none is in this repository. For the package format see [installer-packages.md](installer-packages.md).

## State

Built. The window page is not described here.

## How to use it

```sh
raul ttw verify                                                 # are the two game copies there, did an install stop halfway
raul ttw inspect ~/Downloads/made-up-package.mpi                # title, version, needs, and whether Raul installs it
raul ttw install ~/Downloads/made-up-package.mpi --dry-run      # what it will do; writes nothing
raul ttw install ~/Downloads/made-up-package.mpi                # shows the same, asks, and installs
raul ttw install ~/Downloads/made-up-package.mpi --resume       # goes on after a stop or a failure
raul ttw install ~/Downloads/made-up-package.mpi --folder ~/ttw-files   # into a folder, without an Instance
raul ttw extract ~/Downloads/made-up-package.mpi ~/unpacked     # every file of the package, for a look at its parts
```

`install` works on the current Instance; `--instance` names another one and `--profile` a Profile. The package is the
`.mpi` or the download that holds it. The games come from here:

| Game | Without an option | Another copy |
| --- | --- | --- |
| Fallout: New Vegas | the game of the Instance; with `--folder` as for Fallout 3 | `--new-vegas` |
| Fallout 3 | the copy that the settings name, or the only one that `raul game find` finds | `--fallout3` |
| Oblivion | never looked for; a package that needs it says so | `--oblivion` |

When there is no copy or more than one, the command says so and asks for the folder.

- `--folder` writes the files into a new or empty folder as they are. No Mod is made and no Instance is touched. A folder
  with other files is refused, and so is one inside a game. `raul ttw verify --folder` looks for an install that stopped
  there: go on with it with `--resume`, or choose another folder.
- `--location 'NAME=PATH'` gives a folder or an archive that a package asks for by name. `raul ttw inspect` lists the
  names. The folder is only read.
- `--allow-unsupported-version` installs a version of Tale of Two Wastelands that Raul was not tried with.

## What happens

- `raul ttw install` first shows a plan: the title and the version of the package, the game copies, where the files go, and
  what becomes of an earlier install that stopped. A yes starts it. When something of that changed in between, the plan is
  refused and nothing is done.
- It refuses with exit 2, before anything is written: an Instance or a Profile that is not known, a game copy that is
  missing, a Mod of that name already in the Instance, a file that is no package, a package that needs something that was
  not named, and a feature or a version that Raul does not support. Exit 3 is a damaged package or a game copy that is not
  the expected one, and exit 4 a failed or stopped install.
- `raul ttw verify` reads only names. It ends with exit 3 when a main file of a game is missing, no copy can be chosen, or
  an install stopped halfway. Whether the files of a game are the expected ones is checked by the package itself, before it
  installs anything.
- `raul ttw extract` makes a new folder and leaves none behind when it stops early.
- A download is unpacked first, after a check of the free space: the unpacked size and about 40 GiB for the install.
- For an Instance the files are made under `<instance>/.raul/ttw` and then added as the Mod `Tale of Two Wastelands`, with
  its plugins enabled in the Profile. On success the work folder is removed. A step of adding the Mod that fails is rolled
  back.
- A run that stopped or failed keeps its files and says so; the same command with `--resume` goes on. A journal beside the
  files (`.ttwright-journal.json`) says which files and archives are written; a journal of another package or of other game
  copies is refused. An install that takes longer than three hours is stopped.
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
- An install writes only where its files go. A file that the package aims outside goes under `_ttwright_game_root/`, with a
  warning.

## Limits and known faults

- The package itself must be downloaded by the player from its publisher.
- Versions 3.3 and 3.4 of the package of Tale of Two Wastelands are supported.
- Only the features of a package that [`catalogue/ttwright/`](../../catalogue/ttwright/) lists are implemented; any other is
  refused before writing.

## Where it lives

- Component pages: [ttwright](../components/ttwright.md), [raul](../components/raul.md); usage notes in
  [ttwright USAGE](../components/ttwright/USAGE.md).
- Crates: [`ttwright-cli`](../../crates/ttwright-cli/), [`ttwright-api`](../../crates/ttwright-api/),
  [`ttwright-core`](../../crates/ttwright-core/), [`ttwright-media`](../../crates/ttwright-media/),
  [`raul-jobs`](../../crates/raul-jobs/src/ttw.rs), [`raul-drivers`](../../crates/raul-drivers/src/ttw.rs), [`raul-cli-legacy`](../../crates/raul-cli-legacy/src/ttw.rs).
- Tests: `crates/raul-jobs/src/ttw/tests.rs`, `crates/raul-cli-legacy/tests/ttw.rs`, the unit tests of `raul-drivers`, and the tests of the `ttwright` crates.
  The features it supports are in [`catalogue/ttwright/`](../../catalogue/ttwright/).
