# SPDX-License-Identifier: GPL-3.0-only
# Ported-From: nv-rs-fork/packages-linux-files
Raul's Toolbox for Linux (x86_64)
=================================

What this is: a program of Raul's Toolbox, an unofficial mod manager and launcher for
Fallout: New Vegas and Fallout 3. This package carries no game data. Playing needs a
purchased copy of the game; the programs read the player's own files only after they have
confirmed ownership.

The package raul holds two programs: raul (the command line) and raul-desktop (the window).
The package nvengine holds the engine, nvengine.

Install
  Unpack the tarball, then in the folder:   ./install.sh            (to ~/.local; --prefix DIR for another place)
  Or run the program where it is unpacked; nothing outside the folder is needed.

Use
  raul --help                                the commands of the command line
  raul <command> --help                      what one command does

The window (raul-desktop) also puts a desktop entry in share/applications when install.sh runs.

Files
  The programs, LICENSE.txt (GPL-3.0-only), OWNERSHIP.md (no game content is shipped),
  README.txt (this file), install.sh, INSTALLED-FILES.sha256 (SHA-256 of every
  other file),
  THIRD-PARTY.txt (the licences of what the programs are built from), NOTICES/ (of ported
  code), and for the window a desktop entry.

Licence: GPL-3.0-only; source at https://github.com/JorisJonkers-dev/rauls-toolbox at the release's tag.
The packages are not signed yet.
