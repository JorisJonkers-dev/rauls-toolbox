# nvbase-fetch

One trait for fetching a file from the network. It has no network code of its own: an adapter implements `Fetcher`, and `Asker` for questions to an interface.

Role: `service`. The only input and output is the temporary file (`src/temp.rs`).

| Module | Holds |
| --- | --- |
| `request` | `Url`, which shows only its host because an address can hold a key; `Header`, which never shows its value; `FetchRequest` with a size limit that is not optional; `ResumePoint` |
| `temp` | `TempFile`: the bytes that came so far. It removes itself unless it is accepted or kept, and it only gets its real name when it is accepted |
| `receive` | `Receiver`: the rules that every adapter shares, so that all of them mean the same by too large, cut off, changed and stopped |
| `retries` | `Retries`: tries again what can work a little later, goes on where a download was cut off, and hears a cancel while it waits |
| `ask` | `Asker`: a server that answers a `Question` with a short text, the `Reply`. It gives the status and the headers too, also when the server says no. `ScriptedAsker` is its fake |
| `scripted` | `ScriptedFetcher`: a fake that plays answers one after another and remembers what it was asked |

What may be fetched, from where, how often it is tried and what a wrong digest means to the user stay with the caller.

The design is in [docs/design/raul-and-tools.md](../../docs/design/raul-and-tools.md#fetching).
