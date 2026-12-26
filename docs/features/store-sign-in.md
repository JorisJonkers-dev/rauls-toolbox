# Signing in to Steam or GOG

Summary: show once that you own the game, with `raul account login` or on the Settings page of the window, so that the engine of this project starts it.

The engine of this project starts only for somebody who owns the game on a store that sold it. Raul asks that store with your
own account, straight from your machine, and writes the answer down. The original game and the other engines do not need it.

## State

Partly built. Signing in, checking again and signing out work against made-up stores on the machine of a test. Nobody has
tried them with a real account yet. The engine looks at the answer at every start and refuses without one
([engine-check.md](engine-check.md#do-you-own-the-game)), but it starts no game yet.

## How to use it

```sh
raul account login --steam               # shows a QR code for the Steam app on your phone
raul account login --steam --password    # asks for your name, your password and the code of Steam Guard
raul account login --gog                 # shows an address for your browser, and reads the address of the page after it
raul account status                      # who is signed in, which games you own, and until when each Instance starts
raul account renew                       # asks the stores again, for example after you bought a game
raul account logout --steam              # removes the session, after a question
```

In the [window](desktop-window.md), open Settings. Steam and GOG are under Your stores, with the same steps.

An Instance with Tale of Two Wastelands needs New Vegas and Fallout 3. One may come from Steam and the other from GOG: sign in
to both.

## What happens

- Steam: scan the code with the Steam app and say yes there. With `--password` Steam may ask for the code that the app shows,
  or for one that it sends you by mail. Three wrong codes end the sign-in.
- GOG: sign in on the page of GOG in your own browser. The page after it is empty. Copy its address and paste it where Raul asks.
- A password is hidden while you type it, goes to Steam only and encrypted, and is forgotten after that. No password, code or
  pasted address is an argument, and none is in an output, a log or a file.
- Raul keeps the session, which lets it ask again without you: in the keyring of macOS or Windows, and on Linux in the files
  `steam-session` and `gog-session` beside the settings, which only you can read. `RAUL_NO_KEYRING=1` does the same as for the
  [Nexus key](nexus-key.md).
- The answer is in `ownership.json` in the folder with Raul's own data: the store, the games, the time, the copy of the game,
  and a hash of the number of your account. The hash needs the number in the file `account-salt` beside the settings, so nobody
  can find your account with `ownership.json` alone.
- An answer counts for 30 days, also without a connection. After a week the window asks again by itself, and so does `raul play` when it
  starts the engine of this project, beside the game. In the last week you read until which day the game starts. The other
  engines need no answer.
- When you sign in with another account, the answer for the earlier one goes, also when the store cannot be asked at once.
  Its session is no longer on this machine, and at the store it lasts until it runs out or you end it there. To end it at once,
  use `logout` before you sign in again.
- `status` asks no store. It and `renew` exit with 1 when an Instance would not start.
- `logout` removes the session and the answer of that store, so that its games start again only after the next sign-in. Saves
  and settings stay. Steam is told to end the session; at GOG you can end it on the page of your account.
- An assistant that uses the [tool server](raul-mcp.md) has none of these commands.

## When it does not work

| What you read | What helps |
| --- | --- |
| The account does not own the game | Sign in with the account that bought it. A game that your family shares with you counts once you have started it in Steam |
| The check was made for another copy of the game | `raul account renew`: the Instance uses a copy that Raul has not seen before |
| The clock is earlier than at the last start | Set the clock right, or go online and run `raul account renew` |
| Steam wants you to wait | Wait an hour. More tries make it longer |
| The store gave an answer that Raul does not know | Report it. The message has a number and nothing of your account |

## Limits and known faults

- Not tried with a real account: the QR code, the password with each kind of Steam Guard, the page of GOG, a shared game, and how
  long the sessions of the stores last.
- A copy of the game is known by the name, the size and the start of its main file. The files are not held against the
  list of the store yet.
- The record is a readable file without a signature. Whoever edits it gets past the question.
- Raul does not wipe the memory that held a password: until something else takes its place there, a program that may read the
  memory of Raul can find it.
- The Epic Games Store and other stores are not there.

## Where it lives

- Design: [docs/design/sign-in.md](../design/sign-in.md), with the choices that can still change.
- Component pages: [raul](../components/raul.md), [nvplay](../components/nvplay.md).
- Crates: [`raul-jobs`](../../crates/raul-jobs/src/account/) (the commands), [`raul-store`](../../crates/raul-store/) (signing
  in, checking again, signing out), [`raul-store-steam`](../../crates/raul-store-steam/), [`raul-store-gog`](../../crates/raul-store-gog/),
  [`nvplay-ownership`](../../crates/nvplay-ownership/) (the record and its rule).
- Tests: against the made-up store in [`raul-store-testkit`](../../crates/raul-store-testkit/) and made-up servers on this machine.
