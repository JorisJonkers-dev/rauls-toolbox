# Seed completeness: what came from the five source repositories

Date: 2026-12-14. Branch `docs/seed-gaps`. Status: account of the gaps found after the seeding and what was done about each.

The five sources are the owner's own repositories `loot-rs`, `lodwright-rs`, `ttwright-rs`, `nvmod-rs` and `tally`. Their code
came over first. This note accounts for every file of each source: it is brought here, replaced by something here, present here under
another path or edited, carried as a rule, dropped for a stated reason, or stopped on for a stated reason.

## How the numbers were made

- The sources are read-only clones in `~/.cache/raul/upstream/<source>`, at the commits the ledger records. Tracked files are counted
  with `git ls-files` in each clone.
- The audit script compares each source file with the files tracked here by content, ignoring header lines (`Ported-From`,
  `SPDX-License-Identifier`, `Seeded-Long-File`) and blank lines. A file that was only edited or moved is "not identical", so each
  such file was matched again by its distinctive lines (lines of 20 or more characters that occur in at most 6 files here) and by its
  name. The "gap list" of a source is the list of its files with no identical counterpart before this work; the audit was run again at
  the end (section "Audit at the end").
- A file counts as "present under another path or edited" when at least 30 percent of its distinctive lines, and at least 2 lines, are
  in one file here, or when only the same file name exists here. The ledger entries under `ports/ledger/<source>/` say where each
  crate went.
- Every count below was made with a command (`git ls-files`, the audit script, `grep -c`, `cargo nextest`); none is estimated.


## loot-rs

Commit `52dfb392bbfcb3f9b8eaa935bf38c47687e2c0b4`. 446 tracked files; 281 have an identical counterpart here (content compared with header lines ignored); 165 are in the gap list and fall in the rows below.

| Folder | Fate | Files | Where, or why |
| --- | --- | --- | --- |
| (root) | brought | 3 | `CHANGELOG.md` to `docs/components/loot/CHANGELOG-before-monorepo.md`; `NOTICE.md` to `notices/loot-rs/NOTICE.md`; `README.md` to `docs/components/loot/README.md` |
| (root) | present (edited or moved) | 1 files | present under another path or edited: 1. Main places: `crates/loot-testkit` 1. No descendant: 0 |
| (root) | replaced | `CLAUDE.md` | AGENTS.md |
| (root) | replaced | `Cargo.toml` | Cargo.toml and the manifests of crates/ |
| (root) | replaced | `Taskfile.yml` | `cargo xtask` (see AGENTS.md) and mise.toml |
| (root) | replaced | 11 files: `.gitignore`, `.release-please-manifest.json`, `AGENTS.md`, `CONTRIBUTING.md`, `Cargo.lock`, `SECURITY.md`, `deny.toml`, `mise.toml`, and more | the file of the same name at the repository root |
| (root) | dropped | `.editorconfig` | formatting of old repository; the monorepo has no editorconfig (listed under rules not yet carried) |
| (root) | dropped | `.gitattributes` | line-ending and binary attributes; the monorepo has no .gitattributes (listed under rules not yet carried) |
| (root) | dropped | `.gitleaks.toml` | secret-scan configuration; the monorepo has no secret scan (listed under rules not yet carried) |
| .cargo/ | replaced | `.cargo/config.toml` | the file of the same name at the repository root |
| .config/ | replaced | `.config/nextest.toml` | the file of the same name at the repository root |
| .github/ | replaced | `.github/CODEOWNERS` | .github/CODEOWNERS (written by `cargo xtask codeowners`) |
| .github/ | replaced | `.github/rulesets/main.json`, `.github/rulesets/tags.json` | .github/rulesets/ |
| .github/ | replaced | `.github/workflows/fuzz.yml` | `.github/workflows/nightly.yml` and the fuzz steps of `pr.yml` |
| .github/ | replaced | `.github/workflows/ci.yml` | `.github/workflows/pr.yml` |
| .github/ | replaced | `.github/workflows/release.yml` | `.github/workflows/release.yml` |
| .github/ | replaced | `.github/workflows/mutants.yml` | the mutation step of `.github/workflows/nightly.yml` |
| .github/ | dropped | `.github/workflows/advisories.yml` | daily cargo-deny advisory run of the old repository; `cargo deny` runs in `pr.yml` only (listed under rules not yet carried) |
| .github/ | dropped | `.github/workflows/renovate-relock.yml` | relocks Cargo.lock on Renovate pull requests of the old repository (listed under rules not yet carried) |
| .github/ | dropped | `.github/workflows/oracle-trigger.yml` | triggers the private real-data oracle runner of the old repository |
| .github/ | dropped | `.github/workflows/masterlist.yml` | weekly test against the real masterlist, downloaded in CI (listed under rules not yet carried) |
| .github/ | dropped | `.github/zizmor.yml` | workflow security lint configuration; the monorepo runs `actionlint` only (listed under rules not yet carried) |
| catalogue/ | present (edited or moved) | 6 files | present under another path or edited: 6. Main places: `catalogue/loot` 6. No descendant: 0 |
| docs/ | brought | 12 files under `docs/`: `API.md`, `COMPATIBILITY.md`, `DECISIONS.md`, `GROUPS.md`, `LOOT-APP-CAPTURE.md`, `ORACLE.md`, `OVERVIEW.md`, `RESOURCE-LIMITS.md`, and more | to `docs/components/loot/` (10), `docs/components/loot/decisions/` (1), `docs/components/loot/runbooks/` (1) |
| docs/ | replaced | `docs/PRACTICES.md` | docs/ci.md, docs/testing.md and AGENTS.md |
| docs/ | dropped | `docs/COVERAGE.md` | generated by tally from the catalogue; `pages.yml` renders the report |
| docs/ | dropped | `docs/coverage/tally-report.json` | generated progress report of tally; `pages.yml` renders it |
| docs/ | dropped | `docs/coverage/tally.svg`, `docs/images/how-it-works.svg`, `docs/images/raul-parts.svg` | image; `cargo xtask guard` refuses images off its allow-list |
| examples/ | present (edited or moved) | 2 files | present under another path or edited: 2. Main places: `crates/loot-api` 1, `crates/loot-testkit` 1. No descendant: 0 |
| fuzz/ | present (edited or moved) | 11 files | present under another path or edited: 11. Main places: `fuzz/loot` 11. No descendant: 0 |
| fuzz/ | replaced | `fuzz/README.md` | fuzz/loot/README.md |
| fuzz/ | dropped | `fuzz/seeds/archive_tables/00`, `fuzz/seeds/archive_tables/01`, `fuzz/seeds/archive_tables/02`, `fuzz/seeds/plugin_header/00`, `fuzz/seeds/plugin_header/01`, `fuzz/seeds/plugin_header/02`, `fuzz/seeds/plugin_header/03` | the seed starts with a game file signature (`BSA\0` or `TES4`), which the guard refuses in a seed; `fuzz/loot/seeds/<target>/` has hand-made seeds of other content |
| scripts/ | brought | 18 files under `scripts/`: `fuzz-run.sh`, `capture.sh`, `compare.py`, `Cargo.lock`, `Cargo.toml`, `lib.rs`, `main.rs`, `synthetic.rs`, and more | to `scripts/loot/oracle/` (7), `scripts/loot/oracle/esplugin-diff/` (2), `scripts/loot/oracle/esplugin-diff/src/` (2), `scripts/loot/oracle/libloot-driver/` (2), `scripts/loot/` (1), `scripts/loot/loot-app-capture/` (1), `scripts/loot/oracle/esplugin-diff/tests/` (1), `scripts/loot/oracle/libloot-driver/src/` (1) |
| scripts/ | replaced | `scripts/apply-ruleset.sh` | `.github/rulesets/` and the owner's repository settings of the monorepo |
| scripts/ | replaced | `scripts/install-git-hooks.sh` | `cargo xtask dev setup` |
| scripts/ | replaced | `scripts/hooks/commit-msg` | `cargo xtask hook` (conventional commit check) |
| scripts/ | replaced | `scripts/hooks/pre-push` | `cargo xtask hook` (no push to main) |
| scripts/ | replaced | `scripts/setup-repo.sh` | the owner's repository settings of the monorepo |
| scripts/ | dropped | `scripts/release-packages.sh` | release and publishing plumbing of the old repository |
| src/ | present (edited or moved) | 34 files | present under another path or edited: 34. Main places: `crates/loot-core` 11, `crates/loot-api` 10, `crates/loot-cli` 5, `crates/nvdata-esm` 4, `crates/nvdata-bsa` 2, `crates/nvdata-pe` 1. No descendant: 0 |
| tests/ | present (edited or moved) | 27 files | present under another path or edited: 27. Main places: `crates/loot-api` 11, `crates/loot-cli` 7, `crates/loot-core` 5, `crates/loot-testkit` 2, `crates/nvdata-bsa` 1, `crates/nvdata-esm` 1. No descendant: 0 |

