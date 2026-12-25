# Finding the game and the Toolbox settings

Summary: find the game copies on this machine, check the free space, and keep the folders Raul needs (`raul game find`, `raul game space`, `raul config`, `raul-legacy detect`).

Raul finds the player's own copies of Fallout: New Vegas and Fallout 3 (a copy of the original game) and keeps a small
set of folders in one configuration file. Nothing here writes into a game copy.

## State

Built. `raul game find`, `raul game space` and `raul config` are in the new `raul` program; `detect`, an older `space` and an older `config` are in
`raul-legacy`, the old Toolbox command line, until the two merge. Both read and write the same settings file.
`raul game find` looks at the folders it is given with `--path` or, without it, at the game folders of the settings and
the usual places (Steam libraries, GOG, Heroic, Epic manifests, the Wine and Proton prefixes), and needs the game's executable. `raul game get` and `raul game verify` are not built. See [raul-commands.md](raul-commands.md).

## How to use it

```sh
raul game find                           # the settings and the usual places
raul game find --path /path/to/nv-copy   # only this folder: one line per install: folder, game, version, missing DLC
raul game find --path ~/.wine            # a game that was installed in a Wine or Proton prefix
raul game space                          # the free space for the current Instance and its downloads
raul config list                         # the settings of Raul, and the Instances
raul config set game.newvegas /path/to/nv-copy
raul config set instance modded          # the Instance that commands work on
raul config get instance                 # the value and nothing else, for a script
raul config unset game.fallout3
raul-legacy detect                      # every copy found on this machine; --json for a list, --folder <dir> to check one
raul-legacy space --folder ~/raul-data  # free bytes on the storage the folder is, or would be made, on
raul-legacy config list                 # set <key> <value>, get <key>, unset <key>, and --json on every form
```

The keys of `raul config` are `game.newvegas` and `game.fallout3`, the folders of your copies of the games;
`instance`, the name of the current Instance; and `backup.automatic`, `on` or `off`, whether Raul makes a backup by itself
([Backups of a profile](backups.md)).

| `raul-legacy config` | `raul config` |
| --- | --- |
| `game.newvegas`, `game.fallout3` | the same |
| `ttw.package` | name the package: `raul ttw install <package>` ([ttw-install.md](ttw-install.md)) |
| `storage.root` | no key: its Instance is listed by the name `default`, and `raul instance init` makes more |
| `instance`, a folder that cannot be set | the name of the current Instance, which can be set |

## What happens

- `detect` searches Steam libraries (the roots of Linux, the Flatpak Steam, macOS and Windows, and the libraries named in
  `libraryfolders.vdf`), the usual GOG and Heroic folders, and on Windows the Epic manifests. Each folder counts once.
- A copy is a folder that holds the game executable. The report gives the game, the file version from the executable,
  the storefront (`Steam`, `GOG`, `Epic` or `unknown`, from marker files), whether the version is the supported one and
  the DLC masters that are missing. Exit 0 when a copy is found, 1 when none is.
- `raul config list` prints the settings file, every key with its value, and the Instances with their folders; a star marks
  the current one. `raul config get` prints one value, and nothing when it is not set.
- `raul config set` and `unset` show the old and the new value and ask first. A game key must point at a folder with that
  game, and `instance` at an Instance of the list. Only the line of the key changes in the file: comments, the order and
  keys that this version does not know stay. A file that is written in a way that a change of one line does not fit is
  left alone (exit 2), and the message says which line to write. A change that another program made in the meantime is
  never written over.
- `raul-legacy config set` checks the value first and writes the file through a temporary file and a rename, so a failed write keeps
  the old file. A game key must point at a folder `detect` accepts for that game; `ttw.package` must be an installer
  package (or the archive that holds it); `storage.root` must not be a file. A refused value exits 2 and changes nothing.
  `RAUL_CONFIG_DIR` names another configuration folder.
- `raul game space` shows how much is free of how much where the folder of the Instance is and where its downloads are.
  The downloads can be on another storage, through a link; when both are on the same one, it says that they share the free
  space. `--instance <name>` names another Instance, and `--json` gives the bytes. A folder that is not made yet is looked up
  by the nearest one above it. Exit 1 when the free space is not known, because the storage is not in the system's list.
- `raul-legacy space` does the same for one folder that you name.
- `raul game find` takes one or more `--path` folders (repeat the option). Giving a path looks at that folder only. Without
  a path it looks at the game folders of the settings, then at the usual places, one function in `nvplay-install` that reads
  `libraryfolders.vdf` and the Epic manifests. Through the tool server it never takes a path. A folder is an install only when the game's
  executable (`FalloutNV.exe` for New Vegas, `Fallout3.exe` for Fallout 3, any case) is next to the `Data` folder. A `Data`
  folder alone is not an install. The version is read from the executable as data and printed with the game, and so is the DLC
  that the copy lacks, by its main file. With `--json`
  the output is `{"installs":[{"root","game","executable","version","missing_dlc"}],"looked_at":N}`. Exit 0 when an install is found,
  1 when none is (the message is on standard error), 2 when no folder was given and the places are off (a test), 5 for a command line it does not
  understand. The same job is the MCP tool `game_find` for an assistant, which cannot name a folder; see [raul-mcp.md](raul-mcp.md).

- In a Wine or Proton prefix it looks only in the folders where Steam and GOG put the game, below `drive_c`, and reads nothing
  else: a prefix also holds the settings and the saves. The usual prefixes are the one that Steam makes for the game in each
  library and `~/.wine`; `--path` takes another one, as the folder that Proton is given or as the prefix itself.

## Limits and known faults

- `raul game find` and `raul-legacy detect` agree on the executable rule and look in the same kinds of places, but `detect`
  looks in no prefix and accepts an executable without a `Data` folder. Two other finders remain
  (`raul-core` `detect`, `ttwright-api`), to merge when the area moves.
- Only one New Vegas version is marked supported. Fallout 3 copies are never marked.
- No store sign-in and no download of the game exist yet.
- Paths of the search come from the home folder and the environment of the process. The Windows places are read from the
  program-files variables.

## Where it lives

- Component pages: [raul](../components/raul.md) and [nvplay](../components/nvplay.md).
- Crates: [`raul-core`](../../crates/raul-core/) (`detect`, `config`, `space`), [`raul-cli-legacy`](../../crates/raul-cli-legacy/),
  [`raul-cli`](../../crates/raul-cli/), [`nvplay-install`](../../crates/nvplay-install/).
- Tests: unit tests in these crates, `crates/raul-cli-legacy/tests/config.rs` and `game.rs`, the tests of `raul-cli`, and the tests of `nvplay-install` (`locate.rs`, `find.rs`) on folders made by the testkit, which writes a made-up executable with version data.
