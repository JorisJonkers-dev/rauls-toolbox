# The conflicts view and the virtual Data tree

Summary: see which Mod wins each contested file of a Profile, and which Mod provides each path of the Data folder.

`raul mods conflicts` says, for a Profile, which paths more than one Mod provides and who wins each, and for every Mod
whether it overwrites others, is overwritten, is mixed or is redundant. `raul mods tree` prints the virtual Data folder: each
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

When an archive wins only because of the `.override` file beside it, its line says so:

```
  textures/roadkit/stone.dds: Better Roads (Better Roads.bsa) wins through its .override file over Tall Walls (Tall Walls.bsa)
```

In the window, open a Mod on the page Installed. Its detail says what it shares, one line for each other Mod or archive. The loose
files come first, and the archives as soon as they are read:

```
2 files also in Better Doors (Better Doors.bsa). Paper Maps wins through its .override file.
1 file also in Soft Weather (loose files). Soft Weather wins.
```

## What happens

- The layers, from the highest priority: Overwrite, the enabled Mods in `modlist.txt` order (the first line wins; `nvdata-vfs` decides), and
  the base copy's `Data` folder. Paths are compared without regard to case.
- A Mod's `.mohidden` files and its `meta.ini` provide nothing. The base copy appears in the tree but not in the
  conflicts: a Mod that replaces a base file is not a conflict.
- `--archives` adds the archives of Mods and Overwrite: which archives the game loads (`SArchiveList` of the INI, in that
  order, and the archive named like each active Plugin), where a loose file collides with an archive, and where two
  archives collide. The archive that loads first wins, unless one has an `.override` file beside it (`nvdata-vfs`
  decides, for this view and for the engine of this project); a loose file wins over archives when
  `bInvalidateOlderFiles` is on. These rules come from public documentation, not from observation, and the report says
  so. The base copy's own archives are neither checked nor compared. An archive whose directory is damaged (a table or
  the data of a file runs past the end of the file, a folder block is not where its record says, a file has no name)
  is reported as unreadable and none of its files is listed: an archive is never listed in part.
- With `--only`, the archives of that Mod are shown and no others.
- A line `note:` says what the answer leaves out: a Mod that cannot be read, or the file with your own asset rules
  (`asset-rules.toml` in the folder of the Instance) when it cannot be read. Then only the rules that Raul ships count.
- A Profile that cannot be read, or an `--only` that the Profile does not list, is refused (exit 2). `--json` prints the
  same data for scripts.

### When the archive of a Mod loses

Of two archives that hold the same file, the one the game loads first wins. This rule is **not verified in the game**:
one public page states it (`[documented: geckwiki.com "BSA Files"]`) and two others disagree. The archives in
`SArchiveList` load first, in the order of the list. Then come the archives of the Plugins, in Load order. The place of a
Mod in the Mod list does not matter for its archives.

The game's own archives are in that list, so they win over the archive of a Mod that has no `.override` file. Such a Mod,
when it ships only an archive to replace a file of the game, then changes nothing. This view does not show that, because
it does not compare the game's archives. What you can do:

- Unpack the file from the Mod's archive and put it in the Mod as a loose file. Keep archive invalidation on
  (`bInvalidateOlderFiles=1`): a loose file then wins over every archive. This is the way that works against the
  game's own archives.
- Put an `.override` file beside the archive, as the next part says.
- Against the archive of another Mod, move the Plugin of the Mod that should win up, so that it loads first.

### The `.override` file of a pack

Many large packs have an empty file beside each archive, with the name of the archive and `.override` in place of `.bsa`:
`My Mod - Main.override` for `My Mod - Main.bsa`. It turns the order round:

- An archive with that file wins over every archive without one, whichever loads first
  `[documented: geckwiki.com "BSA Files"]`. Among several with the file the one that loads **last** wins
  `[documented: geckwiki.com "Packing Assets in BSA Tutorial"]`.
- A loose file still wins over all of them, while archive invalidation is on.
- A few models are left out: the atmosphere and the clouds of the sky, the shaking camera and the swaying of weapons.
  For these the usual order counts `[documented: geckwiki.com "BSA Files"]`.
- The capitals in its name do not matter, and what is in it does not either `[hypothesis]`. It counts from any Mod, from
  Overwrite and from the base copy, because a launch puts them all in one `Data` folder.

That the file also wins over the archives of the game itself is a `[hypothesis]` too. For both, the request
[archive-override-file](../../specs/observations/archive-override-file.md) asks the game.

**The original game needs a plugin for it.** By itself it does not read the file: in New Vegas the script extender plugin
JIP LN does, in Fallout 3 the plugin Command Extender `[documented: geckwiki.com "BSA Files"]`. The engine of this project
reads the file without any plugin. This view counts the file in every case. When the Instance starts the original game and
JIP LN is not in the Profile, the last lines name the archives that would lose there, and how many files each. For Fallout
3 Raul cannot tell whether Command Extender is there, and says so. In the window such a Mod has the mark "Needs a plugin", with the
reason in its detail.

## Limits and known faults

- Archive rules are unverified. When `bInvalidateOlderFiles` is off, the engine compares file times; that is not
  modelled and the report says so.
- Only file level. No record-level conflict view exists yet.
- Priority changes are made with [the Mod list commands](mod-list-and-priority.md); a pick of an asset group
  ([Asset groups and picks](asset-groups-and-picks.md)) is not yet part of this view.

## Where it lives

- Crate: [`nvmod-conflicts`](../../crates/nvmod-conflicts/); the commands in
  [`raul-jobs`](../../crates/raul-jobs/src/mods/conflicts.rs). Component: [nvmod](../components/nvmod.md).
- Tests: unit tests in the crate, `crates/nvmod-api/tests/conflicts.rs` and `mods/tests.rs` of `raul-jobs`.
