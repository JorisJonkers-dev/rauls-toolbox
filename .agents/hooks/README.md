<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Hooks

Small shell shims. The logic lives in `xtask`, so there is one implementation, tested in Rust,
for agent hooks, git hooks and CI.

## Event contract

An agent hook reads **one JSON object on standard input** and decides by its exit status.

| Field | Meaning |
| --- | --- |
| `tool` | What the agent is about to do: `read`, `write`, `edit`, `shell` or `stop` |
| `path` | The file the tool reads or writes, absolute or relative to the repository root. Present for `read`, `write` and `edit`. |
| `command` | The command line. Present for `shell`. |

Exit status `0` allows the action. Any other status refuses it, and the reason is one line on
standard error. A refusal exits with status `2`, which agent tools read as "block this action".
Unknown fields are ignored.

The hooks also accept the event Claude Code sends (`tool_input.file_path` and
`tool_input.command`), so its projection calls the shims directly. A tool with another event
shape needs a translation in its projection.

The session's profile is `.agents/profiles/<name>.toml`, chosen by the environment variable
`RAUL_PROFILE`. The default is `build`. When the worktree has a `.claim.json`, the hooks also
hold the session to that claim. A worktree with neither a `.claim.json` nor the `no-task` mark
(the file `no-task` in the worktree's git folder, written by `cargo xtask agent new --no-task`)
has no standing to work: `guard-write` refuses every edit of a path inside the repository.

`guard-write` goes by the worktree that holds the file, not by the folder the session runs in, so
one session that writes in several worktrees needs a claim in each. The main checkout is one of
them. A file that is in no worktree of this clone is not affected. An edit that the hook cannot
judge, because the claim or the profile cannot be read, is refused.

## Scripts

| Script | Runs | Refuses |
| --- | --- | --- |
| `guard-read` | `xtask hook guard-read` | Reading the upstream cache with any profile but `porter`, and every path in the profile's `deny_read` (the lab's private store, the analysis repository) |
| `guard-write` | `xtask hook guard-write` | An edit in a worktree with no claim and no `no-task` mark, writing game file types and images off the allow-list, edits inside the upstream cache, a path outside the profile's `write` globs or inside its `deny_write`, a path outside the claim's globs in `.claim.json`, generated files |
| `guard-git` | `xtask hook guard-git` | `git merge main` and `git merge origin/main` for everyone; with a `.claim.json`: `git commit`, `git push` or `gh pr create` on a branch other than the claim's |
| `stop-handoff` | `xtask hook stop-handoff` | Ending a session whose `.claim.json` has no hand-off note while commits are not pushed. `cargo xtask agent handoff "<note>"` writes the note. |
| `pre-commit` (git) | `xtask guard --staged` | Game data, images off the allow-list, oversized files |
| `pre-commit` (git, second step) | `xtask hook git-pre-commit` | A commit on a branch other than the one `.claim.json` names, and a staged file outside its globs, whichever program wrote it. A lock file is allowed when a manifest of its workspace is staged too. In a merge commit, only a file that differs from both sides counts. A worktree with no `.claim.json` is not compared. |
| `pre-push` (git) | `xtask hook git-pre-push` | A push when the claim in `.claim.json` is not live on GitHub (released, expired or on another branch), or when GitHub cannot be asked. Needs `gh`. The owner may set `RAUL_ALLOW_OFFLINE_PUSH=1` to push when GitHub cannot be reached; it never lets through a claim known not to be live, and nothing sets it automatically. A worktree with no `.claim.json` is not checked. |
| `commit-msg` (git) | `xtask guard --commit-msg <file>` | A commit message without a `Signed-off-by` line |

No hook reads, requires, adds or removes attribution trailers.

The upstream scan does not store its results yet. Until it does, `guard-read` cannot tell a
clear upstream file from an excluded one, so it opens the whole cache to the `porter` profile
and closes it to every other profile. This is a placeholder.

`cargo xtask dev setup` installs the three git hooks into the repository's own hooks folder, the
`hooks` folder of the shared git folder. A hook that is already there is kept as
`<name>.local` and runs first. The setup never changes `core.hooksPath`. If that setting points
somewhere else, the hooks there must call the repository's own hooks, or these do not run.
`cargo xtask dev setup --check` reports the state and changes nothing.

Hooks in an agent tool can be absent. CI runs the same checks and is the real boundary.

## How a shim finds xtask

`_xtask` runs a built `xtask` binary from `target/debug` or `target/release` when one exists,
and falls back to `cargo run -q -p xtask --`. The first run on a fresh clone compiles.
