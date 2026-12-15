# raul-jobs

The jobs of Raul and the runner API of the window.

`registry(&Env)` builds the registry of every job (today `game find`). `Runner` starts a job on a thread and gives its run events,
cancel and result as plain data, with a JSON Schema of the events, for the window. To add a job see `docs/components/raul.md`.
