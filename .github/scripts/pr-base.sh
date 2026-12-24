#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Finds the commit that a pull request is compared with and writes it to GITHUB_ENV as BASE.
#
# A pull request run checks out the merge of the pull request with main as it is now. The first parent of that
# merge is the main it was merged with, so the comparison holds only the changes of the pull request. The base
# that the event names was recorded earlier and does not follow main. It counts only when the checkout is not
# that merge, as in a run on a developer's machine: it can show too many changes, never too few.
#
# Reads EVENT_BASE and EVENT_HEAD, the base and head commit of the event. Needs the full history.
set -euo pipefail

second=$(git rev-parse --verify --quiet 'HEAD^2^{commit}' || true)
if [ -n "$second" ] && [ "$second" = "${EVENT_HEAD:-}" ]; then
  base=$(git rev-parse --verify 'HEAD^1^{commit}')
else
  echo "::warning title=Base commit::the checkout is not the merge of this pull request; comparing with the base of the event"
  base=$(git rev-parse --verify "${EVENT_BASE:?no base commit}^{commit}")
fi
echo "Comparing with $base"
echo "BASE=$base" >> "$GITHUB_ENV"
