#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Checks in a build job what the publish job will check: the files that go to the release (the
# files directly in the packages folder, not the folder a package was staged in) against their
# checksum list, with the publish job's own script. So a trial finds what would stop a publish.
#
#   packaging-check-upload.sh <system> <packages-dir>
set -eu

system="${1:?usage: packaging-check-upload.sh <system> <packages-dir>}"
packages="${2:?usage: packaging-check-upload.sh <system> <packages-dir>}"

copy="$(mktemp -d)"
trap 'rm -rf "$copy"' EXIT
for file in "$packages"/*; do
    [ -f "$file" ] && cp "$file" "$copy/"
done
"$(dirname "$0")/packaging-publish-verify.sh" "$system" "$copy"
