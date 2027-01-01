# Installing a Mod from an archive

Summary: install a Mod from a zip, 7z, rar or tar archive (or a folder) into a Profile, with FOMOD installers, and undo it.

`raul mods install` unpacks an archive into a Mod folder of an Instance, works out which files belong in it, lists the Mod
in the Profile's `modlist.txt` as enabled, activates its Plugins, and builds the prepared mods again. A FOMOD installer
is answered by itself where its XML allows it; otherwise its questions are listed for you to answer. The whole step is
journaled, so it can be undone.

## State

Built. Zip, 7z, rar (RAR4 and RAR5), tar, tar.gz, tar.xz, tar.bz2 and tar.zst are read in process; a folder installs
like an archive. FOMOD installers are read from `fomod/ModuleConfig.xml`. Not covered: password-protected and
multi-volume archives, and other formats (all refused with a message).

## How to use it

```sh
raul mods install "Better Roads-1234-1-0.zip" --name "Better Roads" --dry-run
raul mods install "Better Roads-1234-1-0.zip" --name "Better Roads"
raul mods install "Better Roads-1234-1-0.zip" --name "Better Roads" --on-conflict rename
raul mods install "Pretty Rocks.zip" --after "Better Roads"        # or --position 3
raul mods install "Old Lamps.zip" --other-game                     # also when it is a Mod of the other game
raul mods install "Big Installer.7z"                               # asks the questions, if there are any
raul mods install "Big Installer.7z" --choose "Look/Style=Red" --choose "Extras/Bits=Glow"
raul mods install "Big Installer.7z" --answers answers.json        # {"answers": {"Step/Group": ["Option"]}}
raul mods questions "Big Installer.7z"                             # one step of the installer at a time
raul mods reinstall "Big Installer"                                # again, with its saved answers
raul mods questions --installed "Big Installer" --every-choice     # what was chosen
raul mods reconfigure "Big Installer"                              # asks every question again
raul mods reconfigure "Big Installer" --choose "Look/Style=Blue"   # change an answer
raul instance undo                                                 # undo the last change
```

Without `--name` the Mod is named after the archive file (`Better Roads-1234-1-0.zip` gives `Better Roads-1234-1-0`
unless you name it). Every command takes `--instance <name>` for an Instance other than the current one, `--profile <name>`
for a Profile other than the active one, and `--json`. A command that changes something shows what it would change and asks
`Go on? [y/N]`. `--yes` does not ask, and `--dry-run` shows the plan and stops. An assistant that uses Raul's tool server
cannot name a file of your machine, so it does not get `raul mods install`; it can install an archive that is in the
downloads folder ([Downloads](downloads.md)), and only as a plan.

At a terminal, `raul mods install`, `raul mods downloads install` and `raul mods reconfigure` ask the open questions of the
installer one by one, before they show the plan. Type the numbers of the options (`1` or `1 3`), or press Enter for what is
ticked. An answer that breaks the rule of the question is asked again. At the end you can type the name of a new file for the
answers; `--answers` with that file repeats the install without a question. With `--dry-run` that file is all that is
written, and only when you name one. The answers count as if you had given each with `--choose`.
Without a new answer `reconfigure` asks every question that has a real choice, with the old answers ticked.
Nothing is asked with `--yes` or `--json`, or where nobody can answer: the open questions are listed then (exit 2).

To answer an installer without a terminal, run `raul mods questions <archive>`, add the answer with `--choose` and run it
again, until no question is open. With `--json` the last result is a file for `--answers`. A question or an option with a `=`
in its name goes in quotes of its own: `--choose '"Size=Big/Style"=Red'`.

## What happens

- The archive is extracted to a scratch folder first. A path that leaves the folder, a link, or a file past a limit
  refuses the install (exit 2) and leaves the Instance as it was. The limits are `--max-extract-bytes` (default 32 GiB),
  `-entries` (500000), `-entry-bytes` (8 GiB), `-ratio` (500), `-depth` (64), `-operations` (4000000) and
  `-seconds` (30 minutes); a value that is not a number is a usage error (exit 5).
