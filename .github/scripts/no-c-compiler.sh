#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Stands in for a C compiler and its archiver when Clippy checks for another system. Clippy links nothing, so the
# build scripts only need the files they ask for to be there: every output is made, empty. Never use it to build.
set -euo pipefail

previous=""
for argument in "$@"; do
  case "$argument" in
    -Fo* | /Fo*) : > "${argument:3}" ;;
    -out:* | -OUT:* | /out:* | /OUT:*) : > "${argument#*:}" ;;
    *.a | *.lib) : > "$argument" ;;
    *) if [ "$previous" = "-o" ]; then : > "$argument"; fi ;;
  esac
  previous="$argument"
done
