# The Raul tool server

Summary: `raul mcp` serves the jobs of the registry to an assistant over the Model Context Protocol, read and plan only, never a file path.

`raul mcp` runs a tool server on standard input and output. An assistant that speaks the Model Context Protocol lists the
tools and calls them. The tools are the jobs of the same registry as the command line, so a job added once is on both.

## State

Built for three read-only tools: `doctor`, `game_find` and `verify`. The player's tool set reads and plans: it never offers a job that changes something.

## How to use it

```sh
raul mcp                 # the player's tool set, the default
raul mcp --tools player  # the same, spelled out
raul schema game_find    # the request and outcome schemas of a tool
```

A build with the feature `lab`, for work on this repository, also takes `--tools lab`: the tools of the
[development lab](lab.md).

Add `raul mcp` as the command of an MCP server in the assistant's settings. The server ends when its input ends, and on Ctrl-C.
It first asks the jobs that still run to stop at a safe point and waits for them.

## What happens

- `tools/list` returns each job that has the MCP face, belongs to the player's set and changes nothing. Each tool has the
  name of the job (`game_find`), the summary and help of its spec, and an input schema made from its request type.
- A parameter that names a file or a folder is never in the schema and is refused when given: an assistant names things by id,
  never by path. `game find` takes its folders from the settings of the player and the usual places (Steam, GOG, Heroic, Epic),
  so called through MCP it looks there only. `doctor` and `verify` name an Instance and a Profile by name.
- A job that changes something is reached by its plan only: for each such job in the set the server lists a read-only tool
  `<name>_plan` that returns what would change and a token, and changes nothing. No tool of the player's set applies a plan. No such
  job exists yet.
- A job runs in the process. While it runs, progress goes to the assistant when it asks for it, and a cancel from the
  assistant stops the job.
- A job that finishes with a problem (for example, no install found) is a tool result with the outcome, not a protocol error.
  A request the job cannot read is a protocol error (`invalid params`); a refusal, a failure or a cancel is a tool error with
  its text.
- When another job has to come first, the error says so. A job of the player's set that changes nothing is named as a tool with its
  arguments; any other one is given as the command that the player runs in a terminal. A path in it
  is not told, only that the command needs one.
- A call for a tool that does not exist, belongs to another set or changes something is refused and nothing runs.

## Limits and known faults

- The tool `verify` does not take a catalogue or a Proton program yet.
- `--tools` takes only a set that the build has: in a release that is the player's alone. The set of the lab offers jobs that
  change something as well, such as writing a fixture into the store of the lab; the tool says so in its hints.
- No tool of the player's set changes anything. A changing job is offered as its plan; the window or the command line applies it.

## Where it lives

- Crates: [`raul-mcp`](../../crates/raul-mcp/), [`raul-job`](../../crates/raul-job/), [`raul-jobs`](../../crates/raul-jobs/).
- Related pages: [raul-commands.md](raul-commands.md), [game-discovery.md](game-discovery.md).
- Tests: unit tests in `crates/raul-mcp/src/`, `crates/raul-mcp/tests/wire.rs` (raw protocol lines over an in-memory pipe) and one run
  of the program in `crates/raul/tests/program.rs`.
