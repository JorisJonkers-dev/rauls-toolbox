# Pinned tools

Summary: list, fetch, verify, trust and run the external tools and data files that `tools.lock.toml` pins, each checked by SHA-256, with `raul tools`; make the small add-on Mods of Raul with `raul addons`.

`raul tools` is how Raul gets and runs something it did not build. The lock file `tools.lock.toml` names each tool,
its version and, per platform, one URL with its SHA-256. A tool is fetched only from that URL, checked before it can run,
kept by content hash in a store, and checked again at every run. `nvmod tools` is the older command for the same lock file
and the same store; it also shows which versions of each tool contract nvmod accepts.

## State

Built, with little in the lock. The shipped lock pins two things: `loot-rs`, which is part of the program and not fetched
(its version is the tag the build depends on), and the LOOT masterlist of the game, a data file that
`nvmod sort --fetch-masterlist` takes ([Load order sorting](load-order-sorting.md)). No program is pinned for download yet:
the lock says that nv-rs and lodwright have published no release with a checksum and an attestation. `fetch`, `trust`
and `run` therefore work on the shipped lock only for the masterlist, and on a lock you give with `--lock` for anything
else.

## How to use it

```sh
raul tools list                                   # each pinned tool and where it stands
raul tools verify                                 # the same; exit 3 when a stored file is not the pinned one
raul tools fetch loot-masterlist-falloutnv        # show what is fetched, ask, fetch, check, store
raul tools trust my-helper 1.2.0                  # say which SHA-256 the download has; nothing is recorded
raul tools trust my-helper 1.2.0 --sha256 <hex>   # record it for the Instance, once you compared the value
raul tools run my-helper -- --version             # run the stored file with these arguments
raul tools run my-helper --time-limit 600 -- in out   # stop it when it still runs after 600 seconds
```

`--instance <name>` says whose confirmed checksums count, else the current Instance. `--lock <file>` takes another lock file,
which is trusted as written. `raul tools run` ends with exit code 1 when the tool does not end with 0, and says the first line
of what the tool wrote to its error output. A tool has no time limit unless you give one, because it may work for hours. One
that reaches the limit is stopped with the programs that it started, and that is a failure. The tool server for models can
list, check and plan a fetch by name, but gets no `--lock` and runs no tool.

The older commands:

```sh
nvmod tools list                                                   # each pinned tool and its state
nvmod tools verify --instance ~/fnv                                # list again; exit 3 if a stored file is corrupt
nvmod tools fetch loot-masterlist-falloutnv                        # fetch from the lock's URL, check, store
nvmod tools trust my-helper 1.2.0 --instance ~/fnv                 # prints the SHA-256 of the download; nothing recorded
nvmod tools trust my-helper 1.2.0 --instance ~/fnv --sha256 <hex>  # record it, once you checked the value
nvmod tools run my-helper --lock ./my.lock.toml -- --version       # run the stored file with these arguments
nvmod tools contracts                                              # the contracts and versions nvmod accepts
```

Common options: `--lock <file>`, `--store <dir>` (else `NVMOD_TOOLS_DIR`, else `nvmod/tools` in the user's data folder),
`--instance <dir>`, `--gh <path>`, `--curl <path>`, `--retry-delay-ms <n>`, `--json`.

## What happens

This is what `nvmod tools` does. `raul tools` follows the same rules in its own words: a tool with a failed check is never
used, and nothing is left of a fetch that failed.

- `list` and `verify` print one row per tool: `linked`, `no-asset` (nothing pinned for this platform), `needs-trust` (no
  pinned checksum and no confirmation), `not fetched`, `verified` or `corrupt`. `verify` exits 3 when a stored file does
  not match its hash; `list` always exits 0.
- `fetch` takes the file only from the lock's URL, checks the SHA-256 before the file is made executable, and, for a
  tool that pins an attestation, checks it against the pinned repository and workflow with `gh attestation verify`. A
  missing `gh` fails closed. A failed check installs nothing (exit 3); a failed download or write installs nothing
  (exit 4); a lock or trust rule that forbids it exits 2. `curl` (7.67 or newer) does the download. When the network
  fails it is tried again three times, and a download that was cut off goes on where it ended. A server that says no,
  such as with 404, is not asked again.
- A third-party tool whose lock entry has no checksum is refused until `trust`. `trust` downloads the file, prints its
  SHA-256 and records nothing; run it again with `--sha256` to record that value in `tools.trust.toml` of the Instance. It
  refuses a tool that already pins a checksum. `trust` needs `--instance`.
- `run` takes the tool by name, finds the stored file by its hash, checks the hash again, and starts it with the words
  after `--`, never through a shell, with a timeout (`--timeout-secs`), an output cap and a scrubbed environment. It refuses a
  tool with no pin, one that is not fetched, and one with no file for this platform.
- A tool that speaks a contract answers `contracts --json`; nvmod uses the highest version both sides list that is not above
  the version the lock records. No common version means the tool cannot be verified (exit 3). nvmod accepts the current and
  the previous version of a contract and refuses a newer one.
- `trust`, like every writing command, takes the Instance lock.

## The add-ons of Raul

```sh
raul addons list             # each add-on, and where it stands in the Profile
raul addons apply --dry-run  # show which ones would change
raul addons apply            # make and update them
```

An add-on is a small Mod that Raul makes on this machine out of a plugin that you have, to put something in it right. There is
one today: a dimmer glow for small lamps. Raul makes it only when its plugin is active in the Profile, puts it in the Mod
list above the Mod of that plugin, and turns its own plugin on. When that plugin changes, `apply` makes the add-on again; when
it is not active any more, `apply` turns the add-on off. One that you turned off or removed stays so. A Mod of the same name
that Raul did not make is left alone, and the command says so and ends with exit code 1. The words `raul-legacy addons` do the
same.

## Limits and known faults

- `raul play` brings the add-ons up to date before the game starts; `raul addons apply` does it without playing.
- The `gh` program must be installed and logged in for tools that pin an attestation.
- `raul tools run` and `nvmod tools run` have no program to run in the shipped lock.
- Known gap: one test that compares the lock's `loot-rs` tag with `Cargo.toml` is ignored, because here `loot-rs` is a path
  dependency and the root manifest carries no git tag.
- A lock file given with `--lock` is trusted as written.

## Where it lives

- Crate: [`nvmod-tools`](../../crates/nvmod-tools/) (lock, acquire, verify, store, trust, contracts; schemas under
  `schemas/`), with [`nvmod-runner`](../../crates/nvmod-runner/) as the one process runner. The jobs:
  [`raul-jobs`](../../crates/raul-jobs/src/tools.rs) (`tools`). The older command is in
  [`nvmod-cli`](../../crates/nvmod-cli/src/tools.rs). The add-ons: [`raul-drivers`](../../crates/raul-drivers/src/addons.rs).
  Component: [nvmod](../components/nvmod.md).
- Tests: in `nvmod-tools` (`src/toolbox.rs` and `tests/contracts.rs` among them); `crates/raul-jobs/src/tools/tests.rs`, where
  nothing is fetched or started; `crates/nvmod-cli/tests/tools.rs` (14 tests, with a fake
  release server).
