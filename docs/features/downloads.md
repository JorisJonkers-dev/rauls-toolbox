# The downloads library

Summary: list the archives in the downloads folder with their Mod Organizer 2 state, match them to Mods, install and tidy them.

`nvmod downloads` reads the downloads folder of an Instance (by default `<instance>/downloads`). For each archive it shows
the state that Mod Organizer 2 keeps in the `.meta` file beside it (installed, uninstalled, hidden, paused), the Nexus Mods
ids, and the Mod it matches. It can also install an archive and hide or forget it. It never uses the network.

## State

Built. Fetching downloads is not part of it (there is no network use here); see
[Mod lists and collections](mod-lists-and-collections.md) for watching download folders.

## How to use it

```sh
nvmod downloads list --instance ~/fnv                       # --downloads <dir> for another folder; --json
nvmod downloads list --instance ~/fnv --hash                # add SHA-256 and MD5
nvmod downloads list --instance ~/fnv --unmatched           # archives with no Mod, and Mods with no archive
nvmod downloads show "Fine Grass-777-2-0-1700000000.zip" --instance ~/fnv
nvmod downloads install "Fine Grass-777-2-0-1700000000.zip" --instance ~/fnv --name "Fine Grass"
nvmod downloads hide Other.zip --instance ~/fnv             # unhide undoes it
nvmod downloads forget Other.zip --instance ~/fnv           # move to the trash
```

A line of `list` looks like `installed  777  Fine Grass-777-2-0-1700000000.zip  -> Fine Grass`: the state, the Nexus
mod id, the file and the matched Mod.

## What happens

- A missing `.meta` file is not an error. The archive is listed, its Nexus ids come from the file name when it has the
  Nexus pattern (`name-modid-version-time`), and its state is read from the Mods alone.
- A `.meta` is never written whole. The few keys that nvmod sets (`installed`, `uninstalled`, `removed`) are edited in place,
  so every other byte stays as Mod Organizer 2 wrote it. `hide` and `unhide` edit only the `.meta`.
- `install` is [`nvmod install`](mod-install.md) on the archive (same flags: `--profile`, `--name`, `--answers`,
  `--dry-run` and the extraction limits) and then marks the `.meta` installed.
- `--hash` reads each file and caches the sums by size and time.
- `forget` moves the archive and its `.meta` to `.nvmod/trash/downloads/<id>`; they stay 14 days, and
  `nvmod trash` shows and clears them ([Undo and trash](undo-and-trash.md)). A move that fails is put back.
- A name with a directory part, or a file that is not there, is refused (exit 2). Names are always bare file names.
- A file named `*.unfinished`, or a `.meta` with `paused=true`, shows as `paused`. nvmod's own temporary files are
  not listed as archives, and sub-folders are not read. A `.meta` with `removed=true` shows as `hidden`.

## Limits and known faults

- A Mod is matched to an archive by the file that installed it, then by Nexus mod id; when two Mods tie, the first by
  folder name wins.
- nvmod never pauses or resumes a download; `paused` is only read.

## Where it lives

- Crate: [`nvmod-downloads`](../../crates/nvmod-downloads/); the commands in
  [`nvmod-cli`](../../crates/nvmod-cli/src/downloads.rs). Component: [nvmod](../components/nvmod.md).
- Tests: unit tests in the crate and `crates/nvmod-cli/tests/downloads.rs`.
