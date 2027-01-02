#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Ported-From: nv-rs-fork/packages-smoke-test
# Runs the programs of an unpacked package as a person gets it: from the unpacked folder,
# and after install.sh into a prefix. Checks that each program starts on a clean machine
# (its libraries resolve), parses its command line, and says the version of the release.
#   smoke-test.sh <tree> <product> <version>     <tree> is the unpacked package folder
# What it proves: the binaries start (their libraries resolve), answer --version (raul and
# raul-desktop) or describe (nvengine) with the version of the release, and install.sh puts
# working programs into a prefix. No game data is needed or read.
set -eu
tree="${1:?usage: smoke-test.sh <tree> <product> <version>}"
product="${2:?usage: smoke-test.sh <tree> <product> <version>}"
version="${3:?usage: smoke-test.sh <tree> <product> <version>}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
fail=0

# expect <name> <status> <text the output must hold> -- <command...>
# Every program is called with `timeout`: a window that opens instead of answering ends the
# call after 30 seconds and does not hang the job.
expect() {
    name="$1"; want="$2"; text="$3"; shift 4
    set +e
    timeout 30 "$@" >"$work/out" 2>&1
    got=$?
    set -e
    if [ "$got" -eq 124 ]; then
        echo "FAIL $name: did not finish in 30 s (a window opened?)"; fail=1
    elif [ "$got" -ne "$want" ]; then
        echo "FAIL $name: exit $got, wanted $want"; sed 's/^/    /' "$work/out"; fail=1
    elif ! grep -qF -- "$text" "$work/out"; then
        echo "FAIL $name: output lacks '$text'"; sed 's/^/    /' "$work/out"; fail=1
    elif [ -n "${RAUL_RELEASE_BUILD:-}" ] && grep -qF "development build" "$work/out"; then
        echo "FAIL $name: a release, but the program says it is a development build"; sed 's/^/    /' "$work/out"; fail=1
    else
        echo "ok   $name"
    fi
}

# Every program of the package: the executables at the top of the tree that are not scripts.
programs=""
for f in "$tree"/*; do
    [ -f "$f" ] && [ -x "$f" ] || continue
    case "$(basename "$f")" in
        install.sh|*.desktop|*.txt|*.md) continue ;;
    esac
    programs="$programs $f"
done
[ -n "$programs" ] || { echo "FAIL no program found in $tree" >&2; exit 1; }

for program in $programs; do
    name="$(basename "$program")"
    # The libraries of the program resolve on this machine.
    if command -v ldd >/dev/null 2>&1; then
        if ldd "$program" 2>&1 | grep -q 'not found'; then
            echo "FAIL $name libraries: $(ldd "$program" 2>&1 | grep 'not found')"; fail=1
        else
            echo "ok   $name libraries resolve"
        fi
    fi
    # The program says the version of the release.
    case "$name" in
        nvengine)
            # describe prints JSON; the version appears as "engine_version": "<version>"
            # (serde_json pretty) or "engine_version":"<version>" (compact).
            expect "$name describe names the engine version" 0 "\"engine_version\"" -- "$program" describe
            expect "$name describe has the version" 0 "\"$version\"" -- "$program" describe
            ;;
        *)
            expect "$name --version says the version" 0 "$version" -- "$program" --version
            # `raul --version` is the plain number; `raul version` names a development build.
            # By the path: expect() has its own `name`.
            case "$program" in
                */raul) expect "raul version says the version" 0 "$version" -- "$program" version ;;
            esac
            ;;
    esac
done

# install.sh puts working programs into a prefix, and they say the same version.
if [ -x "$tree/install.sh" ]; then
    prefix="$work/prefix"
    expect "install.sh" 0 "Installed under" -- "$tree/install.sh" --prefix "$prefix"
    for program in $programs; do
        name="$(basename "$program")"
        installed="$prefix/bin/$name"
        [ -x "$installed" ] || { echo "FAIL install.sh did not put $name in $prefix/bin"; fail=1; continue; }
        case "$name" in
            nvengine)
                expect "installed $name names the engine version" 0 "\"engine_version\"" -- "$installed" describe
                expect "installed $name has the version" 0 "\"$version\"" -- "$installed" describe
                ;;
            *)
                expect "installed $name says the version" 0 "$version" -- "$installed" --version
                ;;
        esac
    done
fi

if [ "$fail" -ne 0 ]; then echo "smoke test FAILED"; exit 1; fi
echo "smoke test passed"
