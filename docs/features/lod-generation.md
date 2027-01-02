# Generating LOD

Summary: build the distant view (terrain, water, objects, trees) for a Profile, or for plugins in a folder, with `raul lod`.

lodwright reads a Load order and the files of a Data folder and writes LOD: terrain blocks with water, terrain
textures, the world settings file, object blocks with atlases, tree LOD and a manifest. `raul lod generate` does this
for a Profile and keeps the output as the mod `Generated LOD (<Profile>)`.

## State

Built. Loading the generated blocks in the game has not been checked by a test; that is
marked "owner only" in [the gap list](../components/lodwright/gap-list.md).

## How to use it

```sh
raul lod settings show                          # every setting with its value, its default and what it does
raul lod settings set output.trees false        # shows the change, asks, then writes it
raul lod settings unset output.trees            # the default again
raul lod settings reset                         # every default again
raul lod settings undo                          # undoes the last reset
raul lod request                                # what a run would be asked to build; nothing runs
raul lod masters                                # the plugins that are left out because a master is missing
raul lod estimate                               # the expected size and time
raul lod plan                                   # blocks, triangles and size of the terrain, for each world
raul lod generate                               # shows the plan, asks, then builds
raul lod generate --world MadeUpWorld --dry-run # only shows the plan
raul lod generate --blocks                      # also a line for each block as it is done
raul lod mods                                   # the generated LOD in the Profile, and whether it is out of date
raul lod plan --data Data --plugins plugins.txt
raul lod generate --data Data --plugins plugins.txt --out lod-out --leave-out trees   # no Instance
raul lod generate --data Data --plugin MadeUp.esm --plugin Lamps.esp --out lod-out     # single plugins
raul lod generate --data Data --plugins plugins.txt --out lod-out --far-shapes --include 'lights/*.nif|far-shape'
raul lod settings set memory_cap_mib 8000       # no build of this Profile may use more than 8000 MiB
raul lod settings set terrain.exclude_plugins Hills.esp   # distant land without the land of this plugin
raul lod generate --data Data --plugins plugins.txt --out lod-out --memory-cap 8000 --exclude-land Hills.esp
```

Each command for a Profile takes `--instance` and `--profile`; without them it works on the current Instance and its
active Profile. A run without an Instance takes `--data`, `--plugins` or `--plugin`, and `--out`.

## What happens

- `raul lod request` builds the request from the active plugins of the Profile, its prepared mods and `raul-lod.toml` in
  the folder of the Profile, checks it against the published schema and shows it. A Profile whose mods are not prepared is
  refused, and the last line is the command that prepares them, with the Instance and the Profile. That goes for
  `raul lod estimate`, `raul lod masters` and `raul lod generate` too.
- `raul lod generate` first says what it builds, how large that is and how long it takes, which plugins are left out, and
  whether it adds the mod or takes the place of the one before. A plan is refused when the plugins or the settings changed
  since it was made.
- Before a run it compares the size with the free space where the LOD is built, and refuses when that is too little. For
  files that size is the terrain only, so with objects and trees keep more free. For a
  Profile it counts the size twice, because the LOD is built in a folder of its own and copied into the mod.
- A run can be stopped. The mod then stays as it was, and the next run goes on with the blocks that are done.
- `lod generate` builds in a folder next to the output and replaces the output only when it is complete. The mod it
  replaces gives the new one its place and its enabled state; a new mod goes on top, enabled. If the new mod cannot be added,
  the old one is restored. A run that stops early leaves the mod as it was.
- An output folder inside a git working tree is refused unless `--allow-in-repo` (this run) or the Profile's
  `allow_in_repo` setting allows it. `--timeout-secs` (default two hours, at most a week) is checked between terrain blocks,
  worlds and steps. `--dry-run` shows the plan and builds nothing.
- One run at a time works on an output folder, and so on the LOD of a Profile. A second one is refused with exit code 2 and
  the process that has the folder: let that one finish or stop it, then run again. When a run is killed, or the computer
  stops, the next run goes on and you do not have to remove a file. It does not matter which program started the other run.
- The finished files are on the disk before they take the place of the ones before. When the computer stops while they do,
  the next run restores one whole LOD, the new one or the one before.
