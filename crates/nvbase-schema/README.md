# nvbase-schema

Schema version checks for contracts.

A contract carries an integer `schema_version`. A reader accepts the version it knows and the one before it, and refuses a newer one. `check` is that rule.

No game knowledge. No dependencies.
