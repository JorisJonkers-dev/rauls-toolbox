#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Builds the front end that is built into the window of Raul.
#
#   build-front-end.sh
#
# Runs in the repository root. Installs only what the lock file of apps/raul-ui names, and no
# script of a package runs. The versions of node and pnpm stand in apps/raul-ui/mise.toml; the
# workflow installs them with jdx/mise-action before it calls this script.
set -eu

cd apps/raul-ui
pnpm install --frozen-lockfile --ignore-scripts
pnpm build:desktop