- A second run with the same request and plugins does nothing; when only some inputs changed, terrain blocks whose inputs
  did not change are kept.
- `raul lod settings set` checks a value first; a refused value changes nothing. `reset` removes every generation setting
  (`allow_in_repo` stays) and keeps the old file as `raul-lod.toml.previous`; `undo` restores it, one level.
  A setting can change while the LOD is being made; the next run takes the new value.
- With files, `--plugin` names one plugin and may be given more than once: instead of `--plugins`, or beside it for plugins
  that the file does not have. Those come after the ones of the file. The masters of a plugin have to come before it.
- With files the LOD goes into the folder of `--out`, and no Instance is read or changed. A folder with other files is
  refused unless `--overwrite` is given; then those files stay. `--leave-out` leaves out `land-textures`, `water`, `objects`
  or `trees`. A Profile says this in its LOD settings, and packs its LOD into an archive unless `output.pack` is off.
- What the generator left out or could not find, for example the texture of a landscape, is told as `warning:` lines after the
  outcome, and under `warnings` with `--json`. A run that finds nothing to do builds nothing, so it repeats no warning.
- While a run goes on, a terminal shows the step, how far the run is, and how many minutes are left once it can tell.
  `--blocks` also prints a line for each block of terrain, objects or trees. With `--json` each of them is one JSON value
  on a line of its own, before the document at the end, so another program can follow the run.
- After a run it says how many files of each kind it built, how many blocks of terrain it kept from the run before, how long
  each step took, what the step wrote, and how much memory it used. The memory is known on Linux only. `--json` has this
  for each world under `built`, `terrain_blocks`, `steps` and `peak_memory_mib`.
- An error of the generator ends with its fixed code, such as `(error output_not_empty)`, and shows your home folder as
  `~`, so you can copy it into a report as it is.
- `--json` prints the outcome as one document. Exit codes: 0 done, 2 refused, 3 a file that is damaged, 4 failed or
  stopped, 5 a wrong command line.

### Memory: a limit, and a wish

`memory_cap_mib` (for files `--memory-cap`) is a limit for the whole run, in MiB, and the one to use. A run below it builds
fewer parts at once, so it can take longer, and writes the same files. A run that needs more is refused at its start. The
refusal says how much is enough, with some room, and offers the change: `raul` prints the command, and the window has a
button for it. When the plugins or the worlds alone are too much, there is no such number yet: give a higher limit, or none.
A run that turns out to need more on the way stops too, and the next one goes on with the blocks that are done. The memory
in use is measured on Linux and estimated elsewhere.

`memory_mib` is a wish for the distant land only: fewer blocks of it are built at once to stay near the number, and the rest
of the run may use more. It refuses a run only when the plugins alone are expected to need more. Both change no file, and
with neither the run takes what it needs.

### Land that is left out

These are settings of the Profile, and options for a run for files. Without them a run builds what it always built.

| Setting | For files | What it does |
| --- | --- | --- |
| `terrain.exclude_plugins` | `--exclude-land`, once for each plugin | Distant land looks as the plugins before these left it. |
| `terrain.only_plugins` | `--only-land`, once for each plugin | Only the land of these plugins counts. Name the plugin that the world comes from too. |
| `terrain.drop_unseen` | `--drop-unseen` | Land behind other land goes when no eye can see it that is up to so many units of the game above the ground, 512 to 100000. More keeps more. |

- The first two leave the objects of the plugins alone; `inclusion.exclude_plugins` and `inclusion.only_plugins` are about
  those. A run is refused when they name a plugin that the LOD is not built from.
- `terrain.drop_unseen` needs all four levels of distant land, 4, 8, 16 and 32, because what one level hides depends on the
  others. Raul always builds all four, whatever the settings of a level say.
- `raul lod plan`, `raul lod estimate` and the plan of a run count without the land of plugins that is left out. They do count
  the land that nobody sees, because finding it is a large part of a run, so with `terrain.drop_unseen` the LOD gets
  smaller than they say. After a run the line of the terrain says how long the search took.

### Objects without a far model, and rules of your own

An object is drawn from far when its plugin marks it so and when it has a far model. Two settings add to that. Both are off
until you turn them on, and without them a run builds what it always built.

