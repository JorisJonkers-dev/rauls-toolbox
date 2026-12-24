# nvengine

The engine program.

The engine is a program that a launcher drives with the verbs of `nvplay-contract`: `describe`, `check`, `play` and `scene`. It ships no launcher of its own.

Every run except `describe` leaves a run log, which `raul logs` shows. When a launcher starts the engine and logs too, both are one run. Standard output stays as the contract says, and `NVMOD_LOG` sets how much of the log also goes to standard error.

It does not start the game yet. `play` refuses, because the ownership check does not exist yet and the engine never starts without it.
