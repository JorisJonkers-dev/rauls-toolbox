# The nvdata inspector

Summary: look inside programs, DLLs and scripts with `raul inspect`; dump and verify plugin, archive and mesh files for mod authors (planned).

The plan is a program, `nvdata`, that dumps and verifies plugins (ESM and ESP), archives (BSA) and meshes (NIF) and prints
a JSON contract ([PLAN.md](../PLAN.md), section 8.8, "Tools for mod authors"). This page says what a mod author can do
today with the parts that exist.

## State

`raul inspect` has three commands, below. The rest is planned. There is no `nvdata` program: no crate of the `nvdata` family has a binary, and the name `nvdata-cli` is only
reserved in [docs/port-map.md](../port-map.md). The readers exist as libraries ([nvdata](../components/nvdata.md)). `raul lod probe` exposes a small part of them,
below.

## How to use it

What runs today:

```sh
raul inspect pe ~/mods/MadeUpPlugin/MadeUpPlugin.dll   # what a program or a DLL is
raul inspect catalog                                   # the script extender plugins that Raul knows
raul inspect nvse-usage --names ~/names.tsv            # which extender commands the active plugins call
```

- `raul inspect pe` reads the headers: 32 or 64 bit, program or DLL, whether it can use more than 2 GiB, its versions, its
  exports and imports, and its entry points for the script extender. The file is never run. A file that is not a program or
  a DLL ends with exit code 3.
- `raul inspect catalog` lists what provides each plugin in the original game and in nv-rs. When the Instance has nv-rs, it
  also says how many commands of each extender that has. Your own additions in `catalogue.d` of the settings folder count.
- `raul inspect nvse-usage` counts the commands of the script extenders in the compiled scripts of the active plugins, and
  says which plugins call them. It reads the plugins from the prepared mods, so `raul profile stage` comes first. The names
  of the commands come from a list that you give: on each line the opcode in hexadecimal digits, a tab and the name. With
  a name, and with nv-rs in the Instance, it also says whether nv-rs has the command. A plugin that is damaged, or that
  ends before its own sizes say, is counted as far as it can be read. It is then named, with the reason and the byte in the
  file, because its counts are too low; `--json` has these plugins in `plugins_read_in_part`. One that cannot be opened is
  named too, with the reason. It shows numbers and names only, never the text of a script.

`raul lod probe` looks into meshes and textures:

```sh
raul lod probe nif ~/scratch/made-up.nif --json        # structure and numbers of one mesh file
raul lod probe dds ~/scratch/made-up.dds               # header and channel statistics of one texture
```

- `raul lod probe <nif|dds|settings|dtl> <file>` prints only structure and numbers of one file. A file inside a git
  working tree is refused unless you give `--allow-in-repo`.

## What happens

- `raul lod probe` prints no text from the file.

## Limits and known faults

- Nothing dumps the records of a plugin, the entries of a BSA or the blocks of a NIF as a whole. There is no verify
  command for plugins or archives, and no JSON contract named `nvdata`.
- `raul inspect pe` does not print the `ProductVersion` string of the resource; it is not part of the JSON.
- `probe` covers meshes and textures as lodwright reads them, not every form of the formats.

## Where it lives

- Libraries: [`nvdata-pe`](../../crates/nvdata-pe/), [`nvdata-esm`](../../crates/nvdata-esm/),
  [`nvdata-bsa`](../../crates/nvdata-bsa/), [`nvdata-nif`](../../crates/nvdata-nif/),
  [`nvdata-dds`](../../crates/nvdata-dds/). Commands: [`raul-jobs`](../../crates/raul-jobs/src/inspect.rs) (`inspect`),
  over [`nvmod-tools`](../../crates/nvmod-tools/src/usage.rs) for the use of extender commands.
  Components: [nvdata](../components/nvdata.md), [nvmod](../components/nvmod.md), [lodwright](../components/lodwright.md).
- Tests: `crates/raul-jobs/src/inspect/tests.rs`, and of the readers unit tests in each crate and the [real-file lane](game-data-lane.md).
