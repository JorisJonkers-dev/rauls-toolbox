# The Mod list and its priority

Summary: list the Mods of a Profile, turn them on and off, move them, group them with separators, and manage their folders.

The Mods of a Profile are the lines of its `modlist.txt`. Their order is their priority: position 1 is the highest and
wins a file conflict. `nvmod mods` lists them, enables, disables and moves them, and also creates, renames, clones,
removes, hides files of, annotates and categorises them, and keeps separators that group them. Every change is
journaled, so `nvmod rollback` takes it back.

## State

Built. Nothing is missing from the commands in the help text. The Load order is not changed by these commands: after
a change the report says to run `nvmod sort --apply` ([Load order sorting](load-order-sorting.md)).

## How to use it

```sh
nvmod mods list --instance ~/fnv --profile Default            # --category <id> keeps one category; --json
nvmod mods disable "Pretty Rocks" "Old Roads" --instance ~/fnv   # enable works the same; --dry-run writes nothing
nvmod mods reorder "Pretty Rocks" --after "Better Roads" --instance ~/fnv   # --top --bottom --before --position <n>
nvmod mods separator add Scenery --after "Pretty Rocks" --instance ~/fnv
nvmod mods separator move Scenery --top --instance ~/fnv       # the separator with its whole group
nvmod mods rename "Pretty Rocks" "Stones" --instance ~/fnv
nvmod mods clone Stones --name "Stones copy" [--hardlink] --instance ~/fnv
nvmod mods hide Stones meshes/rock01.nif --instance ~/fnv      # unhide undoes it
nvmod mods note Stones "from the old list" --instance ~/fnv
nvmod mods remove "Stones copy" [--force] --instance ~/fnv
nvmod mods unlisted --instance ~/fnv                           # folders the Profile does not list
nvmod mods adopt "Stray Folder" [--enabled] [--top] --instance ~/fnv
```

`list` prints one line per entry: the position, `+` enabled, `-` disabled or `*` for others, the name, and
`(separator)` or `(folder missing)` where it applies.

## What happens

- `enable` and `disable` take several Mods and change only `modlist.txt`. Plugins that no enabled Mod provides any
  more are named in the report. The Profile is staged again when it was staged before.
- `reorder` moves one entry; `--position <n>` counts before the move.
- A separator is a folder `<label>_separator` with a `meta.ini` and no files, shown as `<label>_separator`. It closes a
  group: the entries above it, back to the previous separator, belong to it. `separator move` takes the group along
  as one step and keeps its inner order, enabled states, header and line ends. `--all-profiles` makes `rename`, `remove`
  and `move` apply to every other Profile that has the separator.
- `remove` moves the folder to `.nvmod/trash`. It is refused when active Plugins of other Mods need a Plugin of
  the Mod, unless `--force`. `rename`, `clone` and `create` refuse a name that exists, and a name that ends in
  `_separator`. `hide` renames a file of the Mod to `<name>.mohidden` (`meta.ini` cannot be hidden).
- `category set <mod> <id>...` is refused when an id is not in the Instance's `categories.dat`.
- `adopt` lists an installed folder that `modlist.txt` lacks, disabled and at the bottom unless `--enabled` or a place
  is given; nothing else changes.
- A change that writes is refused (exit 2) while the game or Mod Organizer 2 runs, and also when the system cannot say
  whether they do (no process list it can read); `--dry-run` is allowed then.
- A usage error exits 5; an unknown Mod or a refused change exits 2.

## Limits and known faults

- The commands work on one Profile at a time (`--profile`, else the only one there is); only separators have
  `--all-profiles`.
- Priority is by Mod. Choosing one mod's files for one kind of thing in the world, whatever the priority, is
  [Asset groups and picks](asset-groups-and-picks.md), partly built.
- A removed Mod comes back with `nvmod rollback` only within the retention of [Undo and trash](undo-and-trash.md).

## Where it lives

- Crates: [`nvmod-install`](../../crates/nvmod-install/) (`lifecycle.rs`, `mods.rs`), `nvmod-api`, the commands in
  [`nvmod-cli`](../../crates/nvmod-cli/src/mods.rs) (`mods_life.rs`). Component: [nvmod](../components/nvmod.md).
- Tests: `crates/nvmod-cli/tests/mods.rs`, `mods_life.rs`, `mod_groups.rs`, `mods_disable_plugins.rs`.
- Related: [Installing a Mod](mod-install.md), [Conflicts view](mod-conflicts-view.md).