Totals of the gap list: brought 33, present (edited or moved) 81, replaced 30, dropped 21. Sum 165 of 165.

## lodwright-rs

Commit `683044e217d8567779cf0bde7bb0c8a86f0a6468`. 414 tracked files; 204 have an identical counterpart here (content compared with header lines ignored); 210 are in the gap list and fall in the rows below.

| Folder | Fate | Files | Where, or why |
| --- | --- | --- | --- |
| (root) | brought | 2 | `CHANGELOG.md` to `docs/components/lodwright/CHANGELOG-before-monorepo.md`; `README.md` to `docs/components/lodwright/README.md` |
| (root) | replaced | `CLAUDE.md` | AGENTS.md |
| (root) | replaced | `Cargo.toml` | Cargo.toml and the manifests of crates/ |
| (root) | replaced | `Taskfile.yml` | `cargo xtask` (see AGENTS.md) and mise.toml |
| (root) | replaced | `VERSIONING.md` | docs/ci.md and .github/workflows/release.yml |
| (root) | replaced | 11 files: `.gitignore`, `.release-please-manifest.json`, `AGENTS.md`, `CONTRIBUTING.md`, `Cargo.lock`, `SECURITY.md`, `deny.toml`, `mise.toml`, and more | the file of the same name at the repository root |
| (root) | dropped | `.editorconfig` | formatting of old repository; the monorepo has no editorconfig (listed under rules not yet carried) |
| (root) | dropped | `.gitattributes` | line-ending and binary attributes; the monorepo has no .gitattributes (listed under rules not yet carried) |
| (root) | dropped | `.gitleaks.toml` | secret-scan configuration; the monorepo has no secret scan (listed under rules not yet carried) |
| .cargo/ | replaced | `.cargo/config.toml` | the file of the same name at the repository root |
| .config/ | replaced | `.config/nextest.toml` | the file of the same name at the repository root |
| .github/ | replaced | `.github/CODEOWNERS` | .github/CODEOWNERS (written by `cargo xtask codeowners`) |
| .github/ | replaced | `.github/pull_request_template.md` | .github/PULL_REQUEST_TEMPLATE.md |
| .github/ | replaced | `.github/rulesets/main.json`, `.github/rulesets/tags.json` | .github/rulesets/ |
| .github/ | replaced | `.github/workflows/fuzz.yml` | `.github/workflows/nightly.yml` and the fuzz steps of `pr.yml` |
| .github/ | replaced | `.github/workflows/pipeline.yml` | `.github/workflows/pr.yml` |
| .github/ | replaced | `.github/workflows/release.yml` | `.github/workflows/release.yml` |
| .github/ | dropped | `.github/workflows/security.yml` | advisory and secret scan of the old repository (listed under rules not yet carried) |
| .github/ | dropped | `.github/workflows/renovate-relock.yml` | relocks Cargo.lock on Renovate pull requests of the old repository (listed under rules not yet carried) |
| .github/ | dropped | `.github/zizmor.yml` | workflow security lint configuration; the monorepo runs `actionlint` only (listed under rules not yet carried) |
| catalogue/ | present (edited or moved) | 5 files | present under another path or edited: 5. Main places: `catalogue/lodwright` 3, `catalogue/nvdata` 2. No descendant: 0 |
| crates/ | present (edited or moved) | 85 files | present under another path or edited: 85. Main places: `crates/lodwright-gen` 19, `crates/lodwright-api` 14, `crates/lodwright-cli` 14, `crates/nvdata-dds` 8, `crates/nvdata-nif` 8, `crates/nvdata-bsa` 5. No descendant: 0 |
| docs/ | brought | 56 files under `docs/`: `OVERVIEW.md`, `RELEASE-TEST.md`, `TESTING.md`, `USAGE.md`, `ab-protocol.md`, `0002-publish-on-crates-io.md`, `bsa-writer.md`, `contracts.md`, and more | to `docs/components/lodwright/contracts/options/` (19), `docs/components/lodwright/` (14), `docs/components/lodwright/decisions/` (11), `docs/components/lodwright/spec/` (7), `docs/components/lodwright/regressions/` (5) |
| docs/ | replaced | `docs/PRACTICES.md` | docs/ci.md, docs/testing.md and AGENTS.md |
| docs/ | dropped | `docs/coverage/FEATURES.md`, `docs/coverage/tally-report.json` | generated progress report of tally; `pages.yml` renders it |
| docs/ | dropped | `docs/coverage/tally.svg`, `docs/images/how-it-works.svg`, `docs/images/raul-parts.svg`, `docs/images/speed.svg` | image; `cargo xtask guard` refuses images off its allow-list |
| docs/ | stopped on | `docs/LICENSING.md` | holds the first marker phrase of `ports/sources.toml` (it says which two files were translated from xEdit, MPL-2.0); only the owner can add a marker exemption |
| docs/ | stopped on | `docs/known-differences/0.10.0.tsv`, `docs/known-differences/0.11.0.tsv`, `docs/known-differences/0.12.0.tsv`, `docs/known-differences/0.15.0.tsv`, `docs/known-differences/0.9.0.tsv` | lists block paths of the game's own LOD tree measured on the owner's game files (copyright rule 1: data taken from game files) |
| docs/ | stopped on | `docs/adr/0001-engine-source-as-a-format-input.md`, `docs/clean-room.md` | names the marker string for the unlicensed decompilation repository listed in `ports/sources.toml`, which no change may hold |
| fuzz/ | present (edited or moved) | 7 files | present under another path or edited: 7. Main places: `fuzz/lodwright` 7. No descendant: 0 |
| fuzz/ | replaced | `fuzz/.gitignore` | `.gitignore` (covers `fuzz/*/target`, `corpus`, `artifacts`; not `coverage`) |
| fuzz/ | replaced | `fuzz/README.md` | fuzz/lodwright/README.md |
| provenance/ | present (edited or moved) | 1 files | present under another path or edited: 1. Main places: `notices/lodwright-rs/provenance/rows/bptc-format.toml` 1. No descendant: 0 |
| xtask/ | carried as a rule | `xtask/src/guards.rs` | provenance part in `xtask/src/provenance_rows.rs`; SPDX, data, gitignore and names checks replaced by `cargo xtask lint` and `guard` (the retired-name check is not carried) |
| xtask/ | carried as a rule | `xtask/tests/guards.rs` | tests of the provenance rules in `provenance_rows.rs` |
| xtask/ | dropped | `xtask/src/lib.rs`, `xtask/src/main.rs` | entry of the old xtask |
| xtask/ | dropped | `xtask/Cargo.toml` | manifest of the old xtask |
| xtask/ | dropped | `xtask/src/release.rs` | release plumbing of the old repository |
| xtask/ | dropped | `xtask/src/settings.rs` | repository settings through `gh` of the old repository |

