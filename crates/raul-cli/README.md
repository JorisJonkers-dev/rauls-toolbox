# raul-cli

The command line of Raul.

Parses the player commands. Every GUI action is also a command here.

Builds the command tree at run time from the job registry (`raul-jobs`), next to its own commands `schema` and `mcp`, and `play`, which
says that it is not available yet. A job may also be a group (`sort` next to `sort check`), and a parameter may have a place instead of an
option.

A job that changes something shows its plan, asks, and applies the plan. `--dry-run` stops at the plan and `--yes` does not ask. Without a
terminal to ask on and without `--yes` the job is refused. While a job runs, a terminal shows one line of progress, and the cancel token of
the `Console` stops the job.
