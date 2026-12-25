# The downloads library

Summary: list the archives in the downloads folder with their Mod Organizer 2 state, match them to Mods, install and tidy them.

`raul mods downloads` reads the downloads folder of an Instance (by default `<instance>/downloads`). For each archive it
shows the state that Mod Organizer 2 keeps in the `.meta` file beside it (installed, not installed, hidden, unfinished)
and the Mod it matches; `show` adds the Nexus Mods ids and what else is known. It can also install an archive
and hide or forget it. It never uses the network.

## State

Built. Fetching downloads is not part of it (there is no network use here); see
[Mod lists and collections](mod-lists-and-collections.md) for watching download folders.

## How to use it

```sh
raul mods downloads list                       # --downloads <dir> for another folder
raul mods downloads list --hash --json         # with SHA-256 and MD5
raul mods downloads list --unmatched           # archives with no Mod, and Mods with no archive
raul mods downloads show "Fine Grass-777-2-0-1700000000.zip"
raul mods downloads install "Fine Grass-777-2-0-1700000000.zip" --name "Fine Grass"
raul mods downloads hide Other.zip             # raul mods downloads unhide undoes it
raul mods downloads forget Other.zip           # move to the trash
```

Every command takes `--instance <name>` for an Instance other than the current one, and `--json`. A command that changes
something shows what it would change and asks `Go on? [y/N]`; `--yes` does not ask, and `--dry-run` shows the plan and
stops.

A line of `list` looks like `installed     Fine Grass-777-2-0-1700000000.zip -> Fine Grass`: the state, the file and the
matched Mod.

The older command `nvmod downloads` still exists and follows the same rules. It takes the folder of the Instance
(`--instance <dir>`) and does not ask.

## What happens

- A missing `.meta` file is not an error. The archive is listed, its Nexus ids come from the file name when it has the
  Nexus pattern (`name-modid-version-time`), and its state is read from the Mods alone.
- A `.meta` is never written whole. The few keys that nvmod sets (`installed`, `uninstalled`, `removed`) are edited in place,
  so every other byte stays as Mod Organizer 2 wrote it. `hide` and `unhide` edit only the `.meta`.
- `install` is [`raul mods install`](mod-install.md) on the archive (same options: `--profile`, `--name`, `--choose`,
  `--answers`, `--on-conflict`, a place in the Mod list and the extraction limits) and then marks the `.meta`
  installed. When the mark cannot be written, the Mod is installed all the same and the text says why. `raul instance
  undo` removes the Mod again.
- `--hash` reads each file and caches the sums by size and time.
- `forget` moves the archive and its `.meta` to `.nvmod/trash/downloads/<id>`; they stay 14 days, and
  `raul instance trash` shows and clears them ([Undo and trash](undo-and-trash.md)). A move that fails is put back.
  `raul instance undo` does not bring a forgotten archive back: move the file out of the trash yourself.
- A name with a directory part, or a file that is not there, is refused (exit 2). Names are always bare file names.
- A file named `*.unfinished`, or a `.meta` with `paused=true`, shows as `unfinished`. nvmod's own temporary files are
  not listed as archives, and sub-folders are not read. A `.meta` with `removed=true` shows as `hidden`.

## Limits and known faults

- A Mod is matched to an archive by the file that installed it, then by Nexus mod id; when two Mods tie, the first by
  folder name wins.
- After an undo of an install, the `.meta` of the archive still says that it is installed: `list` then shows it as
  `installed`, with no Mod behind it.
- Raul never pauses or resumes a download; that state is only read.

## Where it lives

- Crate: [`nvmod-downloads`](../../crates/nvmod-downloads/), the rules as jobs in `nvmod-api` (`downloads.rs`), the `raul`
  commands in [`raul-jobs`](../../crates/raul-jobs/src/packages/downloads.rs), the older command in
  [`nvmod-cli`](../../crates/nvmod-cli/src/downloads.rs). Component: [nvmod](../components/nvmod.md).
- Tests: unit tests in the crate, `packages/tests.rs` of `raul-jobs` and `crates/nvmod-cli/tests/downloads.rs`.
