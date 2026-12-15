---
name: port-from-upstream
description: Take one piece of work from a source: scan first, decide the kind of port, write the ledger entry, keep the notices, and write the port report. For the porter role.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Port from upstream

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: porter.

## When to use

- You hold a claim on an Import issue.
- A Task tells you to seed a file from one of the owner's own repositories. Those are ported the same way.

## Steps

1. Fetch and scan at a pinned commit: `cargo xtask upstream fetch <source>`, then `cargo xtask upstream scan <source> <path>`.
2. Read only files the scan marked clear or review. If a file you need is excluded, the kind is `spec`: take nothing and say so in the report.
3. Decide the kind per piece: `direct`, `adapted`, `reimplementation`, `spec` or `reference`.
4. Place the piece in the crate that the family rules of the plan give it. Keep the source's licence notices and copyright lines in the file, and mark it as ADR 0048 (decision 8) says: the `SPDX-License-Identifier` line stays, the file carries `Ported-From: <source>/<ledger id>`, and a function ported from third-party source (not from one of the owner's repositories) also carries `Port of <name> <version> (<40-character commit>), <file>: <function>` in a comment, with the name as the register in `docs/third-party.md` writes it. The marker strings of `ports/sources.toml` label code translated from the game: never write one. Quote no documentation in code; reword it and cite it (decision 7).
5. Add the ledger entry: `cargo xtask ledger add --source <source> --id <id> --kind <kind>`. It writes `ports/ledger/<source>/<id>.toml`. Fill in `upstream_path`, `upstream_commit`, `home`, `scan`, `license`, `notices` and `reason`.
6. For a tier B piece, ask for the reviewer's note that the piece holds nothing derived from the game. Leave `reviewed_by` empty until it exists.
7. Add tests: the piece's own tests where they come along, plus a mutation twin. Fixtures come from the testkit.
8. Run `cargo xtask ledger check`, `cargo xtask guard`, `cargo xtask lint` (it compares the `Port of` marks with the register and with `ports/sources.toml`, and refuses quoted text in code comments), `cargo xtask deps` and the crate's tests. A third party with no row in the register, or no entry in `ports/sources.toml`, gets both first.
9. If the piece reads or writes game files (a reader of archives, plugins, programs, meshes, textures or load orders), it lands only after `cargo xtask game-data` has passed on a machine that has the game, with the Fallout 3 and mods roots set where the machine has them ("The game-data lane" in `docs/testing.md`). Add one test function for a new reader to the lane. For every failure the lane finds, add a unit test on a generated fixture of the same shape first. In the port report state the counts the summary gives: files read per root, failures per error kind before and after, and the expected classes used. Never put a file name, a path or bytes of a game file or a mod in the report.
10. Open one pull request per coherent piece with the port report: what was taken, its kind, why, the scan results, the tests added, the game-data counts.

## Rules

- From nv-rs, the owner's fork and fnv-coop, only original code is ported. Never a translation crate, never a file with a marker.
- Unlicensed code is never copied. MPL-2.0 files stay under the MPL-2.0.
- An Import pull request may exceed the size target. It still changes one area.

## Done when

- `cargo xtask ledger check` passes: every file of the port has an entry, and every upstream file named scanned clear or review at that commit.
- No marker string appears anywhere in the diff.
- The port report matches the diff, and for a reader of game files it states the counts of `cargo xtask game-data`.
- The crate's tests pass offline.
