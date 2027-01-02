# Setting up an Instance in one run

Summary: make an Instance that is ready to play with `raul setup`, and go on after a stop or start again.

`raul setup` makes an Instance from a copy of the game, or from a Profile of Mod Organizer 2, in one run: the Instance and
its first Profile, the engine, Tale of Two Wastelands, your mods, the prepared mods, the Load order, and a check at the
end. It first reads everything you gave it, shows each step and asks. A run that stops keeps what it made, and goes on
later without doing a step twice.

## State

Built. A mod list and the display settings are no part of a setup: [`raul modlist`](mod-lists-and-collections.md) and
[`raul settings`](game-settings.md) come after it.

## How to use it

```sh
raul setup --instance main --folder ~/games/raul-main --game ~/games/fnv   # a new Instance, empty, that plays
raul setup --instance main --game ~/games/fnv                         # one that the settings know, and that is not made yet
raul setup --instance main --game ~/games/fnv --mod roads.zip --mod lights.7z --answers answers.json
raul setup --instance main --game ~/games/fnv --mo2 ~/mo2/fnv --profile Default
raul setup --instance main --game ~/games/fnv --fallout3 ~/games/fo3 --package ttw.mpi
raul setup --instance capital --folder ~/games/raul-capital --game ~/games/fo3   # an Instance of Fallout 3
raul setup --instance main --resume                                   # go on after a stop
raul setup --instance main --restart                                  # remove what a stopped setup made
```

The command shows what it will do and asks `Go on? [y/N]`. `--yes` does not ask, and `--dry-run` shows the plan and stops.
A plan with two mods looks like this:

```
add the Instance `main` in /raul/main to the settings (/home/me/.config/raul/config.toml), as the current one
make the Instance `main` in /raul/main for the Steam copy of the game in /games/fnv
make the empty Profile `Default`
play it with the engine `nv-rs`
install the mod `roads` from /downloads/roads.zip: 41 files, with Roads.esp
install the mod `lights` from /downloads/lights.7z: 12 files
prepare the mods of the Profile, with the add-ons of Raul that go with the mods
sort the Load order by the LOOT rules that Raul pins, version v0.29, which are downloaded first when they are not here
check the Instance, also by the LOOT rules that Raul pins, version v0.29, which are downloaded first when they are not here
```

| Option | Use |
| --- | --- |
| `--instance <name>` | The name of the Instance. Without it, the current Instance. A new one needs a name |
| `--folder <folder>` | Where a new Instance goes. Only for one that the settings do not know: they get its name and this folder |
| `--game <folder>` | The copy of the game, New Vegas or Fallout 3; the program in it says which. It is only read. `raul game find` lists the copies on this machine |
| `--mo2 <folder>` | Import a Profile of this Mod Organizer 2 instance instead of making an empty Instance |
| `--profile <name>` | The Profile to make, or the one to import |
| `--mod <file>` | An archive or a folder to install as a mod. Give it once for each, in the order of the installs |
| `--answers <file>` | The answers to the questions of installers: `{"answers": {"Step/Group": ["Option"]}}` |
| `--package <file>` | The package of Tale of Two Wastelands |
| `--fallout3 <folder>` | The copy of Fallout 3 for the package. Not needed when this machine has one copy |
| `--engine <name>` | `nv-rs` or `original`. Without it `nv-rs` for New Vegas, and `original` for Fallout 3, which `nv-rs` does not play |
| `--sort` | Sort the Load order of an imported Instance too |
| `--copy` | Copy files instead of making hard links |
| `--masterlist <file>` | LOOT rules of your own instead of the ones that Raul pins |
| `--catalog <file>` | A catalogue of script extender plugins for the check, instead of the built-in one |

## What happens

