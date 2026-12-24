# raul-jobs

The jobs of Raul and the runner API of the window.

`registry(&Env)` builds the registry of every job. Each family of commands has a file `src/<family>.rs` with a function `family` that
returns its jobs and its groups, and `src/lib.rs` has one line for it. The families of the plan are all there; one without a job shows
nowhere. A new command is an entry in the file of its family.

A job that changes an Instance is made with `on_instance`: it plans and applies under the lock of the Instance, and refuses a plan that is
out of date. `Env` holds what a job needs of the machine: the known Instances and the current one, the locks, and what starts programs.
`load_env` reads the first two from Raul's settings file; the program puts in the other two.

`Runner` starts a job on a thread and gives its run events, the parts of its result, cancel and result as plain data, with a JSON Schema
of the events, for the window. A job that changes something is planned with one call and applied with another. To add a job see `docs/components/raul.md`.
