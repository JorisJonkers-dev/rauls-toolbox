# nvplay-ownership

The ownership record and its validation.

The document `Ownership` says which store account owns which games, when that was checked and which data folder it covers. Raul writes it after a sign-in, and the engine reads it at every start. Both ask the same rule, `Ownership::allows`. The crate has no network and no store dependencies, so the engine does not inherit them, and it reads no clock and no disk: the caller gives it the time and the bytes.

| What | Value |
| --- | --- |
| A check is valid for | 30 days, `DEFAULT_OFFLINE_SECONDS` |
| Raul checks again by itself after | 7 days, `RENEW_AFTER_SECONDS` |
| Raul gives notice before the end | 7 days, `NOTICE_SECONDS` |
| A clock may be earlier than the latest time that was seen by | 1 day, `CLOCK_SLACK_SECONDS` |

- There is a record for each store and data folder, so the two games of one Instance may come from two stores.
- The games are those of `nvplay-contract`, which a launch plan names as well.
- A data folder is known by `data_folder_id`: the name, the size and the first 64 KiB of its main file.
- Whoever starts something calls `Ownership::seen` with the time and writes the document when that changed it. A clock that was set back does not extend the period.

How a player signs in is in [docs/design/sign-in.md](../../docs/design/sign-in.md).
