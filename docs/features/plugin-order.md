# Editing the Plugin list by hand

Summary: list the Plugins of a Profile, turn them on and off, move one, or hold one at a place in the Load order.

`raul plugins` reads and edits the Plugin list of a Profile: which Plugins exist, which are active, in what order, and
where each comes from. It is the by-hand route; the automatic route is sorting
([Load order sorting](load-order-sorting.md)).

## State

Built. The commands are `list`, `enable`, `disable`, `move`, `lock` and `unlock`.

## How to use it

```sh
raul plugins list                                   # the Load order, * marks an active plugin
raul plugins disable Stones.esp                     # raul plugins enable, with --with-masters
raul plugins move Stones.esp --after Roads.esp      # --top --bottom --before
raul plugins lock Stones.esp 4                      # raul plugins unlock Stones.esp
```

Each of these but `list` shows what it would change and asks `Go on? [y/N]`; `--yes` does not ask and `--dry-run` shows
the plan and stops.

`list` prints position, `*` for active, the name and notes: `forced first`, `locked at <n>`, the mod that provides it, and
the masters it needs that are missing. Every write command takes `--dry-run`.

## What happens

- A write sets `plugins.txt` (Windows code page), `loadorder.txt` and, for a lock, `lockedorder.txt` together in one
  journaled step, then sets the file times of the prepared Plugins. `raul instance undo` restores the files byte for byte.
- The forced primary Plugins are the main file of the game, `FalloutNV.esm` or `Fallout3.esm`, and for Tale of Two Wastelands the
  masters of both games. They stay first and cannot be moved, disabled or locked; nothing can be placed before them. A
  move to `--top` puts the Plugin right after them.
- `enable` is refused when a master is not active, unless `--with-masters` enables the masters too, in order. It is
  refused when a master is not installed, and when masters form a cycle.
- `disable` is refused while an active Plugin has it as a master.
- `move` is refused for a locked Plugin, for a place that breaks the master order, and for a name not in the Load order.
  `lock` takes a position inside the range after the forced Plugins, and is refused when it would break the master order.
- A refusal exits 2 and writes nothing; a step that fails is rolled back (exit 4).

## Limits and known faults

- The "plugins" count of the setup checks takes its limit from the engine (ADR 0049): an engine with a fixed limit gives it
  in `limits.plugins` of `describe --json`, and Raul has no number of its own. The count warns from 25 places below the
  limit and fails above it; an engine that gives no limit has none, so nothing is said. No command shows this count yet:
  it comes with the choice of an engine for an Instance (#10), where the adapter of the original game states its limit.
- Only the Plugin list of one Profile; it does not read the masterlist and gives no advice. Run the sort for that.
- A disabled or moved Plugin is not checked against what a mod needs at run time; the
  [Doctor](doctor.md) checks missing masters.
- The crate has no file access of its own and is planned to merge into `nvmod-profile`.

## Where it lives

- Crate: [`nvmod-plugins`](../../crates/nvmod-plugins/), which writes through `nvmod-sort` and `nvmod-journal`; the
  `raul` commands in [`raul-jobs`](../../crates/raul-jobs/src/plugins.rs). Component: [nvmod](../components/nvmod.md).
- Tests: unit tests in the crate, the test module of `crates/raul-jobs/src/plugins.rs`, and `mod_manager_tests.rs` there.