**Before the question.** The plan writes nothing. It refuses what no run could finish: a folder that holds something, a
copy of the game that does not pass the Doctor, an archive that cannot be read, a mod of [the other game](mod-install.md#what-happens), an installer with a question that
`--answers` does not answer, `nv-rs` for a copy of Fallout 3, the package of Tale of Two Wastelands with a copy of Fallout 3 in
`--game`, two archives that would become the same mod, lists of Mod Organizer 2 that contradict each
other, LOOT rules that cannot be read, and a package of Tale of Two Wastelands that Raul does not install. When one of
the files changes between the plan and the yes, the command says that the plan is out of date and writes nothing.

**A new Instance.** When the settings do not know the name, the command is refused and says what to add: a name, and a folder that
fits the copy of the game ([`raul game space --game`](game-discovery.md#what-happens) shows the same with its free space). With `--folder`, the first line of the plan says what the settings get: the name and the folder, and
that this Instance is the current one from then on. A name that the settings have already, and a folder that another
Instance is in, that is inside another Instance or around one, that is inside the copy of the game or that is there already, is
refused before anything is written. The settings are written right before the first step. When that step fails or is
stopped, there is no Instance, and the settings are again as they were. After it, the Instance stays in the settings, so
`--resume` needs only its name. Of two setups that write the settings at the same moment, one is refused. `--resume` and `--restart` take no
`--folder`. After a `--restart` the Instance is still in the settings: set it up again with its name.

**The steps.** They run in the order of the plan. An imported Instance keeps the Load order of Mod Organizer 2, and its
plugins get the file times that go with it, unless you give `--sort`. The LOOT rules are downloaded before the first step, so
without a connection nothing is made. The Instance is locked from the moment it exists until the run ends, so no other
command changes it in between.

**A stop.** Each step that ends is written to a journal in the Instance (`.raul/setup-journal.json`). When you press Ctrl+C or
a step fails, everything that was made stays, and the message says which steps are done and how to go on:

- `--resume` shows the steps that are left and goes on with the next one. No step runs twice, and an install of Tale of Two
  Wastelands goes on where it was. It needs only the Instance: the journal knows what you asked for.
- `--restart` removes the Instance, so that you can start again. It never touches the game or the folder of mod
  Organizer 2; where the Instance has hard links to its files, only the links go.

**What `--restart` refuses.** It removes only what the setup made. It refuses a folder without a journal, an Instance whose
setup is finished, an Instance that is in use, and one where something was added or changed since. The message names the
mods, Profiles or files that are not as the setup left them. Move away what you want to keep, or go on with `--resume`,
which leaves your changes alone.

**The check at the end.** When the Instance does not pass, it stays, and the outcome names what was found. Put that right,
and `--resume` checks again.

Exit codes: 0 the Instance is ready, or removed; 2 refused, nothing changed; 3 the Instance is made and does not pass the
check; 4 a step failed or the run was stopped; 5 the options do not go together (`--resume` and `--restart` take the
Instance and nothing else). With `--json` the outcome has `steps`, each with its `state` (`done`, `done-before`,
`not-needed`, `failed`), `verified`, `findings` and `notes`.

## Limits and known faults

- The setup makes an Instance for `nv-rs` or `original`. Choose `nvengine` afterwards with `raul engine use nvengine`.
- The setup does not get the engine `nv-rs`. Until `raul engine update` has got it, `raul play` refuses and says so. With
  `--engine original` the game can be played at once.
- Each archive is read twice: once for the plan and once for its install.
- An installer that looks for a plugin of Tale of Two Wastelands other than `TaleOfTwoWastelands.esm` is tried in the plan
  without it, so it may still stop the run with a question. Add the answer to the file of `--answers`, and go on with `--resume`.
- After a crash in the middle of a step, `--restart` cannot tell what that step wrote from what you did, so it refuses and
  names the parts. When the crash came in the install of a mod or right after it, `--resume` refuses too, until
  `raul instance undo` has undone the install.
- When something else changes the settings while the first step of a new Instance fails, its name stays in them. The message
  says so, and `raul setup` with only the name makes it.
- `--restart` refuses an Instance whose setup was begun by a Raul that kept no record of what it made.
- A resume does not check again the files of the steps that are done. The check at the end does.
- A stop that arrives while the last step runs is not seen; the run ends as done.

## Where it lives

- Component pages: [raul](../components/raul.md), [nvmod](../components/nvmod.md).
- Crates: [`raul-jobs`](../../crates/raul-jobs/src/setup.rs) (the command), [`raul-core`](../../crates/raul-core/) (`setup`,
  `journal`), [`nvmod-api`](../../crates/nvmod-api/) (the steps).
- Related: [mod-install.md](mod-install.md), [mo2-import.md](mo2-import.md), [ttw-install.md](ttw-install.md),
  [staging.md](staging.md), [load-order-sorting.md](load-order-sorting.md).
- Tests: `crates/raul-jobs/src/setup/tests.rs` and the folder beside it, `crates/raul-core/tests/setup.rs`, `journal.rs` and
  `setup_command.rs`.
