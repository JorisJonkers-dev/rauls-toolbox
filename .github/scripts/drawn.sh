#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# After the engine tests: fails when the tests that draw were left out because no graphics driver was found. Such a run is
# green otherwise (engine/crates/nvengine-render-wgpu/tests/picture.rs). Without a result file nothing was tested.
set -euo pipefail
results=${1:-engine/target/nextest/ci/junit.xml}
if [ -f "$results" ] && grep -q all_left_out_because_there_is_no_graphics_driver "$results"; then
  echo "::error title=Nothing was drawn::this machine has no graphics driver, so the tests that draw were left out"
  exit 1
fi
