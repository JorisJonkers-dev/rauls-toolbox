# raul-ui-model

The toolkit-free view model of the Raul window: the pages, the wizard state machines, the command palette and keymap, the job table, and the mapping of the setup event stream onto wizard state. Every type is plain data and every transition a pure method, so the behaviour is tested without a window. The window itself (`raul-gui`) is not in this repository yet.

Role: service; `src/pages/ttw.rs` (the home folder lookup) is its edge. Seeded from the old `rauls-trusty-toolbox` repository (ledger `ports/ledger/rauls-trusty-toolbox/raul-ui-model.toml`). Its tests read the fixtures in `crates/raul-drivers/contracts/`. See [docs/components/raul.md](../../docs/components/raul.md).
