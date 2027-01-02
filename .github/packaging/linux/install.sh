#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Ported-From: nv-rs-fork/packages-linux-files
# Installs an unpacked release tree (the folder this script is in) under a prefix.
#   ./install.sh [--prefix DIR]     default: ~/.local
# Puts every program of the tree in DIR/bin and, when the tree has a desktop entry, puts it in
# DIR/share/applications with the program's full path. Nothing outside DIR is touched and no
# game file is read.
set -eu
prefix="${HOME:?}/.local"
if [ "${1:-}" = "--prefix" ]; then
    [ "$#" -eq 2 ] || { echo "usage: install.sh [--prefix DIR]" >&2; exit 2; }
    prefix="$2"
elif [ "$#" -ne 0 ]; then
    echo "usage: install.sh [--prefix DIR]" >&2
    exit 2
fi
here="$(dirname "$(readlink -f "$0")")"
mkdir -p "$prefix/bin" "$prefix/share/applications" "$prefix/share/doc/rauls-toolbox"
# Every executable at the top of the tree is a program of the package.
for program in "$here"/*; do
    [ -f "$program" ] && [ -x "$program" ] || continue
    case "$(basename "$program")" in
        install.sh|*.desktop|*.txt|*.md) continue ;;
    esac
    name="$(basename "$program")"
    install -m 0755 "$program" "$prefix/bin/$name"
    echo "installed $prefix/bin/$name"
done
# A desktop entry names its program; the installed path replaces the bare name. The prefix may
# hold &, | or a backslash, which sed would read as its own characters: they are escaped first.
for entry in "$here"/*.desktop; do
    [ -f "$entry" ] || continue
    name="$(basename "$entry")"
    program="$(sed -n 's|^Exec=||p' "$entry" | head -n 1 | cut -d' ' -f1)"
    if [ -n "$program" ] && [ -f "$prefix/bin/$program" ]; then
        escaped="$(printf '%s' "$prefix/bin/$program" | sed 's/[&|\\]/\\&/g')"
        sed "s|^Exec=$program|Exec=$escaped|" "$entry" >"$prefix/share/applications/$name"
        echo "installed $prefix/share/applications/$name"
    fi
done
for doc in "$here"/*.txt "$here"/*.md; do
    [ -f "$doc" ] || continue
    install -m 0644 "$doc" "$prefix/share/doc/rauls-toolbox/$(basename "$doc")"
done
echo "Installed under $prefix."
case ":$PATH:" in
*":$prefix/bin:"*) ;;
*) echo "($prefix/bin is not on your PATH)" ;;
esac
