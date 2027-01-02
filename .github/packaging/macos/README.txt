# SPDX-License-Identifier: GPL-3.0-only
# Ported-From: nv-rs-fork/packages-macos-files
Raul's Toolbox for macOS (Apple silicon and Intel)
==================================================

What this is: a program of Raul's Toolbox, an unofficial mod manager and launcher for
Fallout: New Vegas and Fallout 3, built natively for macOS as one binary for Apple silicon
and Intel Macs (two builds joined with lipo). This package carries no game data. Playing
needs a purchased copy of the game; the programs read the player's own files only after they
have confirmed ownership.

The package raul holds two programs: raul (the command line) and raul-desktop (the window).
The package nvengine holds the engine, nvengine.

Install
  Unpack the tarball and run the program where it is; nothing outside the folder is needed.
  Or copy the program to /Applications or ~/Applications.

Use
  raul --help                                the commands of the command line
  raul <command> --help                      what one command does

The binary is not signed or notarised yet: macOS asks before the first run (System Settings,
Privacy & Security).

Files
  The programs (universal: arm64 and x86_64), LICENSE.txt (GPL-3.0-only), OWNERSHIP.md (no
  game content is shipped), README.txt (this file), INSTALLED-FILES.sha256 (SHA-256 of every other file),
  THIRD-PARTY.txt (the licences of what the programs are built from) and NOTICES/ (of ported code).

Licence: GPL-3.0-only; source at https://github.com/JorisJonkers-dev/rauls-toolbox at the release's tag.
