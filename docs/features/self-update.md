# Updating Raul

Summary: look for a newer Raul release, download and verify it, install it with a check and a way back (`raul update`).

`raul update` replaces the running install with a newer release from the project's GitHub Releases. Nothing is
downloaded until a command asks for it, and nothing that identifies you is sent.

## State

Built.
A local development build, made from a checkout, is never updated: its commands say so and download nothing.

## How to use it

```sh
raul update check                         # every newer release, with what is new in it; reads the release list only
raul update status                        # can this install update itself? what is downloaded or kept?
raul update download                      # the newest release, or --tag v0.6.0; --allow-older for an older version
raul update install                       # install what was downloaded, check it, roll back if it fails
raul update rollback                      # roll back to the version before the last update
raul update auto on                       # the window's check at start; off until turned on
raul update self-check                    # are the files of this program whole?
```

`download`, `install`, `rollback` and `auto` show what they are about to do and ask first; `--yes` does not ask and `--dry-run`
only shows. Every command takes `--json`. The window has all of them but `self-check`; an assistant has none.

## What happens

- `check` reads the release list and downloads nothing. `download` is the only command that downloads: it checks the files
  against the release's checksums and gets them ready. An older version is refused unless `--allow-older`.
- `install` puts the downloaded version in place, runs `update self-check` on it to see that it starts and works, and rolls back
  at once if it does not. `rollback` rolls back to the version before the last update.
- How an install updates depends on where the program is: a folder holding the program and its checksum list (tarball
  or portable zip), an AppImage file, or a macOS app bundle. An install made by Nix or a system package manager, a folder
  you cannot write to, or an installer is not updated by Raul and says why. On macOS, updates are downloaded from the release
  page for now.
- A refused update command exits 2 with the reason, before anything is downloaded. A download that does not match its checksums
  exits 3, and an update that did not stay exits 4. A mistyped command is a usage error.
- After an update, the first command confirms the new version before it does anything else, or restores the old one
  when files are missing or changed. It says nothing when all is well. When something is wrong it says so on standard
  error and in the [run log](run-logs.md), and the command goes on.
- An `AppImage` is updated only by the program that runs from it. A terminal that is an `AppImage` itself is not touched.
- `self-check [--expect <version>]` is the check a new version runs on itself; it fails for another version than expected.
- `auto on` or `auto off` changes one line of the window's settings, and `status` shows it. The window's check at start is off
  until turned on.

## Limits and known faults

- Only release builds update, and the release page these commands ask is still that of the old Toolbox.
- Two commands at the same moment, right after an update, can make the second one take the new version for one that did
  not finish starting. It then restores the old version; install the update again.
- Downloads use `curl` (7.67 or newer), over HTTPS only; without `curl` a download fails. When the network fails it is tried
  again three times, and a file that was cut off goes on where it ended.
- An update takes a lock file in the install's work folder. A lock left by a process that is known to be gone (the shared
  process check of `nvbase-process`, on Linux, macOS and Windows) is taken over. While its process runs, the update is
  refused ("another update of this install is running"). When nobody can tell, because the system does not say or the
  file holds no process id, the update is refused too and the message names the lock file: it is safe to delete when no
  other `raul` window or command is open. Raul never takes over a lock on a guess.

## Where it lives

- Component page: [raul](../components/raul.md).
- Crates: [`raul-core`](../../crates/raul-core/) (`selfupdate`, `update`), [`raul-jobs`](../../crates/raul-jobs/src/update.rs) (`update`), [`raul`](../../crates/raul/src/main.rs) (the first start).
- Tests: `crates/raul-jobs/src/update/tests.rs` on a made-up install, unit tests of `raul-core` on synthetic folders.
