# Import from Mod Organizer 2

Summary: build a new Instance from one Mod Organizer 2 profile, and bring over its custom executables, without writing to the MO2 instance.

`raul instance import-mo2` reads one Profile of a Mod Organizer 2 (MO2) instance and makes a new Instance from it: the
Profile's lists, every Mod folder it names, and a Profile record. `raul exec import` reads the custom executables of an
MO2 instance into the list of programs of an Instance. MO2 is only read.

## State

Built. The import covers one Profile per run, its three list files and its Mod folders. What is left out is named in the
findings of each run (see "What happens" and the limits).

## How to use it

```sh
raul doctor --mo2 ~/mo2/fnv --game ~/games/fnv                                    # first see what is wrong in it
raul instance import-mo2 --instance main --folder ~/games/raul-main --mo2 ~/mo2/fnv --game ~/games/fnv --profile Default
raul exec import ~/mo2/fnv                                                        # the custom executables
raul profile stage                                                                # build the Staging tree
```

`raul doctor --mo2` finds more than the import refuses: damaged plugin files, one DLL in two Mods, missing requirements and
conflicts of extender plugins ([The Doctor](doctor.md)). They are easier to put right in Mod Organizer 2, before the import.

The new Instance goes to the folder of `--folder`, and its name and that folder go into the settings of Raul as the current
Instance. When the import does not end, both are gone again: the folder and the name in the settings. Without `--folder` it goes to the folder that the settings give for its name: the current Instance, or the one that
`--instance <name>` names ([Instances and profiles](profiles.md)). `--copy` never makes a hard link. The command reads the Profile, shows what it would bring
over and asks `Go on? [y/N]`; `--yes` does not ask and `--dry-run` shows the plan and stops. Without `--profile` the import takes the
Profile MO2 last selected, or the only one there is; with several and no selection it refuses and names them.

The plan looks like this:

```
add the Instance `main` in /raul/main to the settings (/home/me/.config/raul/config.toml), as the current one
import the Profile `Default` of the Mod Organizer 2 instance in /mo2/fnv into a new Instance `main` in /raul/main, for the
  Steam copy of the game in /games/fnv
bring over 212 Mod folder(s) with 48211 file(s), 31.4 GiB (hard links where the disk allows it)
the Mod list has 205 Mod(s), 190 enabled; the Load order has 143 plugin(s), 140 active
[info] settings.ini: a profile file nvmod does not use yet; it stays in the MO2 instance (import.profile-file-not-imported)
[warning] Old Roads: listed in modlist.txt but has no folder in the MO2 mods folder; not imported (import.mod-folder-missing)
```

## What happens

- The MO2 instance needs a `ModOrganizer.ini`. The new Instance folder must not exist and must not lie inside the MO2
  instance. `--game` is the base copy of the game (Steam or GOG) as for `raul instance init`
  ([Profiles](profiles.md)).
- The instance and the copy of the game must be of the same game. `gameName` in `ModOrganizer.ini` says which one the instance
  is of: New Vegas, Tale of Two Wastelands or `Fallout 3` `[hypothesis]`, observation request
  `specs/observations/fallout3-files-of-a-setup.md`. When the copy is of the other one, the import is refused and names both.
  The new Instance is one of that game ([Instances and profiles](profiles.md)).
- Before you are asked, and before anything is written, the three lists are checked against each other. The import is refused
  (exit 2, nothing written) when `plugins.txt` or `loadorder.txt` is missing, a Plugin is active but not in `loadorder.txt`, the active
  Plugins are in another order in the two files, or an active Plugin comes only from a disabled Mod. Each is one
  finding with a code such as `import.plugin-not-in-loadorder`; the refusal names the first eight.
- The plan and the import read the Profile in the same way, so they agree. When the Profile or a Mod folder changed between
  the plan and the yes, the command refuses with "the plan is out of date" and writes nothing; run it again.
- `modlist.txt`, `plugins.txt` and `loadorder.txt` are copied byte for byte, so `plugins.txt` keeps its Windows code
  page. A `profile.json` record of the Mods and the Load order is written beside them. Every Mod folder the Profile lists
  is mirrored with hard links, or copied where a link cannot be made (`--copy` always copies). Symbolic links and special
  files inside a Mod are not followed.
- `categories.dat` is copied too, so the categories of the Mods keep their names
  ([The Mod list](mod-list-and-priority.md)).
- What is left out is reported as findings, not as failures, in the plan and in the outcome: a Mod listed with no folder (`import.mod-folder-missing`,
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

- The plan says how large the files are, but not whether there is room for them: with `--copy`, or on another disk, the
  files of every Mod take that much space again.
- The Instance file records no selected Profile after an import; a command with no `--profile` works when the Instance
  has one Profile, and otherwise needs `raul profile select`.
- The MO2 Overwrite folder is not copied: move its files into a Mod in MO2 first.
- Only one Profile is imported per run.
- Under Wine only `Z:` maps by default; a path on another drive is a finding and the entry is left out.
- A SIGTERM or SIGINT during the import rolls the step back and exits 4.

## Where it lives

- Crates: [`nvmod-mo2`](../../crates/nvmod-mo2/) (reading and import), [`nvmod-plan`](../../crates/nvmod-plan/src/registry.rs)
  (`import_mo2` of the registry), the job in [`nvmod-api`](../../crates/nvmod-api/src/import_mo2.rs), the `raul` command in
  [`raul-jobs`](../../crates/raul-jobs/src/instance.rs). Component: [nvmod](../components/nvmod.md).
- Tests: those of `nvmod-mo2`; in `raul-jobs` the test modules of `src/instance.rs` and `src/play/tests.rs`, and
  `src/mod_manager_tests.rs`. The fixtures are written in code.
