# Mod lists and Nexus collections

Summary: read, plan and export a Mod list or a Nexus collection with `raul modlist`, and fetch and install one with the old `raul-legacy modlist`.

A Mod list is a file (`raul-modlist/1`) that names Mods in the order they go in, where to get each one and, for a Mod
with an installer, the choices to answer. Raul carries four lists and reads others from a file. It says what a Profile has
and lacks, and writes a Profile as a list. A list holds names, numbers and pages, and never a file of a Mod.

## State

The new `raul` lists, shows, plans and exports, reads a collection, and shows and keeps the answers for installers. Fetching
the archives and installing a list are still in `raul-legacy`, the old Toolbox command line, which also keeps its copy of the
commands that `raul` has now.

## How to use it

```sh
raul modlist list                                    # the lists that Raul carries, and those saved on this machine
raul modlist show essentials                         # what a list holds, in order
raul modlist show --file my-list.toml                # the same for a list in a file
raul modlist plan essentials                         # what the active Profile has and lacks, and where to get the rest
raul modlist masters essentials                      # plugins that wait for one that is not there; exit 1 when there are any
raul modlist export --output my-list.toml            # write the active Profile as a list; without --output it is printed
raul modlist export --output my-list.toml --id my-list --name "My list" --notes essentials
raul modlist nexus https://www.nexusmods.com/newvegas/collections/made-up-slug --save   # a collection as a list; no download
raul modlist choices essentials --check              # what the installers are answered; exit 1 when an answer does not fit
raul modlist choices essentials --mod paint          # the questions of one Mod, its options and what is chosen
raul modlist choices essentials --mod paint --choose "Look/Style=Blue"                  # your answer; --clear drops it
```

The commands that are still in the old program take the folder of the Instance:

```sh
raul-legacy modlist fetch my-list.toml --open --limit 5 --instance ~/raul/inst
raul-legacy modlist watch my-list.toml --install --instance ~/raul/inst            # recognise archives you download
raul-legacy modlist install my-list.toml --instance ~/raul/inst --dry-run
echo "$KEY" | raul-legacy nexus key set                       # the key is read from standard input
```

A `raul` command takes the name of a list, as `raul modlist list` shows it, or `--file` with a file. It works on the current
Instance and its active Profile; `--instance <name>` and `--profile <name>` name others. `--json` gives everything as data. An
assistant that uses Raul's tool server cannot name a file of your machine, so it only gets the lists by name.

## What happens

- `list`, `show`, `plan` and `masters` read only, and ask no server. A name that no list has is refused (exit 2) with the names
  that there are. A file in the folder of the saved lists cannot take the name of a list that Raul carries.
- `plan` compares by the names of the Mods: one that the Profile lists and whose folder is there is not needed. For each other
  Mod it prints the page or the address, the name of the file, and what the list says about getting it.
- `masters` names each plugin that an active plugin needs and that is not there or not active, and with a list the Mod that
  brings it.
- `export` writes a Profile as a list: the Mods in order, whether they are on, their plugins and, from `meta.ini`, the numbers
  of Nexus Mods. A Mod without such a number is one that a person has to find, and the command names those. A Mod with an installer
  carries its answers; `--notes <list>` keeps what the list that the Profile came from says about them. When the
  saved answers of a Mod cannot be read, the list has none for it and the command names the Mod. A Profile with Tale of Two
  Wastelands gives a list that needs it. The Instance is only read. When the output file is there already, the plan says so.
- `nexus` asks Nexus Mods what a New Vegas collection holds and shows it. With `--save` it becomes a list on this machine; the
  plan says so when a list of that name is replaced. A Mod that the collection calls optional is switched off in the list;
  `--all-enabled` makes a second list, `<name>-all`, with every Mod on. No file of a Mod is downloaded. An API key is not
  needed. One that you saved is sent along in a header, and is in no message, no `--json` and no file.
- `choices` shows each Mod whose installer asks something, and who answers it: the list, you, an install with other answers, or
  nobody yet. A Mod that nobody answers shows up only when its archive is in the downloads folder. `--check` compares the
  answers with the installers. `--mod <id>` shows the questions of one Mod as they follow from the answers. With `--choose` or
  `--answers <file>` your answers are kept for this list and Profile (`.raul/choices/`), never in the list, and count at the next
  install from the list; what you do not name stays as it was. An answer that the installer does not take is refused.
  Your answers for a Mod take the place of all that the list says for it, also when the list changes later.
- In the old program, `fetch` writes nothing.
- `watch` watches your download folders and the Instance's downloads folder and recognises an archive by file name, then
  size, then md5. A match is copied into the Instance's downloads folder; your file stays. `--once` scans and stops;
  `--scan-existing` also takes archives already there; `--fetch` downloads files that have a direct link.
- `fill` fetches the files the list wants from Nexus Mods (a Premium key downloads them; any other answer names each file's page
  for a hand download), then runs `install`. Finished files are not fetched again, so a run is safe to repeat. A file is
  tried three times, each with a fresh link; one that was cut off goes on where it ended. Until a file is whole and checked
  its name ends in `.raul-part`. A stop is heard while a file comes, and removes the part.
- `install` installs each Mod whose archive is in the downloads folder, in the list's order and names; a Mod with no
  archive is reported and left. An installer is answered with the list's recommended choices when they still match;
  otherwise, and with `--fomod ask`, it waits for your choices (`needs-answers`) and the rest goes on. When the list says
  `plugins = loot`, the Plugins are then sorted with loot-rs (`--no-sort` skips that). `--dry-run` writes nothing.
- `enable <list> [--off]` switches on or off the Mods of the list the Profile has, as one change.
- `nexus key set` keeps the key in the OS keyring, or with `--file` in a file only you can read; `NEXUS_API_KEY` overrides
  both. `key status` asks Nexus who the key belongs to (exit 1 when no key is set). The key is never printed or put on a command line.

## Limits and known faults

- The Nexus key is not kept in a secret store on Linux in this build: use `NEXUS_API_KEY` or the key file
  ([raul-core README](../../crates/raul-core/README.md)).
- A Nexus download needs a Premium key; other accounts download by hand.
- `modlist nexus` reads a New Vegas collection only.
- `watch --install` places a Mod last, not at its place in the list.

## Where it lives

- Component page: [raul](../components/raul.md); see also [mod-install.md](mod-install.md) and [downloads.md](downloads.md).
- Crates: [`raul-jobs`](../../crates/raul-jobs/src/modlist.rs) (`modlist`), [`raul-modlist`](../../crates/raul-modlist/), [`raul-core`](../../crates/raul-core/) (`nexus`), [`raul-cli-legacy`](../../crates/raul-cli-legacy/src/modlist.rs).
- Tests: `crates/raul-jobs/src/modlist/tests.rs`, `crates/raul-cli-legacy/tests/modlist.rs`, `modlist_export.rs`, `modlist_fill.rs`, `modlist_fomod.rs`, `modlist_install.rs`;
  unit tests of `raul-modlist`.