Totals of the gap list: brought 58, carried as a rule 2, present (edited or moved) 98, replaced 27, dropped 17, stopped on 8. Sum 210 of 210.

## ttwright-rs

Commit `4316ba5e5df69375bc9e3ea06934f7064f448820`. 143 tracked files; 42 have an identical counterpart here (content compared with header lines ignored); 101 are in the gap list and fall in the rows below.

| Folder | Fate | Files | Where, or why |
| --- | --- | --- | --- |
| (root) | brought | 2 | `CHANGELOG.md` to `docs/components/ttwright/CHANGELOG-before-monorepo.md`; `README.md` to `docs/components/ttwright/README.md` |
| (root) | replaced | `CLAUDE.md` | AGENTS.md |
| (root) | replaced | `Cargo.toml` | Cargo.toml and the manifests of crates/ |
| (root) | replaced | `VERSIONING.md` | docs/ci.md and .github/workflows/release.yml |
| (root) | replaced | 11 files: `.gitignore`, `.release-please-manifest.json`, `AGENTS.md`, `CONTRIBUTING.md`, `Cargo.lock`, `SECURITY.md`, `deny.toml`, `mise.toml`, and more | the file of the same name at the repository root |
| (root) | dropped | `flake.lock`, `flake.nix`, `package.nix` | Nix packaging of the old repository; the monorepo has none |
| (root) | dropped | `.editorconfig` | formatting of old repository; the monorepo has no editorconfig (listed under rules not yet carried) |
| (root) | dropped | `.gitattributes` | line-ending and binary attributes; the monorepo has no .gitattributes (listed under rules not yet carried) |
| (root) | dropped | `.gitleaks.toml` | secret-scan configuration; the monorepo has no secret scan (listed under rules not yet carried) |
| .cargo/ | replaced | `.cargo/config.toml` | the file of the same name at the repository root |
| .config/ | replaced | `.config/nextest.toml` | the file of the same name at the repository root |
| .github/ | replaced | `.github/CODEOWNERS` | .github/CODEOWNERS (written by `cargo xtask codeowners`) |
| .github/ | replaced | `.github/pull_request_template.md` | .github/PULL_REQUEST_TEMPLATE.md |
| .github/ | replaced | `.github/rulesets/main.json`, `.github/rulesets/tags.json` | .github/rulesets/ |
| .github/ | replaced | `.github/ISSUE_TEMPLATE/bug.yml`, `.github/ISSUE_TEMPLATE/config.yml`, `.github/ISSUE_TEMPLATE/feature.yml` | `.github/ISSUE_TEMPLATE/` |
| .github/ | replaced | `.github/workflows/fuzz.yml` | `.github/workflows/nightly.yml` and the fuzz steps of `pr.yml` |
| .github/ | replaced | `.github/workflows/pipeline.yml` | `.github/workflows/pr.yml` |
| .github/ | replaced | `.github/workflows/release.yml` | `.github/workflows/release.yml` |
| .github/ | dropped | `.github/workflows/security.yml` | advisory and secret scan of the old repository (listed under rules not yet carried) |
| .github/ | dropped | `.github/workflows/renovate-relock.yml` | relocks Cargo.lock on Renovate pull requests of the old repository (listed under rules not yet carried) |
| .github/ | dropped | `.github/workflows/upstream-sync.yml` | syncs the `upstream` branch of the SulfurNitride fork; the monorepo has no such branch |
| catalogue/ | present (edited or moved) | 1 files | present under another path or edited: 1. Main places: `catalogue/ttwright` 1. No descendant: 0 |
| crates/ | present (edited or moved) | 40 files | present under another path or edited: 40. Main places: `crates/ttwright-api` 15, `crates/ttwright-media` 10, `crates/ttwright-cli` 4, `crates/ttwright-contract` 3, `crates/ttwright-testkit` 3, `crates/ttwright-core` 2. No descendant: 0 |
| crates/ | dropped | `crates/xtask/Cargo.toml`, `crates/xtask/src/main.rs`, `crates/xtask/src/ruleset.rs` | `cargo xtask apply-ruleset` of the old repository (applies the branch ruleset through `gh`); the monorepo keeps `.github/rulesets/` and the owner applies them |
| docs/ | brought | 3 | `docs/OVERVIEW.md` to `docs/components/ttwright/OVERVIEW.md`; `docs/USAGE.md` to `docs/components/ttwright/USAGE.md`; `docs/adr/0001-publish-on-crates-io.md` to `docs/components/ttwright/decisions/0001-publish-on-crates-io.md` |
| docs/ | replaced | `docs/COVERAGE.md` | docs/testing.md (the monorepo sets no coverage floor) |
| docs/ | dropped | `docs/coverage/FEATURES.md`, `docs/coverage/tally-report.json` | generated progress report of tally; `pages.yml` renders it |
| docs/ | dropped | `docs/coverage/tally.svg`, `docs/images/how-it-works.svg`, `docs/images/raul-parts.svg` | image; `cargo xtask guard` refuses images off its allow-list |
| fuzz/ | present (edited or moved) | 5 files | present under another path or edited: 5. Main places: `fuzz/ttwright` 4, `Cargo.lock` 1. No descendant: 0 |
| fuzz/ | replaced | `fuzz/README.md` | fuzz/ttwright/README.md |
| scripts/ | dropped | `scripts/check-publish.sh` | publishing plumbing of the old repository (`cargo publish --dry-run`) |
| scripts/ | dropped | `scripts/release-assets.sh` | release plumbing of the old repository |
| tools/ | dropped | `tools/coverage-gate/Cargo.lock`, `tools/coverage-gate/Cargo.toml` | the monorepo sets no coverage floor (docs/testing.md) |
| tools/ | dropped | `tools/coverage-gate/src/main.rs` | the monorepo sets no coverage floor (docs/testing.md); a candidate for `cargo xtask` if the owner wants the changed-line gate |

