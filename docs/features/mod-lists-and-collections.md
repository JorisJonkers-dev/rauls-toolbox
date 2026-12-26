# Mod lists and Nexus collections

Summary: read, plan, export, get and install a Mod list or a Nexus collection with `raul modlist`.

A Mod list is a file (`raul-modlist/1`) that names Mods in the order they go in, where to get each one and, for a Mod
with an installer, the choices to answer. It is for one game: `game = "fnv"` for New Vegas, `"fo3"` for Fallout 3. Raul
carries four lists, and takes others from a file and from a Profile of Mod Organizer 2. A list can be based on other lists and
then holds only what it adds, changes or takes out. Raul says what a Profile has and lacks, and writes a Profile as a list. A
list holds names, numbers and pages, and never a file of a Mod.

## State

Built.

## How to use it

```sh
raul modlist list                                    # the lists that Raul carries, and those saved on this machine
raul modlist show essentials                         # what a list holds, in order
raul modlist show --file my-list.toml                # the same for a list in a file
raul modlist plan essentials                         # what the active Profile has and lacks, and where to get the rest
raul modlist masters essentials                      # plugins that wait for one that is not there; exit 1 when there are any
raul modlist export --output my-list.toml            # write the active Profile as a list; without --output it is printed
raul modlist export --output my-list.toml --id my-list --name "My list" --notes essentials
raul modlist export --output mine.toml --id mine --based-on beautiful   # only what the Profile has otherwise than Beautiful
raul modlist import my-list.toml                     # save the list of another person on this machine
raul modlist import --from-mo2 /games/mo2 --profile Evening   # a Profile of Mod Organizer 2 as a list, without an Instance
raul modlist nexus https://www.nexusmods.com/newvegas/collections/made-up-slug --save   # a collection as a list; no download
raul modlist delete made-up-slug                      # delete a list that --save saved; the Mods from it stay
raul modlist restore made-up-slug                     # bring it back
raul modlist choices essentials --check              # what the installers are answered; exit 1 when an answer does not fit
raul modlist choices essentials --mod paint          # the questions of one Mod, its options and what is chosen
raul modlist choices essentials --mod paint --choose "Look/Style=Blue"                  # your answer; --clear drops it
raul modlist fetch essentials --open                 # download what Raul may download, and open the pages of the rest
raul modlist watch essentials                        # take over what you download, until nothing is missing
raul modlist install essentials --dry-run            # what an install would do; without --dry-run it asks first
raul modlist install essentials --only paint --again # install one Mod again; its files of now go to the trash
raul modlist fill essentials                         # fetch and install in one run; the same command goes on after a stop
raul modlist fill essentials --new-profile           # the same into a Profile of its own, named after the list
raul modlist enable essentials --off                 # switch the Mods of the list off together, and on without --off
```

A `raul` command takes the name of a list, as `raul modlist list` shows it, or `--file` with a file. It works on the current
Instance and its active Profile; `--instance <name>` and `--profile <name>` name others. `--json` gives everything as data. An
assistant that uses Raul's tool server cannot name a file of your machine, so it only gets the lists by name.

## The lists that Raul carries

They are the four lists of the first Raul, for Tale of Two Wastelands in New Vegas. All that was in them is here: every
Mod, group, answer of an installer and note, in the same order. A test keeps it so.

| List | What it is | Based on | Adds | Mods | Groups | Mods with answers for their installer | Missing |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Essentials (`essentials`) | fixes, tools that other Mods need, and speed | | 48 | 48 | 3 | 2 | nothing |
| Vanilla+ (`vanilla-plus`) | that, and menus and conveniences | Essentials | 50 | 98 | 7 | 4 | nothing |
| Beautiful Lite (`beautiful-lite`) | Essentials with light, weather and finer pictures, without the large texture packs | Essentials | 28 | 76 | 7 | 3 | nothing |
| Beautiful (`beautiful`) | all of them, and the whole look | Vanilla+ and Beautiful Lite | 206 | 332 | 39 | 19 | nothing |

Beautiful changes nothing that the lists below it say, and puts eight Mods of Vanilla+ in another place.

The first Raul itself took five Mods out of its lists on 13 December 2026, and they stay out: NVAC, because it hides a
crash for want of memory from the crash logger, and four that a newer Mod replaces (Windows Ambient Light at Night by WALaNE,
Wasted Mojave by Curated Rock LOD, Contrasted LOD Noise by Special Series LODN, and Clean Companion Wheel by Companion
Wheel Extender with Reinvented the (Companion) Wheel).

## A list on top of others

Your own list can be based on one that Raul carries, or on one that you saved. It holds only what you want otherwise, and the
list below stays as it is:

