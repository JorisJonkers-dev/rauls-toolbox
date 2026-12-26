# nvengine

The engine program.

The engine is a program that a launcher drives with the verbs of `nvplay-contract`: `describe`, `check`, `play` and `scene`. It ships no launcher of its own.

Every run except `describe` leaves a run log, which `raul logs` shows. When a launcher starts the engine and logs too, both are one run. Standard output stays as the contract says, and `NVMOD_LOG` sets how much of the log also goes to standard error.

`check` reads the plugins of the launch plan as a game would: it finds their files, builds the table of their records and makes the forms. Everything that is wrong with a plugin is a `log` event with the level `warning`. It has the name of the plugin, and for a record its kind, its id and the subrecord, and nothing that the record says. The game would go on without such a record, so a warning does not change how the check ends. A plugin that no folder of the plan has makes the plan stale (exit code 4).

Both `check` and `play` ask first whether the player owns the game, by the record that the plan names. What a record means is for `nvplay-ownership` to say, which Raul asks too. Without a yes they end with exit code 3, and no plugin, archive or picture of the game is opened. For `play` a window then says what is wrong and what to do in Raul (`src/screen.rs`), when there is somebody who can see one.

It does not start the game yet, so `play` ends with exit code 1 after a yes.

| File | Has |
| --- | --- |
| `src/verbs.rs` | What each verb does, and in which order things are asked |
| `src/ownership.rs` | The record, the clock and the copy of the game for the question |
| `src/screen.rs` | The window for a player without a check |
