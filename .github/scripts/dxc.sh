#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# usage: dxc.sh, on a Windows runner, before the tests of the engine.
#
# Finds the newest dxcompiler.dll and dxil.dll of the Windows SDK, copies them to $RUNNER_TEMP/dxc, puts that folder on
# PATH and sets WGPU_DX12_COMPILER=Dxc for the next steps. Nothing is downloaded. Bevy takes the compiler from that
# variable (WgpuSettings::default in bevy_render), and wgpu-hal then loads the bare name dxcompiler.dll, which Windows
# looks for in the folders of PATH too. When the SDK has no such pair, the job goes on with the old compiler (FXC) and
# says so in one line. When the files are there and cannot be loaded, there is no driver to draw with, and drawn.sh
# fails the job.
#
# The SDK folder is $DXC_SDK, by default the one of the runners of GitHub.
set -euo pipefail

sdk=${DXC_SDK:-"/c/Program Files (x86)/Windows Kits/10"}
dest=${RUNNER_TEMP:-${TMPDIR:-/tmp}}/dxc

# The newest folder under the bin folder of the SDK that holds both files, newest version first.
newest=""
while IFS= read -r dll; do
  dir=$(dirname "$dll")
  if [ -f "$dir/dxil.dll" ]; then
    newest=$dir
    break
  fi
done < <(find "$sdk/bin" -type f -name dxcompiler.dll -path '*/10.*/x64/*' 2>/dev/null | sort -Vr)

if [ -z "$newest" ]; then
  echo "no dxcompiler.dll under the Windows SDK; the tests go on with the old compiler (FXC)"
  exit 0
fi

mkdir -p "$dest"
cp "$newest/dxcompiler.dll" "$newest/dxil.dll" "$dest/"
if [ -n "${GITHUB_PATH:-}" ] && [ -n "${GITHUB_ENV:-}" ]; then
  if command -v cygpath >/dev/null; then
    cygpath -w "$dest" >>"$GITHUB_PATH"
  else
    echo "$dest" >>"$GITHUB_PATH"
  fi
  echo "WGPU_DX12_COMPILER=Dxc" >>"$GITHUB_ENV"
  echo "the DXC of the Windows SDK: $newest (copied to $dest, on PATH, WGPU_DX12_COMPILER=Dxc)"
else
  echo "the DXC of the Windows SDK: $newest (copied to $dest; GITHUB_PATH or GITHUB_ENV is not set, so add $dest to PATH and set WGPU_DX12_COMPILER=Dxc yourself)"
fi
