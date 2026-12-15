# nvmod-deploy

Builds the Staging tree of an nvmod Instance: a hard-link tree of lowercased paths.

Role: service. It writes the staging tree of an Instance to disk, so all but one file are edge files. The plan names it an adapter; it stays a service while `nvmod-backup`, `-conflicts`, `-doctor`, `-journal`, `-sort`, `-install`, `-profile`, `-plan` and `-api` depend on it, because a service may not depend on an adapter.

Edge files: `src/incremental.rs`, `src/lib.rs`, `src/lock.rs`, `src/plan.rs`, `src/records.rs`, `src/stamp.rs`, `src/sweep.rs`.

## To tighten

- Winners come from `nvdata-vfs` (`Plan::build`); the plan only turns its view into links.
- The plan of what to link (`plan.rs`) and the glob rules would be separated from the writes; the writing part becomes an adapter behind a seam owned by those services once `nvdata-vfs` supplies the view.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-stage.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
