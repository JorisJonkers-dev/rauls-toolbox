# Updating Raul

Summary: look for a newer Raul release, download and verify it, install it with a check and a way back (`raul update`).

`raul update` replaces the running install with a newer release from the project's GitHub Releases
(`JorisJonkers-dev/rauls-toolbox`, tags `raul-v<version>`). Nothing is downloaded until a command asks for it, and
nothing that identifies you is sent.

## State

Built.
A local development build, made from a checkout, is never updated: its commands say so and download nothing.

## How to use it

```sh
raul update check                         # every newer release, with what is new in it; reads the release list only
raul update status                        # can this install update itself? what is downloaded or kept?
raul update download                      # the newest release, or --tag 0.6.0; --allow-older for an older version
raul update install                       # install what was downloaded, check it, roll back if it fails
raul update rollback                      # roll back to the version before the last update
raul update auto on                       # the window's check at start; off until turned on
raul update self-check                    # are the files of this program whole?
```

`download`, `install`, `rollback` and `auto` show what they are about to do and ask first; `--yes` does not ask and `--dry-run`
only shows. Every command takes `--json`. The window has all of them but `self-check`; an assistant has none.

## What happens

- `check` reads the release list and downloads nothing. Only releases whose tag is `raul-v<version>` count; releases of
  the engine (`nvengine-v<version>`), drafts and pre-releases are skipped. Both products share the list, so it is read
  page by page (50 releases each) until a page holds a release of Raul, at most 10 pages.
- `download` is the only command that downloads: it checks the files against the release's checksums and gets them
  ready. An older version is refused unless `--allow-older`.
- The package for this system is `raul-<version>-linux-x86_64.tar.gz`, `raul-<version>-windows-x86_64.zip` or
  `raul-<version>-macos-universal.tar.gz`. It holds one folder with both programs, `raul` and `raul-desktop`, and
  `INSTALLED-FILES.sha256`, the list of its files; a package with only one of the programs, or without the list, is
  refused. The checksums of the packages are in `SHA256SUMS-linux`, `SHA256SUMS-windows` or `SHA256SUMS-macos`.
- `install` puts the downloaded version in place, runs `update self-check` on the new `raul` to see that it starts and
  works, and rolls back at once if it does not. From the window it also asks the new `raul-desktop` for its version, to
  see that it starts. `rollback` rolls back to the version before the last update.
- A copy is updated by Raul when it is a folder you can write to that has `INSTALLED-FILES.sha256` beside the programs:
  the unpacked tarball or zip, on Linux, Windows and macOS. A copy made by the Windows installer or by `install.sh` has
  no such list, and neither has a macOS app bundle or an AppImage. Those, installs by Nix or a system package manager,
  and folders you cannot write to are not updated by Raul: it says why, naming the release page.
- A power cut during the exchange of the files is ended by the next start of `raul` or of the window, whichever of the
  two is there: the version before the update is restored.
- A refused update command exits 2 with the reason, before anything is downloaded. A download that does not match its checksums
  exits 3, and an update that did not stay exits 4. A mistyped command is a usage error.
- After an update, the first command or the first start of the window confirms the new version before it does anything else, or restores the old one
  when files are missing or changed. It says nothing when all is well. When something is wrong it says so on standard
  error and in the [run log](run-logs.md), and the command goes on.
- `self-check [--expect <version>]` is the check a new version runs on itself; it fails for another version than expected.
- `auto on` or `auto off` changes one line of the window's settings, and `status` shows it. The window's check at start is off
  until turned on.

## Limits and known faults

- Only release builds update.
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
