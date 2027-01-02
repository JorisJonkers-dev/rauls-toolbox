# Install Raul

Summary: download a package of a release for your system, unpack it, and run the program. The packages are not signed yet.

## What it is

Raul and the engine are released apart. A release carries the package of its product, `raul`
(which holds both the command line `raul` and the window `raul-desktop`) or `nvengine` (the
engine), for Linux, Windows and macOS. There is a tarball for Linux, a zip and an installer
for Windows and a tarball for macOS; an AppImage and a dmg are left out for now. The
Download page of the site lists the files of the newest release of each product. Each name
says the product, the version, the system and the processor, for example
`raul-0.1.0-linux-x86_64.tar.gz`.

## State

Partly built. The workflow that builds the packages exists (`.github/workflows/packages.yml`).
On Linux every package is a tarball with `install.sh`, which puts the programs under a
prefix; the package `raul` carries a desktop entry for the window too. On Windows the
package comes as a zip and an Inno Setup installer. On macOS every program is built for
both processors and joined with `lipo` into one universal binary. The window is built with
plain cargo, as `.github/actions/window` does; `tauri.conf.json` has
`"bundle": {"active": false}`, so the bundler of Tauri makes no package. The packages are
not signed; signing needs accounts of the owner (the ticket, out of scope). A trial run on
GitHub proves the workflow on the three systems.

## How to use it

1. Open the Download page of the site and find the newest release.
2. Download the package of your system:
   - **Linux**: `raul-<version>-linux-x86_64.tar.gz`. Unpack it with
     `tar -xzf raul-<version>-linux-x86_64.tar.gz`, then run `./install.sh` in the unpacked
     folder (to `~/.local`; `--prefix DIR` for another place), or run the programs where
     they are.
   - **Windows**: `raul-<version>-windows-x86_64.zip`, or the installer
     `raul-<version>-windows-x86_64.exe`. Unpack the zip with the explorer or
     `Expand-Archive`, or run the installer (per user, no administrator rights).
   - **macOS**: `raul-<version>-macos-universal.tar.gz`. Unpack it with `tar -xzf`. Every
     binary is universal: it runs on Apple silicon and Intel Macs.
3. Run a program from the unpacked folder: `./raul --version` on Linux and macOS,
   `raul.exe --version` on Windows. It answers with its version.

## What is in a package

- The programs of the product. The package `raul` holds two: `raul`, the command line,
  which carries its data files inside the program (compiled in with `include_str!`) and
  downloads engines and tools into your own data folder when you ask; and `raul-desktop`,
  the window, which needs the web view of the system at run time. The package `nvengine`
  holds the engine, which reads your game files at the paths a launch plan names; Raul
  passes the plan.
- `LICENSE.txt`: the licence of this project (GPL-3.0-only).
- `OWNERSHIP.md`: the text on the ownership of the game (LEGAL.md). Playing needs your own
  purchased copy of Fallout: New Vegas.
- `README.txt`: a read-me for your system.
- `install.sh` (Linux): puts the programs in `bin` under a prefix and, for the package
  `raul`, the desktop entry in `share/applications`.
- `raul-desktop.desktop` (Linux, the package `raul`): the desktop entry for the window.
- `NOTICES/`: the notices of the code ported from other projects.
- `THIRD-PARTY.txt`: the licence texts of every crate the programs are built from and, for
  the window, of the npm packages whose code the build of the front end put into it.
- `INSTALLED-FILES.sha256`: the SHA-256 of every other file in the package, which an update
  of an unpacked folder checks. Check them with `sha256sum -c INSTALLED-FILES.sha256` on Linux,
  `shasum -a 256 -c INSTALLED-FILES.sha256` on macOS, `Get-FileHash` on Windows. The Windows
  installer leaves the file out: an installed copy is not updated by Raul, and neither is one
  that `install.sh` put under a prefix.

## What happens

- Nothing of a game is in a package. The workflow applies the game-content rules to the
  folder that is packed (`.github/scripts/packaging-guard.js`); a finding stops the build.
  (`cargo xtask guard` checks the tracked files of the repository and takes no folder, so
  the rules for a packed folder live in that script.)
- The smoke test tries each package as a person gets it: the checksum is checked, the
  archive is unpacked into an empty folder, the programs in it are run, and on Linux
  `install.sh` is run into a prefix and the installed programs are run too. On Windows the
  installer also installs silently into a folder, the installed program is run, and the
  installer uninstalls again.
- A published package is built from clean sources without any cache; a trial may use the
  cache. A tagged build sets `RAUL_RELEASE_BUILD`, which marks the program as a release
  build (crates/raul-core/src/build_info.rs); a trial does not, and the smoke test of a
  release refuses a program that calls itself a development build. Windows programs of a
  trial and of a release alike link the C runtime in and have the paths of the build machine
  remapped.
- The build jobs only read; separate jobs publish to the release with the rights to attest
  and upload, after they have checked that every uploaded file is in the checksum list of
  its system.
- Every file of a release has a build attestation
  (`gh attestation verify <file> --repo JorisJonkers-dev/rauls-toolbox`). It says that a run of
  `packages.yml`, started on `main`, published these bytes. It does not say which job compiled
  them, and the commit it names is that of `main` when the run started, not that of the tag;
  the build jobs check out the tag. The publish jobs make it, so that no job that runs the
  build scripts of dependencies holds a token that can attest.
- The packages are not signed yet. Windows may show a warning, and macOS may refuse to open
  the program until you allow it in the settings.

## Where it lives

The workflow: `.github/workflows/packages.yml`. The scripts: `.github/scripts/packaging-*`
(`packaging-names.js` makes the names, `packaging-contents.js` says which files are in,
`packaging-guard.js` refuses game content, `packaging-licenses.js` collects the licence
texts, `packaging-pack.js` assembles the package, `packaging-version.sh` reads the version,
`packaging-guard-release.sh` guards the tag, `packaging-pack.sh` and `packaging-smoke.sh`
drive the pack and smoke steps, `packaging-publish-verify.sh` checks the downloaded
packages). The files for each system: `.github/packaging/{linux,macos,windows}/`. The
Download page: `apps/raul-ui/src/site/pages/DownloadPage.vue`.
