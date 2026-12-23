# Mod lists and Nexus collections

Summary: read, plan, export, fetch and install a Mod list, and read a Nexus collection as one (`raul-legacy modlist`, `raul-legacy nexus key`).

A Mod list is a file (`raul-modlist/1`) that names Mods in the order they go in, where to get each one and, for a Mod
with an installer, the choices to answer. Raul carries four lists and reads others from a file. It plans what a Profile
has and lacks, helps you fetch the missing archives, and installs the list from your downloads folder.

## State

The `raul` commands on this page are in `raul-legacy`, the old Toolbox command line, until it and `raul` merge.

Built in the old Toolbox command line (`raul-legacy modlist`, `raul-legacy nexus`). The new `raul` program does not have
these commands yet ([raul-commands.md](raul-commands.md)). `modlist install` places Mods in the list's order; `modlist watch
--install` places a Mod last and not yet in list order (noted in the help as issue 681).

## How to use it

```sh
raul-legacy modlist list                                    # the lists raul carries
raul-legacy modlist show essentials                         # what a list holds, in order
raul-legacy modlist plan my-list.json --instance ~/raul/inst --profile Default    # has and lacks, where to download
raul-legacy modlist fetch my-list.json --open --limit 5 --instance ~/raul/inst
raul-legacy modlist watch my-list.json --install --instance ~/raul/inst            # recognise archives you download
raul-legacy modlist install my-list.json --instance ~/raul/inst --dry-run
raul-legacy modlist export --instance ~/raul/inst --profile Default --id my-list -o my-list.json
raul-legacy modlist nexus https://www.nexusmods.com/newvegas/collections/made-up-slug --save                # read a collection; nothing downloaded
echo "$KEY" | raul-legacy nexus key set                       # the key is read from standard input
```

## What happens

- `list`, `show`, `plan`, `masters`, `fetch`, `nexus` (without `--save`) and `choices` (without `--set`, `--clear`, `--reinstall`)
  write nothing. `plan` reads nothing from Nexus. `show` takes a bundled id or a file; an unknown name is refused (exit 2).
- `export` writes a Profile as a list: Mods in order, enabled state, plugins and, from `meta.ini`, the Nexus ids. A Mod with
  no Nexus id is listed as by hand with a note. A Mod installed from an installer carries its choices. The Instance is only read.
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
- `choices` shows, per Mod, whether the choices are baked (the list's), custom (yours) or asks; `--check` says what does not fit
  its archive. Your answers are saved as the Profile's choices, never into the list.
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
- Crates: [`raul-modlist`](../../crates/raul-modlist/), [`raul-core`](../../crates/raul-core/) (`nexus`), [`raul-cli-legacy`](../../crates/raul-cli-legacy/src/modlist.rs).
- Tests: `crates/raul-cli-legacy/tests/modlist.rs`, `modlist_export.rs`, `modlist_fill.rs`, `modlist_fomod.rs`, `modlist_install.rs`;
  unit tests of `raul-modlist`.
