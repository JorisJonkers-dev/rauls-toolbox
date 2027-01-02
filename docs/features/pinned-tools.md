# Pinned tools

Summary: list, download, verify, trust and run the external tools and data files that `tools.lock.toml` pins, each checked by SHA-256, with `raul tools`; make the small add-on mods of Raul with `raul addons`.

`raul tools` is how Raul gets and runs something it did not build. The lock file `tools.lock.toml` names each tool,
its version and, per platform, one URL with its SHA-256. A tool is downloaded only from that URL, checked before it can run,
kept by content hash in a store, and checked again at every run.

## State

Built, with little in the lock. The shipped lock pins two things: `loot-rs`, which is part of the program and not downloaded
(its version is the tag the build depends on), and the LOOT masterlist of the game, a data file that
`raul sort` takes ([Load order sorting](load-order-sorting.md)). No program is pinned for download yet:
the lock says that nv-rs and lodwright have published no release with a checksum and an attestation. `fetch`, `trust`
and `run` therefore work on the shipped lock only for the masterlist, and on a lock you give with `--lock` for anything
else.

## How to use it

```sh
raul tools list                                   # each pinned tool and where it stands
raul tools verify                                 # the same; exit 3 when a stored file is not the pinned one
raul tools fetch loot-masterlist-falloutnv        # show what it would download, ask, download, check, store
raul tools trust my-helper 1.2.0                  # say which SHA-256 the download has; nothing is recorded
raul tools trust my-helper 1.2.0 --sha256 <hex>   # record it for the Instance, once you compared the value
raul tools run my-helper -- --version             # run the stored file with these arguments
raul tools run my-helper --time-limit 600 -- in out   # stop it when it still runs after 600 seconds
```

`--instance <name>` says whose confirmed checksums count, else the current Instance. `--lock <file>` takes another lock file,
which is trusted as written. `raul tools run` ends with exit code 1 when the tool does not end with 0, and says the first line
of what the tool wrote to its error output. A tool has no time limit unless you give one, because it may work for hours. One
that reaches the limit is stopped with the programs that it started, and that is a failure. The tool server for models can
list, check and plan a download by name, but gets no `--lock` and runs no tool.

## What happens

A tool with a failed check is never used, and nothing is left of a download that failed.

- `list` and `verify` print one row per tool: `linked`, `no-asset` (nothing pinned for this platform), `needs-trust` (no
  pinned checksum and no confirmation), `not-fetched` (not downloaded yet), `verified` or `corrupt`. `verify` exits 3 when a stored file does
  not match its hash; `list` always exits 0.
- `fetch` takes the file only from the lock's URL, checks the SHA-256 before the file is made executable, and, for a
  tool that pins an attestation, checks it against the pinned repository and workflow with `gh attestation verify`. A
  missing `gh` fails closed. A failed check installs nothing (exit 3); a failed download or write installs nothing
  (exit 4); a lock or trust rule that forbids it exits 2. `curl` (7.67 or newer) does the download. When the network
  fails it is tried again three times, and a download that was cut off goes on where it ended. A server that says no,
  such as with 404, is not asked again.
- A third-party tool whose lock entry has no checksum is refused until `trust`, and the refusal ends with that
  command, without the checksum: that is for you to compare. `trust` downloads the file, prints its
  SHA-256 and records nothing; run it again with `--sha256` to record that value in `tools.trust.toml` of the Instance. It
  refuses a tool that already pins a checksum.
- `run` takes the tool by name, finds the stored file by its hash, checks the hash again, and starts it with the words
  after `--`, never through a shell, with an output cap and a scrubbed environment. It refuses a
  tool with no pin, one that is not downloaded, and one with no file for this platform. For the first two it names the
  command that comes first.
- `trust`, like every writing command, takes the Instance lock.

## The add-ons of Raul

```sh
raul addons list             # each add-on, and where it stands in the Profile
raul addons apply --dry-run  # show which ones would change
raul addons apply            # make and update them
```

An add-on is a small mod that Raul makes on this machine out of a plugin that you have, to put something in it right. There is
one today: a dimmer glow for small lamps. Raul makes it only when its plugin is active in the Profile, puts it in the mod
list above the mod of that plugin, and turns its own plugin on. When that plugin changes, `apply` makes the add-on again; when
it is not active any more, `apply` turns the add-on off. One that you turned off or removed stays so. A mod of the same name
that Raul did not make is left alone, and the command says so and ends with exit code 1.

## Limits and known faults

- `raul play` brings the add-ons up to date before the game starts; `raul addons apply` does it without playing.
- The `gh` program must be installed and logged in for tools that pin an attestation.
- `raul tools run` has no program to run in the shipped lock.
- Known gap: one test that compares the lock's `loot-rs` tag with `Cargo.toml` is ignored, because here `loot-rs` is a path
  dependency and the root manifest carries no git tag.
- A lock file given with `--lock` is trusted as written.

## Where it lives

- Crate: [`nvmod-tools`](../../crates/nvmod-tools/) (lock, acquire, verify, store, trust; schemas under
  `schemas/`), with [`raul-runner`](../../crates/raul-runner/) as the process runner. The jobs:
  [`raul-jobs`](../../crates/raul-jobs/src/tools.rs) (`tools`). The add-ons: [`raul-drivers`](../../crates/raul-drivers/src/addons.rs).
  Component: [nvmod](../components/nvmod.md).
- Tests: in `nvmod-tools` (`src/toolbox.rs` among them), and `crates/raul-jobs/src/tools/tests.rs`, where nothing is downloaded
  or started.
