# Releases

Summary: one release pull request for Raul and the engine; merging it makes the tags, the GitHub releases and the builds.

## State

Partly built. The release pull request, its checks, the tags and the releases are built. The programs of a release are
built by `packages.yml`, which is not in the repository yet; until it is, a release has no files to download. Nothing here
has run on GitHub yet: the [trial](#a-trial) does that. `raul update` does not see these releases: it still asks the older
toolbox repository for tags `v<version>` ([self-update.md](self-update.md)).

## How to use it

1. Merge changes as usual. Titles of type `feat`, `fix`, `perf` and `revert` make a release and are listed in it.
2. `release.yml` runs on every push to `main` and keeps one pull request, `chore: release main`, up to date.
3. To release, approve that pull request and add it to the merge queue. The manifest needs the owner's review.
4. The push that the queue makes runs `release.yml` again. For each product in the pull request it makes the tag
   (`raul-v<version>`, `nvengine-v<version>`) and the GitHub release, then starts
   `packages.yml` with that tag and `publish=true`, and the site.

## What happens

- **Where a version lives.** In `crates/raul/version.txt` and `engine/crates/nvengine/version.txt`, which release-please
  writes and the programs read when they are compiled. Not in a `Cargo.toml`: both crates take the version of their
  workspace (`sync-workspace --check`), and a new one there changes lock files that the builds read with `--locked`.
- **What counts for a product.** A change below `crates/` counts for Raul, one below `engine/` for the engine. A change of
  a crate in `crates/` that the engine also uses is listed under Raul only.
- **No changelog file.** The list of changes is in the pull request and in the release. `cargo xtask lint` refuses a
  `CHANGELOG.md`.
- **The first release** is 0.1.0 for each product that has a change. It lists only what came after the commit that
  `bootstrap-sha` in `release-please-config.json` names, not the whole history.
- **Checks of the release pull request.** With the GitHub App, `pr.yml` starts as for any pull request. Without it,
  `release.yml` starts `pr.yml` on the branch of the release (`workflow_dispatch`). That run checks the head of the branch,
  not its merge with `main`; the merge queue checks the merge. The checks of the area and of the claimed Task are left out
  for this pull request only: a bot's, from `release-please--branches--main` of this repository, that changes nothing but
  the two versions and `.release-please-manifest.json` (`cargo xtask release-pull-request`).
- **A merged release pull request with no tag** keeps the label `autorelease: pending`. release-please then opens no new
  pull request and logs `There are untagged, merged release PRs outstanding`. Run the failed `Release` run again
  (`gh run rerun <id> --failed`); it makes the missing tag and changes the label to `autorelease: tagged`.
- **A build that did not start** (the job `Start the build of each released product` is red) leaves the tag and the release
  in place. Start it by hand: `gh workflow run packages.yml --ref main -f product=raul -f tag=raul-v0.1.0 -f publish=true`.

## Set up once

1. Under Settings, Actions, General, allow GitHub Actions to create pull requests.
2. Protect the tags: `gh api repos/JorisJonkers-dev/rauls-toolbox/rulesets --input .github/rulesets/tags.json`. Expect the
   ruleset `Release tags`.
3. Optional: a GitHub App with write access to contents, issues and pull requests, installed on this repository; its
   values as the secrets `RELEASE_APP_ID` and `RELEASE_APP_PRIVATE_KEY` of the environment `release`, limited to `main`.
   Without them the token of the workflow is used, and the token step shows an error that does not fail the run.

## A trial

The release pull request on another branch, which makes no tag. Do this after the workflows are on `main`.

1. `git fetch origin && git push origin origin/main:refs/heads/release-trial`
2. `gh workflow run release.yml --ref main -f target-branch=release-trial`, then `gh run watch`. Expect a green run; the
   job `Start the build of each released product` is skipped.
3. `gh pr list --base release-trial`. Expect `chore: release release-trial` with raul 0.1.0, and nvengine 0.1.0 if an
   engine file changed since `bootstrap-sha`. It changes the manifest and the `version.txt` files only.
4. `gh pr checks <number>`. Expect `Pipeline Complete` to pass. In the log of `Guard`, `Is this the release pull request`
   precedes the skipped steps of the area and the Task. Without the App, `gh run list --workflow pr.yml` shows the run
   with the event `workflow_dispatch`. Check that the pull request counts it as the required check.
5. `gh pr close <number> --delete-branch && git push origin --delete release-trial`

A trial build of the programs, which publishes nothing (needs `packages.yml`):
`gh workflow run packages.yml --ref main -f product=raul`, and the same with `product=nvengine`.

## The first release

1. Do the trial and the trial build, and try the built programs.
2. `gh pr list --label "autorelease: pending"`, and read the pull request.
3. `gh pr review <number> --approve`, then `gh pr merge <number>` (this adds it to the queue).
4. `gh run watch` for `Release`, then `gh release list`. Expect `raul: v0.1.0` and `nvengine: v0.1.0`.

## Where it lives

`.github/workflows/release.yml`, `release-please-config.json`, `.release-please-manifest.json`,
`.github/scripts/pr-event.js`, `xtask/src/release_pr.rs`, and [ci.md](../ci.md). The workflow follows the release builds of
the owner's fork of nv-rs (`ports/ledger/nv-rs-fork/release-workflow.toml`).
