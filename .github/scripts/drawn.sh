#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# usage: drawn.sh [all|part], after the engine tests.
# Fails when the tests that draw were left out because no graphics driver was found. They are one test, whose name says
# which it was (engine/crates/nvengine-render-wgpu/tests/picture.rs), and both pass. With `all`, after a run of every
# crate, it also fails when neither name is there. With `part`, after one part of them, it fails when no test that draws
# is there: each part has crates with such tests.
set -euo pipefail
results=${RESULTS:-engine/target/nextest/ci/junit.xml}
has() { [ -f "$results" ] && grep -q "$1" "$results"; }
if has all_left_out_because_there_is_no_graphics_driver; then
  echo "::error title=Nothing was drawn::this machine has no graphics driver, so the tests that draw were left out"
  exit 1
fi
if [ "${1:-}" = all ] && ! has the_made_up_world_is_in_the_picture; then
  echo "::error title=Nothing was drawn::$results does not name the test that draws"
  exit 1
fi
if [ "${1:-}" = part ] && ! has 'drawn::' && ! has the_made_up_world_is_in_the_picture; then
  echo "::error title=Nothing was drawn::$results names no test that draws"
  exit 1
fi
