# raul-engine-nvengine

Starts an engine program that speaks `nvplay-contract`, which `nvengine` does. It passes the launch plan on as it is.

- The plan is written to a folder of its own in the work folder and removed when the program ends.
- A stop first creates the stop file, when the engine takes one, so that the game can save. A game that still runs half a minute later is ended. On Windows a program without a window cannot be asked to end in another way, so only an engine that takes the stop file can save there.
- `check` and `play` ask the engine first what it can do, so an engine that lacks one is not started for it.

The tests run on a small engine that is in the test itself, on every system.
