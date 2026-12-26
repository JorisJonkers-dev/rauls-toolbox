# SPDX-License-Identifier: GPL-3.0-only
"""The made-up plugins that `examples/made-up-mods.rs` writes. `check.py` says where they are."""

import os
from pathlib import Path

ROOT = Path(os.environ["MADE_UP_MODS"])
DATA = ROOT / "Data"
MODS = ROOT / "mods"
ODD = ROOT / "odd"
WORLD = DATA / "MadeUpWorld.esm"
LIGHTER = DATA / "LighterRifle.esp"
STRONGER = DATA / "StrongerRifle.esp"
RIFLE = "MadeUpWorld.esm:000801"
