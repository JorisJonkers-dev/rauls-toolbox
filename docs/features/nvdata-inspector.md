# The nvdata inspector

Summary: dump and verify plugin, archive and mesh files for mod authors (planned; only small pieces exist today).

The plan is a program, `nvdata`, that dumps and verifies plugins (ESM and ESP), archives (BSA) and meshes (NIF) and prints
a JSON contract ([PLAN.md](../PLAN.md), section 8.8, "Tools for mod authors"). This page says what a mod author can do
today with the parts that exist.

## State

Planned. There is no `nvdata` program: no crate of the `nvdata` family has a binary, and the name `nvdata-cli` is only
reserved in [docs/port-map.md](../port-map.md). The readers exist as libraries ([nvdata](../components/nvdata.md)). Two
other command lines expose a small part of them, below.

## How to use it

What runs today:

```sh
nvmod pe ~/mods/MadeUpPlugin/MadeUpPlugin.dll --json   # inspect one PE file (a plugin DLL or an executable)
lodwright probe nif ~/scratch/made-up.nif --json       # structure and numbers of one mesh file
lodwright probe dds ~/scratch/made-up.dds              # header and channel statistics of one texture
```

- `nvmod pe <file> [--json]` prints the machine type, 32 or 64 bit, whether it is a DLL, whether it is large-address
  aware, the number of sections, the file and product versions of the version resource, the exports, the imports and the
  NVSE view of the exports. The file is read, never run.
- `lodwright probe <nif|dds|settings|dtl> <file>` prints only structure and numbers of one file. A file inside a git
  working tree is refused unless you give `--allow-in-repo`.
- `nvmod nvse-usage` counts the extender opcodes the compiled scripts of the active plugins call; it prints opcode numbers,
  counts and plugin file names only.

## What happens

- `nvmod pe` exits 0 when the file was inspected and 1 when it could not be (with `--json`, an object with the file and
  the error is printed); wrong arguments exit 5.
- `lodwright probe` prints no text from the file.

## Limits and known faults

- Nothing dumps the records of a plugin, the entries of a BSA or the blocks of a NIF as a whole. There is no verify
  command for plugins or archives, and no JSON contract named `nvdata`.
- `nvmod pe` does not print the `ProductVersion` string of the resource; it is not part of the JSON.
- `probe` covers meshes and textures as lodwright reads them, not every form of the formats.

## Where it lives

- Libraries: [`nvdata-pe`](../../crates/nvdata-pe/), [`nvdata-esm`](../../crates/nvdata-esm/),
  [`nvdata-bsa`](../../crates/nvdata-bsa/), [`nvdata-nif`](../../crates/nvdata-nif/),
  [`nvdata-dds`](../../crates/nvdata-dds/). Commands: `crates/nvmod-cli/src/pe.rs`, [`lodwright-cli`](../../crates/lodwright-cli/).
  Components: [nvdata](../components/nvdata.md), [nvmod](../components/nvmod.md), [lodwright](../components/lodwright.md).
- Tests of the readers: unit tests in each crate and the [real-file lane](game-data-lane.md).
