# nvdev-lab-cli

The `lab` command line of the development lab. Each subcommand is one request of
[nvdev-lab](../nvdev-lab); this crate only parses arguments and prints.

```text
lab status
lab runs list
lab fixture generate <NAME> [--master <FILE>]... [--master-flag] [--records <N>]
lab engine check
```

`--json` prints the same result structs that the MCP server returns. Without it the output is
a few plain lines.

| Setting | Flag | Environment |
| --- | --- | --- |
| Store folder (outside every git repository) | `--store <DIR>` | `RAUL_LAB_STORE`, then `$XDG_STATE_HOME/raul-lab` |
| Engine program | `--engine <FILE>` | `RAUL_LAB_ENGINE` |
| Game data folder (only "configured or not" is reported) | none | `NVENGINE_GAME_DATA` |

The output goes to the terminal of a local session. CI calls this binary, never the MCP
server.
