#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Ported-From: loot-rs/loot-scripts
# Original: scripts/fuzz-run.sh@52dfb392bbfc
# Run fuzz targets for a fixed time each, seeded from fuzz/loot/seeds/<target> and, for the masterlist target, from the
# synthetic masterlists of the golden tests. Needs a nightly toolchain and cargo-fuzz.
#
#   scripts/loot/fuzz-run.sh                      every target, FUZZ_SECONDS (default 15) each
#   scripts/loot/fuzz-run.sh condition 600        one target, 600 seconds
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
seconds="${2:-${FUZZ_SECONDS:-15}}"
cd "$root"
fuzz_dir=fuzz/loot
if [ $# -ge 1 ]; then targets=("$1"); else mapfile -t targets < <(cargo +nightly fuzz list --fuzz-dir "$fuzz_dir"); fi
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
for target in "${targets[@]}"; do
  dirs=("$fuzz_dir/corpus/$target")
  mkdir -p "$fuzz_dir/corpus/$target"
  [ -d "$fuzz_dir/seeds/$target" ] && dirs+=("$fuzz_dir/seeds/$target")
  if [ "$target" = masterlist_yaml ]; then
    mkdir -p "$scratch/$target"
    for file in crates/loot-api/tests/golden_check/*/masterlist.yaml; do
      cp "$file" "$scratch/$target/$(basename "$(dirname "$file")")"
    done
    dirs+=("$scratch/$target")
  fi
  echo "== $target ($seconds s)"
  cargo +nightly fuzz run --fuzz-dir "$fuzz_dir" "$target" "${dirs[@]}" -- -max_total_time="$seconds" -rss_limit_mb=2048 -timeout=10
done
