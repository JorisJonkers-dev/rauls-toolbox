# Load order sorting

Summary: sort the plugins of a Profile by the masterlist, with no limit on their number.

## What it is

Load order sorting puts the plugins of a Profile in the order the masterlist's rules and the plugins' own
master lists ask for. The rules are a port of the plugin graph of the libloot library. A sort shows the moves first
and writes them only when the person says yes, and one undo undoes the whole sort.

## State

Built. There is no fixed limit on the number of plugins
(ADR 0049). The only bounds are the most a load order can hold, memory and a budget of work that grows with the square
of the load order.

## How to use it

```sh
raul sort                                  # show the moves for the active Profile, ask, then write them
raul sort --dry-run                        # only show them
raul sort --profile Main --mode minimal    # move only the plugins that break a rule
raul sort --mode keep                      # keep the order, and set the plugin file times to it
raul sort check                            # what the rules say about the order as it is; exit 1 when one is broken
raul sort rules status                     # which rules Raul pins, how old the ones here are, and the Bash Tags they know
raul sort rules update                     # update the pinned rules, so that a later sort needs no network
raul sort rules update --instance capital  # those for the game of another Instance
raul sort files --masterlist masterlist.yaml --plugins plugins.txt --data Data   # a Load order in files
raul sort check --masterlist masterlist.yaml --plugins plugins.txt --data Data   # check that one
```

A sort needs the prepared mods of the Profile, because it reads the plugins there. Without one it refuses, and ends with the
command that prepares them, for you to paste:

```text
raul sort: refused: the Profile `Default` has no prepared mods, which the plugins are read from
raul sort: do this first:
  raul profile stage --instance main --profile Default
```

`--masterlist <file>` sorts with a file of your own in the place of the pinned one.

`raul sort files` prints the sorted order, the moves and what the rules say, and writes nothing. It and `raul sort check`
also take `--userlist`, `--prelude`, `--game-dir`, `--extra-data`, `--language` and `--strict-groups`.

A program that links `loot-api` sorts with `api::sort`. It can pass a lower limit on the number of plugins with
`SortOptions::with_max_plugins`, for a caller that does not trust its list.

## What happens

- `raul sort` lists each plugin that moves, with its old and its new place and the rule that moves it. A plugin that only
  shifts because another one passed it is not listed. A yes writes exactly the order that was shown. When something changed
  the order in between, nothing is written and it says so.
- The write is `plugins.txt`, `loadorder.txt` and the file times of the plugins in the prepared mods, as one entry in the
  journal of the Instance: `raul instance undo` undoes it. A sorted order is left alone.
- The rules are the masterlist version that Raul pins for the game of the Instance: New Vegas and Fallout 3 have one each, and the
  main file of that game comes first. `raul sort rules status` and `update` mean the rules for the game of the current Instance or of
  the one that `--instance` names; without any Instance those of New Vegas. `raul sort files` sees the game by the main file in
  the list. A list without one is sorted as one of New Vegas, and the answer says so (`game_assumed` with `--json`). A sort downloads it when it is not on this machine and checks its
  checksum. When the download fails, a sort uses an older one that is here, and a line says so. A preview may download the
  rules; it writes nothing in the Instance.
- The answer of a sort and of a check ends with the masterlist that was used: its file, its version when it is the one that
  Raul pins, the day of the update when LOOT wrote the file, and its id. The id is what `git hash-object` prints for the
  file, and what LOOT keeps of its own masterlist, so you can compare the two.
- Below a plugin that the rules say something about, the text shows the pages that the masterlist names for it and the
  Bash Tags in the description of the plugin. With `--json` every plugin has them, in `links` and `tags_in_description`.
  Only addresses with `http` and `https` are shown, and nothing opens them.
- The texts and the errors of these commands write your home folder as `~`, so you can copy them into a report.
- `raul sort` ends with exit code 0 also when a rule stays broken, such as a missing requirement: the text lists it. `raul
  sort check` and `raul sort files` end with 1 then.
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
  installed and restore after the installed plugin that precedes it.
- `too-many-plugins` is given only above the limit the caller set, or above what a load order can hold (about 536
  million). `too-much-work` is given when the budget of work runs out; the budget is one billion steps and ten for
  every pair of plugins.

## Measured

Generated plugins with header masters, `after` rules and two groups, in a shuffled load order. One run on a
development machine, test profile (optimised, with debug information):

| Plugins | The sort of the plugin set only | The whole `api::sort` call on plugin files on disk |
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
`src/sort/ranks.rs`), `loot-api`, `nvmod-api`
(`src/sort_apply.rs`), `raul-core` (`src/sort_rules.rs`), `raul-jobs` (`src/sort.rs`). Tests: `crates/loot-core/tests/scale.rs`,
`crates/nvdev-systest/tests/loot_synthetic.rs`.
