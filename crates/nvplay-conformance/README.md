# nvplay-conformance

The tests that every engine program has to pass, whoever wrote it.

`assert_engine_conforms` starts an engine through a function that the caller gives and checks what `nvplay-contract` asks of it: the description, the exit codes and the event stream, for a plan that is missing, broken, changed, or names a game that is not there. An engine runs it on its own program; Raul runs it on each of its engine adapters.

It depends on the contract and nothing else, so that an engine can use it without what the rest of the `nvplay` test helpers need. This crate is never a normal dependency. List it under `[dev-dependencies]`.
