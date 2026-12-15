# Old toolbox features: keep, change or drop

This is the first cut of the acceptance list for the rebuild (phase 7, step 1). It was read on
2026-12-13 from the old repositories: READMEs, CLI modules, GUI page modules and decision
records. It works at the level of feature groups. The item-level list goes into the tally
catalogues when tally moves in; this page decides what each group becomes.

**Keep** means the rebuild must do it. **Change** means it stays with a different shape, and the
column says which. **Drop** means it is not rebuilt.

## Raul: commands and pages

| Feature group | Where it is today | Verdict | Reason or new shape |
| --- | --- | --- | --- |
| Setup pipeline: init, profile, stage, sort, verify; dry run; rollback; resume journal | `raul-core` setup, `raul setup`, Setup page | Change | Kept in full for engines that need placed files. For our engine the stage step is skipped: the plan mounts mod folders (section 8.6). |
| Instances and Profiles in the MO2 style | nvmod, Mods page | Keep | |
| MO2 import | `nvmod-import` | Keep | Becomes `nvmod-mo2` |
| Mod install with FOMOD, downloads, Nexus by link, collections | `nvmod-modinstall`, `nvmod-downloads`, `raul nexus`, Mods install page | Keep | |
| Nexus API key in the OS keyring | `raul nexus`, old ADR-0024 | Keep | Same store as the session tokens of section 6 |
| Mod lists as TOML files of references; export; watch; the bundled Beautiful list | `raul-modlist`, `raul modlist …` | Keep | Lists hold references only (rule 9) |
| Conflict view | `nvmod-conflicts` | Change | Winners come from `nvdata-vfs` and `nvdata-resolve`, so the view and the engine cannot disagree |
| Load order page and sorting | `loot-rs`, Load order page, `raul sort` | Keep | |
| LOD generation and its settings; one generated LOD mod per profile | lodwright, LOD pages, `raul lod` | Keep | |
| Tale of Two Wastelands build | ttwright, TTW page, `raul ttw` | Keep | |
| Doctor checks | `nvmod-doctor` | Keep | |
| Saves and backups | `nvmod-saves`, `nvmod-backup` | Keep | |
| Engine channels: Stable and Rolling; Versions page; self-update of Raul and its packages as one unit | `raul update`, Versions page, old ADR-0011 and 0020 | Change | Channels apply to our engine and to nv-rs releases through `raul engine`. One updater. |
| Benchmarks, scene runs, stability test, location pictures with zoom | `raul-bench`, `raul scene`, `raul bench` | Change | Moves to the lab for developers. Players keep a benchmark and a stability test. Pictures rendered from game data stay on the player's machine and are never uploaded (rule 1). |
| Support bundle | `raul support-bundle` | Keep | Redaction rules of the lab apply |
| Game detection, including Proton prefixes as a place to find files | `raul detect` | Keep | Becomes `raul game find` (`nvplay-install`) |
| Disk space check | `raul space` | Keep | Part of `raul doctor` |
| Add-ons | `raul addons` | Keep | Reviewed item by item in phase 7 |
| Home, Settings pages; readable-first theme | GUI | Keep | Toolkit stays egui (old ADR-0012) |
| Launch through a compatibility layer: `--via-proton`, `--proton`, the Proton field of the launch plan | `raul play`, `nvmod-run`, UI service | **Drop** | Decision 10: no player path through Proton, Wine or CrossOver. The old repository already forbade it for Raul (old ADR-0006); the leftover flags go. |
| Launch with a program of the player's own (`--viewer`) | `raul play` | Change | Becomes the engine adapters of section 8.3; no free-form program |
| Components as git submodules with a pin file; packages on a container registry | old ADR-0008, 0017, 0018 | **Drop** | One monorepo, no submodules (decision 3) |
| Two workspaces for one `raul` binary | old ADR-0004 | **Drop** | The GUI joins the root workspace ([ADR 0010](../adr/0010-the-gui-joins-the-root-workspace.md)) |
| Progress pictures and status pages committed by a bot | site, catalogue | **Drop** | Rendered in CI and deployed to Pages (decision 28) |
| Screenshots of the game in documentation | `docs/images`, `docs/design/screenshots` | **Drop** | Rule 1. Images of Raul's own windows without game content may return through the allow-list in `guard.toml`. |

## The compatibility layer, per engine adapter

| Adapter | Windows | macOS and Linux |
| --- | --- | --- |
| `raul-engine-platinum` (our engine) | Native | Native |
| `raul-engine-nvrs` (nv-rs releases) | Native | Native where nv-rs ships a native build; otherwise not offered |
| `raul-engine-original` (the original game) | Supported | **Not offered.** No Wine or Proton path, not even an unsupported one. |

Raul contains no code that starts a program through a compatibility layer. A Proton prefix is
still read to find the player's game files, and nothing else.

Developers who observe the original game on a machine that is not class A follow
[ADR 0040](../adr/0040-oracle-classes-for-original-game-capture.md). That is lab tooling, not a
Raul feature.

## Not verified

- The plan speaks of 19 GUI pages. The page modules found are ten: home, load order, LOD, LOD
  settings, mods, mod install, settings, setup, TTW, versions. The other nine may be views
  inside those modules or pages of the design demo. Count them in phase 7 from the running
  application.
- The add-ons were not read one by one.
- Feature lists of loot-rs, lodwright-rs and ttwright-rs were not read at item level. All of
  their functions are kept by decisions 6 and 12.
