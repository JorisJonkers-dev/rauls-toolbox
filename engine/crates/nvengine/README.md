# nvengine

The engine program.

The engine is a program that a launcher drives with the verbs of `nvplay-contract`: `describe`, `check`, `play` and `scene`. It ships no launcher of its own.

Every run except `describe` leaves a run log, which `raul logs` shows. When a launcher starts the engine and logs too, both are one run. Standard output stays as the contract says, and `NVMOD_LOG` sets how much of the log also goes to standard error.

`check` reads the plugins of the launch plan as a game would: it finds their files, builds the table of their records and makes the forms. Everything that is wrong with a plugin is a `log` event with the level `warning`. It has the name of the plugin, and for a record its kind, its id and the subrecord, and nothing that the record says. The game would go on without such a record, so a warning does not change how the check ends. A plugin that no folder of the plan has makes the plan stale (exit code 4).

It does not start the game yet. `play` refuses, because the ownership check does not exist yet and the engine never starts without it. For the same reason a `check` in which nothing else is wrong ends with exit code 3.
