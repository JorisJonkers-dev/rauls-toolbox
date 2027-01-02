#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Packs the built programs of a product into the archive of its system.
#
#   packaging-pack.sh <product> <version> <system> <arch> <format> <bin-dir> <out-dir>
#
# bin-dir holds the built programs (as <name>[.exe]) and, in its folder lists/, the lists of
# licences that build-program.sh wrote. Every file in bin-dir itself is a program and goes into
# the package, named by packaging-names.js. The archive is
# written to <out-dir>, with the checksum list of the product and system beside it.
set -eu

product="${1:?usage: packaging-pack.sh <product> <version> <system> <arch> <format> <bin-dir> <out-dir>}"
version="${2:?}"
system="${3:?}"
arch="${4:?}"
format="${5:?}"
bin="${6:?}"
out="${7:?}"

# The suffix of a program file on this system.
suffix=""
case "$system" in
    windows) suffix=".exe" ;;
esac

args=()
for program in "$bin"/*; do
    [ -f "$program" ] || continue
    name="$(basename "$program")"
    # The name without the suffix of the system, as packaging-names.js knows it.
    args+=("${name%"$suffix"}=$program")
done
[ ${#args[@]} -gt 0 ] || { echo "::error::no programs in $bin" >&2; exit 1; }

mkdir -p "$out"
node "$GITHUB_WORKSPACE/.github/scripts/packaging-pack.js" "$product" "$version" \
    "$system" "$arch" "$format" "$out" "${args[@]}" "$bin"/lists/*.json
