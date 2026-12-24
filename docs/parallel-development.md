# Parallel development on one machine

Many people and agents build at once, each in its own git worktree. This page says how that is
set up and what was measured. The reasons are in section 12 of [PLAN.md](PLAN.md).

## Setup

1. `cargo xtask dev setup` installs the pinned tools from `mise.toml`, including mbx
   (`mr-boxington`), the shared build cache.
2. Once per machine: `mbx setup && mbx doctor`.
3. A worktree for an agent: `cargo xtask agent new <name>`. It lands outside the repository, next
   to the clone: `~/Projects/<owner>/worktrees/<repo>/<name>` for a clone at
   `~/Projects/<owner>/<repo>`. `--worktrees <folder>` names another folder.

Rules for everyone, people and agents:

- Run Cargo normally. Never set `CARGO_TARGET_DIR`, `RUSTFLAGS` or `RUSTC_WRAPPER`: each
  changes every cache key or switches the cache off.
- Never share one target folder between worktrees. Cargo locks the whole folder, so builds
  would wait on each other.
- The engine is its own workspace: build it from `engine/`.

## Bake-off, 2026-12-13

Step 0 of the rollout in section 12.6. One run per scenario, so read the numbers as rough.

- Machine: Apple M4 Max, 16 cores, 64 GB, macOS on APFS.
- Workload: `cargo build --workspace` in `engine/` (Bevy 0.20 without default features, 141
  packages), in fresh worktrees of one commit.
- Not measured: sccache and kache. sccache is not installed here; mbx cannot run beside it.

| Scenario | Plain Cargo | mbx with `build-dir` set | mbx, no `build-dir` |
| --- | --- | --- | --- |
| First build in a worktree | 30.5 s | 37.7 s | 5.9 s (store already warm) |
| Second worktree, same commit | 21.4 s | 30.9 s | 6.5 s |
| Next commit (a root crate changed) | 0.4 s | 1.3 s | 1.9 s |
| First edit of an engine crate | 0.4 s | 0.9 s | 1.1 s |
| Second edit of the same crate | 0.4 s | 0.9 s | 0.9 s |
| Three test runs at once, three worktrees | 21.4 s | 27.3 s | 5.9 s |

What this shows:

1. **A `build-dir` template in `.cargo/config.toml` switches off mbx's sharing.** With it, mbx
   looked nothing up ("103 not looked up") and was slower than plain Cargo. The setting was
   removed. It was only a fallback, and it is not needed: every worktree has its own `target/`
   anyway.
2. **Without it, mbx is about 3.3 times faster on a second worktree** and about 3.6 times
   faster on three test runs at once. That meets the bar of "at least 2 times" on the second
   worktree.
3. **The edit loop is slower with mbx: about 1 s against 0.4 s.** By ratio that misses the bar
   of "not worse than 1.5 times". In seconds the cost is about half a second, on crates that
   are still tiny. Measure again when the engine crates have real code.
4. **A `build-dir` template leaves its folders behind.** Each removed worktree left about
   270 MB under `~/.cargo/build/`, which nothing collects. Another reason not to use it.

## Decision state

- Removing `build-dir`: done, on the evidence above.
- mbx as the local cache: confirmed by the owner on 2026-12-13 (decision 39), because several
  worktrees build at once. The slower edit loop is accepted; measure it again when the engine
  crates have real code.
- Remote cache and the cache used in CI: not started. They need the bucket and the runner
  machines (rollout steps 5 and 6).

## Rollout state

| Step | State |
| --- | --- |
| 0 Bake-off | Done, above |
| 1 Baseline | Done: profiles, pinned toolchain, hakari, nextest config. Two worktrees build at once without waiting on a lock. |
| 2 Local shared cache | Works. The "over 90% hits" check: the second worktree looked up and restored its dependencies and built in 6.5 s. |
| 3 Agent command | `cargo xtask agent new`, `list`, `rm`, `doctor` exist. Not yet tried with Codex or OpenCode. |
| 4 Load control | Not done: `scheduler.tests`, reserved CPUs and nextest groups for GPU tests wait for tests that need them. |
| 5 Remote cache | Not started |
| 6 Cache in CI | Not started |
