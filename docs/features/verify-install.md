# Verify an install

Summary: confirm that an Instance is sound with `raul verify` (or `nvmod verify`), and look at one program file, the plugin catalogue and extender use with `pe`, `catalog` and `nvse-usage`.

`raul verify` and `nvmod verify` are the one command that says whether an install is confirmed. It runs the Doctor on the Instance, checks that
the installed nv-rs is the file its install record names, and prints the launch plan of the vanilla plus xNVSE path. Three
read-only helpers sit beside it: `nvmod pe` inspects one program file, `nvmod catalog` lists the known NVSE plugins, and
`nvmod nvse-usage` counts the extender commands the active plugins call.

## State

Built. `raul verify` is a job of the registry over the same verification as `nvmod verify` (the job of `nvmod-api`), and is also the
read-only tool `verify` of `raul mcp`. `nvmod verify` and `raul-legacy verify` still work and are duplicates that go when the area
moves. `pe`, `catalog` and `nvse-usage` stay in `nvmod` for now. `nvse-usage` is built and tested on synthetic files only: its own document says not to run it on real game data until
the owner has recorded an answer on whether the scan may read compiled scripts.

## How to use it

```sh
raul verify                                        # the current Instance and Profile of the settings
raul verify --instance default --profile Main --fail-on warning
raul verify --catalog ./my-plugins.json            # check the script extender plugins against a catalogue of your own
nvmod verify --instance ~/fnv --profile Default --masterlist ./masterlist.yaml --fail-on warning
nvmod pe ~/games/fnv/FalloutNV.exe                       # format, large address aware, versions, NVSE entry points
nvmod catalog --instance ~/fnv                           # the plugins nvmod knows, with what provides each one
nvmod nvse-usage --instance ~/fnv --profile Default --plugin-names ./names.tsv
```

`verify` also takes `--catalog <file>`, `--proton <program>` and `--json`. `pe`, `catalog` and `nvse-usage` take `--json`.

## What happens

- `verify` reads only. The Doctor part is the report of [the Doctor](doctor.md) on the Instance and Profile; with
  `--masterlist` the Load order is also checked against it. The nv-rs part compares `nv-rs/bin/nv-viewer` with the
  checksum in `nv-rs/install.json`. The launch plan lists a Linux entry that invokes Proton and a Windows entry that runs
  the game executable, and says whether xNVSE starts (when the base copy has `nvse_loader.exe`) or not.
- The install is confirmed when no finding of the Doctor is at or above `--fail-on` (default `error`; also `warning`,
  `info`) and nv-rs, if installed, matches its record. A mismatch, a record without a checksum or a missing program fails it.
  No nv-rs install is reported, not failed. The report is printed in both cases.
- `raul verify` names the Instance and the Profile, as [`raul doctor`](doctor.md) does, and prints the report on standard output
  when it is not confirmed too. `--catalog <file>` names a catalogue that is read in place of the one Raul brings; one that
  cannot be read refuses the run and is named. It is for the command line only, and `--masterlist` is for the command
  line and the window: the tool server takes names, never a path. Raul offers no path through Proton, so there is no
  `--proton`.
- Exit codes of `verify`: 0 confirmed, 2 refused (not an Instance, no usable Profile, unreadable catalogue), 3 not
  confirmed, 5 command line not understood.
- `pe` reads one file without running it: format, whether it is large address aware, file and product version, whether
  it exports an NVSE plugin entry point, and the export count. A file that is not a readable PE exits 1.
- `catalog` lists each entry with its DLL name, where it comes from, the date it was observed or marked unverified, and what provides it on the vanilla and nv-rs targets. With
  `--instance` it also reads the Instance's `capabilities.json` and says whether it was used, missing or invalid.
- `nvse-usage` needs a staged Instance. For the active plugins of the Profile it reads the compiled script bytes and counts
  call sites of extender opcodes. The report holds only opcode numbers, command names from tables you name, counts, a status
  (`built`, `missing`, `no-table`, `unchecked`) and plugin file names; script text and record contents never reach it. Without
  `--jip-table` and `--nvse-names` the rows of those blocks have no name and are `unchecked`. Exit 2 when the Instance,
  Profile, `plugins.txt`, staging tree or a named table cannot be read.

## Limits and known faults

- `verify` does not start the game and does not change anything.
- The count of `nvse-usage` is a lower bound: lambda bodies and arguments of other shapes are not followed.
- The name tables of `nvse-usage` are read at run time from files you name; none is carried in this repository.
- Some catalogue entries are marked `unverified` (the first one, xNVSE, is) and the rest `observed` with a date.
- The storefront markers behind the base copy check are unverified against every edition.

## Where it lives

- Job: `verify` in [`raul-jobs`](../../crates/raul-jobs/src/verify.rs), over `nvmod_api::uniform`.
- Crates: [`nvmod-api`](../../crates/nvmod-api/src/verify.rs), [`nvmod-doctor`](../../crates/nvmod-doctor/),
  [`nvmod-catalog`](../../crates/nvmod-catalog/), [`nvdata-pe`](../../crates/nvdata-pe/), the commands in
  [`nvmod-cli`](../../crates/nvmod-cli/src/verify.rs) (`catalog.rs`, `pe.rs`, `nvse_usage.rs`). Component:
  [nvmod](../components/nvmod.md), [nvse-usage](../components/nvmod/nvse-usage.md).
- Tests: `crates/nvmod-cli/tests/verify.rs` (10 tests), `tests/nvse_usage.rs` (7 tests); 17 in `nvmod-catalog`.
