# raul-cli

The command line of Raul.

Parses the player commands. Every GUI action is also a command here.

Builds the command tree at run time from the job registry (`raul-jobs`): `game find`, `schema`, `mcp`. `play` and `doctor` are stubs: they parse and say that they are not available yet. The other
player commands of the plan are not present.