Totals of the gap list: brought 5, present (edited or moved) 46, replaced 28, dropped 22. Sum 101 of 101.

## nvmod-rs

Commit `141f52e5ab966e10cbb69be7448505de7f4777b0`. 556 tracked files; 250 have an identical counterpart here (content compared with header lines ignored); 306 are in the gap list and fall in the rows below.

| Folder | Fate | Files | Where, or why |
| --- | --- | --- | --- |
| (root) | brought | 2 | `CHANGELOG.md` to `docs/components/nvmod/CHANGELOG-before-monorepo.md`; `README.md` to `docs/components/nvmod/README.md` |
| (root) | replaced | `Cargo.toml` | Cargo.toml and the manifests of crates/ |
| (root) | replaced | `Taskfile.yml` | `cargo xtask` (see AGENTS.md) and mise.toml |
| (root) | replaced | 10 files: `.gitignore`, `.release-please-manifest.json`, `CONTRIBUTING.md`, `Cargo.lock`, `SECURITY.md`, `deny.toml`, `mise.toml`, `release-please-config.json`, and more | the file of the same name at the repository root |
| (root) | dropped | `.editorconfig` | formatting of old repository; the monorepo has no editorconfig (listed under rules not yet carried) |
| (root) | dropped | `.gitattributes` | line-ending and binary attributes; the monorepo has no .gitattributes (listed under rules not yet carried) |
| (root) | dropped | `.gitleaks.toml` | secret-scan configuration; the monorepo has no secret scan (listed under rules not yet carried) |
| (root) | dropped | `clippy.toml` | the ban of `std::process::Command` outside `nvmod-runner` as a clippy lint; the test `crates/nvmod-runner/tests/no_command_elsewhere.rs` carries it (listed under rules not yet carried) |
| .cargo/ | replaced | `.cargo/config.toml` | the file of the same name at the repository root |
| .config/ | replaced | `.config/nextest.toml` | the file of the same name at the repository root |
| .github/ | replaced | `.github/CODEOWNERS` | .github/CODEOWNERS (written by `cargo xtask codeowners`) |
| .github/ | replaced | `.github/pull_request_template.md` | .github/PULL_REQUEST_TEMPLATE.md |
| .github/ | replaced | `.github/rulesets/main.json`, `.github/rulesets/tags.json` | .github/rulesets/ |
| .github/ | replaced | `.github/workflows/fuzz.yml` | `.github/workflows/nightly.yml` and the fuzz steps of `pr.yml` |
| .github/ | replaced | `.github/workflows/pipeline.yml` | `.github/workflows/pr.yml` |
| .github/ | replaced | `.github/workflows/release.yml` | `.github/workflows/release.yml` |
| .github/ | dropped | `.github/workflows/security.yml` | advisory and secret scan of the old repository (listed under rules not yet carried) |
| .github/ | dropped | `.github/workflows/release-assets.yml` | release plumbing of the old repository (builds and attaches assets) |
| .github/ | dropped | `.github/workflows/packages-dry-run.yml` | release plumbing of the old repository (package dry run) |
| .github/ | dropped | `.github/workflows/renovate-relock.yml` | relocks Cargo.lock on Renovate pull requests of the old repository (listed under rules not yet carried) |
| .github/ | dropped | `.github/zizmor.yml` | workflow security lint configuration; the monorepo runs `actionlint` only (listed under rules not yet carried) |
| catalogue/ | present (edited or moved) | 3 files | present under another path or edited: 3. Main places: `catalogue/nvmod` 3. No descendant: 0 |
| crates/ | present (edited or moved) | 216 files | present under another path or edited: 216. Main places: `crates/nvmod-cli` 50, `crates/nvmod-api` 24, `crates/nvmod-install` 13, `crates/nvmod-doctor` 12, `crates/nvmod-mo2` 8, `crates/nvmod-testkit` 8. No descendant: 0 |
| docs/ | brought | 28 files under `docs/`: `DECISIONS.md`, `OVERVIEW.md`, `RELEASE-TEST.md`, `TESTING.md`, `USAGE.md`, `2026-11-20-engine-install-removed.md`, `2026-11-20-overwrite-commands.md`, `2026-11-20-run-starts-only-the-named-program.md`, and more | to `docs/components/nvmod/decisions/` (21), `docs/components/nvmod/` (7) |
| docs/ | replaced | `docs/releasing.md` | docs/ci.md and .github/workflows/release.yml |
| docs/ | replaced | `docs/PRACTICES.md` | docs/ci.md, docs/testing.md and AGENTS.md |
| docs/ | dropped | `docs/coverage/FEATURES.md`, `docs/coverage/tally-report.json` | generated progress report of tally; `pages.yml` renders it |
| docs/ | dropped | `docs/coverage/tally.svg`, `docs/images/how-it-works.svg`, `docs/images/raul-parts.svg` | image; `cargo xtask guard` refuses images off its allow-list |
| fuzz/ | present (edited or moved) | 13 files | present under another path or edited: 13. Main places: `fuzz/nvmod` 12, `Cargo.lock` 1. No descendant: 0 |
| fuzz/ | replaced | `fuzz/README.md` | fuzz/nvmod/README.md |
| scripts/ | replaced | `scripts/apply-ruleset.sh` | `.github/rulesets/` and the owner's repository settings of the monorepo |
| scripts/ | replaced | `scripts/repo_guards.py` | `cargo xtask lint` (SPDX, banned names) and `cargo xtask guard` (data, size); the check of `version.workspace` and the frozen DECISIONS.md is not carried |
| scripts/ | replaced | `scripts/setup-repo.sh` | the owner's repository settings of the monorepo |
| scripts/ | dropped | `scripts/package_release.py` | release packaging of the old repository |
| scripts/ | dropped | `scripts/test_package_release.py` | self-test of the dropped release packaging |
| scripts/ | dropped | `scripts/test_repo_guards.py` | self-test of the replaced guards |

