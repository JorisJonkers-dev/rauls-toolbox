# SPDX-License-Identifier: GPL-3.0-only
# Ported-From: nv-rs-fork/packages-windows-installer
Raul's Toolbox for Windows (x86_64)
===================================

What this is: a program of Raul's Toolbox, an unofficial mod manager and launcher for
Fallout: New Vegas and Fallout 3. This package carries no game data. Playing needs a
purchased copy of the game; the programs read the player's own files only after they have
confirmed ownership.

The package raul holds two programs: raul (the command line) and raul-desktop (the window).
The package nvengine holds the engine, nvengine.

Install
  Run the installer (<product>-<version>-windows-x86_64.exe) and choose a folder, or unpack
  the zip and run the program where it is; nothing outside the folder is needed.
  The installer is per user and needs no administrator rights.

Use
  raul --help                                the commands of the command line
  raul <command> --help                      what one command does

Files
  The programs, LICENSE.txt (GPL-3.0-only), OWNERSHIP.md (no game content is shipped),
  README.txt (this file), INSTALLED-FILES.sha256 (SHA-256 of every other file),
  THIRD-PARTY.txt (the licences of what the programs are built from) and NOTICES/ (of ported code).

Licence: GPL-3.0-only; source at https://github.com/JorisJonkers-dev/rauls-toolbox at the release's tag.
The packages and the installer are not signed yet: Windows SmartScreen asks before the first run.
