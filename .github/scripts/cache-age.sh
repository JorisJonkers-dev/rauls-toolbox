#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# usage: cache-age.sh, in the folder of the repository, as the last step of a job that saves a Cargo cache.
#
# Gives every file of the build folders the present time. rust-cache deletes what is older than a week when it restores a
# cache whose name does not fit exactly, and a package of somebody else that was built once keeps its time from cache to
# cache. So a week after they were built, every run would compile all of them again (docs/ci.md, "When the files turn a
# week old").
#
# All get the same time: Cargo builds a package again when something it depends on is newer than the package.
set -euo pipefail

now=$(date +%Y%m%d%H%M.%S)
for dir in target engine/target apps/raul-desktop/target python/target; do
  if [ -d "$dir" ]; then
    find "$dir" -exec touch -h -t "$now" {} +
    echo "$dir: every file has the time $now"
  fi
done
