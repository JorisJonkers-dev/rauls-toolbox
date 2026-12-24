# nvengine-app

The plugin wiring of the engine, and the start of its run log.

Each engine crate exports one plugin group. This crate lists the groups, so adding a feature never edits a long wiring file.

`run_log::start` starts the log of a run with `nvdiag-log`, or joins the run of the launcher that started the engine. It is here because one crate has to do it for the program; every other crate of the engine writes with the `tracing` macros. The folders of the launch plan have a name in the log, such as `$GAME` and `$MODS`, and other paths are hidden.

`nvengine` is a placeholder prefix; the engine has no name yet.
