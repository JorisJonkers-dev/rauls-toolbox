#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Verifies the downloaded packages of one system before they go to the release: every
# checksum list must check, and every file that goes to the release must be in a list.
#
#   packaging-publish-verify.sh <system> <dir>
#
# system: linux, macos or windows
# dir:    the folder the artifacts were downloaded to
set -eu

system="${1:?usage: packaging-publish-verify.sh <system> <dir>}"
dir="${2:?usage: packaging-publish-verify.sh <system> <dir>}"

# Node and not sha256sum: the build job of macOS runs this too, and it need not have that program.
node "$(dirname "$0")/packaging-sums.js" --check "$system" "$dir"
ls -l "$dir"
