# Changes of the contract between a launcher and an engine

One part for each version of the schemas in `schemas/`, the newest first. Each line names what it is about as `cargo xtask contracts` prints it.

## 2

- `launch-plan.schema.json#/properties/games`: the plan says which games are played: New Vegas, Fallout 3, or both in one. A plan without it is New Vegas and has the same digest as before. An engine that does not know the field refuses a plan with it, because the digest is another one, and so plays no game as the wrong one.