```toml
schema = "raul-modlist/1"
id = "mine"
name = "My Beautiful"
based_on = ["beautiful"]           # one or more lists, by their names

[[removes]]                        # a Mod that you do not want, and why
mod = "conelrad-640"
why = "I like the radio as it was"

[[overrides]]                      # a Mod that you want otherwise: name only what changes
mod = "gear-checklist"
enabled = false
why_off = "not in this game"

[[mods]]                           # a Mod that you add, as in every list
id = "my-lamps"
name = "My lamps"
after = "raul-small-lamp-glow"     # right behind this Mod
source = { type = "manual", url = "https://example.org/lamps" }
```

`raul modlist export --based-on beautiful` writes such a list from a Profile. Every command works on the whole list: the lists
below, with yours on top. `show` names what each list adds, and `show`, `plan` and `install` say from which list a Mod is.

- **Order.** A Mod that goes in later wins a file conflict. What a list adds goes behind everything below, or right behind the
  Mod that `after` names; an empty `after` puts it first. Without `after` it goes behind the one that your list adds before it.
  An `after` in `[[overrides]]` moves a Mod.
- **Two lists below.** A Mod that both have is there once. When one of them changed it, moved it or took it out and the other
  did not, that counts. When both say something of their own, such as two different files, the later one in `based_on` counts and
  Raul says so. Two different Mods that only share an `id` both stay: that of the later list gets another `id`, and Raul names it. At the same place, the Mods of the later one go behind those of the earlier one.
- **The same folder name.** A Mod of your list with the `id` or the folder name of a Mod below takes its place.
- **Answers for an installer** in `[[overrides]]` replace all answers that the lists below have for that Mod.
- **What is gone.** When a newer Raul no longer has a Mod that your list changes or takes out, the rest of your list still
  counts, and `show`, `plan` and `install` name what does nothing any more.
- **Refused** are a list that is based on one that is not here, lists that are based on each other in a circle, and lists for
  different games.
- **An older Raul** (before 26 December 2026) refuses a list with `based_on`. It says that it does not know that field, and
  installs nothing. A list without the new fields is as before for every Raul.

## Lists from other mod managers

`raul modlist import` saves a list on this machine, and the other commands take its name from then on. It makes no Instance and
copies no Mod. What it cannot find out it says, in the plan and in the answer.

| From | How | What the list has |
| --- | --- | --- |
| a list of another person | `raul modlist import <file>` | all that is in the file. A list that it is based on has to be here |
| Mod Organizer 2 | `raul modlist import --from-mo2 <folder>` | the Mods of one Profile in their order, whether they are on, the separators as groups, and for each Mod its page, version, archive and, when it came from one file, the number of that file |
| a collection of Nexus Mods | `raul modlist nexus <link> --save` | what the collection says on Nexus Mods |
| Vortex | through a collection | Raul does not read the files of Vortex, see below |
| Wabbajack | through Mod Organizer 2 | Raul does not read a `.wabbajack` file, see below |

- **Mod Organizer 2.** The folder is the one with `ModOrganizer.ini`; the folders for Mods and Profiles are read where that file
  puts them. The answer names the Mods without a page at Nexus Mods, those without a folder, those with a page and no exact file,
  what Mod Organizer 2 does not manage, and files in the overwrite folder. A list never has a Load order or your answers to the
  installers from there: Raul sorts the plugins and asks the installers again. To take over the Mods themselves, make an Instance
  with [`raul instance import-mo2`](mo2-import.md).
- **`--based-on beautiful`** writes only what that Profile has otherwise than the list, as `export` does. The answers of the list
  for the installers count then.
- **Vortex.** Its public pages name the folder with the unpacked Mods and the folder with its own data, and do not say how that
  data is written, nor where the order of the Mods stands `[documented]`
  <https://github.com/Nexus-Mods/Vortex/wiki/MODDINGWIKI-Users-General-Moving-Vortex-to-a-new-PC>,
  <https://github.com/Nexus-Mods/Vortex/wiki/MODDINGWIKI-Users-General-Managing-File-Conflicts>. So Raul does not guess. Make a
  collection of your Mods in Vortex, publish it, and take it with `raul modlist nexus`.
- **Wabbajack.** Its pages do not say how a `.wabbajack` file is built, only that it holds the changes to files and not the files
  `[documented]` <https://wiki.wabbajack.org/modlist_author_documentation/Pre-Compilation.html>. An installed list is a folder
  with Mod Organizer 2 in it, as the readme of such a list says `[documented]`
  <https://github.com/wabbajack-tools/mod-lists/blob/master/noir/README.md>: let Wabbajack install it, and import that folder with
  `--from-mo2`.

## With our own engine

When the Instance is played with `nvengine` ([`raul engine use nvengine`](launch-and-run.md)), `show` puts the verdict behind
each Mod that Raul knows, and `plan` also says why and what to do:

