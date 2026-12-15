# ttwright-store

The SQLite cache of archive files that an install extracts: files stay on disk, which keeps the memory use of a large
install low. The cache file is removed when the cache is dropped.

Part of [ttwright-rs](https://github.com/JorisJonkers-dev/ttwright-rs), a Rust installer for Tale of Two Wastelands and
other MPI packages, a rewrite of [SulfurNitride/TTW_Linux_Installer](https://github.com/SulfurNitride/TTW_Linux_Installer).
The crates are released together with one version number, so use the same version of every `ttwright-*` crate you depend on.
You need your own copy of the games; no game files are included.

Role: `adapter`. It binds `rusqlite`; `ttwright-media` is its caller, so no seam is needed.

GPL-3.0-only.
