# nvmod-assets

Asset groups and picks ([ADR 0054](../../docs/adr/0054-asset-groups-and-picks.md), feature page
[asset-groups-and-picks](../../docs/features/asset-groups-and-picks.md)): the rules, with no input and output.

Role: domain. The rules it shares with the file precedence (the folded path, the strength of an archive, the
override rank) come from [`nvdata-precedence`](../nvdata-precedence/README.md). What it works on is read elsewhere:
`nvmod_instance::picks` reads and writes the picks of a Profile and reads the rules of an Instance,
`nvmod_conflicts::groups` reads the files, textures and meshes of the mods.

## What it holds

| Module | Holds |
| --- | --- |
| `ruleset` | `RuleSet`: versioned data (`schema_version`, `rule_set_version`), a validating loader, ordered path rules (folder prefix, name pattern, kind of file), variant rules (suffixes of normal and glow maps follow the base texture), use rules, `layered` for a player's corrections and `over`, which reads a player's file on top of a set. `RuleSet::shipped()` reads `rules/default.toml`. |
| `classify` | `classify(files, rule_set, uses)`: every file in exactly one group, with the deciding rule (`Decision`); `UseTable` is the input "path to kinds of record or mesh that refer to it"; disagreements between path and use rules are reported. |
| `picks` | `Picks` (ordered, validated, serde with `schema_version`), `PickRule` (group and mod identity, for a mod list), `PickRanks` (the picks as `nvdata-vfs` override ranks). |
| `resolve` | `resolve(sources, picks, classification, mesh_textures)`: winners, order of copies, reason (`Reason`) and `Warning`s. |
| `preview` | `preview(offerings, classification)`: file count, bytes and texture dimension and format histograms per group and mod, from facts handed in. |

## Rules of the default rule set

Written only from the public structure of the data folder: the top-level `textures` and
`meshes` folders, their conventional first-level folders and generic words in names. No name of
a game or mod file. See the header of `rules/default.toml`: of its 40 folder names, 17 are named
by a public page and the other 23 are a convention of this project; no page contradicts a name
([#23](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/23)).

## Tests

Unit tests in every module; `tests/properties.rs` (classification is total, deterministic and
order independent; no picks is plain priority; a pick never selects a file its mod lacks;
removing a pick restores plain winners; fall-through); `tests/agree_with_vfs.rs` (resolver and
`nvdata-vfs` with `PickRanks` name the same winners and order); fuzz targets `rule_set_parse` and
`picks_parse` in `fuzz/nvmod`. Catalogue group `staging.asset_groups`.

## Wired

The wiring slice is built: the Profile stores picks (`profile.json`, schema 2), staging
(`nvmod-deploy`), the conflict view and the tree (`nvmod-conflicts`) take their winners from
`PickOrder` (as ranks of `nvdata-vfs`), the launch plan digest covers picks (`nvplay-contract`), `raul picks` and
`raul picks groups` run as jobs of `nvmod-api`, and a mod list carries picks (`raul-modlist`). `edit.rs` holds the two edits of the picks,
`order.rs` the picks as the override ranks every site gives `nvdata-vfs` (it orders nothing itself), `report.rs` the groups view data.

## Follow-up

1. The use table from records (`nvdata-records`): until it exists, a file in an odd folder is in
   `other`.
2. LOD marked stale when a changed group feeds it.
3. Interface: a groups view and pick editing in the window; `raul` takes the commands over
   (ADR 0056).
4. The engine reads the picks from the launch plan.
5. Apply the picks of a mod list when `raul` installs it (the list carries them, and
   `raul_modlist::picks::import_picks` reads them).