Totals of the gap list: brought 30, present (edited or moved) 232, replaced 27, dropped 17. Sum 306 of 306.

## tally

Commit `9f71ce55987e060429a0253a5ac81cb70bde615f`. 78 tracked files; 40 have an identical counterpart here (content compared with header lines ignored); 38 are in the gap list and fall in the rows below.

| Folder | Fate | Files | Where, or why |
| --- | --- | --- | --- |
| (root) | brought | 1 | `CHANGELOG.md` to `docs/components/tally/CHANGELOG-before-monorepo.md` |
| (root) | present (edited or moved) | 2 files | present under another path or edited: 2. Main places: ``crates/tally/README.md` (the image is left out)` 1, `crates/tally` 1. No descendant: 0 |
| (root) | replaced | `CLAUDE.md` | AGENTS.md |
| (root) | replaced | `Cargo.toml` | Cargo.toml and the manifests of crates/ |
| (root) | replaced | `Taskfile.yml` | `cargo xtask` (see AGENTS.md) and mise.toml |
| (root) | replaced | 11 files: `.gitignore`, `.release-please-manifest.json`, `AGENTS.md`, `CONTRIBUTING.md`, `Cargo.lock`, `SECURITY.md`, `deny.toml`, `mise.toml`, and more | the file of the same name at the repository root |
| (root) | dropped | `.editorconfig` | formatting of old repository; the monorepo has no editorconfig (listed under rules not yet carried) |
| (root) | dropped | `.gitattributes` | line-ending and binary attributes; the monorepo has no .gitattributes (listed under rules not yet carried) |
| (root) | dropped | `.gitleaks.toml` | secret-scan configuration; the monorepo has no secret scan (listed under rules not yet carried) |
| .cargo/ | replaced | `.cargo/config.toml` | the file of the same name at the repository root |
| .github/ | replaced | `.github/CODEOWNERS` | .github/CODEOWNERS (written by `cargo xtask codeowners`) |
| .github/ | replaced | `.github/rulesets/main.json`, `.github/rulesets/tags.json` | .github/rulesets/ |
| .github/ | replaced | `.github/workflows/ci.yml` | `.github/workflows/pr.yml` |
| .github/ | replaced | `.github/workflows/release.yml` | `.github/workflows/release.yml` |
| .github/ | dropped | `.github/workflows/advisories.yml` | daily cargo-deny advisory run of the old repository; `cargo deny` runs in `pr.yml` only (listed under rules not yet carried) |
| .github/ | dropped | `.github/workflows/renovate-relock.yml` | relocks Cargo.lock on Renovate pull requests of the old repository (listed under rules not yet carried) |
| .github/ | dropped | `.github/zizmor.yml` | workflow security lint configuration; the monorepo runs `actionlint` only (listed under rules not yet carried) |
| docs/ | dropped | `docs/images/how-it-works.svg` | image; `cargo xtask guard` refuses images off its allow-list |
| scripts/ | replaced | `scripts/apply-ruleset.sh` | `.github/rulesets/` and the owner's repository settings of the monorepo |
| scripts/ | replaced | `scripts/install-git-hooks.sh` | `cargo xtask dev setup` |
| scripts/ | replaced | `scripts/hooks/commit-msg` | `cargo xtask hook` (conventional commit check) |
| scripts/ | replaced | `scripts/hooks/pre-push` | `cargo xtask hook` (no push to main) |
| scripts/ | replaced | `scripts/setup-repo.sh` | the owner's repository settings of the monorepo |
| src/ | present (edited or moved) | 2 files | present under another path or edited: 2. Main places: `crates/tally` 2. No descendant: 0 |
| tests/ | present (edited or moved) | 1 files | present under another path or edited: 1. Main places: `crates/tally` 1. No descendant: 0 |

Totals of the gap list: brought 1, present (edited or moved) 5, replaced 25, dropped 7. Sum 38 of 38.

## What the code folders came to

- Files of the code folders (`src`, `tests`, `crates`, `examples`, `fuzz`, `catalogue`, `provenance`) that are present under another path
  or edited: loot-rs 81, lodwright-rs 98 (with the three catalogue files), ttwright-rs 46, nvmod-rs 232, tally 5 (with `README.md`).
  The crates of the sources were split and renamed (ADR 0047, `docs/where-things-go.md`), so a file often lives in a crate of another
  name: for example `nvmod-formats` is spread over `nvdata-ini`, `nvdata-fos`, `nvdata-text`, `nvdata-loadorder` and `nvmod-mo2`.
- Source files with no descendant here: the 7 fuzz seeds of loot-rs (`fuzz/seeds/archive_tables/00` to `02` and
  `fuzz/seeds/plugin_header/00` to `03`) and the 3 files of the `crates/xtask` crate of ttwright-rs (`Cargo.toml`, `src/main.rs`,
  `src/ruleset.rs`). No other source file is without a descendant. The seeds start with a game file signature, which the guard refuses in a
  seed; the xtask crate only applied branch rulesets through `gh`.
- The one provenance file of lodwright-rs that the audit lists, `provenance/rows/bptc-format.toml`, is edited here: the row names `crates/nvdata-dds/src/bc7.rs` where it named `crates/lodwright-dds/src/bc7.rs`
  (`notices/lodwright-rs/provenance/rows/bptc-format.toml`).

## Lodwright catalogue

