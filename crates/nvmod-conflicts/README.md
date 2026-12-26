# nvmod-conflicts

File-level conflicts between the Mods of an nvmod profile and the virtual Data tree (read only).

Role: service. It reads the Instance and the base copy; `src/base.rs`, the walk of the base copy's folder, and `src/groups/`, the files, textures and meshes of the mods for the groups view, do input and output of their own. It depends on `nvmod-mo2`, `nvmod-instance` and `nvmod-deploy`, which are services, so it cannot be a domain crate yet.

Edge files: `src/base.rs`, `src/groups/gather.rs`, `src/groups/read.rs`.

## To tighten

- Winners already come from `nvdata-vfs` (`vfs_of`); the crate stays a service because `archives.rs` reads archive directories through `nvdata_bsa::read_file` and it depends on services. It keeps no winner rule: the archive axes put the archives of `SArchiveList` in the INI tier and those named like a plugin in the plugin tier, each in load order, with the `.override` files of the Profile beside them, and ask which one wins. `src/groups/gather.rs` orders the archives for the groups view by the same rule (`nvdata_vfs::override_file::weakest_first`).

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-conflicts.toml`). See [docs/components/nvmod.md](../../docs/components/nvmod.md).
