# Asset groups and picks

Summary: choose parts of mods per Profile (partly built).

Choose parts of mods per Profile: the road textures of one mod, the rock textures of another.
Raul sorts every texture and mesh of every mod into one named asset group (roads, rocks,
architecture and so on). A pick says that, in this Profile, one mod wins one group. The
decision is [ADR 0054](../adr/0054-asset-groups-and-picks.md).

## State

**Built, with a command line and no window yet.** You can pick mods per group and look at the
groups with `raul picks`; staging, the conflict view (`raul mods conflicts`, `raul mods tree`)
and the launch plan digest follow the picks.

What works:

- The rule set (versioned data, with a loader that refuses what it does not know) and the
  default rule set Raul ships for textures and meshes; classification (every file in exactly
  one group, with the rule that decided); picks, with validation.
- The Profile stores the picks in `profile.json` (schema 2; a schema 1 file reads as no picks).
- `raul picks groups` reads the mod folders and archives of the Profile and shows, per group, what
  each mod offers: files, size, texture sizes and formats, where the mod stands among the
  picks and how many files it wins. It prints the warnings and the disagreements.
- The Staging tree, the conflict view and the virtual Data tree take their winners from one
  place, `nvdata-vfs`, so they agree. With no picks they are exactly what they were.
- An Instance may have a file with rules of your own, `asset-rules.toml`. They go in front of the
  shipped rules, and staging, the conflict view and the commands follow them.
- The launch plan carries the picks and its digest covers them.
- A mod list carries the picks as rules (a group and the id of a Mod of the list, never a
  file); a rule that names a Mod the list lacks is refused with a sentence.

**Not built yet:** no window offers the groups or the picks; nothing reads the use table from
plugins and meshes, so a texture in an odd folder lands in `other` instead of with the object
that uses it; LOD is not marked stale when a changed group feeds it; the engine does not take the
picks from the launch plan yet.

## How to use it

```text
raul picks groups [<group>]
raul picks list
raul picks set <group> <mod> [--fallback]
raul picks clear <group> [<mod>]
raul picks rules
```

Every command takes `--instance <name>` for an Instance other than the current one, `--profile
<name>` for a Profile other than the active one (`rules` has none), and `--json`. `set` and
`clear` show what they would change and ask `Go on? [y/N]`; `--yes` does not ask, and `--dry-run`
shows the plan and stops.

1. Run `raul picks groups`. Each group lists the mods that offer files in it, with the number of
   files, their size, and the sizes and formats of their textures.
2. Pick a mod for a group with `raul picks set roads <mod>`. The mod becomes the strongest of
   the group; a second pick is the stronger one, and `--fallback` makes it the weakest instead,
   used for the files the others do not have.
3. Run `raul profile stage` as usual. The files of the group come from the picked mod.
   `raul picks groups` shows the winners at once, without staging.
4. `raul picks clear roads` removes every pick of the group, `raul picks clear roads <mod>`
   one pick. Clearing nothing is not an error. The group `other` can be picked like any other.
   A pick is not in the journal: `raul instance undo` does not take it back, `clear` does.

Exit codes: 0 done, 1 when `rules` finds a mistake in your own rules, 2 refused (an unknown
group, a mod that is not an enabled mod of the Profile, or a `profile.json` this build cannot
read), 4 when the answer to the question was no, 5 usage.

The older commands `nvmod picks` and `nvmod groups` still exist and follow the same rules. They
take the folder of the Instance (`--instance <dir>`) and do not ask.

To share a Profile, export the mod list with `raul modlist export`: it carries each pick as a group
and the id of the mod in the list. Whoever rebuilds the list with `raul modlist install` or `fill`
downloads the mods with their own account and gets the same winners. No file of a mod is copied
into the list. A pick of a mod that the Profile no longer has stops the export; clear it first.

### Worked example on the synthetic `picks-demo`

