# nvdev-mcp

The MCP server of the development lab. It speaks MCP over standard input and output and
offers one tool per request of [nvdev-lab](../nvdev-lab). It holds no logic: each tool calls
the lab and returns the lab's result struct.

| Tool | Request |
| --- | --- |
| `status` | State of the lab |
| `runs_list` | Stored runs |
| `fixture_generate` | Write a synthetic plugin into the lab store |
| `engine_check` | Ask the engine program to describe itself |

A test fails when the tool list and `RequestKind::ALL` differ.

```text
nvdev-mcp [--store <DIR>] [--engine <FILE>] [--destination remote|local]
```

`--destination` says where tool results go. The default is `remote`: what a tool returns goes
to a model, so the server releases only shareable results. `local` is for a development
session on this machine, which may also receive frames. Frames are never published either
way. No tool of this server returns game-derived output today.

The store and the engine are found as for the `lab` command line: `--store`, then
`RAUL_LAB_STORE`, then `$XDG_STATE_HOME/raul-lab`; `--engine`, then `RAUL_LAB_ENGINE`.

CI calls `lab`, never this server.
