# nvplay-ownership

The ownership record, its file, and the one answer to whether a game may start.

The document `Ownership` says which store account owns which games, when that was checked and which data folder it covers. Raul writes it after a sign-in, and the engine reads it at every start.

Role: `service`. The crate has no network and no store dependencies, so the engine does not inherit them. It reads no clock: the caller gives it the time. `src/disk.rs` is its edge.

| Item | Is |
| --- | --- |
| `answer` | Yes until some day, or why not. Raul and the engine both ask it, so they always say the same |
| `Allowed` | A yes, with the notice that the player reads in the last week |
| `Refused`, `Help` | The reason as the player reads it, and what to do in Raul |
| `RecordFile` | The document on the disk: read, written alone, and `saw` for the time of a start |
| `copy_id` | Which copy of a game a data folder is. It reads the start of the main file and nothing else |

| What | Value |
| --- | --- |
| A check is valid for | 30 days, `DEFAULT_OFFLINE_SECONDS` |
| Raul checks again by itself after | 7 days, `RENEW_AFTER_SECONDS` |
| Raul gives notice before the end | 7 days, `NOTICE_SECONDS` |
| A clock may be earlier than the latest time that was seen by | 1 day, `CLOCK_SLACK_SECONDS` |

- There is a record for each store and data folder, so the two games of one Instance may come from two stores.
- The games are those of `nvplay-contract`, which a launch plan names as well.
- A data folder is known by `data_folder_id`: the name, the size and the first 64 KiB of its main file.
- Whoever starts something calls `RecordFile::saw` with the time. A clock that was set back does not extend the period.
- `Ownership::for_tests` is a record that allows everything. It is there only with the feature `test-record` and debug assertions, so no release takes it. Only `dev-dependencies` may ask for the feature, and `cargo xtask deps` looks after that.
- `answer` asks for the copy last. So nobody opens a file of the game for a player who has never signed in.

How a player signs in is in [docs/design/sign-in.md](../../docs/design/sign-in.md).
