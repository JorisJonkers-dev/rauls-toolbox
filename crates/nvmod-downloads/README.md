# nvmod-downloads

The downloads library of an nvmod Instance: the archives of a downloads folder with their MO2 .meta files, matched to installed Mods, hashed on request.

Role: service. It lists, matches and hashes the archives of a downloads folder. It links no network client, so nothing here is a seam for the network; `hash.rs`, `ops.rs` and `scan.rs` read and write files.

Edge files: `src/hash.rs`, `src/ops.rs`, `src/scan.rs`.

## To tighten

- The matching of an archive to a Mod and the document types in `lib.rs` are pure; the three edge files would shrink to the reads.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-downloads.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