- The game of the Instance counts: a folder `nvse` for New Vegas, or `fose` for Fallout 3, at the top of an archive is the one of the
  script extender and stays where it is, and the `meta.ini` of the Mod names the game as Nexus Mods does (`newvegas` or
  `fallout3`), so a number of Nexus Mods is one of that game.
- A Mod of the other game is refused (exit 2), with the reasons, and nothing changes. Three things say of which game a Mod is: the
  folder `nvse` or `fose` at its top, without the one of this game; a plugin that has a main file or a DLC of a game as a master;
  and the name of the game in a `meta.ini` in the archive. When something in the Mod is for this game too, such as a plugin
  that needs a master of this game, it is installed, and a line that begins with `note:` says what is of the other one.
  - `--other-game` installs the Mod all the same, with that line. Its `meta.ini` then names the other game, because its number on
    Nexus Mods is one of that game. `reinstall` with the same archive does not ask again. `reconfigure`, and `reinstall` with
    `--archive`, refuse as an install does, unless the `meta.ini` of the Mod names the other game already.
  - In a Profile where `TaleOfTwoWastelands.esm` is active, the files of Fallout 3 are there. Only a folder `fose` is of
    the other game then, and a Mod that has nothing but that folder is refused. Install Tale of Two Wastelands before the Mods for it.
  - Only the files that would be installed count: of an installer with a choice for each game, those that you chose.
  - A setup that installs Tale of Two Wastelands takes the Mods for it. A Mod in a list of Mods is installed as the list says,
    without a question; the [Doctor](doctor.md) names it afterwards.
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
- A FOMOD whose choices can be inferred installs with no questions; the plan lists what was chosen and why. When
  a choice cannot be inferred and nobody is at a terminal, nothing is written and the command is refused (exit 2) with the
  questions, their options and how many of them to choose. `--choose` and `--answers` complete it; `--choose` counts where both answer a question. Wrong
  answers (too many, an unknown option, bad JSON) are refused with exit 2.
- The answers are saved as `mods/<name>/.nvmod/fomod-answers.json`. `reinstall` replays them against the archive the
  Mod came from (or `--archive`); `reconfigure` replays them with the new answers in their place.
- The plan of an install unpacks the archive, and so does the change after your yes: a large archive takes that time more
  than once. When the archive has other files by then, or the plan would be another one for some other reason, the command
  refuses with "the plan is out of date" and changes nothing.
- A folder is installed whole or not at all: one inside it that cannot be read, or that is nested deeper than 64, refuses
  the install (exit 2) and is named. Links in it are followed.
- `--dry-run` lists the files and writes nothing. A step that fails is rolled back by itself (exit 4); SIGTERM or SIGINT
  does the same. `raul instance undo` removes the Mod again and restores the three profile files. A backup of the Profile
  is taken first when the newest is over an hour old ([Backups](backups.md)).

## Limits and known faults

- `raul instance undo` undoes the last journaled change, then the one before it, and only while they are within the
  retention described in [Undo and trash](undo-and-trash.md).
- The FOMOD game and script extender version conditions are assumed satisfied; the Doctor checks versions.
- The archive and FOMOD code is planned to split into two crates (`nvmod-install` and an archive adapter).

## Where it lives

- Crate: [`nvmod-install`](../../crates/nvmod-install/), the rules as jobs in `nvmod-api` (`install.rs`, `fomod.rs`), the
  `raul` commands in [`raul-jobs`](../../crates/raul-jobs/src/packages/install.rs). Component: [nvmod](../components/nvmod.md).
- Of which game a Mod is: `OtherGame` in [`nvmod-core`](../../crates/nvmod-core/src/games.rs), beside the table of the two games. The
  Doctor asks the same function.
- Tests: `crates/nvmod-install/tests/` (bounded extraction, in-process archives), the unit tests of `other_game.rs`, `packages/tests.rs` of
  `raul-jobs`, and `crates/raul/tests/cut_off.rs` for an install that fails or is stopped.
- Related: [Mod list and priority](mod-list-and-priority.md), [Downloads](downloads.md).
