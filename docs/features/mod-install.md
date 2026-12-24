# Installing a Mod from an archive

Summary: install a Mod from a zip, 7z, rar or tar archive (or a folder) into a Profile, with FOMOD installers, and undo it.

`nvmod install` unpacks an archive into a Mod folder of an Instance, works out which files belong in it, lists the Mod
in the Profile's `modlist.txt` as enabled, activates its Plugins, and builds the Staging tree again. A FOMOD installer
is answered by itself where its XML allows it and otherwise asks. The whole step is journaled, so it can be undone.

## State

Built. Zip, 7z, rar (RAR4 and RAR5), tar, tar.gz, tar.xz, tar.bz2 and tar.zst are read in process; a folder installs
like an archive. FOMOD installers are read from `fomod/ModuleConfig.xml`. Not covered: password-protected and
multi-volume archives, and other formats (all refused with a message).

## How to use it

```sh
nvmod install "Better Roads-1234-1-0.zip" --instance ~/fnv --profile Default --name "Better Roads" --dry-run
nvmod install "Better Roads-1234-1-0.zip" --instance ~/fnv --profile Default --name "Better Roads"
nvmod install "Better Roads-1234-1-0.zip" --instance ~/fnv --name "Better Roads" --on-conflict rename
nvmod install "Pretty Rocks.zip" --instance ~/fnv --after "Better Roads"    # or --position 3
nvmod install "Big Installer.7z" --instance ~/fnv --interactive             # answer the FOMOD on the terminal
nvmod install "Big Installer.7z" --instance ~/fnv --json                    # exit 1 and the questions, if any
nvmod install "Big Installer.7z" --instance ~/fnv --answers answers.json    # {"answers": {"Step/Group": ["Option"]}}
nvmod mods reinstall "Big Installer" --instance ~/fnv                       # again, with its saved answers
nvmod mods reconfigure "Big Installer" --instance ~/fnv --interactive       # change the answers
nvmod rollback --instance ~/fnv                                             # undo the last change
```

Without `--name` the Mod is named after the archive file (`Better Roads-1234-1-0.zip` gives `Better Roads-1234-1-0`
unless you name it). Without `--profile` the Instance's only Profile is used. Every command takes `--json`.

## What happens

- The archive is extracted to a scratch folder first. A path that leaves the folder, a link, or a file past a limit
  refuses the install (exit 2) and leaves the Instance as it was. The limits are `--max-extract-bytes` (default 32 GiB),
  `-entries` (500000), `-entry-bytes` (8 GiB), `-ratio` (500), `-depth` (64), `-operations` (4000000) and
  `-seconds` (30 minutes); a value that is not a number is a usage error (exit 5).
- An archive with a name that Windows cannot hold is refused on every system, and the message names it: one of
  `<>:"|?*`, a dot or a space at the end of a file or folder name, or a device name such as `CON`.
- A wrapper folder, or a `Data` folder, around the files is removed. A plugin file name that does not fit the Windows
  code page is refused.
- The Mod is added enabled at the top of `modlist.txt` (priority 1, the highest), unless `--after <mod>` puts it just
  under that entry or `--position <n>` at that place. Its Plugins are activated in `plugins.txt` (Windows code page)
  and `loadorder.txt` (UTF-8). If the archive name looks like a Nexus Mods file name (`name-modid-version-time`),
  the ids and version go into the Mod's `meta.ini`.
- A Mod of that name already exists: the install is refused (exit 2) unless `--on-conflict` says `replace` (keeps priority,
  enabled state, Plugin states and `meta.ini`; the old folder goes to the trash), `merge` (new files over the folder) or
  `rename` (`<name> 2`, `<name> 3`).
- When the `meta.ini` of the old Mod is there and cannot be read, `replace` and `merge` fail (exit 4) and the old Mod
  stays, because its notes and ids would be lost.
- A FOMOD whose choices can be inferred installs with no questions; the report lists what was chosen and why. When
  a choice cannot be inferred, nothing is written and the command exits 1 with the questions (`--json`: status
  `questions`). `--answers` completes it; wrong answers (too many, an unknown option, bad JSON) are refused with exit 2.
  `--interactive` asks each open group; it cannot be combined with `--answers`.
- The answers are saved as `mods/<name>/.nvmod/fomod-answers.json`. `reinstall` replays them against the archive the
  Mod came from (or `--archive`); `reconfigure` replays them with the answers from `--answers` or `--interactive`.
- A folder is installed whole or not at all: one inside it that cannot be read, or that is nested deeper than 64, refuses
  the install (exit 2) and is named. Links in it are followed.
- `--dry-run` lists the files and writes nothing. A step that fails is rolled back by itself (exit 4); SIGTERM or SIGINT
  does the same. `nvmod rollback` removes the Mod again and restores the three profile files. A backup of the Profile
  is taken first when the newest is over an hour old ([Backups](backups.md)).

## Limits and known faults

- `nvmod rollback` undoes only the last journaled change, and only while it is within the retention described in
  [Undo and trash](undo-and-trash.md).
- The FOMOD game and script extender version conditions are assumed satisfied; the Doctor checks versions.
- The archive and FOMOD code is planned to split into two crates (`nvmod-install` and an archive adapter).

## Where it lives

- Crate: [`nvmod-install`](../../crates/nvmod-install/), the command in
  [`nvmod-cli`](../../crates/nvmod-cli/src/install_mod.rs), the job in `nvmod-api`.
  Component: [nvmod](../components/nvmod.md).
- Tests: `crates/nvmod-install/tests/` (bounded extraction, in-process archives), `crates/nvmod-cli/tests/install.rs`,
  `archives.rs` and `fomod_interactive.rs`.
- Related: [Mod list and priority](mod-list-and-priority.md), [Downloads](downloads.md).
