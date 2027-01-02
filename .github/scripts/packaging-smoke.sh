#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# The smoke test of a tarball package, as a person gets it: the checksum is checked, the
# archive is unpacked into an empty folder, and the system's smoke test runs the programs
# in it. On Linux install.sh is also run into a prefix, by the smoke test itself.
#
#   packaging-smoke.sh <product> <version> <system> <arch> <packages-dir>
#
# system: linux or macos (Windows has its own step, for the zip and the installer)
# packages-dir: the folder the archive was written to
#
# Writes the checksum list SHA256SUMS-<system> beside the archive. Uses shasum on
# macOS, where sha256sum is not on every runner.
set -eu

product="${1:?usage: packaging-smoke.sh <product> <version> <system> <arch> <packages-dir>}"
version="${2:?}"
system="${3:?}"
arch="${4:?}"
dir="${5:?}"

base="$product-$version-$system-$arch"
cd "$dir"

case "$system" in
    linux)
        sha256sum "$base.tar.gz" > "SHA256SUMS-linux"
        sha256sum --check "SHA256SUMS-linux"
        ;;
    macos)
        shasum -a 256 "$base.tar.gz" > "SHA256SUMS-macos"
        shasum -a 256 --check "SHA256SUMS-macos"
        ;;
    *)
        echo "::error::no smoke test driver for $system" >&2
        exit 2
        ;;
esac

unpacked="$(mktemp -d)"
tar -xzf "$base.tar.gz" -C "$unpacked"
node "$GITHUB_WORKSPACE/.github/scripts/packaging-inventory.js" "$unpacked/$base"
"$GITHUB_WORKSPACE/.github/packaging/$system/smoke-test.sh" "$unpacked/$base" "$product" "$version"
rm -rf "$unpacked"
