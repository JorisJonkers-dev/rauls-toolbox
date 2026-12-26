# nvengine-playground

A small made-up world in which the author of a code mod plays it: without the game, without a window, and one tick at a time.

- `Playground::with_mod` starts a world with a mod that was compiled into the test, `with_program` with the program of one, and `without_mod` with none. `Scene` does the same for a world that has a plugin more, or other limits.
- `place` puts a thing into the room and `activate` uses it. `tick` makes one tick; nothing passes by itself.
- `log`, `messages` and `cost` say what the mod did.
- A mod that fails, or goes over a limit, ends the test with the tick, the reason and what it did cost.

## How it works

- The room comes from a plugin that `nvsim-testkit` makes and the readers of the game read. Nothing in it is from a game.
- The mod runs in the host of the engine, `nvengine-codemod`, with everything it asks for granted. `with_program` runs it in the sandbox of `nvengine-codemod-wasm`.
- A mod that is compiled into the test has no sandbox around it. Its calls and commands are counted and its steps are not, so only the program shows what a mod costs.
- What a test does between two ticks happens at once and belongs to the next one.
- The role of the crate is `testkit`, because its world comes from other testkits. No program that is shipped can depend on it.

## The world

One room with a player in it. These objects are there: `lamp`, `switch`, `chest`, `person`, `stone`, `coin` and `message`. A mod can subscribe to the events `activated`, `enabled`, `moved` and `placed`. The functions are those of `nvdata-script` that have a body in `nvsim-items`, `nvsim-light`, `nvsim-script` or `nvsim-world`.
