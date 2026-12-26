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
- For an Instance that is played with `nvengine`, the engine of this project, it says how the Mods and tools for the picture,
  the menus and the script extender stand with it: see [below](#mods-with-nvengine).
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

### Mods with `nvengine`

ENB, New Vegas Reloaded, a pack of shaders or a plugin of the script extender change the original program. `nvengine` is another program,
so what they do is not there, or it does the same by itself. The Doctor says so before you start, for an Instance whose engine is
`nvengine` (`raul engine use nvengine`). With another engine it says nothing of this.

There is one finding for the Profile, `nvengine.mods`: a warning when something works only with the original game, or an information
when Raul only does not know something. It never stops a start. Behind the findings is a line for each Mod or tool:

```
Mods and tools with `nvengine`, the engine of this Instance: 1 only with the original game, 1 works in part, 1 not needed
  [only with the original game] ENB (in the copy of the game): it draws its effects into the picture of the original program: …
  [works in part] NMC's Texture Pack (in the Mod Pack): its textures and models are used like those of the game, …
  [not needed] DXVK (in the copy of the game): it makes the original program draw through Vulkan, …
  to have what only the original game gives, play this Profile with it: `raul play --engine original`
```

In the window the page Doctor has the same list under "Mods with this engine", with a link "What it does" to the page about each. When
something works only with the original game, the button "Play with the original game" starts that once, and the engine of the Instance
stays. On the page Installed a Mod of the list has its verdict beside its name, and the reason in its detail.

| Verdict | What it means |
| --- | --- |
| works | It does all that it does in the original game. A test of this project shows it |
| works in part | The line says which part. "Expected" means that nobody has tried the Mod itself with this engine yet |
| built in | The engine does the same by itself, and that is finished |
| not needed | It helps the original program with something that this engine needs no help with. It can stay |
| only with the original game | What it does is not there. The line says when it is planned for this engine |
| not known | Raul has no page about it, so it does not guess |

**Today no Mod has "works" or "built in".** Nobody has played with a real Mod in this engine yet, and what the engine is to do instead of
such a Mod is not finished. The large texture packs (SALVO, NMC's and others) work in part, and that is expected. The display Mods (JAM, One
HUD, Vanilla UI Plus, DarNified UI and others) work only with the original game.

**How a Mod is known.** By its number on Nexus Mods in the `meta.ini`, by its name, by the name of its library, or by a file that only it has:
`enbseries.ini` or `enblocal.ini` for ENB, `reshade.ini` for ReShade, `dxvk.conf` for DXVK. A library in front of the graphics driver
(`d3d9.dll`, `dxgi.dll` and others) without such a file is "not known". So is a plugin of the script extender that Raul has no page
about. A Mod that Raul does not know and that brings shader files or menu files is listed with what holds for such files, and one that brings
both has a line for each. The same holds for a Mod whose verdict is "works in part", because that verdict is about its textures and models. A
verdict of "only with the original game" or "not needed" is about the whole Mod, so what is in it gets no more lines, but for a plugin that Raul
knows by name. Raul looks at names and places. For this list it opens no program and starts none, and it uses no network.

**What is not listed.** A Mod that Raul does not know and that brings only textures, models, sounds or plugins of the game. Its files are used
like those of any other Mod. Files inside archives are not looked at.

It is the same for New Vegas, Fallout 3 and Tale of Two Wastelands. In Tale of Two Wastelands a Mod of Fallout 3 is known by its name, and by
its number when its `meta.ini` says that it is of Fallout 3. A number without a game is taken as one of the game
of the Instance. The libraries that Raul knows by name are those of New Vegas.

The verdicts are data: `nvengine-mods.toml` and the parts `[plugin.nvengine]` of `nvse-plugins.toml` in
[`nvmod-catalog`](../../crates/nvmod-catalog/). Each has its reason, the public page that says what the Mod does, whether that page was read, and
the rows of [the engine's feature catalogue](../../catalogue/nvengine/) that it hangs on. A test fails when a verdict says "built in" and
the row is not done, and when one says "only with the original game" and every row is done. With `--json` all of it is in the
field `nvengine` of the report.

## Limits and known faults

- No line about `nvengine` comes from a trial with the Mod itself. The page of a Mod on Nexus Mods was read by nobody, because the site refuses
  automated readers: such a line has the tag `hypothesis` in the JSON.
- `raul play --engine nvengine` for one time does not say it, when the Instance has another engine. Raul does not remember whether a Profile
  was started before, so the finding stays as long as the Mods do.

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
