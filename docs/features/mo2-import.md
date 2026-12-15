# Import from Mod Organizer 2

Summary: build a new Instance from one Mod Organizer 2 profile, and bring over its custom executables, without writing to the MO2 instance.

`nvmod import-mo2` reads one Profile of a Mod Organizer 2 (MO2) instance and makes a new nvmod Instance from it: the
Profile's lists, every Mod folder it names, and a Profile record. `nvmod exec import` reads the custom executables of an
MO2 instance into the executables registry of an Instance. MO2 is only read.

## State

Built. The import covers one Profile per run, its three list files and its Mod folders. What is left out is named in the
findings of each run (see "What happens" and the limits).

## How to use it

```sh
nvmod import-mo2 --mo2 ~/mo2/fnv --instance ~/fnv --base ~/games/fnv --profile Default   # --copy never links, --json
nvmod exec import --mo2 ~/mo2/fnv --instance ~/fnv                                         # the custom executables
nvmod stage --instance ~/fnv --profile Default                                             # build the Staging tree
```

Without `--profile` the import takes the Profile MO2 last selected, or the only one there is; with several and no
selection it refuses and names them.

## What happens

- The MO2 instance needs a `ModOrganizer.ini`. The new Instance folder must not exist and must not lie inside the MO2
  instance. `--base` is the base copy of the game (Steam or GOG) as for `nvmod init`
  ([Profiles](profiles.md)).
- Before anything is written the three lists are checked against each other. The import is refused (exit 1, nothing
  written) when `plugins.txt` or `loadorder.txt` is missing, a Plugin is active but not in `loadorder.txt`, the active
  Plugins are in another order in the two files, or an active Plugin comes only from a disabled Mod. Each is one
  finding with a code such as `import.plugin-not-in-loadorder`.
- `modlist.txt`, `plugins.txt` and `loadorder.txt` are copied byte for byte, so `plugins.txt` keeps its Windows code
  page. A `profile.json` record of the Mods and the Load order is written beside them. Every Mod folder the Profile lists
  is mirrored with hard links, or copied where a link cannot be made (`--copy` always copies). Symbolic links and special
  files inside a Mod are not followed.
- What is left out is reported as findings, not as failures: a Mod listed with no folder (`import.mod-folder-missing`,
  warning), a foreign entry of `modlist.txt` (`import.foreign-entry`), an MO2 Overwrite folder that holds files
  (`import.overwrite-not-imported`, warning), other files of the Profile folder, such as `settings.ini`
  (`import.profile-file-not-imported`), and paths of `ModOrganizer.ini` that do not map to this machine
  (`import.unmapped-path`, warning).
- A failing step removes the new Instance again (exit 4). A folder that is not an MO2 instance, a name already in use, or an
  Instance inside the MO2 instance exits 2. A command line that is not understood exits 5.
- `exec import` adds each entry whose binary, and working directory when given, maps to this machine. Under Wine paths
  only `Z:` maps; on Windows every drive does. Title, arguments, Steam app id and the hidden flag come over. An entry
  that does not map is left out with the finding `exec.unmapped-path`. An entry whose title is reserved (`game`,
  `nv-rs`) or taken is left out, so a second import adds nothing.

## Limits and known faults

- The Instance file records no selected Profile after an import; a command with no `--profile` works when the Instance
  has one Profile, and otherwise needs `nvmod profile select`.
- The MO2 Overwrite folder is not copied: move its files into a Mod in MO2 first.
- Only one Profile is imported per run.
- Under Wine only `Z:` maps by default; a path on another drive is a finding and the entry is left out.
- A SIGTERM or SIGINT during the import rolls the step back and exits 4.

## Where it lives

- Crates: [`nvmod-mo2`](../../crates/nvmod-mo2/) (reading and import), [`nvmod-plan`](../../crates/nvmod-plan/src/registry.rs)
  (`import_mo2` of the registry), the jobs in [`nvmod-api`](../../crates/nvmod-api/src/import_mo2.rs), the commands in
  [`nvmod-cli`](../../crates/nvmod-cli/src/import.rs). Component: [nvmod](../components/nvmod.md).
- Tests: 30 in `nvmod-mo2`; `crates/nvmod-cli/tests/import_mo2.rs` (12 tests) and the registry import test in
  `tests/run.rs`. The fixtures are written in code.
