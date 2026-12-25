# The Mod list and its priority

Summary: list the Mods of a Profile, turn them on and off, move them, group them with separators, and manage their folders.

The Mods of a Profile are the lines of its `modlist.txt`. Their order is their priority: position 1 is the highest and
wins a file conflict. `raul mods` lists them, enables, disables and moves them, and also creates, renames, clones,
removes, hides files of and annotates them, and keeps separators that group them. `raul plugins` does the same for the
plugins of the Profile and their Load order. Every change is journaled, so `raul instance undo` takes it back.

## State

Built. `raul mods` has every command of `nvmod mods`. The
`mods` commands do not change the Load order: sort it afterwards ([Load order sorting](load-order-sorting.md)), or
change it by hand with `raul plugins`.

## How to use it

```sh
raul mods list                                      # with version, categories and note; --category <id> keeps one category
raul mods disable "Pretty Rocks" "Old Roads"        # raul mods enable works the same
raul mods reorder "Pretty Rocks" --after "Better Roads"    # --top --bottom --before --position <n>
raul mods conflicts                                 # the files that several Mods have, and who wins; --only <mod>
raul mods tree --under textures                     # the files the game will see, and where each comes from
raul mods tree --without "Better Roads"             # what another Mod gives without this one, and what is gone
raul mods separator add Scenery --after "Pretty Rocks"
raul mods separator move Scenery --top              # the separator with its whole group
raul mods separator rename Scenery Looks            # --all-profiles: in every Profile that has it
raul mods separator remove Looks
raul mods create "My fixes"                         # an empty Mod, at the top unless a place is given
raul mods rename "Pretty Rocks" "Stones"
raul mods clone Stones --to "Stones copy"           # --hardlink
raul mods hide Stones textures/rock01.txt           # raul mods unhide undoes it
raul mods note Stones "from the old list"
raul mods category set Stones "Models and Textures" 5   # by name or number, the main one first; none clears them
raul mods remove "Stones copy"                      # --force
raul mods unlisted                                  # folders the Profile does not list
raul mods adopt "Stray Folder" --enabled --top
raul plugins list                                   # the Load order, * marks an active plugin
raul plugins disable Stones.esp                     # raul plugins enable, with --with-masters
raul plugins move Stones.esp --after Roads.esp      # --top --bottom --before
raul plugins lock Stones.esp 4                      # raul plugins unlock Stones.esp
```

Every command takes `--instance <name>` for an Instance other than the current one, `--profile <name>` for a Profile
other than the active one, and `--json`. A command that changes something shows what it would change and asks
`Go on? [y/N]`. `--yes` does not ask, and `--dry-run` shows the plan and stops. Where nobody can answer, as in a script,
the command refuses (exit 2) unless one of the two is given. An assistant that uses Raul's tool server gets the plans of
these commands and cannot apply them.

The older commands `nvmod mods` and `nvmod plugins` still exist and follow the same rules. They take the folder of the
Instance (`--instance <dir>`) and do not ask, and `nvmod mods category set` takes numbers only.

`list` prints one line per entry: the position (1 is the highest priority), `+` enabled, `-` disabled or `*` for others, the
name, `(separator)` or `(folder missing)` where it applies, and the categories in brackets, the main one first.

## What happens

- A `raul` command that changes something holds the lock of the Instance while it plans and while it applies. Its plan
  is a dry run of the same change. When something else changed the Mod list or the Load order between the plan and the
  yes, the command refuses with "the plan is out of date" and changes nothing; run it again.
- `--dry-run` takes no lock, so you can look at a change while the game runs. The change itself is refused then.
- `tree --without <mod>` lists each file that comes from another Mod or from the game when that enabled Mod is left out, and
  each file that is gone then. It changes nothing; with `--json` the whole tree that is left is in the answer too.
- A place is given once. `reorder`, `separator add` and `separator move` need one; `create` and `adopt` have a default.
  Two places, or none where one is needed, are refused (exit 2).
- `conflicts` lists each enabled Mod with the files it wins and loses, and each contested file with the Mod that wins
  it first. `tree` lists what `raul profile stage` would build, and builds nothing. More on both is in
  [Conflicts view](mod-conflicts-view.md).
- `plugins enable`, `disable`, `move`, `lock` and `unlock` write the two plugin lists of the Profile together. A plugin
  that is not in the Load order is refused. More on the Load order is in [Plugin order](plugin-order.md).
- `enable` and `disable` take several Mods and change only `modlist.txt`. Plugins that no enabled Mod provides any
  more are named in the report. The Profile is staged again when it was staged before.
- `reorder` moves one entry; `--position <n>` counts before the move.
- A separator is a folder `<label>_separator` with a `meta.ini` and no files, shown as `<label>_separator`. It closes a
  group: the entries above it, back to the previous separator, belong to it. `separator move` takes the group along
  as one step and keeps its inner order, enabled states, header and line ends. `--all-profiles` makes `rename`, `remove`
  and `move` apply to every other Profile that has the separator. When the `modlist.txt` of one of them cannot be read,
  the change is refused (exit 2), names the Profile and changes none.
- `remove` moves the folder to `.nvmod/trash`. It is refused when active Plugins of other Mods need a Plugin of
  the Mod, unless `--force`. `rename`, `clone` and `create` refuse a name that exists, and a name that ends in
  `_separator`. A clone whose name ends in `backup` is a backup and is not listed. `hide` renames a file of the Mod to `<name>.mohidden` (`meta.ini` cannot be hidden).
- `category set` replaces the categories of a Mod and changes nothing else of it. The categories that exist are those in the
  `categories.dat` of the Instance, the file that Mod Organizer 2 keeps them in. Another one is refused (exit 2) and the
  answer names those there are. Without that file no category can be set. A name that two categories have is refused too:
  give the number.
- A note or a category is refused (exit 2) when the `meta.ini` of the Mod is there and cannot be read: writing it again
  would lose what it holds.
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
- A removed Mod comes back with `raul instance undo` only within the retention of [Undo and trash](undo-and-trash.md).

## Where it lives

- Crates: [`nvmod-install`](../../crates/nvmod-install/) (`lifecycle.rs`, `mods.rs`), the rules as jobs in `nvmod-api`
  (`mods.rs`, `plugins.rs`), the `raul` commands in [`raul-jobs`](../../crates/raul-jobs/src/mods.rs) (`mods.rs`,
  `plugins.rs`), the older commands in [`nvmod-cli`](../../crates/nvmod-cli/src/mods.rs) (`mods_life.rs`). Components:
  [nvmod](../components/nvmod.md), [raul](../components/raul.md).
- Tests: the test modules of `crates/raul-jobs/src/mods.rs` and `plugins.rs`, one or more for each command, on an
  Instance made in code; `crates/nvmod-api/src/mods.rs`; `crates/nvmod-cli/tests/mods.rs`, `mods_life.rs`,
  `mod_groups.rs`, `mods_disable_plugins.rs`.
- Related: [Installing a Mod](mod-install.md), [Conflicts view](mod-conflicts-view.md).
