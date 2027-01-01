# 0006: The engine starts only after an ownership check

- Status: Accepted, with an open part (the offline period; legal review). The legal
  review is done since 2027-01-01; see
  [0063](0063-the-legal-review-is-done.md). The offline period stays open.
- Date: 2026-12-13
- Plan: decision 13; section 7

## Context

The engine plays the game from its data files. A pirated copy has the same files. The owner
wants official builds to run only for people who own the game on a store that sold it.

## Decision

The engine starts only with a valid ownership record.

- Store sign-in lives in Raul (`raul-store-steam`, `raul-store-gog`). `raul account login`
  checks the player's own store account from their machine and writes the record: the store,
  the account id hashed with a per-install salt, the time of the check, and the data folder it
  covers.
- `nvplay-ownership` defines and validates the record. It has no network and no store
  dependencies. Raul and the engine both link it.
- The engine checks the record at every start, including a direct start without Raul. Without
  a valid record it shows only a screen that points to `raul account login`.
- The data folder is tied to the record by verifying its files against the store's manifest or
  GOG's installer checksums.
- A successful check stays valid offline for 30 days by default.
- Tests use a test implementation that cannot be built into release binaries.

No project server is involved and nothing about the player is sent anywhere else.

## Consequences

- The check stops casual piracy and shows intent. It cannot stop a determined person: the
  engine is GPL-3.0 software, anyone may remove the check from their own build, and the GPL
  forbids terms that prohibit that. `LEGAL.md` says so plainly.
- On GOG this is stricter than the original game, which checks nothing.
- Steam sign-in by a third party is tolerated, not an official API. A way to switch methods is
  kept.
- The engine cannot be started from data files alone, also by developers; lab runs go through
  Raul's launch path.

## Alternatives considered

- **No check; require only the data files.** Rejected by decision 13.
- **A project server that vouches for players.** Rejected: it would hold data about players
  and be a single point of failure.
- **Put store sign-in in the engine.** Rejected: the engine would inherit network and store
  dependencies.
