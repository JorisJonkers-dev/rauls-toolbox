#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Reads the labels a pull request has now and writes them as one line of JSON, a list of names, to GITHUB_ENV
# (PR_LABELS) and to GITHUB_OUTPUT (labels).
#
# The event holds the labels of the moment it was sent. A label set right after the pull request was opened is
# missing there, and running the job again sends the same event. The labels of the event count only when GitHub
# does not answer.
#
# Reads GITHUB_REPOSITORY, PR_NUMBER, EVENT_LABELS (a JSON list of names) and GH_TOKEN. A label is untrusted text:
# it stays inside a JSON string and never becomes part of a command.
set -euo pipefail

# GitHub allows at most 100 labels on a pull request, so one page holds them all.
if ! labels=$(gh api "repos/$GITHUB_REPOSITORY/issues/$PR_NUMBER/labels?per_page=100" | jq -ce 'map(.name)'); then
  echo "::warning title=Labels::cannot read the labels from GitHub; using those of the event"
  labels=$(jq -c . <<<"$EVENT_LABELS")
fi
echo "Labels: $labels"
echo "PR_LABELS=$labels" >> "$GITHUB_ENV"
echo "labels=$labels" >> "$GITHUB_OUTPUT"
