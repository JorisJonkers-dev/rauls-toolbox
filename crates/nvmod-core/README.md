# nvmod-core

Shared types of nvmod: severities, findings, the plain form of a path and the Instance and Profile data model with its schema.

Role: domain. It does no input or output: the file index, the findings and the Instance and Profile data model with its schema. The hard link and the step point of a cancel (`links`, `cancel`) moved to `nvmod-instance`, which does the file work.

## To tighten

- The Instance and Profile schema and their load functions are the documents the plan calls `nvmod-contract`; they would move to that crate when it is made. The file index is gone: every winner of a file path comes from `nvdata-vfs`.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-core.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
