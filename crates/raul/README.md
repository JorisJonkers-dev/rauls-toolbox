# raul

The Raul program.

The `raul` binary. All behaviour lives in the library crates; this one wires them. It starts the run log of the command, turns Ctrl-C into a
stop at the next safe point and a second one into an end at once, and gives the jobs the lock of an Instance and the runner that starts programs, which hands them the id of the
run. `logs`, `schema` and help write no run log. `--log-level`, or else `NVMOD_LOG`, says how much of the log also goes
to standard error.

A line for a test.
