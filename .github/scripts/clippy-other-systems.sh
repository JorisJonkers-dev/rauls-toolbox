#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Clippy for Windows and macOS on this machine, for the workspace in the current folder. It finds what only those
# systems compile, such as an import that is used on Linux alone, without a runner of theirs. Nothing is linked and no
# test runs: that stays with the merge queue. The one part that needs a tool of the other system is the C code of some
# dependencies, and no-c-compiler.sh stands in for it.
set -euo pipefail

stand_in="$(cd "$(dirname "$0")" && pwd)/no-c-compiler.sh"
for target in x86_64-pc-windows-msvc aarch64-apple-darwin; do
  echo "::group::Clippy for $target"
  rustup target add "$target"
  for tool in CC CXX AR; do
    export "${tool}_${target//-/_}=$stand_in"
  done
  cargo clippy --workspace --all-targets --profile ci --target "$target" -- -D warnings
  echo "::endgroup::"
done
