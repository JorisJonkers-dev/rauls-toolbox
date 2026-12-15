---
name: triage-upstream
description: Read the fetch and scan output for every source, write the upstream digest, and open Import issues. For the scout role.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Triage upstream

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: scout.

## When to use

- On the daily round, after the sources have moved.
- When someone asks what a source has changed since the last port.

## Steps

1. Fetch each source into the cache outside the repository: `cargo xtask upstream fetch <source>`.
2. Scan it: `cargo xtask upstream scan <source>`. Read the summary: counts of clear, review and excluded files.
3. List the changes since the ledger's commits: `cargo xtask upstream diff <source>`.
4. For each change, name its kind of work from the paths and the scan result only: direct port, adapted port, reimplementation, spec only, reference only, skip.
5. Write the upstream digest: one section per source, sorted by kind of work, with commit ids and paths. No code is quoted.
6. Open one Import issue per coherent piece with the Import form: `gh issue create --template import.yml`. Fill in source, paths, commit, tier, scan result and the proposed kind.
7. Record skips in the digest, not as issues.

## Rules

- You never open an excluded file. For those, the path and the fact that it changed are all you report.
- Tier C sources are not fetched by this role.
- The cache lives at `~/.cache/raul/upstream/`. Nothing from it is committed.

## Done when

- The digest lists every source in `ports/sources.toml`, including those with no change.
- Every Import issue names a source, a commit and a scan result.
- No excluded file was opened and no upstream text was copied into an issue.

## Not available yet

- Not available yet: `cargo xtask upstream` arrives in phase 6.
- Not available yet: The Import form arrives in phase 3.