| It says | What it means for the list |
| --- | --- |
| built in, not needed | the engine does it itself, or has no need of it: you can leave the Mod out |
| works, works in part | the engine reads the files of the Mod. Without the Mod it is not there |
| only with the original game | this engine cannot run it. `raul play --engine original` plays the Profile with the original game |
| not known | nobody has read or tried it |

Raul says nothing about a Mod that is not in its data, such as most quests, places and sounds, and gives their number. The
verdicts are those of the [Doctor](doctor.md), from the same data. A list knows only the numbers and names of the Mods, so the
Doctor, which reads the files that are there, can say more. `show` looks at the current Instance, or at the one that
`--instance` names.

A list can name the graphics that it is made for, with the names of [the settings of the engine](graphics.md):

```toml
[graphics]
style = "enhanced"     # or original
preset = "ultra"       # or low, medium, high
```

Beautiful Lite and Beautiful are made for `graphics.style = enhanced`. `show` and `plan` say so. Raul does not set it, because
the engine keeps its settings itself: choose it there. The original game does not know these settings. A list that is based on
others takes over what it does not say itself.

## What happens

- `list`, `show`, `plan` and `masters` read only, and ask no server. A name that no list has is refused (exit 2) with the names
  that there are. A file in the folder of the saved lists cannot take the name of a list that Raul carries.
- A list is refused in an Instance of the other game, and the message names both games. A list that names no game is for New Vegas.
  The lists that Raul carries are for New Vegas.
- `plan` compares by the names of the Mods: one that the Profile lists and whose folder is there is not needed. For each other
  Mod it prints the page or the address, the name of the file, and what the list says about getting it.
- `masters` names each plugin that an active plugin needs and that is not there or not active, and with a list the Mod that
  brings it.
- `import` saves the list beside the settings, in the place of an earlier one with that name, which the plan says. With `--output` it
  writes a file. `--id` and `--name` give it another name. A name that Raul carries itself is refused.
- `export` writes a Profile as a list for the game of the Instance: the Mods in order, whether they are on, their plugins and, from `meta.ini`, the numbers
  of Nexus Mods. A Mod without such a number is one that a person has to find, and the command names those. A Mod with an installer
  carries its answers; `--notes <list>` keeps what the list that the Profile came from says about them. When the
  saved answers of a Mod cannot be read, the list has none for it and the command names the Mod. A Profile with Tale of Two
  Wastelands gives a list that needs it. The [picks](asset-groups-and-picks.md) of the Profile go along, each as a group of
  files and the Mod of the list that wins it, never as a file; a pick of a Mod that the Profile no longer has stops the export.
  With `--based-on <list>` the new list holds only what the Profile has otherwise than that one, and the plan names the Mods
  that it takes out. The Instance is only read. When the output file is there already, the plan says so.
- `nexus` asks Nexus Mods what a New Vegas collection holds and shows it. With `--save` it becomes a list on this machine; the
  plan says so when a list of that name is replaced. A Mod that the collection calls optional is switched off in the list;
  `--all-enabled` makes a second list, `<name>-all`, with every Mod on. No file of a Mod is downloaded. An API key is not
  needed. One that you saved is sent along in a header, and is in no message, no `--json` and no file.
- `delete` deletes a list that was saved on this machine, after its plan. Raul keeps the file aside and `restore` brings it back; of
  each name only the list that was deleted last is kept, and the plan says so when an earlier one goes for good. `list` names the
  deleted lists. When other saved lists are based on it, the plan names them: they cannot be used until it is back. A list that
  Raul carries is not deleted (exit 2). `restore` is refused while a list has the name again, and both
  stay. The Mods and the archives stay in both cases. `raul instance undo` does not know of it, because a list lies beside the
  settings of Raul and not in an Instance.
- `choices` shows each Mod whose installer asks something, and who answers it: the list, you, an install with other answers, or
  nobody yet. A Mod that nobody answers shows up only when its archive is in the downloads folder. `--check` compares the
  answers with the installers. `--mod <id>` shows the questions of one Mod as they follow from the answers. With `--choose` or
  `--answers <file>` your answers are kept for this list and Profile (`.raul/choices/`), never in the list, and count at the next
  install from the list; what you do not name stays as it was. An answer that the installer does not take is refused.
  Your answers for a Mod take the place of all that the list says for it, also when the list changes later.
- `fetch` gets the archives of the Mods that the Profile lacks, and installs nothing. Raul downloads a file from an address that
  the list names with its checksum, and from Nexus Mods with the key of an account that has Premium. For every other file it
  names the page and says why, in the order of the list; `--open` opens those pages in the browser, 10 at a time or as many as
  `--limit` says. When the list names only the Mod, Nexus is asked for its files, and the one that fits the version, the name or
  the date in the list is taken. A file comes in under a name that ends in `.raul-part` and gets its own name when it is whole
  and has the size and the checksum that the list or Nexus says. A name that leads out of the folder is refused, and a file of
  yours is never replaced. After a stop the same command goes on with what is missing; when Nexus asks to slow down it says so.
