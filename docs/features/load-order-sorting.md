# Load order sorting

Summary: sort the plugins of a Profile by the masterlist, with no limit on their number.

## What it is

Load order sorting puts the plugins of a Profile in the order the masterlist's rules and the plugins' own
master lists ask for. It is `loot-rs sort` (a port of the plugin graph of the libloot library), and the **Load
order** page of Raul uses it. Sorting reads the plugins and the masterlist and writes nothing; Raul applies the
result only when the person asks.

## State

The `raul` commands on this page are in `raul-legacy`, the old Toolbox command line, until it and `raul` merge.

Built. There is no fixed limit on the number of plugins (ADR 0049). The only bounds are the most a load order can
hold, memory and a budget of work that grows with the square of the load order.

## How to use it

```text
loot-rs sort --masterlist <masterlist.yaml> --plugins <plugins.txt> --data <Data dir> [--json] [--mode full|minimal]
loot-rs check --masterlist <masterlist.yaml> --plugins <plugins.txt> --data <Data dir> [--strict-groups]
```

`sort` prints the sorted order, with the messages, Bash Tags and findings that apply. `--mode minimal` keeps the
given order wherever the rules allow and moves as few plugins as it can. `check` does not sort: it reports which
rules the given order breaks. In Raul, `raul-legacy sort --instance <dir> --fetch-masterlist` shows the moves and
`--apply` writes them.

A program that links `loot-api` sorts with `api::sort`. It can pass a lower limit on the number of plugins with
`SortOptions::with_max_plugins`, for a caller that does not trust its list.

## What happens

- Plugins with the master flag come first, then the others. Inside each part the order follows the header masters,
  the masterlist's `req` and `after` rules, the groups, the records and archive files two plugins both change, and
  last the names. Where no rule orders two plugins, they keep the order they were given in.
- Up to 1,024 plugins the sorter answers exactly as libloot's search does. Above that, a long search is replaced
  by a topological order that is kept up to date while edges are added. The order is valid and unique, but where
  two plugins tie it can differ from libloot's.
- Rules that cannot all hold stop the sort with an error: `conflict` (two plugins that each have to load first),
  `master-order` (a plugin without the master flag has to load before one with it), `group-cycle` and
  `rule-cycle` (the plugins of the circle, with the rule of each link). Nothing is sorted then.
- A plugin whose header cannot be read is still sorted, without the rules its header would add, and the output
  lists it in its warnings. A plugin the load order lists but the `Data` folder does not hold is reported as not
  installed and put back after the installed plugin that precedes it.
- `too-many-plugins` is given only above the limit the caller set, or above what a load order can hold (about 536
  million). `too-much-work` is given when the budget of work runs out; the budget is one billion steps and ten for
  every pair of plugins.

## Measured

Generated plugins with header masters, `after` rules and two groups, in a shuffled load order. One run on a
development machine, test profile (optimised, with debug information):

| Plugins | `loot-rs` sort of the plugin set only | The whole `api::sort` call on plugin files on disk |
| --- | --- | --- |
| 300 | 1.3 ms | 28 ms |
| 1,000 | 44 ms | 0.26 s |
| 5,000 | 0.56 s | 2.1 s |
| 20,000 | 6.8 s | 21 s |

Before the change a list of more than 1,024 installed plugins was refused. The bounds in the tests are far above
these numbers, so that a slow machine does not fail them.

## Limits and known faults

- The command line reads a `plugins.txt` of at most 1 MiB, which is about 40,000 plugins.
- The graph keeps two bit matrices of the plugins squared and a table of four bits for each pair, so 20,000
  plugins hold about 100 MB for the overlap table and 50 MB for each matrix.
- Above 1,024 plugins the order can differ from libloot's where plugins tie (see above). Such a difference is not
  compared with libloot; the libloot comparison runs on the sizes libloot sorts quickly.

## Where it lives

[Component page](../components/loot.md), [resource limits](../components/loot/RESOURCE-LIMITS.md),
[ADR 0049](../adr/0049-no-fixed-limit-on-plugins-and-mods.md). Crates: `loot-core` (`src/sort.rs`,
`src/sort/ranks.rs`), `loot-api`, `loot-cli`. Tests: `crates/loot-core/tests/scale.rs`,
`crates/nvdev-systest/tests/loot_synthetic.rs`.
