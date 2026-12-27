# nvengine-playground

A small made-up world in which the author of a code mod plays it: without the game, without a window, and one tick at a time.

- `Playground::with_mod` starts a world with a mod that was compiled into the test, `with_program` with the program of one, and `without_mod` with none. `Scene` does the same for a world that has a plugin more, or other limits.
- `place` puts a thing into the room and `activate` uses it. `tick` makes one tick; nothing passes by itself.
- `call` calls a function by its name, of the game or of the mod, and `value` reads what the mod keeps. Both give what came out, and `equals` ends the test when that is something else: on the line of the test, with the tick, both values, and what the mod said until then.
- `log`, `messages` and `cost` say what the mod did.
- `compare` plays the same in two worlds and gives the first tick in which they differ, with everything that differs then. One mod in both has to be the same; when it is not, it takes something from outside of the game.
- `compare_twins` does it for the scripts of a plugin beside a mod that does their work. It looks at what a player can see. What comes exactly one tick later in one of the two is listed and is no difference, because a mod always writes for the next tick.
- `run_tests` runs a program that is itself a test, in any language that can write a mod. Each function of its manifest is one test, in a world of its own.
- A mod that fails, or goes over a limit, ends the test with the tick, the reason and what it did cost.

## How it works

- The room comes from a plugin that `nvsim-testkit` makes and the readers of the game read. Nothing in it is from a game.
- The mod runs in the host of the engine, `nvengine-codemod`, with everything it asks for granted. `with_program` runs it in the sandbox of `nvengine-codemod-wasm`.
- A mod that is compiled into the test has no sandbox around it. Its calls and commands are counted and its steps are not, so only the program shows what a mod costs.
- What a test does between two ticks happens at once and belongs to the next one. What a mod asks for comes with the next tick, also when the test called its function.
- `call` takes the thing on which a function is called as the first argument. A mod gives it as the last one that can be a form, until a mod can call a function on something.
- A whole number is the same as one with a fraction when both are as large. A number and a text are never the same.
- The role of the crate is `testkit`, because its world comes from other testkits. No program that is shipped can depend on it.
- A comparison looks at every store by its digest, and has words for the places, rooms, turns, lights, globals, variables, things held, kept data and events. Another store is named by its id.
- A program that is a test runs in a second host, with the functions of [src/tested/rows.toml](src/tested/rows.toml) and nothing else. It asks for `test.run`, which no game offers. The first thing that goes wrong is why it failed, whatever the program does after it.

The page for authors is [Playing a mod in a test](../../../docs/features/playing-a-mod-in-a-test.md). A test compares its examples with those in `tests/playing/`.

## The world

One room with a player in it. These objects are there: `lamp`, `switch`, `chest`, `person`, `stone`, `coin` and `message`. A mod can subscribe to the events `activated`, `enabled`, `moved` and `placed`. The functions are those of `nvdata-script` that have a body in `nvsim-items`, `nvsim-light`, `nvsim-script` or `nvsim-world`.
