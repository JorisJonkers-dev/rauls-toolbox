# raul-core

The orchestration of Raul: game detection, the setup pipeline and its journal, the configuration and the Nexus identity, the pinned masterlist, the update check and the self-update, and the contracts of Raul's own documents. Terms follow `GLOSSARY.md`.

Tokens are not stored in a secret store on Linux in this build: the Nexus key lives in `NEXUS_API_KEY` or the key file there, because the Secret Service store of `keyring` brings three unmaintained packages (RUSTSEC-2026-0370 to 0372). macOS uses the Keychain and Windows the Credential Manager.

Role: `seeded` (it links `keyring`, which no service may, and most of its files do input and output); sorting it is a Task of its own. Seeded from the old `rauls-trusty-toolbox` repository (ledger `ports/ledger/rauls-trusty-toolbox/raul-core.toml`). See [docs/components/raul.md](../../docs/components/raul.md).
