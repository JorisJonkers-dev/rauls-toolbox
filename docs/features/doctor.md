# The Doctor

Summary: check a base copy, an Instance or a Mod Organizer 2 folder for what is wrong, read only, and say it as findings with a severity and an id (`raul doctor`).

`raul doctor` looks at a base copy of the game, or at an Instance (its Staging tree, Load order, extender plugins and
Profile lists), and reports findings. It never writes and never runs anything. Each finding has a severity (`info`,
`warning` or `error`), an id such as `loadorder.missing-master`, and a sentence that says what to do.

## State

Built. `raul doctor` is a job of the registry, and is also the read-only tool `doctor` of `raul mcp`. Three targets exist: a base copy (`--base`), an Instance (`--instance`) and a folder of
Mod Organizer 2 (`--mo2`). The extender checks read a catalogue
of NVSE plugins (`raul inspect catalog` lists it). Several facts the checks rest on are not verified: see Limits.

## How to use it

```sh
raul doctor                                         # the current Instance and Profile of the settings
raul doctor --instance default --profile Main       # an Instance and a Profile, by name
raul doctor --base ~/fnv-base --json                # a base copy by itself, the report as JSON
raul doctor --fail-on warning                       # exit 1 on a warning as well
raul doctor --mo2 ~/mo2/fnv --game ~/games/fnv      # a Mod Organizer 2 folder, before you import it
raul doctor --masterlist masterlist.yaml            # also compare the Load order with what the sort would give
```

Example output:

```
raul doctor: base copy ~/fnv-base (Steam)
executable: FalloutNV.exe 1.4.0.525 (4GB/large address aware: yes)
findings: 1 error(s), 0 warning(s), 1 info
  [info] FalloutNV.exe: 4GB-patched (large address aware); nv-rs accepts it (base.exe-4gb-patched)
  [error] nvse_1_4.dll: xNVSE is an external DLL on the vanilla target and nvse_1_4.dll is not in the base copy (extender.missing)
```

For a copy of Fallout 3 the report names `Fallout3.exe`, the version 1.7.0.3 and the script extender FOSE in the same places. The
ids stay the same for both games, also `pe.not-nvse-plugin` and those that begin with `nvse.`, so a script that reads them needs no
second list. The catalogue is of plugins of xNVSE, so for Fallout 3 nothing that comes from the catalogue is said.

## What happens

- `--base` checks the storefront, the game executable (its build, whether it is 32-bit, whether it is 4GB-patched, and
  whether a backup of it exists) and the `Data` folder. An Epic or unknown storefront is refused. A 4GB-patched
  executable is accepted and noted. A loader of the script extender without the library beside it
  (`extender.library-missing`: `nvse_loader.exe` without `nvse_1_4.dll`, or `fose_loader.exe` without `fose_1_7.dll`) starts no
  extender `[hypothesis]`. `raul play` and `raul verify` count on none then: they start the program of the game itself and say why.
