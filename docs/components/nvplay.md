# nvplay

What both a launcher and an engine link: the launch contract between them, the ownership record and install discovery. `nvplay-contract/schemas/` holds the JSON schemas generated from the contract types.

## Crates

| Crate | Role | Does |
| --- | --- | --- |
| [`nvplay-contract`](../../crates/nvplay-contract/) | contract | The protocol between a launcher and an engine program. |
| [`nvplay-testkit`](../../crates/nvplay-testkit/) | testkit | Builders for tests of the `nvplay` family and of everything that uses it. |
| [`nvplay-conformance`](../../crates/nvplay-conformance/) | testkit | The tests that every engine program has to pass. |
| [`nvplay-install`](../../crates/nvplay-install/) | service | Finding and verifying installs of the game. |
| [`nvplay-ownership`](../../crates/nvplay-ownership/) | domain | The ownership record that Raul writes after a sign-in, and the one rule by which Raul and the engine judge it. |

Not crates:

- [`schemas/`](../../crates/nvplay-contract/schemas/): The JSON schemas of the contract, inside `nvplay-contract`.

## Tests

```
cargo nextest run --locked -p nvplay-contract -p nvplay-testkit -p nvplay-conformance -p nvplay-install -p nvplay-ownership
```

The layout is described in [docs/architecture.md](../architecture.md) and [ADR 0047](../adr/0047-flat-crates-folder.md); where each old repository went is in [docs/where-things-go.md](../where-things-go.md).
