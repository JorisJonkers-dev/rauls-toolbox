# Editing the Plugin list by hand

Summary: list the Plugins of a Profile, turn them on and off, move one, or hold one at a place in the Load order.

`raul plugins` reads and edits the Plugin list of a Profile: which Plugins exist, which are active, in what order, and
where each comes from. It is the by-hand route; the automatic route is sorting
([Load order sorting](load-order-sorting.md)).

## State

Built. The commands are `list`, `enable`, `disable`, `move`, `lock` and `unlock`. The older commands `nvmod plugins …`
still exist and follow the same rules.

## How to use it

```sh
raul plugins list                                   # the Load order, * marks an active plugin
raul plugins disable Stones.esp                     # raul plugins enable, with --with-masters
raul plugins move Stones.esp --after Roads.esp      # --top --bottom --before
raul plugins lock Stones.esp 4                      # raul plugins unlock Stones.esp
```

Each of these but `list` shows what it would change and asks `Go on? [y/N]`; `--yes` does not ask and `--dry-run` shows
the plan and stops. The older commands name the Instance and do not ask:

```sh
nvmod plugins list --instance ~/fnv --profile Default                  # --json for scripts
nvmod plugins enable "Road Kit.esp" --with-masters --instance ~/fnv     # also the masters it needs
nvmod plugins disable "Road Kit.esp" --instance ~/fnv
nvmod plugins move "Road Kit.esp" --after "Rock Kit.esp" --instance ~/fnv   # --top --bottom --before --after
nvmod plugins lock "Road Kit.esp" 5 --instance ~/fnv                    # hold it at position 5
nvmod plugins unlock "Road Kit.esp" --instance ~/fnv
```

`list` prints position, `*` for active, the name and notes: `forced first`, `locked at <n>`, the Mod that provides it, and
the masters it needs that are missing. Every write command takes `--dry-run`.

## What happens

- A write sets `plugins.txt` (Windows code page), `loadorder.txt` and, for a lock, `lockedorder.txt` together in one
  journaled step, then sets the file times of the staged Plugins. `nvmod rollback` restores the files byte for byte.
- The forced primary Plugins stay first and cannot be moved, disabled or locked; nothing can be placed before them. A
  move to `--top` puts the Plugin right after them.
- `enable` is refused when a master is not active, unless `--with-masters` enables the masters too, in order. It is
  refused when a master is not installed, and when masters form a cycle.
- `disable` is refused while an active Plugin has it as a master.
- `move` is refused for a locked Plugin, for a place that breaks the master order, and for a name not in the Load order.
  `lock` takes a position inside the range after the forced Plugins, and is refused when it would break the master order.
- A refusal exits 2 and writes nothing; a step that fails is put back (exit 4).

## Limits and known faults

- The "plugins" count of the setup checks takes its limit from the engine (ADR 0049): an engine with a fixed limit gives it
  in `limits.plugins` of `describe --json`, and Raul has no number of its own. The count warns from 25 places below the
  limit and fails above it; an engine that gives no limit has none, so nothing is said. No command shows this count yet:
  it comes with the choice of an engine for an Instance (#10), where the adapter of the original game states its limit.
- Only the Plugin list of one Profile; it does not read the masterlist and gives no advice. Run the sort for that.
- A disabled or moved Plugin is not checked against what a Mod needs at run time; the
  [Doctor](doctor.md) checks missing masters.
- The crate has no file access of its own and is planned to merge into `nvmod-profile`.

## Where it lives

- Crate: [`nvmod-plugins`](../../crates/nvmod-plugins/), which writes through `nvmod-sort` and `nvmod-journal`; the
  `raul` commands in [`raul-jobs`](../../crates/raul-jobs/src/plugins.rs) and the older ones in
  [`nvmod-cli`](../../crates/nvmod-cli/src/plugins.rs). Component: [nvmod](../components/nvmod.md).
- Tests: `crates/nvmod-cli/tests/plugins.rs` and unit tests in the crate.
