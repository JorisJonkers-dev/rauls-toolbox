# nvdev-testctl-proto

Wire types of the engine test-control channel: the lab sends a command, the engine answers.
The crate holds serde types only, no transport and no logic, so the engine can link it behind
its `testctl` feature without linking the lab.

The channel carries one JSON object per line. Each request has an `id` that the response
echoes. Commands are a closed list: there is no command that evaluates text or writes a
free-form field. The design is in section 14.4 of [docs/PLAN.md](../../docs/PLAN.md).

A change to a type here changes the protocol. Raise `PROTOCOL_VERSION` with it.
