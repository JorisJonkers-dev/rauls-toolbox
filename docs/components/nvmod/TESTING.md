<!-- Ported-From: nvmod-rs@141f52e5ab966e10cbb69be7448505de7f4777b0 docs/TESTING.md -->
# Testing

`cargo xtask check nvmod` runs the checks and tests of the nvmod crates. The rules for tests in this repository are in
[docs/testing.md](../../testing.md). Tests build every file they need in code with `nvmod-testkit`; no game or mod file is
ever committed.

## Feature catalogue

`catalogue/nvmod/` lists what nvmod promises: the areas (Instance, Mods, Staging tree, Plugins, Doctor, backups and
import, running programs, external tools, the library and command line, file readers), their groups (one TOML file
each) and the items in them, with a state (`implemented`, `missing`, `deferred`, `n/a`; `gated` marks an item that
needs something CI does not have). The catalogue follows no upstream program, so it has no reference lists.

Tests say which items they prove, and only what they assert on:

```rust
use nvmod_testkit::{covers, ids};

#[test]
fn an_overlay_entry_is_recognised_and_marked_as_user() {
    covers(&[ids::doctor::nvse::OVERLAY]);
    // ...
}
```

The files `catalogue/nvmod/covers.d/*.tsv` say it for tests that do not, such as those of the commands of `raul`.

`crates/nvmod-testkit/build.rs` writes the `ids` module from the catalogue, so a wrong or removed id does not compile.
Every crate's tests reach it through `nvmod-testkit`. To change an item's state edit its catalogue file; to rename
one, keep the old id in `aliases`; an item that goes away keeps its entry with `retired`.

How the check and the reports work is the same for every product: see [docs/testing.md](../../testing.md#feature-catalogues)
and [feature catalogues](../../features/feature-catalogues.md).
