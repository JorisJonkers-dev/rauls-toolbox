#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Joins the two macOS halves of every program with lipo and checks that both processors
# are in the result.
#
#   packaging-lipo.sh <product> <halves-dir> <out-dir>
#
# halves-dir holds macos-half-<product>-aarch64-apple-darwin/ and
# macos-half-<product>-x86_64-apple-darwin/, each with the same program files.
# out-dir gets the joined programs, and the lists of licences (lists/) of one half: both halves
# are built from the same crates and packages.
set -eu

product="${1:?usage: packaging-lipo.sh <product> <halves-dir> <out-dir>}"
halves="${2:?}"
out="${3:?}"

mkdir -p "$out"
for half in "$halves/macos-half-$product-aarch64-apple-darwin"/*; do
    [ -f "$half" ] || continue
    name="$(basename "$half")"
    lipo -create -output "$out/$name" \
        "$halves/macos-half-$product-aarch64-apple-darwin/$name" \
        "$halves/macos-half-$product-x86_64-apple-darwin/$name"
    chmod 0755 "$out/$name"
    archs="$(lipo -archs "$out/$name")"
    # lipo names them in either order, with one space between: each is looked for on its own.
    for arch in arm64 x86_64; do
        case " $archs " in
            *" $arch "*) ;;
            *) echo "::error::$name is not universal: lipo -archs says '$archs'" >&2; exit 1 ;;
        esac
    done
done
cp -R "$halves/macos-half-$product-aarch64-apple-darwin/lists" "$out/lists"
