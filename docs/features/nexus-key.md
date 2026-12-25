# The Nexus Mods key

Summary: save, check and remove the API key with which Raul asks Nexus Mods (`raul account nexus-key set`, `status`, `clear`).

Raul asks Nexus Mods which files a Mod has and, for a Premium account, downloads them. For that it needs the API key of your
account, which you make on the page of your account at Nexus Mods. Without a key everything else in Raul works.

## State

Built in the new `raul` program. The older command `raul-legacy nexus key` uses the same places and stays until the two command
lines merge. Signing in with a browser is not built.

## How to use it

```sh
raul account nexus-key set                   # asks for the key; paste it and press Enter
raul account nexus-key set < ~/nexus-key     # reads the first line of a file
raul account nexus-key status                # where the key is, and which account it belongs to
raul account nexus-key clear                 # removes the saved key, after a question
NEXUS_API_KEY=... raul account nexus-key status   # a key from the environment, which is not saved
```

| Old | New |
| --- | --- |
| `raul-legacy nexus key set`, `clear`, `status` | `raul account nexus-key set`, `clear`, `status` |
| `raul-legacy nexus key set --file` | set `RAUL_NO_KEYRING=1` for every `raul` command |

## What happens

- The key is the first line of standard input. It is never an argument, because other programs on the machine can read those.
  At a terminal it is shown as you type.
- `set` keeps the key in the keyring of macOS or Windows. This build knows no keyring on Linux, so there the key is in the file
  `nexus-api-key` beside the settings, which only you can read. When the keyring has taken the key, an earlier one in the
  file is removed. When it does not take the key, nothing is saved, and the message says what to do instead.
- With `RAUL_NO_KEYRING=1` no command opens the keyring: `set` uses the file, and a key that is in the keyring stays there.
- `NEXUS_API_KEY` in the environment comes before a saved key. `set` and `clear` say so when it is set, and never change it.
- `status` asks Nexus Mods whether it takes the key, and shows the name of the account and whether it is a Premium one. It
  exits with 1 when there is no key or the key is not taken, and with 4 when Nexus Mods cannot be asked.
- `set` and `clear` also forget the name of the account that the window of the old Toolbox remembers in its settings.
- `clear` removes the key from this machine. The key still works until you revoke it on the page of your account.
- The key is in no output, no `--json`, no message, no log and no bug report. The window can check and remove a key, and the
  tool server for an assistant has none of these commands.
- A key that is not a key (empty, with a space or a quote in it) is refused with exit 5 and not repeated.

## Limits and known faults

- A key that is typed is shown on the screen.
- `status` does not say how many requests are left today; `raul-legacy nexus key status` does.

## Where it lives

- Component page: [raul](../components/raul.md).
- Crates: [`raul-jobs`](../../crates/raul-jobs/src/account.rs) (`account`), [`raul-core`](../../crates/raul-core/src/nexus/) (`nexus`: `key`, `client`, `fetched`, `redact`), [`nvbase-keys`](../../crates/nvbase-keys/) (the places).
- Tests: unit tests at the end of these files, with made-up keys and a fetcher that answers from a list.
