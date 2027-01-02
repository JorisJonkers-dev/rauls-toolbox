#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Uploads the files of one system to the release. The checksum list goes last: when it is
# in the release, the system is complete. A second start that finds the list already there
# says so and changes nothing, so files people have already downloaded are not exchanged.
# When the list is not there, an earlier run was cut off; the files are replaced. An upload
# that was cut off can leave an asset behind under the file's name, in the state `starter`:
# only an asset in the state `uploaded`, with the size of the file, is there.
#
#   packaging-upload.sh <tag> <system> <dir>
#
# Needs GH_TOKEN and REPO in the environment, and `gh` on the PATH.
set -eu

tag="${1:?usage: packaging-upload.sh <tag> <system> <dir>}"
system="${2:?}"
dir="${3:?}"

cd "$dir"

list="SHA256SUMS-$system"

# What the release holds already: name, state and size of each asset.
existing="$(gh release view "$tag" --repo "$REPO" --json assets --jq '.assets[] | [.name, .state, .size] | @tsv')"

# When the checksum list of this system is in the release already, the system is complete.
if [ -f "$list" ]; then
    size="$(wc -c < "$list" | tr -d ' ')"
    if printf '%s\n' "$existing" | grep -qxF "$(printf '%s\tuploaded\t%s' "$list" "$size")"; then
        echo "the release holds $list already: $system is complete, nothing is changed"
        exit 0
    fi
fi

# Upload every file but the checksum list first.
files=""
for file in *; do
    case "$file" in
        SHA256SUMS-*) continue ;;
    esac
    files="$files $file"
done
# shellcheck disable=SC2086
if [ -n "$files" ]; then
    gh release upload "$tag" $files --repo "$REPO" --clobber
fi

# The checksum list goes last. --clobber removes what a run that was cut off left behind.
if [ -f "$list" ]; then
    gh release upload "$tag" "$list" --repo "$REPO" --clobber
fi

echo "uploaded $system to $tag"
