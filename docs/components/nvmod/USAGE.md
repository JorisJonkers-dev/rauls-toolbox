<!-- Ported-From: nvmod-rs@141f52e5ab966e10cbb69be7448505de7f4777b0 docs/USAGE.md -->
# Using nvmod

The [README](README.md) is the short version. This page has how the old Toolbox used nvmod, the commands of today and the
downloads of the old repository. It came with the code from the repository `nvmod-rs`; nothing is published from here yet.
The program `nvmod` is gone: `raul` does this now.

## Used from the old Toolbox

The **Mods** page of the old Toolbox is nvmod: install a mod from its archive, answer a FOMOD installer's questions in the window,
turn mods on and off, change their priority, remove them, and undo any of it. It takes an automatic snapshot of the
profile before an install or a change to the list.

<p align="center">
  <em>Picture, not carried into this repository: raul's Mods page: the mods with their priority and the selected mod's actions</em>
  <em>Picture, not carried into this repository: Installing a mod with an installer: its questions in raul's window</em>
</p>

The **Load order** page lists the plugins and sorts them with nvmod's sort, which uses
[loot-rs](https://github.com/JorisJonkers-dev/loot-rs) and the LOOT masterlist. raul shows the moves and the
masterlist's messages before anything changes. The Home page's load order check runs nvmod's Doctor.

<p align="center">
  <em>Picture, not carried into this repository: raul's Load order page: a preview of three moves with the masterlist's messages</em>
</p>

Its setup makes the Instance with nvmod's jobs. In this repository `raul` has the commands ([raul commands](../../features/raul-commands.md)).

## The commands

```sh
raul instance init --instance main --folder ~/fnv --game "<game folder>"   # a new Instance from a game copy
raul instance import-mo2 --instance main --folder ~/fnv --mo2 <MO2 folder> --game "<game folder>"
raul mods install <mod archive>                          # a FOMOD installer asks on the terminal
raul mods list
raul mods separator move "Armour" --after "Weapons"      # a group, with all its Mods, as one step
raul mods unlisted --profile New                         # installed Mods this Profile does not list
raul mods adopt "Some Mod" --profile New                 # list one of them (disabled unless --enabled)
raul profile stage                                       # the Profile's data folder
raul sort                                                # the LOOT order; it asks before it writes
raul mods conflicts
raul doctor
raul instance undo                                       # undo the last change
raul instance trash                                      # the size of the trash and what is due to go
raul --help                                              # every command
```

They work on the current Instance; `--instance <name>` names another one. A command that changes something asks first;
`--yes` does not ask, and `--dry-run` only shows.

What a change removes or replaces (a removed Mod, a deleted Profile with its Staging tree, a replaced folder, a
forgotten download, files of Overwrite) is not deleted at once: it moves to `.nvmod/trash` in the Instance, so
`raul instance undo` can bring it back. It is kept for a limited time. Of each profile the newest 20 changes and every
change of the last 14 days can be rolled back; an older change is removed for good, with its files in the trash, the
next time a change completes. A deleted profile and a forgotten download go after 14 days. `raul instance trash` shows the size of the trash and
what is due, `raul instance trash clean` removes that now, and `raul instance trash empty` removes the whole trash (the changes that
put files there can then no longer be rolled back). To keep more or less, put
`{"keep_entries": 20, "keep_days": 14}` with other numbers in `.nvmod/retention.json`.

Other commands handle profiles, plugins, downloads, saves, backups and Overwrite. Every command prints JSON with
`--json`, so scripts never depend on a window. Programs link the `nvmod-api` crate: typed jobs with progress and
cancel, the way `raul` calls them.

Each [release](https://github.com/JorisJonkers-dev/nvmod-rs/releases/latest) of the old repository has the command for Linux x86-64,
Windows x86-64 (portable) and macOS (one binary for Apple silicon and Intel), with `SHA256SUMS`, an SBOM and an
artifact attestation.
