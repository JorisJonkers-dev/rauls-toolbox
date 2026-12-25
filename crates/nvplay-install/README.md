# nvplay-install

Finding and verifying installs of the game.

| Item | Purpose |
| --- | --- |
| `Game` | Which game an install is. It is `nvplay_contract::game::Game`, whose crate also has the names of its files. |
| `Install` | One install: the store it came from, its root folder and its data folder |
| `InstallLocator` | The interface of everything that can find installs |
| `FolderLocator` | Looks only at folders it is given. Store discovery (Steam libraries, GOG) arrives as further locators. |
| `Manifest`, `verify` | A list of files with size and digest, and the check of a folder against it |

This crate reads. It never writes into an install, and it never uploads anything.

## What counts as an install

A folder is an install when it has a child folder named `Data`, compared without regard to case. That is the layout every store ships. Whether the files inside are complete is a separate question, answered by `verify` against a manifest.

## Digests

File digests use the digest of `nvplay-contract` (SHA-256). It finds damaged and changed files. It is not the hash a store publishes: Steam depot manifests use SHA-1 and GOG installers MD5, and those belong to the store crates (docs/adr/0030). `ManifestEntry::digest` names its algorithm; `verify` reports an entry whose algorithm it does not know instead of passing it.