- `objects.far_shapes` (for files `--far-shapes`) draws an object that is marked but has no far model with a simplified copy
  of its full model. `objects.far_shape_keep` is the share of the triangles that the copy keeps (0.25), and
  `objects.far_shape_error` how far it may stray from the model, as a share of its size (0.05). For files they are
  `--far-shape-keep` and `--far-shape-error`. A model that is see-through or drawn without lighting gets no copy.
- `inclusion.include_rules` (for files `--include`, once for each rule) also draws objects that no plugin marks. A rule is a
  model below `meshes`, in which `*` stands for any text, and what narrows it, with `|` between them:

  | In the rule | Meaning |
  | --- | --- |
  | `lights/*.nif` | the model; always first |
  | `plugin=Lamps.esp` | only the objects of this plugin |
  | `type=STAT` | only this type of record, by its four letters |
  | `far-shape` | make a simplified copy of the full model where there is no far model |
  | `keep=0.25`, `max-error=0.05` | the limits of that copy; each also asks for the copy |

```sh
raul lod settings set objects.far_shapes true
raul lod settings set inclusion.include_rules 'lights/*.nif|plugin=Lamps.esp|far-shape' 'signs/*'
```

Your rules come before the ones that Raul has itself, and the first rule that fits gives the limits. A rule for a plugin that
is not active does nothing, and `raul lod settings show` warns about it. A rule that cannot be read is refused and changes
nothing. An object that is off when the game starts stays out.

### Packed LOD, and when you may still see the original distant land

Raul packs the LOD it generates into one archive, `Lodwright LOD.bsa`, with a small Plugin that makes the game open it
and an empty file `Lodwright LOD.override`. A run for files (`--data` and `--out`) writes loose files.

The game opens its own archives before this one, and some of them hold files with the same names. Of two archives with the
same file the game uses the one it opened first. Public documentation says so (`[documented: geckwiki.com "BSA Files"]`); **nobody has verified it in the game yet**.
So on the original game you may still see the original distant land, in all places or only in some.

Two things help. You need only one of them:

- **Install JIP LN**, a plugin for the script extender. It reads the `.override` file and lets the new archive win. You do
  not have to generate the LOD again.
- **Turn packing off** and generate the LOD again. The files are then loose files in the mod, and a loose file wins over
  every archive while archive invalidation is on:
  `raul lod settings set output.pack false`.

`raul doctor` warns with `archive.packed-lod-loses` when the packed LOD and an archive that loads before it hold the same
files and JIP LN is not in the Profile. In Fallout 3 the plugin is Command Extender, and Raul cannot tell whether it is
there, so the warning always comes and says so. Raul does not change anything by itself.

The engine of this project reads the `.override` file without any plugin. There the packed LOD wins over every archive
that has no such file ([more on that file](mod-conflicts-view.md#the-override-file-of-a-pack)).

## Limits and known faults

- `raul lod plan` covers terrain only, with the levels as the LOD settings of the Profile have them. Without a recorded build `raul lod estimate` reads its figures from that plan.
- The gap list names the open items: in-game load check, per-block quality tuning and streaming of large plugins.
- What the generator promises about the limit and the land that is left out is in
  [the notes on its options](../components/lodwright/contracts/options/README.md).

## Where it lives

- Component pages: [lodwright](../components/lodwright.md), [raul](../components/raul.md); documents in
  [`docs/components/lodwright/`](../components/lodwright/README.md). See also [lod-inspection.md](lod-inspection.md).
- Crates: [`lodwright-api`](../../crates/lodwright-api/),
  [`lodwright-gen`](../../crates/lodwright-gen/), [`lodwright-core`](../../crates/lodwright-core/),
  [`raul-drivers`](../../crates/raul-drivers/src/lod.rs), [`raul-jobs`](../../crates/raul-jobs/src/lod.rs).
- Tests: `crates/raul-jobs/src/lod/tests.rs`; `crates/raul/tests/lod_killed.rs`; the tests of `raul-drivers` and of the
  `lodwright-*` crates; catalogue [`catalogue/lodwright/`](../../catalogue/lodwright/).