- `catalogue/lodwright/known-gaps.tsv` listed 21 evidence documents that had not been brought. All 21 exist now under
  `docs/components/lodwright/`, and every item names its new path. The list is empty (count 0, header kept). The code that reads it
  stays: removing it would also remove the `evidence-file` finding parser and its tests, which is not a clean cut.
- Other catalogue notes that named brought documents now name the new paths: 19 files under `catalogue/lodwright/`, one in
  `catalogue/nvdata/formats/meshes_and_images.toml` and one in `catalogue/loot/tool/cli.toml`.
- `cargo xtask catalogue check` passes for all seven catalogues.

## Lodwright provenance rule

- New module `xtask/src/provenance_rows.rs`, run by `cargo xtask lint`; ledger entry `ports/ledger/lodwright-rs/lodwright-provenance-check.toml`.
- Ported from the provenance check in `xtask/src/guards.rs` of lodwright-rs. The records live in `notices/lodwright-rs/provenance/`
  (110 rows in `sources.toml`, 33 row files).
- Checks carried: every `source:` comment names a row; rows have their fields, unique ids, a date, a licence and an `https://` or
  `oracle:` url, and no forbidden input; a row file is named after its id and holds one row; the log mentions every frozen row; an
  engine-port row cites one file at a commit with a licence, a second reader and notes, and a row under another licence than
  GPL-3.0-or-later has its notice in `THIRD-PARTY-NOTICES.md`.
- Forbidden inputs: the fixed words (an unlicensed generator, decompiled, disassembled or leaked code) stay in the code. The rule also reads
  `ports/sources.toml` at run time, with the parser of `cargo xtask upstream`, and refuses a row whose url or fact holds any marker string of
  any source or the address of any source of tier C. The parser allows markers on mixed sources only, so a tier C source has none; its address
  is used instead. No name of a forbidden repository is written in the code. Two tests use a made-up table.
- Checks not carried: the SPDX, game-data, `.gitignore` and retired-name checks of that file (lint and guard do the first three; the
  retired name is listed below), and the base-reference mode that refuses new rows in the frozen table.
- A check that lodwright-rs did not have was added because the task asked for it: every row is cited by a comment. Result today: 296
  comments, all naming a row (no violation); 37 of the 143 rows are cited by no comment (documents cite them). They are listed, with
  the date and the count, in `notices/lodwright-rs/unused-rows.tsv`, and the rule accepts exactly that list.
- 16 unit tests cover each check, and one more test runs the rule over the checked-in records.
- After the readers of lodwright moved into the kernel crates, the rule needed no change: it reads every tracked file with a comment leader, so the
  `// source:` comments of `nvdata-bsa`, `nvdata-vfs`, `nvdata-esm`, `nvdata-dds`, `nvdata-nif` and `nvdata-testkit` (103 lines in 14 files) are read. The count did not move: 296
  ids in 247 comment lines in 44 files before and after, and the list of unused rows is still the same 37 (the rule refuses the tree when the list is not exact).

## The two ignored tests

- `crates/loot-api/tests/api_job.rs`, `the_api_version_is_the_released_crate_version`: it protected that the API version is the released
  crate version. It now reads `[workspace.package]` of the root `Cargo.toml`, checks that the crate inherits that version, and compares
  the API version and `CARGO_PKG_VERSION` with it. The `#[ignore]` is gone.
- `crates/nvmod-tools/src/lock.rs`, `the_shipped_lock_is_valid_and_records_the_loot_rs_tag_of_cargo_toml`: it protected that the tag pinned
  in `tools.lock.toml` for the linked tool loot-rs (`v0.11.2`) is the git tag that the root `Cargo.toml` depends on. Here loot is a path
  dependency (`loot-api = {{ path = "../loot-api" }}` in `crates/nvmod-cli`, `nvmod-api`, `nvmod-sort`) at the workspace version `0.0.0`.
  The pin to a tag of a sibling repository no longer exists, and the lock still names that tag, so there is nothing equal to compare.
  The ignore stays and nothing is deleted. The shipped lock file and the test need an owner decision about how a linked tool is pinned
  inside the monorepo.
- The three `real_masterlist` ignores are unchanged.

## Rules not yet carried

Each rule is read from a document or file of a source. For a rule that is not carried, the last column is where it should go. For a rule carried on 2026-12-14, it says where the rule lives now.

