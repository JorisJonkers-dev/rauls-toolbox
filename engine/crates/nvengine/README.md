# nvengine

The engine program.

The engine is a program that a launcher drives with the verbs of `nvplay-contract`: `describe`, `check`, `play` and `scene`. It ships no launcher of its own.

It does not start the game yet. `play` refuses, because the ownership check does not exist yet and the engine never starts without it.
