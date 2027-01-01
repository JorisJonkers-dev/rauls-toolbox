# tally

**tally draws progress bars that nobody updates by hand.** Each Raul project keeps a list of the features it must
have (for a rebuilt program, everything the original does) and its tests say which feature they prove. tally counts
both and draws how far along the project is: built, tested, and passing on Linux, Windows and macOS.

## What it looks like

The picture for [loot-rs](https://github.com/JorisJonkers-dev/loot-rs), redrawn on every change to its main branch:

<p align="center">
  <em>Picture, not carried into this repository: loot-rs features: built, with a test, tested on some OSes and tested on all OSes, per area</em>
</p>

## Why it helps

- 📋 **One list of what matters**: every feature, where it comes from, and its state.
- ✅ **Honest numbers**: a feature counts as tested on all OSes only when a test for it passed on Linux, Windows and macOS.
- 🔒 **No silent drops**: a removed feature or a falling count stops the change until someone says why.

## Where the code came from

A feature whose code came from another project says so with `ported_from = "<source id>"`, on the item or on its group,
and the progress site shows each source with its features and the project's own work apart from them
([the catalogue format](docs/FORMAT.md#where-the-code-came-from)).

## Learn more

- [Using tally](docs/USAGE.md): what it checks, its commands, adding it to a repository, development.
- [The catalogue format](docs/FORMAT.md) and [decisions](docs/adr).

Licence: GPL-3.0-only ([LICENSE](LICENSE)).

A line for a test.
