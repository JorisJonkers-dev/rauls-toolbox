# Generating LOD

Summary: build the distant view (terrain, water, objects, trees) for a Profile with `raul-legacy lod` or `lodwright`.

lodwright reads a Load order and the files of a Data folder and writes LOD: terrain blocks with water, terrain
textures, the world settings file, object blocks with atlases, tree LOD and a manifest. `raul-legacy lod generate` does this for
a Profile and keeps the output as the Mod `Generated LOD (<Profile>)`.

## State

The `raul` commands on this page are in `raul-legacy`, the old Toolbox command line, until it and `raul` merge.

Built. `lodwright plan`, `generate`, `schema`, `defaults` and the Raul commands `lod plan`, `generate`, `mods`, `estimate`,
`masters` and `settings` exist. Loading the generated blocks in the game has not been checked by a test; that is
marked "owner only" in [the gap list](../components/lodwright/gap-list.md).

## How to use it

```sh
raul-legacy lod settings show --instance ~/raul/inst --profile Default
raul-legacy lod settings set output.trees false --instance ~/raul/inst --profile Default
raul-legacy lod plan --instance ~/raul/inst --profile Default       # the request that would be sent; nothing runs
raul-legacy lod estimate --instance ~/raul/inst --profile Default   # expected size and time (terrain only)
raul-legacy lod generate --instance ~/raul/inst --profile Default --world MadeUpWorld
lodwright plan --data ~/data-folder --load-order plugins.txt          # on its own: blocks per level, counts
lodwright generate --data ~/data-folder --load-order plugins.txt --out ~/lod-out
```

## What happens

- `lod plan` builds the request from the Profile's active plugins, its Staging tree and `raul-lod.toml` in the Profile's
  folder, checks it against the published schema and prints it. `lod mods` lists the generated LOD Mods the Profile has.
- `lod generate` builds in a folder next to the output and replaces the output only when it is complete. The Mod it
  replaces gives the new one its place and its enabled state; a new Mod goes on top, enabled. If the new Mod cannot be added,
  the old one is put back. A run that stops early leaves the Mod as it was.
- An output folder inside a git working tree is refused unless `--allow-in-repo` (this run) or the Profile's
  `allow_in_repo` setting allows it. `--timeout-secs` (default two hours, at most a week) is checked between terrain blocks,
  worlds and steps. `--dry-run` writes nothing.
- A second run with the same request and plugins does nothing; when only some inputs changed, terrain blocks whose inputs
  did not change are kept.
- `lod settings set` checks a value first; a refused value changes nothing. `reset` removes every generation setting
  (`allow_in_repo` stays) and keeps the old file as `raul-lod.toml.previous`; `undo` puts it back, one level.
- `--json` prints `raul-events` lines. Exit codes follow `raul-legacy ttw`: 0 success, 2 refused or unsupported,
  4 failed or cancelled. `lodwright` exits 0 ok, 1 failed, 2 usage, 3 unsupported; with no data, plugins and `--out`
  (or request) it answers `unsupported` (exit 3) and writes nothing.
- `lodwright generate --events FILE` writes one JSON line per finished terrain, object and tree block.

### Packed LOD, and when you may still see the original distant land

Raul packs the LOD it generates into one archive, `Lodwright LOD.bsa`, with a small Plugin that makes the game open it
and an empty file `Lodwright LOD.override`. (`lodwright` on its own writes loose files unless the request asks for an
archive.)

The game opens its own archives before this one, and some of them hold files with the same names. Of two archives with the
same file the game uses the one it opened first. Public documentation says so (`[documented: geckwiki.com "BSA Files"]`); **nobody has verified it in the game yet**.
So on the original game you may still see the original distant land, in all places or only in some.

Two things help. You need only one of them:

- **Install JIP LN**, a plugin for the script extender. It reads the `.override` file and lets the new archive win. You do
  not have to generate the LOD again.
- **Turn packing off** and generate the LOD again. The files are then loose files in the Mod, and a loose file wins over
  every archive while archive invalidation is on:
  `raul-legacy lod settings set output.pack false --instance ~/raul/inst --profile Default`.

`raul doctor` warns with `archive.packed-lod-loses` when the packed LOD and an archive that loads before it hold the same
files and JIP LN is not in the Profile. Raul does not change anything by itself.

## Limits and known faults

- `lod estimate` covers terrain only; objects and trees are not in lodwright's plan.
- The gap list names the open items: in-game load check, hiding unseen faces, per-block quality tuning,
  a memory cap option and streaming of large plugins.

## Where it lives

- Component pages: [lodwright](../components/lodwright.md), [raul](../components/raul.md); documents in
  [`docs/components/lodwright/`](../components/lodwright/README.md). See also [lod-inspection.md](lod-inspection.md).
- Crates: [`lodwright-cli`](../../crates/lodwright-cli/), [`lodwright-api`](../../crates/lodwright-api/),
  [`lodwright-gen`](../../crates/lodwright-gen/), [`lodwright-core`](../../crates/lodwright-core/),
  [`raul-drivers`](../../crates/raul-drivers/src/lod.rs), [`raul-cli-legacy`](../../crates/raul-cli-legacy/src/lod.rs).
- Tests: `crates/raul-cli-legacy/tests/lod.rs`, `lod_generate.rs`, `lod_settings.rs`, `lod_stop.rs`; the tests of the
  `lodwright-*` crates; catalogue [`catalogue/lodwright/`](../../catalogue/lodwright/).