`cargo xtask synth picks-demo --out <dir>` writes a made-up install and three mod archives:
`SynthCrisp` (large road, rock and wall textures), `SynthWeathered` (small road and rock
textures and a road mesh, one archive) and `SynthOdd` (a road texture, a rock mesh that names
`SynthCrisp`'s rock texture). Install them in that order, so `SynthCrisp` has the highest
priority. Then:

```text
$ raul picks groups
$ raul picks set roads SynthWeathered
$ raul profile stage
```

The roads of the Staging tree are `SynthWeathered`'s; its normal map does not exist, so that
file stays `SynthCrisp`'s (fall-through); the rocks and the wall are still `SynthCrisp`'s.
`raul picks set rocks SynthOdd` then makes `raul picks groups rocks` warn that the mesh of
`SynthOdd` names a texture `SynthCrisp` wins. The program test
`crates/nvdev-systest/tests/picks_program.rs` runs this with the older commands.

### One worked example

Three mods offer textures. Mod `weathered` has road and rock textures. Mod `crisp` has road
textures only. Mod `big` is the highest in the priority order and has road, rock and
architecture textures.

| Picks | Roads | Rocks | Architecture |
| --- | --- | --- | --- |
| none | `big` | `big` | `big` |
| roads: `crisp` | `crisp` | `big` | `big` |
| roads: `crisp`; rocks: `weathered` | `crisp` | `weathered` | `big` |

The third line is the look "roads of one mod, rocks of another, the rest by priority".

## What happens

- **Groups.** A file is in the group of the first rule that matches it. Path rules come first:
  a folder, a name pattern and a kind of file (texture or mesh). A normal map or a glow map
  follows the texture it belongs to, by a list of name suffixes in the rule set. Use rules
  come next: a file no path rule placed, or placed in `other`, takes the group of the kind of
  record or mesh that refers to it, so a texture in an odd folder lands with the object that
  uses it. A file no rule matches is in `other`.
- **Disagreement.** When a path rule says one group and a use rule another, Raul keeps one
  and lists the file as a disagreement. The rule set says, per group, which side wins; by
  default the path does.
- **Winners.** A picked mod wins the files of its group, whatever its priority. Of two picked
  mods the one picked first wins.
- **Fall-through.** A file the picked mod does not have goes to the next pick for the group,
  and when no pick has it, to the normal priority order. A group without a pick follows the
  normal priority order.
- **Loose and archive.** `raul picks groups` applies a pick to a mod's files wherever they are, but
  staging can only choose between loose files ([Limits and known faults](#limits-and-known-faults)).
  Between files of the same pick rank, any loose file beats any archive. Of two archives the one that is loaded
  first wins; this is not verified in the game. The Load order of their plugins decides that, not
  the mod list. `raul picks groups` names an archive that the game does not load, and its files win
  nothing.
- **Not picked.** Files that are not textures or meshes are never affected by a pick.
- **The warning.** When a mesh won through a pick refers to a texture that another mod wins,
  Raul warns: the mesh may not fit that texture. The warning says whether the mesh's own mod
  has a copy of the texture. Two more warnings: a pick that selects nothing (the mod has no
  file in the group), and a pick that wins nothing (earlier picks cover every file). A mesh that
  names a texture which only the game has gives no warning. Raul reads the loose meshes for this,
  not the ones inside an archive.
- **Rules that cannot be read.** When `asset-rules.toml` has a mistake, Raul uses none of it. The
  shipped rules stay in use, and `raul picks rules`, `groups` and `list` and `raul profile
  stage` say what is wrong; `raul mods conflicts` says it only with `--json`.

### How to correct a rule

A file in the wrong group is a wrong rule, not a wrong pick. Put your own rules in the file
`asset-rules.toml` in the folder of the Instance, next to `nvmod-instance.json`. They are read
first, so they win over the shipped ones. They hold for every Profile of the Instance.

```toml
schema_version = 1
id = "my-rules"
rule_set_version = 1
title = "My rules"

# Everything in this folder is a road.
[[rule]]
group = "roads"
folder = "textures/made-up/tarmac"

# A group of your own, for textures with "sign" in their name.
[[group]]
id = "signs"
title = "Signs"

[[rule]]
group = "signs"
name = "*sign*"
file_kind = "texture"
```

- The four lines at the top are required.
- A `[[rule]]` names a group and at least one of `folder` (that folder and everything below it),
  `name` (a pattern for the name of the file, without its folder) and `file_kind` (`texture` or
  `mesh`). With more than one of them, all must fit. The first rule that fits decides.
- You may name the shipped groups. A `[[group]]` with the id of a shipped group changes its title
  and its `on_disagreement`: `"use"` where the use rules know better than the folders.
- The [shipped rules](../../crates/nvmod-assets/rules/default.toml) show every kind of rule.

After a change run `raul picks rules` to check the file, and `raul picks groups` to see where the
files are now. The next start builds the Staging tree again. When you *delete* the file, run
`raul profile stage` yourself: Raul does not notice that at the start.

Rules hold folders, name patterns and kinds of record, never names taken from a game file.

## Limits and known faults

- **A pick does not reach into an archive.** Staging chooses between loose files. When the picked
  mod has a file only inside its archive (`.bsa`), `raul picks groups` names it as the winner, but the
  game still reads a loose file of another mod, or the archive it loads first. The game's own
  archives load before those of a mod, so they win over them. To make such a pick work, unpack
  the files from the archive into the mod as loose files and keep archive invalidation on. See
  [When the archive of a Mod loses](mod-conflicts-view.md#when-the-archive-of-a-mod-loses).
- Textures and meshes only. Sounds, interface files, animations and record-level picks are
  later and each needs its own decision.
- The shipped rule set knows the conventional first-level folders of the data folder and a few
  generic words. Folders outside the convention fall to `other` unless a use rule places them.
  The folder names are to be confirmed by the owner against public documentation.
- A pick can split a mod's intent; the warning is all Raul does about it.
- No fixed limit on mods, picks or files.

## Where it lives

- Component pages: [nvmod](../components/nvmod.md), [nvdata](../components/nvdata.md).
- Crates: [`nvmod-assets`](../../crates/nvmod-assets/README.md) (the rules),
  [`nvmod-instance`](../../crates/nvmod-instance/README.md) (reads and writes the picks and your
  rules), `nvmod-api` (`picks.rs`, the jobs), [`raul-jobs`](../../crates/raul-jobs/src/picks.rs)
  (the `raul` commands), [`nvmod-conflicts`](../../crates/nvmod-conflicts/README.md) (reads the files of the mods),
  [`nvdata-vfs`](../../crates/nvdata-vfs/README.md) (the override ranks).
- Decision: [ADR 0054](../adr/0054-asset-groups-and-picks.md); related
  [ADR 0049](../adr/0049-no-fixed-limit-on-plugins-and-mods.md).
- Tests: unit tests in the crate, `tests/properties.rs` and `tests/agree_with_vfs.rs`,
  catalogue group `staging.asset_groups` in [`catalogue/nvmod`](../../catalogue/nvmod/).
