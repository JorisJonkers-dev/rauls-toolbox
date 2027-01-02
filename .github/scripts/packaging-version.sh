#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Reads the version of a product from its version.txt, which release-please writes, and
# validates it against a release tag when one is given.
#
#   packaging-version.sh <product> [tag]
#
# product: raul or nvengine
# tag:     a release-please tag like raul-v0.1.0, or empty for a trial
#
# Writes to GITHUB_OUTPUT:   version=<the version of version.txt>
# Writes to GITHUB_ENV:      RAUL_RELEASE_BUILD=1, but only when a tag is given: a release
#                            build is one the release workflow made (crates/raul-core/build.rs
#                            and src/build_info.rs); a trial is a development build.
#
# Stops when the version of version.txt and the version of the tag differ: a package must
# not be named for a version its program does not say.
set -eu

product="${1:?usage: packaging-version.sh <product> [tag]}"
tag="${2:-}"

case "$product" in
    raul) file="crates/raul/version.txt" ;;
    nvengine) file="engine/crates/nvengine/version.txt" ;;
    *) echo "::error::no product $product" >&2; exit 2 ;;
esac

version="$(tr -d '[:space:]' < "$file")"
[ -n "$version" ] || { echo "::error::$file is empty" >&2; exit 1; }
# Only digits and dots in the form 1.2.3 (with an optional pre-release suffix after a dash):
# the version goes into file names and into GITHUB_OUTPUT, and must not carry anything else.
case "$version" in
    *[!0-9.A-Za-z-]*|*..*|.*|*.)
        echo "::error::$file says '$version', which is not a version of digits and dots" >&2
        exit 1
        ;;
esac
if ! printf '%s' "$version" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$'; then
    echo "::error::$file says '$version', which is not a version in the form 1.2.3" >&2
    exit 1
fi

if [ -n "$tag" ]; then
    # The tag has the form <product>-vX.Y.Z; the guard has checked that already.
    want="${tag#*-v}"
    if [ "$version" != "$want" ]; then
        echo "::error::$file says $version, but the tag $tag says $want; release-please has not written the file yet, or the tag is wrong" >&2
        exit 1
    fi
    # A tagged build is a release build: the program offers updates and does not show its commit.
    echo "RAUL_RELEASE_BUILD=1" >> "$GITHUB_ENV"
fi

echo "version=$version" >> "$GITHUB_OUTPUT"
echo "version $version of $product (from $file)"
