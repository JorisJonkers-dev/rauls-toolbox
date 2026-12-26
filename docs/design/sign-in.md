# Signing in to a store

The engine starts only for a player who owns the game on a store that sold it ([ADR 0006](../adr/0006-the-engine-starts-only-after-an-ownership-check.md), [PLAN.md](../PLAN.md) section 7). This page says what a player does for that, what Raul keeps, and what happens when something goes wrong. The code is in `raul-store`, `raul-store-steam` and `raul-store-gog`; the rule itself is in `nvplay-ownership`.

## What a player does

| Way | In a terminal | In the window: Settings, Your stores |
| --- | --- | --- |
| Steam with the app | `raul account login --steam` draws a QR code. Scan it with the Steam app on your phone and say yes there | Sign in to Steam shows the same code |
| Steam with a password | `raul account login --steam --password` asks for the account name and the password, then does what Steam asks: a code from the app, a code from a mail, or a yes in the app | The same three questions, one at a time |
| GOG | `raul account login --gog` shows an address. Sign in there, in your own browser, and paste the address of the empty page that GOG ends on | Sign in to GOG opens the browser; paste the address into the field |
| See how it stands | `raul account status` | The same lines, always there |
| Check again now | `raul account renew` | Check again |
| Sign out | `raul account logout --steam` or `--gog` | Sign out |

After a sign-in Raul asks the store which of the two games the account owns, New Vegas and Fallout 3, and writes that down for the folder of every game it knows from your Instances. An Instance with both games in one needs both; one may come from Steam and the other from GOG. Without an Instance Raul signs in all the same, and the check is written down by the next `raul account renew` or start.

Nothing more is asked for 30 days. When a check is older than 7 days, `raul play` and the window check again by themselves, without a question and without holding up a start. In the last 7 days a notice names the day on which the check ends.

## What is kept, where and how long

| What | Where | How long |
| --- | --- | --- |
| Password, code, pasted address | Nowhere. Sent once, to the store that it is for | Until the question is answered |
| Session token of the store | The keyring of macOS or Windows; on Linux a file beside the settings that only you can read, like the [Nexus key](../features/nexus-key.md) | Until you sign out, or the store ends it |
| The check: store, time, folder, games, and a hash of the account number | `ownership.json` in Raul's data folder | Valid for 30 days |
| The random number that goes into that hash | `account-salt` beside the settings, readable by you only | Always, so that the hash stays the same |

- The hash cannot be turned back into the account without that number, so `ownership.json` alone tells nobody who you are.
- A folder is known by the name, the size and the first 64 KiB of the main file of the game in it. You may move it. Mods do not change it.
- `ownership.json` also has the latest time that Raul has seen, so a clock that is set back does not add days.
- No server of this project takes part, and nothing goes to anyone but the store.
- The record is an honest answer and no lock. It is a readable file without a signature, so whoever edits it, or copies it with the game to another computer, gets past the question. The engine is open source, so a signature would stop nobody who wants to.

## What goes wrong

| What happens | What the player reads | What still works |
| --- | --- | --- |
| Wrong password | Steam does not take this name and password | Nothing was saved; try again |
| Wrong or late code | That code is wrong or too old, and the question comes again | The sign-in goes on, three times at most |
| Nobody answers, or the QR code runs out | The time for this sign-in is over | Nothing was saved |
| Too many tries | Steam wants you to wait before the next try | An earlier check |
| The account does not own a game | This account does not own Fallout 3, by name | A game that it does own |
| No connection | Steam cannot be reached | An earlier check of the same account, until its last day |
| The store ended the session | Sign in again | An earlier check, until its last day |
| The check ran out | The day it ended, and `raul account login` | Saves and settings stay as they are |
| The clock is more than a day earlier than before | Set the clock, or check again | The next check puts it right |

Family Sharing: Steam tells Raul only of shared games that were started once in Steam. The message for a game that is not found says that, and asks to start it there once.

## How Raul asks

```mermaid
flowchart LR
  JOB[account login, renew, logout] --> USE[raul-store: sign in, renew, sign out]
  USE --> SEAM{{GameStore}}
  SEAM -.-> STEAM[raul-store-steam]
  SEAM -.-> GOG[raul-store-gog]
  SEAM -.-> MADE[raul-store-testkit]
  USE --> RULE[nvplay-ownership]
  ENGINE[the engine] --> RULE
  STEAM --> ASK{{Asker of nvbase-fetch}}
  GOG --> ASK
```

- **Steam** has a sign-in service that is asked over HTTPS, `IAuthenticationService`, and `IPlayerService/GetOwnedGames` for the games. Valve documents the second; the first is in its public list of interfaces without a text. New Vegas is app 22380 or 22490, Fallout 3 is 22300 or 22370.
- **GOG** has the sign-in page of its own client, with the identity that the public [description of its interface](https://gogapidocs.readthedocs.io/) gives for it.
- **A start does not wait for a store** while an earlier check still counts: it reads one file, and a new check goes on beside the game. It waits only when the engine would refuse to start without a new one.

## The made-up store cannot reach a release

- It is `raul-store-testkit`, a crate with the role `testkit`. `cargo xtask deps` refuses such a crate among the dependencies of anything that ships, and a test puts it there and sees that refusal.
- The addresses of Steam and GOG are constants. Another address can be given only in the tests of the adapters themselves, in code that a normal build does not have. There is no setting and no variable for it.
- The rule has no third store: a record that names one is not read.

## Why Steam is not asked through steamroom

PLAN.md names the library [steamroom](https://docs.rs/steamroom). Version 0.3.0 and the two others that speak the same protocol do not pass the checks of this repository, tried on 2026-12-26 with its `deny.toml`:

| Crate | New packages | `cargo deny` |
| --- | --- | --- |
| steamroom 0.3.0 | 184 | Fails: RUSTSEC-2023-0071 in `rsa` 0.9, for which 0.10 is the correction, and older versions of `zip` |
| steam-vent 0.5.0 | 153 | Fails: RUSTSEC-2023-0071, RUSTSEC-2024-0437, and two licences |
| steamguard 0.19.0 | 141 | Fails: RUSTSEC-2023-0071, and one licence |
| `rsa` 0.10.0 alone | about 20 | Passes |

steamroom has a type for the list of licences but no ready call to read it. Signing in and asking for the owned games needs seven requests over HTTPS, so Raul makes those itself, through the network seam it has, and uses `rsa` 0.10 for one thing: Steam wants the password encrypted with a key it hands out. The download of a game is a task of its own and still needs steamroom or SteamCMD. When steamroom passes, it can take this place behind `GameStore` without a change to a job.

## Choices for the owner

| Choice | Taken | The other way |
| --- | --- | --- |
| The library for Steam | None: HTTPS through our own seam, with `rsa` 0.10 | steamroom, once it no longer pulls in RUSTSEC-2023-0071 |
| What Steam shows first | The QR code, for which no password is typed into Raul | Name and password first |
| How Raul names itself to Steam | A device called "Raul", of the kind of the mobile app, because only that kind can be renewed over HTTPS | Another kind, with a sign-in every day |
| The GOG identity | The one of GOG's own client, as other open programs use it | Ask GOG for one |
| Family Sharing | Counts when Steam lists the game | Only games that the account bought |
| A clock that is set back | One day of slack, then a new check | No slack |
| The record | A readable file. Whoever edits it gets past the question | Sign it with a key in the keyring, which the engine then has to open at each start |
| The folder | Known by its main file. The files are not yet held against the manifest of the store | Verify every file, when the download exists |
