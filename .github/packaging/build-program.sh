#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Builds the programs of a product for a target and lays them out for packing.
#
#   build-program.sh <product> <target> <out-dir>
#
# product: raul or nvengine
# target:  a Rust target triple (for example aarch64-apple-darwin), or "host" for the
#          runner's own target (no --target flag)
# out-dir: where the built programs are written, as <name>[.exe]; nothing else goes into it
#          but the folder lists/, with the licences of what the programs are made of
#
# raul builds two programs: the command line (root workspace) and the window
# (apps/raul-desktop, a workspace of its own with its own lock file, after the front end
# that apps/raul-ui builds). nvengine builds the engine (engine workspace, with its own lock
# file). The toolchain comes from rust-toolchain.toml; no cache is read here. On Linux the
# window needs the web view libraries, which the workflow installs before it calls this
# script. RAUL_RELEASE_BUILD must be set by the caller for a release build (see
# crates/raul-core/build.rs); packaging-version.sh does that for a tagged build.
set -eu

product="${1:?usage: build-program.sh <product> <target> <out-dir>}"
target="${2:?usage: build-program.sh <product> <target> <out-dir>}"
out="${3:?usage: build-program.sh <product> <target> <out-dir>}"

# The suffix of a program file on this system, and the --target flag when one is given.
suffix=""
case "$(uname -s)" in
    MINGW*|MSYS*|CYGWIN*) suffix=".exe" ;;
esac
flag=""
[ "$target" = host ] || flag="--target $target"

# The number of jobs: the host may set CARGO_BUILD_JOBS (this machine sets 4); on a runner
# nothing sets it and 6 is used. Never raise what the host sets.
jobs="${CARGO_BUILD_JOBS:-6}"

# For a Windows build: the C runtime is linked into the program (crt-static) and the
# paths of the build machine are remapped out of it. Given as a --config file, not through
# RUSTFLAGS (which this repository forbids): .cargo/config.toml (the linker) stays in place,
# because --config adds to it and rustflags and linker are different keys. A trial builds
# like this too, so that it tests what a release does.
release_config=""
triple="$target"
[ "$target" = host ] && triple="$(rustc -vV | sed -n 's/^host: //p')"
case "$triple" in
    *-pc-windows-*)
        workspace="${GITHUB_WORKSPACE:-$(pwd)}"
        cargo_home="${CARGO_HOME:-${HOME}/.cargo}"
        rustup_home="${RUSTUP_HOME:-${HOME}/.rustup}"
        config_file="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/raul-release-config.toml"
        {
            printf '[target.%s]\n' "$triple"
            printf "rustflags = ['-C', 'target-feature=+crt-static', "
            printf "'--remap-path-prefix=%s=raul', " "$workspace"
            printf "'--remap-path-prefix=%s/registry=cargo', " "$cargo_home"
            printf "'--remap-path-prefix=%s=rustup']\n" "$rustup_home"
        } > "$config_file"
        release_config="--config $config_file"
        ;;
esac

mkdir -p "$out/lists"
# What cargo says a build is made of is large and names folders of this machine: only the list of
# licences made from it goes on.
raw="$(mktemp -d)"
trap 'rm -rf "$raw"' EXIT
licenses="$(dirname "$0")/../scripts/packaging-licenses.js"

case "$product" in
    raul)
        # The command line, from the root workspace.
        cargo build --locked --release -p raul $flag $release_config -j "$jobs"
        if [ "$target" = host ]; then
            cp "target/release/raul$suffix" "$out/raul$suffix"
        else
            cp "target/$target/release/raul$suffix" "$out/raul$suffix"
        fi
        # The front end that is built into the window, then the window itself, from its own
        # workspace. Without the feature `window` nothing of Tauri is compiled.
        "$(dirname "$0")/build-front-end.sh"
        ( cd apps/raul-desktop && cargo build --locked --release --features window $flag $release_config -j "$jobs" )
        if [ "$target" = host ]; then
            cp "apps/raul-desktop/target/release/raul-desktop$suffix" "$out/raul-desktop$suffix"
        else
            cp "apps/raul-desktop/target/$target/release/raul-desktop$suffix" "$out/raul-desktop$suffix"
        fi
        # The licences of every crate of the root workspace, of the window's own workspace,
        # and of the npm packages whose code the front end's build put into the window.
        cargo metadata --format-version 1 --locked > "$raw/crates.json"
        cargo metadata --format-version 1 --locked --manifest-path apps/raul-desktop/Cargo.toml --features window > "$raw/window.json"
        node "$licenses" crates "$raw/crates.json" "$out/lists/crates.json" raul
        node "$licenses" crates "$raw/window.json" "$out/lists/window-crates.json" raul-desktop
        node "$licenses" npm apps/raul-ui/dist/desktop-packages.json "$out/lists/npm.json"
        ;;
    nvengine)
        # The engine, from its own workspace.
        cargo build --locked --release --manifest-path engine/Cargo.toml -p nvengine $flag $release_config -j "$jobs"
        if [ "$target" = host ]; then
            cp "engine/target/release/nvengine$suffix" "$out/nvengine$suffix"
        else
            cp "engine/target/$target/release/nvengine$suffix" "$out/nvengine$suffix"
        fi
        cargo metadata --format-version 1 --locked --manifest-path engine/Cargo.toml > "$raw/crates.json"
        node "$licenses" crates "$raw/crates.json" "$out/lists/crates.json" nvengine
        ;;
    *)
        echo "::error::no product $product" >&2
        exit 2
        ;;
esac

echo "built $product for $target in $out"
ls -l "$out"
