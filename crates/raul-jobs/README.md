# raul-jobs

The jobs of Raul and the runner API of the window.

`registry(&Env)` builds the registry of every job. Each family of commands has a file `src/<family>.rs` with a function `family` that
returns its jobs and its groups, and `src/lib.rs` has one line for it. The families of the plan are all there; one without a job shows
nowhere. A new command is an entry in the file of its family.

A job that changes an Instance is made with `on_instance`. Its plan only reads and takes no lock, and is refused while another command has the
Instance. Its apply takes the lock, plans again, and refuses a plan that is out of date, also one that had read half of another change. A job of `nvmod-api` becomes one of these with `carry` in `src/nvmod.rs`, which brings its progress, its cancel, its error and
its result over.

`Env` holds what a job needs of the machine. `load_env` reads the known Instances and the current one from Raul's settings file. The program
puts in the locks, what starts programs, what fetches files, what tells the free space of a folder, and the folders of Raul's own data and of
the tools with a pinned version.

`Runner` starts a job on a thread and gives its run events, the parts of its result, cancel and result as plain data, with a JSON Schema
of the events, for the window. A job that changes something is planned with one call and applied with another. To add a job see `docs/components/raul.md`.
