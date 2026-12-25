# The conflicts view and the virtual Data tree

Summary: see which Mod wins each contested file of a Profile, and which Mod provides each path of the Data folder.

`nvmod conflicts` says, for a Profile, which paths more than one Mod provides and who wins each, and for every Mod
whether it overwrites others, is overwritten, is mixed or is redundant. `nvmod tree` prints the virtual Data folder: each
path with the layer that provides it. Both only read; they write nothing.

## State

Built for files. Records (what the plugins change) are not compared yet; the view is by file. The archive axes
(`--archives`) are built on rules that nobody has checked in the game: the report marks them `unverified`. The winners, and
the order of the Mods that lose, come from `nvdata-vfs`, the single source of file precedence, so the view, the Staging
tree and the engine cannot disagree.

## How to use it

```sh
raul mods conflicts                                      # the active Profile of the current Instance
raul mods conflicts --only "Better Roads" --archives     # only what involves that Mod, with the archives
raul mods tree --under meshes/roads                      # each path of a folder with its provider
```

`raul mods conflicts --archives` answers like this. Under the loose files it says which archives the game loads and why, and
which files in them another source has too:

```
1 loose file(s) of the Profile `Default` come from more than one source; the first one named wins
Better Roads: 3 file(s), wins 1, loses 0
Tall Walls: 3 file(s), wins 0, loses 1
  meshes/roadkit/shared.nif: Better Roads over Tall Walls
2 archive(s) are loaded, and 1 file(s) in them come from more than one source (from public documentation, ...)
  Better Roads.bsa of Better Roads: 12 file(s), loaded by plugin Better Roads.esp
  Tall Walls.bsa of Tall Walls: 7 file(s), loaded by plugin Tall Walls.esp
  textures/roadkit/stone.dds: Tall Walls (Tall Walls.bsa) over Better Roads (Better Roads.bsa)
```

The older commands do the same for the folder of an Instance:

```sh
nvmod conflicts --instance ~/fnv --profile Default
nvmod conflicts --instance ~/fnv --mod "Better Roads"        # only what involves that Mod
nvmod conflicts --instance ~/fnv --archives --json           # add the archive axes
nvmod tree --instance ~/fnv --path meshes/roads              # a prefix; each path with its provider
```

Example output for two Mods that both provide `meshes/roadkit/shared.nif`:

```
nvmod conflicts: profile `Default`: 1 contested path(s)
  Better Roads: overwrites others (1 won, 0 lost of 3 file(s))
  Tall Walls: overwritten by others (0 won, 1 lost of 3 file(s))
  meshes/roadkit/shared.nif: Better Roads beats Tall Walls
```

## What happens

- The layers, from the highest priority: Overwrite, the enabled Mods in `modlist.txt` order (the first line wins; `nvdata-vfs` decides), and
  the base copy's `Data` folder. Paths are compared without regard to case.
- A Mod's `.mohidden` files and its `meta.ini` provide nothing. The base copy appears in the tree but not in the
  conflicts: a Mod that replaces a base file is not a conflict.
- `--archives` adds the archives of Mods and Overwrite: which archives the game loads (`SArchiveList` of the INI, in that
  order, and the archive named like each active Plugin), where a loose file collides with an archive, and where two
  archives collide. The archive that loads first wins (`nvdata-vfs` decides); a loose file wins over archives when
  `bInvalidateOlderFiles` is on. These rules come from public documentation, not from observation, and the report says
  so. The base copy's own archives are neither checked nor compared. An archive whose directory is damaged (a table or
  the data of a file runs past the end of the file, a folder block is not where its record says, a file has no name)
  is reported as unreadable and none of its files is listed: an archive is never listed in part.
- With `--only`, the archives of that Mod are shown and no others.
- A line `note:` says what the answer leaves out: a Mod that cannot be read, or the file with your own asset rules
  (`asset-rules.toml` in the folder of the Instance) when it cannot be read. Then only the rules that Raul ships count.
- A Profile that cannot be read, or a `--mod` that the Profile does not list, is refused (exit 2). `--json` prints the
  same data for scripts.

### When the archive of a Mod loses

Of two archives that hold the same file, the one the game loads first wins. This rule is **not verified in the game**:
one public page states it (`[documented: geckwiki.com "BSA Files"]`) and two others disagree. The archives in `SArchiveList` load first, in the order of the
list. Then come the archives of the Plugins, in Load order. The place of a Mod in the Mod list does not matter for its
archives.

The game's own archives are in that list, so they win over the archive of a Mod. A Mod that ships only an archive, to
replace a file of the game, then changes nothing. This view does not show that, because it does not compare the game's
archives. What you can do:

- Unpack the file from the Mod's archive and put it in the Mod as a loose file. Keep archive invalidation on
  (`bInvalidateOlderFiles=1`): a loose file then wins over every archive. This is the way that works against the
  game's own archives.
- Against the archive of another Mod, move the Plugin of the Mod that should win up, so that it loads first.
- If you use the script extender plugin JIP LN, an empty file next to the archive can let it win. The file has the name of
  the archive with `.override` in place of `.bsa`: `My Mod - Main.override` for `My Mod - Main.bsa`. The game itself does
  not read that file, and this view does not take it into account.

## Limits and known faults

- Archive rules are unverified. When `bInvalidateOlderFiles` is off, the engine compares file times; that is not
  modelled and the report says so.
- Only file level. No record-level conflict view exists yet.
- Priority changes are made with [the Mod list commands](mod-list-and-priority.md); a pick of an asset group
  ([Asset groups and picks](asset-groups-and-picks.md)) is not yet part of this view.

## Where it lives

- Crate: [`nvmod-conflicts`](../../crates/nvmod-conflicts/); the commands in
  [`nvmod-cli`](../../crates/nvmod-cli/src/conflicts.rs). Component: [nvmod](../components/nvmod.md).
- Tests: unit tests in the crate and `crates/nvmod-cli/tests/conflicts.rs`.
