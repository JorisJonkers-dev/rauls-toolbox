# nvplay-contract

The protocol between a launcher and an engine program.

An engine is a program. A launcher drives it with a small set of verbs and versioned documents. This crate is the single definition of that protocol; the engine is its producer. The contract only grows.

| Module | Holds |
| --- | --- |
| `protocol` | Verbs, exit codes, the schema version |
| `invoke` | The command line of each verb, and the stop file |
| `document` | Reading a versioned JSON document: the version is checked before the rest is parsed |
| `events` | The progress stream: one JSON object per line on standard output |
| `describe` | What `describe --json` prints: capabilities and the engine's settings schema |
| `plan` | The LaunchPlan: everything an engine needs to start, and a digest of it |
| `game` | Which game is played, New Vegas, Fallout 3 or both in one, and one table of everything that depends on it |
| `digest` | The digest used by the plan |

## The game

`Game` is the word of the whole project for one of the two games. `LaunchPlan::games` lists the games of a plan, and `LaunchPlan::played` gives the row of the table for them: the first day of a new game, the names of the files, and where the sky is seen from. A plan that does not list any is from before and is New Vegas, with the digest that it always had. A plan for another game has the list in its digest, so an engine from before the list refuses it as changed, and does not play it as New Vegas.

A value that depends on the game goes into this table. The test `tests/one_table.rs` reads the source of the simulation, the engine and the crates between a launcher and an engine, and fails when other code names a game.

## Schemas

The JSON schemas live in `crates/nvplay-contract/schemas/`. They are generated from the types here. The test `tests/schemas.rs` fails when a committed schema is stale. Rewrite them with:

```sh
UPDATE_SCHEMAS=1 cargo nextest run -p nvplay-contract --test schemas
```

## Versions

Every document carries an integer `schema_version`. A reader accepts the version it was built for and the one before it, and refuses anything else.

## Open point

The digest is SHA-256, written as `sha256:<64 hex digits>` (docs/adr/0030). The algorithm name is part of the text; a reader refuses a digest whose algorithm it does not know. Schema version 2 introduced it: version 1 used a non-cryptographic digest and was never released, so a version 1 plan reads but fails its digest check and must be written again.