- `--instance` also checks the chosen Profile, or the only one there is:
  - The Staging tree: there is none (`stage.missing`), a run stopped half way (`stage.interrupted`), it is made of copies
    (`stage.degraded`), a program changed it (`stage.unswept`), or files of a Mod differ only in case
    (`stage.case-collision`).
  - The lists and the Mod folders: a listed Mod has no folder (`profile.mod-folder-missing`), a folder is in the list of no
    Profile (`profile.mod-unlisted`), a list is missing (`profile.list-missing`), or the Profile's `fallout.ini` is read-only
    (`profile.fallout-ini-read-only`).
  - The Nexus id in the `meta.ini` of a Mod that the catalogue knows: another one (`meta.modid-mismatch`) or none
    (`meta.modid-missing`).
  - A Mod that is enabled and of the other game (`mod.other-game`), with the reasons that
    [an install](mod-install.md#what-happens) gives. A Mod with a part for this game is no finding, and neither is a Mod of
    Fallout 3 in a Profile with Tale of Two Wastelands, unless all it has is a folder `fose`. The game that Raul or Mod
    Organizer 2 wrote into the `meta.ini` counts only when it is the other one.
  - The libraries (DLLs) of the extender plugins, in the merged view of the Mods, Overwrite and the base copy: one cannot be
    read (`pe.unreadable`), is not 32-bit (`pe.not-32-bit`), is no library (`pe.not-a-dll`) or no plugin
    (`pe.not-nvse-plugin`), or needs the Visual C++ runtime (`pe.needs-vc-runtime`); two Mods hold the same one
    (`plugin.shadowed`, which names the copy that wins).
  - What the catalogue says about those libraries: one that a library needs is missing (`plugin.missing-requirement`), two do
    not go together (`plugin.conflict`), a newer one replaces it (`plugin.replaced`), its settings file is missing
    (`plugin.ini-missing`), it needs another version of the game or of the extender (`plugin.game-version-mismatch`,
    `plugin.xnvse-version-mismatch`, `plugin.xnvse-version-unknown`, `plugin.requirements-unknown`), or its entry is the
    player's own (`catalog.user-entry`). The extender itself has `extender.missing`, `extender.version-mismatch` and
    `extender.version-unknown`.
  - A file that the virtual file system refuses to mount (`mod.path-refused`): its path is absolute, has a `..` part or a
    control character, or it is a link that leaves the folder of the Mod or Overwrite. The finding has the Mod's name and
    the reason.
  - The Load order: a missing master (`loadorder.missing-master`, which says when the master is of the other game), plugin file times that do not follow the order
    (`loadorder.times-out-of-order`), an order other than the one the sort would give (`loadorder.differs-from-loot`), a base
    master that the Profile does not list (`loadorder.base-master-unlisted`), or no list at all (`loadorder.lists-missing`).
  - The archives: one that the game never loads (`archive.not-listed`), one that `SArchiveList` names and nothing provides
    (`archive.listed-missing`), archive invalidation that is only half on (`archive.invalidation`), a damaged one
    (`archive.corrupt-header`, `archive.unsupported-version`), and generated LOD in an archive that loses to an archive
    loaded before it (`archive.packed-lod-loses`, see
    [Generating LOD](lod-generation.md#packed-lod-and-when-you-may-still-see-the-original-distant-land)).
  - For a Profile with the Tale of Two Wastelands main plugin, three values of its `Fallout.ini` (`ttw-ini.start-quest`,
    `ttw-ini.lip-files`, `ttw-ini.intro-movie`).
- What the game of the Instance has decides the checks: its main file, its DLC, its archives, its extender. New Vegas loads its DLC
  also when the Load order does not list it. Fallout 3 loads what the list names `[hypothesis]`, observation request
  `specs/observations/fallout3-files-of-a-setup.md`, so there `loadorder.base-master-unlisted` says that the DLC is not in the game.
- A fault is said once. When the check of the Load order says that a Profile has no lists, `profile.list-missing` does not say it
  again, and what `extender.*` or the built-in extenders of nv-rs settle is no missing requirement.
- `--mo2` takes a folder of Mod Organizer 2. The checks of the lists, the libraries, the Mods of the other game and the refused
  paths are the same ones there, and their sentences say what Mod Organizer 2 does. Only there it also names a library that
  the catalogue does not know (`catalog.unknown-plugin`) and says whether anything starts the extender (`launch.*`).
- For an Instance, `raul doctor` also looks at its disk: less than 20 GiB free is a warning (`disk.low-space`), because an
  install or a LOD run may fill it. Free space that the system does not say is no finding. `raul game space` shows the figures.
- After the findings it says for `raul play`, `raul sort` and `raul lod generate` whether they can do their work on this
  Instance, and why not, such as a Staging tree that is not built. Each is asked for its plan as the command makes it,
  without anything written or started. This does not change the exit code. An engine that is a program of its own
  (`nvengine`, `nv-rs`) is not asked, because the Doctor starts nothing; `raul play --dry-run` does.

  ```
  commands on this Instance:
    raul play: ready: the game with `original` and the Profile `Main`
    raul sort: ready: 143 plugin(s)
    raul lod generate: ready: 143 plugin(s)
  ```
- `--mo2` looks at a folder of Mod Organizer 2 as it is, for what to put right there before
  [`raul instance import-mo2`](mo2-import.md) brings it over: plugin files that are damaged or not for this game (`pe.*`), one
  DLL in two Mods (`plugin.shadowed`), what the catalogue knows about a plugin (a missing requirement, a conflict, a
  replacement, missing settings: `plugin.*`), and the problems of the Profile (`profile.*`, such as a Mod with no folder).
  `--profile` names the Profile, else it is the one that is selected there. `--game` names the copy of the game, for a folder
  that says another one or none. Nothing in the folder is written.
- A field the catalogue does not record is reported as unknown; nothing is guessed.
- On an Instance whose target is nv-rs, the report ends with a readiness block (`nv_rs.readiness` in the JSON): how many
  of the extender plugins in the Staging tree are built into nv-rs, partly built in, external or absent
  (see the [readiness note](../components/nvmod/doctor-readiness.md)).
- `raul doctor` names an Instance and a Profile, never a folder: `--instance` takes the name the settings give (today `default`,
  the Instance under the storage root), `--profile` a Profile of it. Without them it uses the current ones, or the only
  Instance. `--base`, `--masterlist`, `--mo2` and `--game` take paths and are for the command line and the window only. Through the tool server
  `doctor` takes `instance`, `profile` and `fail_on`, never a path. The report is printed on standard output also when it has
  findings. With `--json` the output is the report with its counts and each finding.
- Exit codes: 0 when no finding is at or above `--fail-on` (default `error`; `info`, `warning` or `warn`, `error` are the
  values), 1 when one is, 2 for a refusal such as a folder that is not an Instance, 5 for a command line not understood.
  With `--json` a refusal prints `{"refused": true, ...}`.

## Limits and known faults

- Read only. The Doctor advises on a 4GB patch and never applies it.
- Facts that nobody has verified yet are named in the code as unverified assumptions, among them the game executable
  build the plan targets; the catalogue's categories are recorded from the plugins' roles and unverified, and a
  wrong one moves a count between readiness rows, never a finding.
- The Load order check against the sort needs the Staging tree; without one the checks have nothing to read and
  `stage.missing` says so. Without `--masterlist` the compared order uses the plugin headers only.
- The checks in the edge files read the disk themselves and are planned to take their values as arguments.

## Where it lives

- Job: `doctor` in [`raul-jobs`](../../crates/raul-jobs/src/doctor.rs), over `nvmod_api::uniform` in [`nvmod-api`](../../crates/nvmod-api/src/uniform.rs).
- Crate: [`nvmod-doctor`](../../crates/nvmod-doctor/), built on `nvdata-pe` and the catalogue crate `nvmod-catalog`.
  Component: [nvmod](../components/nvmod.md).
- Tests: unit tests of the job in `raul-jobs`, `crates/nvmod-api/tests/uniform.rs` and `doctor.rs` (the Mods of an Instance), unit tests in the crate (one per check family) and `crates/nvmod-doctor/tests/doctor.rs`.
- Related: [Verify an install](verify-install.md), [Load order sorting](load-order-sorting.md).
