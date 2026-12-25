# nvbase-jobs

The uniform shape of a long-running job: progress and outcome.

Every long operation in every component reports `Progress` and ends in an `Outcome`, so one caller can drive them all the same way.

A job that runs until it is stopped, such as one that follows a log, gives its result in `Part`s to the same sink.

No game knowledge. It has the events, the failure kinds and the cancel token every job uses; its only dependencies are `serde`, `serde_json` and `schemars`.

`cancel` is the cooperative stop flag (moved from `nvmod-instance`): `request` sets it, `requested` reads it, `enter` gives one thread its own flag, and `INTERRUPTED` is the reason a stopped step reports. The safe point `step_point`, with its test hooks that read `NVMOD_FAIL_AT` and `NVMOD_PAUSE_AT`, stays in `nvmod-instance`, because it reads the environment.