- `watch` looks into the downloads folder of your browser and copies each archive that the list wants into the downloads folder of
  the Instance, under the name that the list gives. An archive is known by its checksum, its name, the number of its page, its
  version or its size. One with another size or checksum than the list says is not taken, and the message says what differs
  (exit 1). Your own file stays. `--also <folder>` looks into another folder too, `--once` takes what is there and ends, and
  `--scan-existing` also takes what was there before the watch. No server is asked about the files in your folders.
- `install` puts in each Mod that the Profile lacks and whose archive is in the downloads folder, in the order and under the
  names of the list. An archive that does not have the size and the checksum of the list is not installed. An installer gets the answers
  that `choices` shows; when it asks something else the Mod waits, says what it was asked, and the rest goes on. With `--ask` a
  Mod waits for your own answers where only the list has some. A Mod that the list has switched off goes in switched off. Then
  what is new goes into the groups of the list, and the Load order is sorted by the rules of the masterlist (`--no-sort` leaves
  it). Last, the Mods that the list picks win their groups of files. Exit code 1 when a Mod could not be installed, or the
  groups, the sort or the picks did not come.
- A pick of the list counts as soon as its Mod is in the Profile and switched on; the answer names those that do nothing yet. A
  group in which you picked a Mod that the list does not pick stays yours, and the plan says so. The picks are set when a Mod
  went in, so one that you take away with `raul picks clear` comes back with the next Mod of the list.
- In an Instance without a Profile, `install` and `fill` make one with the name of the list, or with the name that `--profile`
  gives. The plan names it, and it is made only when there is something to install. With `--new-profile` they make one next to the Profiles that are
  there, and use it again when it is there. With several Profiles, `raul profile select` says which one is active, and the answer names
  that command when the new one is not. A Mod whose folder another Profile brought is named and left alone; `raul mods adopt`
  lists it in the new one.
- `install` leaves alone what is there: a Mod that you changed, moved, switched off or added stays as it is, and so does a folder
  that the Profile does not list. `--only <id> --again` installs one Mod again, at the place and in the state that it has.
- `install` can be stopped at any time. Ctrl-C ends it after the step that it is at. When the program was cut off, the next run
  puts the change that was not finished back first, says so in its plan, and goes on. The end is the same as without the stop.
  Each Mod is a change of its own in the history of the Instance, and `raul instance undo` takes back the last one.
- A list that needs Tale of Two Wastelands is refused as long as the Instance has none, before anything is downloaded or
  installed; the message names `raul ttw install`. When its folder is there and the Profile does not list it, `install` lists it.
- `fill` does what `fetch` does and then what `install` does. Before the first download the plan says what keeps a Mod out, as far
  as that can be known without its archive. A file that did not come does not keep the others out. A file that came stays, so
  the same command goes on after a stop, and after you got a file yourself.
- `enable` switches on the Mods of the list that the Profile has, as one change; with `--off` it switches them off. A Mod that the
  list itself has switched off stays off, and the command names it.

## Limits and known faults

- A download from Nexus Mods needs an API key (`raul account nexus-key set`) and an account with Premium. Others download by
  hand. The key goes to Nexus Mods in a header and to no other server, and is in no message, no `--json` and no file of a list.
- `modlist nexus` reads a New Vegas collection only.
- What a list only describes is not done by `install`, and its plan names it: files of a Mod to hide, and files to pick out of an
  archive.
- An archive for which the list gives no size and no checksum is known by its name, so another file of that name goes in, too.
- To know what an installer asks, its archive is unpacked. The plan of a list with large archives takes a while for that.

## Where it lives

- Component page: [raul](../components/raul.md); see also [mod-install.md](mod-install.md) and [downloads.md](downloads.md).
- Crates: [`raul-jobs`](../../crates/raul-jobs/src/modlist.rs) (`modlist`), [`raul-modlist`](../../crates/raul-modlist/), [`raul-core`](../../crates/raul-core/) (`nexus`).
- How lists are put together: `raul-modlist`, `src/stack.rs` (the whole list from its layers) and `src/difference.rs` (the way
  back, from a Profile). The verdicts with `nvengine` are in [`nvmod-catalog`](../../crates/nvmod-catalog/). Mod Organizer 2 is
  read by [`nvmod-mo2`](../../crates/nvmod-mo2/), through `nvmod-api`.
- Tests: `crates/raul-jobs/src/modlist/tests.rs` and the folder beside it; `crates/raul-modlist/tests/`, where `first_raul.rs`
  keeps the lists of the first Raul whole.
