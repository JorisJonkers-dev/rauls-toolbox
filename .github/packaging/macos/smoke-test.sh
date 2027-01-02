#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Ported-From: nv-rs-fork/packages-smoke-test
# Runs the programs of an unpacked package as a person gets it: from the unpacked folder.
# Checks that each program starts on a clean machine, parses its command line, and says the
# version of the release. On macOS every binary is universal (arm64 and x86_64 joined with
# lipo); `lipo -archs` must name both.
#   smoke-test.sh <tree> <product> <version>     <tree> is the unpacked package folder
set -eu
tree="${1:?usage: smoke-test.sh <tree> <product> <version>}"
product="${2:?usage: smoke-test.sh <tree> <product> <version>}"
version="${3:?usage: smoke-test.sh <tree> <product> <version>}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
fail=0

# Every program gets 30 seconds: a window that opens instead of answering ends the call and
# does not hang the job. macOS has no `timeout`, so the alarm of perl ends the program (14 is
# its signal, 142 the exit code that the shell then sees).
expect() {
    name="$1"; want="$2"; text="$3"; shift 4
    set +e
    perl -e 'alarm shift; exec @ARGV or exit 127' 30 "$@" >"$work/out" 2>&1
    got=$?
    set -e
    if [ "$got" -eq 142 ]; then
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
    # Every binary is universal: both processors must be in.
    if command -v lipo >/dev/null 2>&1; then
        archs="$(lipo -archs "$program" 2>/dev/null || true)"
        case "$archs" in
            *arm64*x86_64*|*x86_64*arm64*) echo "ok   $name is universal: $archs" ;;
            *) echo "FAIL $name is not universal: lipo -archs says '$archs'"; fail=1 ;;
        esac
    fi
    case "$name" in
        nvengine)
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

if [ "$fail" -ne 0 ]; then echo "smoke test FAILED"; exit 1; fi
echo "smoke test passed"
