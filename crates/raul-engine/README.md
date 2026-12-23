# raul-engine

One trait for every engine that Raul can start.

| Item | Holds |
| --- | --- |
| `EngineAdapter` | `describe`, `check` and `play` of one engine. A game that is played ends with the player or with the cancel token. |
| `EngineError` | Why an engine did not do it, with the reasons of the engine, in words for a player |
| `Answer` | Reads the event stream of an engine program and its exit code. The adapters share it. |

An adapter starts a program and translates; it holds no rule about mods or load order. The adapters are crates of their own: `raul-engine-nvengine` is the first. This crate does no input or output.