| Rule | Source | Place it should go |
| --- | --- | --- |
| `std::process::Command` is started only in `nvmod-runner` (ADR-0005), enforced by a clippy `disallowed-methods` ban. The monorepo has no `clippy.toml`. A test, `crates/nvmod-runner/tests/no_command_elsewhere.rs`, walks the sources of `nvmod-*`, `nvdata-*` and `nvdiag-*`. Outside `nvbase-process` and `nvmod-runner`, `grep` finds 125 lines naming `process::Command` or `Command::new` in 59 files of `crates/` (15 lines in 6 files under `src/`, 110 in 53 files elsewhere, mostly tests), and 21 more in `xtask/`. | nvmod-rs `clippy.toml` | Carried on 2026-12-14: the `xtask lint` rule `xtask/src/process_ban.rs`, with today's uses in `xtask/process-uses.tsv` (5 files, 11 lines) and the text in `docs/architecture.md`, section Processes. Allowed crates: `nvbase-process`, `nvmod-runner`. Not carried: AGENTS.md rule 12 has no line for it (the lint row of its command table names it) |
| Each test checks one behaviour and is named as that behaviour; tests run with no retries; a flaky test is fixed or quarantined with an issue for at most 14 days. `docs/testing.md` has none of this. | `CLAUDE.md` of loot-rs, lodwright-rs and tally | Carried on 2026-12-14: `docs/testing.md`, section "Three rules for every test", and `docs/adr/0051-tests-run-without-retries.md`; dated retries and a reason on every `#[ignore]` are checked by `xtask/src/quarantine.rs`. One behaviour per test and the 14 days of a quarantine stay review rules |
| Never copy masterlist data into the repository; tests write their own small YAML and generate plugin bytes. | `CLAUDE.md` of loot-rs | Carried on 2026-12-14: `docs/components/loot.md`, section "No masterlist data in the repository", checked by `cargo xtask guard` (`xtask/src/guard/rules.rs`: a YAML file over 32 KiB in the loot folders needs a first line `# synthetic`). `LEGAL.md` was not edited |
| The resource-limit tests run under a 512 MiB address-space limit (`prlimit --as=536870912`), one test binary at a time, so that a regression fails instead of swapping. Only the documents mention it here. | `Taskfile.yml`, `docs/PRACTICES.md` of loot-rs | `docs/testing.md` and `nightly.yml` |
| Every workspace crate inherits `version.workspace = true`, and the release configuration bumps the workspace version. | `scripts/repo_guards.py` of nvmod-rs | Carried in part on 2026-12-14: `cargo xtask sync-workspace --check` (`xtask/src/sync_workspace.rs`) checks `version`, `edition`, `rust-version`, `license` and `publish` of every crate of both workspaces. Not carried: that the release configuration bumps the workspace version |
| The retired tool name (`lodgen`) appears nowhere except the provenance records, the clean-room document and the changelog; the one file that may name the older generator, for a speed comparison, may use one spelling. | `xtask/src/guards.rs` of lodwright-rs | `guard.toml` or `cargo xtask lint` |
| The frozen provenance table and its log take no new rows or entries; a new row is its own file. Needs a base reference. | `xtask/src/guards.rs` of lodwright-rs | `xtask/src/provenance_rows.rs`, with `--base` |
| lodwright's input rule: no unlicensed generator source, no decompiled or leaked code, and no GPL, LGPL or AGPL source as an input for learning a format. ADR 0048 allows porting GPL source, so this rule is stricter for lodwright's clean-room rows. | `docs/clean-room.md` and ADR 0001 of lodwright-rs (not brought, see below) | `docs/third-party.md` |
| tally's dependencies stay `toml`, `serde` and `serde_json`, and `idsgen` stays standard-library only because repositories copy it into a build script. Only the second half is written down here (`docs/components/tally.md`). | `CLAUDE.md` of tally | `cargo xtask deps` |
| Keep the upstream authors' credit on code ported from the SulfurNitride installer. | `CLAUDE.md` of ttwright-rs | `crates/ttwright-core/ORIGIN.md` already says it; `LEGAL.md` could say it for every port |
| Files of the repository root that the sources had and this repository has not: `.editorconfig`, `.gitattributes` (LF line endings, binary file types), `.gitleaks.toml` (secret scan), `.github/zizmor.yml` (workflow security lint, with a pin policy). | the five sources | Carried on 2026-12-14: `.editorconfig`, `.gitattributes`, `.gitleaks.toml` and `.github/zizmor.yml` (jobs `Workflow security` and `Secret scan` in `pr.yml`; tools pinned in `mise.toml`). The pin policy of the old `zizmor.yml` is kept with two temporary exceptions for the workflows that still use major tags (`docs/ci.md`, "Not carried yet") |
| Workflows that had no counterpart: a daily `cargo deny` advisory run against the unchanged lock (`advisories.yml`, `security.yml`), a Renovate relock of `Cargo.lock` (`renovate-relock.yml`), a weekly test against the real masterlist (`masterlist.yml`), the sync of the fork branch (`upstream-sync.yml` of ttwright-rs). | the five sources | Carried on 2026-12-14: the daily advisory run, as `.github/workflows/advisories.yml` (both lock files). Not carried, each with what it needs in `docs/ci.md`, "Not carried yet": the Renovate relock, the weekly real-masterlist test, the sync of the fork branch |

Rules that differ by decision and are not gaps: the coverage floors (loot-rs 90 to 95 percent of lines, ttwright-rs 70 percent of the
changed lines; `docs/testing.md` sets no floor) and the frozen `DECISIONS.md` (the lint bans that name; the old lists are kept as
`DECISIONS-before-monorepo.md`).

## Scripts that could become xtask commands

Not ported now.

- `scripts/loot/fuzz-run.sh`: a timed run of the fuzz targets with the committed seeds, next to `cargo xtask fuzz check` and `replay`.
- `scripts/loot/oracle/run.py` and `random_diff.py`: the differential test against libloot, as `cargo xtask oracle`. It needs libloot
  from crates.io and the Rust driver, so it stays a script until the owner wants it in the default tools.
- The `release` and `decisions` checks of `scripts/repo_guards.py` of nvmod-rs (see the rules above), in `cargo xtask lint`.
- `tools/coverage-gate` of ttwright-rs (the changed-line coverage gate): only if the owner decides to have a gate.
- `scripts/loot/oracle/materialise.py` repeats `loot-testkit`'s `synth_data` example in Python; it can go when the oracle is ported.

## Documents not brought, with reason

| Document | Source | Reason |
| --- | --- | --- |
| `docs/clean-room.md`, `docs/adr/0001-engine-source-as-a-format-input.md` | lodwright-rs | Name the marker string for the unlicensed decompilation repository of `ports/sources.toml`, which no change may hold (checked: `cargo xtask upstream scan-diff` refuses a copy). Their rules are under "Rules not yet carried". |
| `docs/LICENSING.md` | lodwright-rs | Holds the first marker phrase of `ports/sources.toml` (it says which two files were translated from xEdit, MPL-2.0). Only the owner can add a marker exemption. The same two files are named in `README.md` and the decision `0002-publish-on-crates-io.md`, which are brought. |
| `docs/known-differences/0.9.0.tsv`, `0.10.0.tsv`, `0.11.0.tsv`, `0.12.0.tsv`, `0.15.0.tsv` | lodwright-rs | Each lists block paths of the game's own LOD tree that were measured on the owner's game files. LEGAL.md rule 1: no data taken from game files. |
| `AGENTS.md`, `CLAUDE.md`, `CONTRIBUTING.md`, `SECURITY.md` | the five sources | Replaced by `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md` of this repository. The rules they held that the monorepo lacks are listed above. |
| `docs/PRACTICES.md` | loot-rs, lodwright-rs, nvmod-rs | Describes the old repository's CI and engineering practice. Replaced by `docs/ci.md`, `docs/testing.md` and `AGENTS.md`. |
| `VERSIONING.md` (lodwright-rs, ttwright-rs), `docs/releasing.md` (nvmod-rs) | three sources | The release process of the old repositories. Replaced by `.github/workflows/release.yml`, `release-please-config.json` and `docs/ci.md`. |
| `docs/COVERAGE.md` | ttwright-rs | Describes the changed-line coverage gate of the old CI. Replaced by `docs/testing.md`. |
| `docs/COVERAGE.md` | loot-rs | Generated by tally from the catalogue. `pages.yml` renders the report. |
| `docs/coverage/FEATURES.md`, `tally-report.json`, `tally.svg` | lodwright-rs, nvmod-rs, ttwright-rs, loot-rs | Generated progress reports. |
| `docs/images/*.svg` and `docs/coverage/tally.svg` | the five sources | Images. The guard refuses images off its allow-list (it is empty). |

Brought documents that the owner may want to review:

