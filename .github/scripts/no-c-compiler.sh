#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Stands in for a C compiler and its archiver when Clippy checks for another system. Clippy links nothing, so the
# build scripts only need the files they ask for to be there: every output is made, empty. A library is an archive with
# nothing in it, because sccache reads the libraries that a crate names. Never use it to build.
set -euo pipefail

archive() { printf '!<arch>\n' > "$1"; }

previous=""
for argument in "$@"; do
  case "$argument" in
    -Fo* | /Fo*) : > "${argument:3}" ;;
    -out:* | -OUT:* | /out:* | /OUT:*) archive "${argument#*:}" ;;
    *.a | *.lib) archive "$argument" ;;
    *) if [ "$previous" = "-o" ]; then : > "$argument"; fi ;;
  esac
  previous="$argument"
done
