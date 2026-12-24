# Updating Raul

Summary: look for a newer Raul release, download and verify it, install it with a check and a way back (`raul-legacy update`).

`raul-legacy update` replaces the running install with a newer release from the project's GitHub Releases. Nothing is
fetched until a command asks for it, and nothing that identifies you is sent.

## State

The `raul` commands on this page are in `raul-legacy`, the old Toolbox command line, until it and `raul` merge.

Built in the old Toolbox command line (`raul-legacy update`). A local development build, made from a checkout, is never
updated: its commands say so and fetch nothing. Not in the new `raul` program ([raul-commands.md](raul-commands.md)).

## How to use it

```sh
raul-legacy update check                  # reads the release list only
raul-legacy update status                 # can this install update itself? what is downloaded or kept?
raul-legacy update download               # or --tag <tag>; --allow-older for an older version
raul-legacy update install                # install what was downloaded, check it, go back if it fails
raul-legacy update rollback               # back to the version before the last update
raul-legacy update auto on                # the window's check at start; off until turned on
```

Every command takes `--json`.

## What happens

- `check` reads the release list and downloads nothing. `download` is the only command that downloads: it checks the files
  against the release's checksums and gets them ready. An older version is refused unless `--allow-older`.
- `install` puts the downloaded version in place, runs `update self-check` on it to see that it starts and works, and goes back
  at once if it does not. `rollback` goes back to the version before the last update.
- How an install updates depends on where the program is: a folder holding the program and its checksum list (tarball
  or portable zip), an AppImage file, or a macOS app bundle. An install made by Nix or a system package manager, a folder
  you cannot write to, or an installer is not updated by Raul and says why. On macOS, updates are downloaded from the release
  page for now.
- A refused update command exits 2 with the reason, before anything is fetched. A mistyped command is a usage error.
- `self-check [--expect <version>]` is the check a new version runs on itself; it fails for another version than expected.
- `auto` without a word shows the setting; `on` or `off` sets it. The window's check at start is off until turned on.

## Limits and known faults

- Only release builds update.
- Downloads use `curl` (7.67 or newer), over HTTPS only; without `curl` a fetch fails. When the network fails it is tried
  again three times, and a file that was cut off goes on where it ended.
- An update takes a lock file in the install's work folder. A lock left by a process that is known to be gone (the shared
  process check of `nvbase-process`, on Linux, macOS and Windows) is taken over. While its process runs, the update is
  refused ("another update of this install is running"). When nobody can tell, because the system does not say or the
  file holds no process id, the update is refused too and the message names the lock file: it is safe to delete when no
  other `raul` window or command is open. Raul never takes over a lock on a guess.

## Where it lives

- Component page: [raul](../components/raul.md).
- Crates: [`raul-core`](../../crates/raul-core/) (`selfupdate`, `update`), [`raul-cli-legacy`](../../crates/raul-cli-legacy/src/update.rs).
- Tests: `crates/raul-cli-legacy/tests/update_flow.rs`, unit tests of `raul-core` on synthetic folders.
