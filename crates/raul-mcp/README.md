# raul-mcp

The tool server of Raul: `raul mcp`.

Serves the jobs of the registry over the Model Context Protocol on standard input and output. The player's set reads and plans only;
the lab's set may also change things. No tool takes a parameter that names a file. Progress is forwarded, and a cancel, the end of the
input or a stop of the program ends the jobs before the server ends. See `docs/features/raul-mcp.md`.
