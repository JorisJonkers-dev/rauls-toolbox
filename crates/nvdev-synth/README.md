# nvdev-synth

Synthetic test worlds: a fake New Vegas-like or Fallout 3-like install (executable with the supported
version resource, INI files, a base master, add-on masters, mod plugins, archives, loose files), made by
code from a size class and a seed. Every byte is produced here; nothing comes from a game file, a mod or
another project's installer.

| Module | Holds |
| --- | --- |
| `spec` | `Game`, `Size` (tiny, small, medium, large), `Spec` |
| `model` | The plain-data description of a world (plugins, worlds, cells, references, assets) |
| `builder` | `build(spec)`: the model, deterministic per seed |
| `render`, `assets`, `write` | Model to bytes, and to a folder (the one place that writes files) |
| `noise` | Seeded terrain heights |
| `ttw` | An installer package for `ttwright` with every operation kind, and damaged variants |
| `mods` | Mod archives for `nvmod`: plain, wrapped, wizard, conflicting, with masters, empty, hostile |
| `loot` | Plugin sets and masterlists for the sorter: chains, cycles, groups, rules, 300 to 5,000 plugins |
| `preset` | Named presets for `cargo xtask synth`, and the store marker files of `write` |

Role `testkit`: a `[dev-dependencies]` entry only. It is a crate of its own because a whole world joins
families (plugins from `lodwright-testkit`, archives and executables from `nvdata-testkit`, meshes and
textures from the `nvdata-nif` and `nvdata-dds` writers), and no testkit may depend on another family's
testkit. Generated files go to temporary folders, or to the ignored `.synth/` folder by `cargo xtask synth`; see "Synthetic worlds" in `docs/testing.md`.
