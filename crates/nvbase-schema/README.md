# nvbase-schema

Schema version checks for contracts.

A contract carries an integer `schema_version`. A reader accepts the version it knows and the one before it, and refuses a newer one. `check` is that rule.

Two kinds of contract need another rule. Files of the player are read since 1.0, and programs that are updated together need the same version ([docs/design/contracts.md](../../docs/design/contracts.md)). A type that implements `Contract` states its name, its version and its `ReadPolicy`, and `accept` says how many versions a document is behind.

No game knowledge. No dependencies.