- No brought document names a decompiler, disassembly, address or symbol as the source of a fact. The words appear only in the
  lodwright rules that forbid such inputs (`docs/components/lodwright/OVERVIEW.md`). `cargo xtask guard` and `scan-diff` pass.
- No brought document credits an AI tool. (`decisions/DECISIONS-before-monorepo.md` of nvmod names `CLAUDE.md` and `AGENTS.md`
  files only to say that the repository had none.)
- The lodwright README and overview embed by address six pictures of the old toolbox repository (`lod-modded-strip.jpg`,
  `lod-overpasses-freeside.jpg`, `lod-plain-hoover.jpg`, `lod-modded-black-mountain.jpg` and two screenshots of its window). The loot,
  ttwright and nvmod documents embed 4, 4 and 5 screenshots of the app window the same way. Nothing is stored here, but the
  LOD pictures are renders from game data, so the owner should decide whether those documents may point at them.
- 12 `<img src="docs/...">` references in the READMEs point at the dropped `.svg` images (4 `how-it-works`, 4 `raul-parts`, 3 `tally`
  report, 1 `speed`). Their text is kept.
- Link check over `docs/components/` (script `linkcheck.py` in the scratch folder, relative links only): links checked 328 missing 8. The 8 are 5 links to `clean-room.md` and 2 to `LICENSING.md`, which are not brought, and the placeholder `(url)` in `loot/API.md`, which is in the source. 15 links that the move broke were fixed.
- Old repository addresses of issues, pull requests and releases are unchanged.
- The ledger mark of a brought document folder is the plain `SOURCE.txt` in it. `cargo xtask ledger check` did not read files under
  `docs/`; it now reads plain files under `docs/components/` (a change in `xtask/src/ledger.rs`). ADR 0025 says "Markdown files and
  `ports/` are not searched"; the ADR gains one sentence saying that such a folder is marked by a `SOURCE.txt` file, and nothing else in it changes.

## Scripts

| Source | Script | Fate |
| --- | --- | --- |
| loot-rs | `scripts/oracle/*.py`, `libloot-driver/`, `oracle-ci/real-data.yml`, `loot-app-capture/capture.sh`, `fuzz-run.sh` (13 files) | Brought to `scripts/loot/` with paths fixed and a mark; ledger `loot-scripts`. The 7 Python scripts pass `--selftest`; the two shell scripts pass `bash -n` and `shellcheck`; the Rust driver, the capture (needs Wine and a download) and the fuzz run (needs nightly and cargo-fuzz) were not run. |
| loot-rs | `scripts/oracle/esplugin-diff/` (5 files) | Brought to `scripts/loot/oracle/esplugin-diff/` (ledger `loot-scripts`). It reads `nvdata-esm::loot_plugin` and `loot_records` by path; two small helpers open the file for the readers that now take a reader. Its 11 tests pass (`cargo test --manifest-path scripts/loot/oracle/esplugin-diff/Cargo.toml`). |
| loot-rs | `apply-ruleset.sh`, `setup-repo.sh`, `install-git-hooks.sh`, `hooks/commit-msg`, `hooks/pre-push` | Replaced by `.github/rulesets/`, the owner's settings, `cargo xtask dev setup` and `cargo xtask hook`. |
| loot-rs | `release-packages.sh` | Dropped: release and publishing plumbing. |
| nvmod-rs | `repo_guards.py` | Replaced by `cargo xtask lint` and `guard`; two checks not carried (see rules). |
| nvmod-rs | `package_release.py`, `test_package_release.py`, `test_repo_guards.py` | Dropped: release packaging and self-tests of dropped scripts. |
| nvmod-rs, tally | `apply-ruleset.sh`, `setup-repo.sh` and (tally) `install-git-hooks.sh`, `hooks/*` | Replaced as for loot-rs. |
| ttwright-rs | `scripts/check-publish.sh`, `release-assets.sh` | Dropped: publishing and release plumbing. |
| ttwright-rs | `tools/coverage-gate/` (3 files) | Dropped: the monorepo sets no coverage floor. |
| lodwright-rs | `xtask/` (7 files) | Provenance check carried as `xtask/src/provenance_rows.rs`; the other guards are done by lint and guard; `release.rs`, `settings.rs` and the entry files are release and repository-settings plumbing: dropped. |

## Tests

`cargo nextest run --workspace --locked --tests` on this branch, rebased on the main that holds the kernel readers: 3673 passed, 9 skipped. That main had 3655 passed and 10 skipped. The 18
more passed tests are the 17 tests of `xtask/src/provenance_rows.rs` and the un-ignored `the_api_version_is_the_released_crate_version`;
the skipped count fell by that one test. No test was lost. The 9 that stay skipped are the `real_masterlist` ignores, the pinned loot-rs
tag test of `nvmod-tools` and the other ignores that were there before. The 11 tests of `scripts/loot/oracle/esplugin-diff` run with their own
`cargo test --manifest-path`; the workspace run does not include them.

## Audit at the end

The audit script (`audit.py` in the scratch folder of the first run, with the repository path set to this branch) was run again.
The "before" column is the gap list taken against `main` at 8c53c19 (the readers of lodwright, loot and ttwright already moved into the kernel crates), so it is larger than the list of the first run for lodwright-rs (193 to 210), nvmod-rs (301 to 306), loot-rs and ttwright-rs (one file each): the moved files are no longer identical to their sources.
A brought document whose only change is its header comment counts as identical; one whose links were fixed does not.

| Source | Tracked files | Not identical before | Not identical after |
| --- | ---: | ---: | ---: |
| loot-rs | 446 | 165 | 162 |
| lodwright-rs | 414 | 210 | 193 |
| ttwright-rs | 143 | 101 | 99 |
| nvmod-rs | 556 | 306 | 284 |
| tally | 78 | 38 | 37 |

The files still listed after this work are the ones that fall in the rows above as replaced, dropped, stopped on, present (edited or moved), or brought with fixed links.

## Changes after this account (2026-12-14, owner's decisions)

- The three lodwright documents this account lists as "stopped on" (`docs/clean-room.md`,
  `docs/adr/0001-engine-source-as-a-format-input.md`, `docs/LICENSING.md`) are brought to `docs/components/lodwright/`,
  reworded only where they named strings the upstream scan refuses, and each starts with a note that it is history and
  that the rules of this repository are stricter. The rows above keep their first state.
- Every picture embed in the brought documents and crate READMEs is replaced by its caption as text (37 embeds in 11
  files): the remote pictures of the old toolbox repository and the references to images that were not brought. No
  document here points at a picture any more.
- The link check over `docs/components/` now reports one missing link: the `(url)` placeholder that the source has.
