# SPDX-License-Identifier: GPL-3.0-only
"""Builds the module for Python as `pip install` does, installs it into target/ and runs the tests on it.

    cd python && mise exec -- python check.py

Words after it go to unittest, such as `-k damaged`. Nothing outside of target/ is changed.
"""

import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE / "target" / "python"


def run(*words, **settings):
    print("+", *words, flush=True)
    subprocess.run([str(word) for word in words], cwd=HERE, check=True, **settings)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--profile", default="dev", help="the profile of Cargo; dev when it is left out")
    parser.add_argument("--config", action="append", default=[], help="a setting for Cargo, or a file with settings")
    options, words = parser.parse_known_args()
    how = ["--locked", "--profile", options.profile]
    for setting in options.config:
        how += ["--config", setting]

    shutil.rmtree(OUT, ignore_errors=True)
    run("maturin", "build", *how, "--interpreter", sys.executable, "--out", OUT / "wheels")
    [wheel] = (OUT / "wheels").glob("*.whl")
    # No index: the library needs no other package.
    run(sys.executable, "-m", "pip", "install", "--quiet", "--no-index", "--target", OUT / "site", wheel)
    made_up = OUT / "made-up"
    run("cargo", "run", *how, "--example", "made-up-mods", "--", made_up)
    paths = {**os.environ, "PYTHONPATH": str(OUT / "site"), "MADE_UP_MODS": str(made_up)}
    # -b keeps what a passing test prints to itself, -W error a warning from passing by.
    run(sys.executable, "-W", "error", "-m", "unittest", "discover", "-s", "tests", "-b", *words, env=paths)


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as failed:
        sys.exit(failed.returncode)
