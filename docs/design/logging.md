# Logging

Status: draft for the owner's review, 2026-12-23, Tasks #114 and #138 of epic #113. Decisions D19
to D22 are in the [README](README.md#decisions). It builds on [ADR
0046](../adr/0046-one-component-for-diagnostics.md) (one component for diagnostics) and on the
crate `nvdiag-log`. A type marked `today` exists in the code; every other name is a proposal.

## The rule

**A log file is JSON, one record per line (NDJSON), and every value a person may want to filter on
is a field of its own.** Text for people is made from the records when they are shown; it is never
the stored form. Filtering happens twice: when a record is written, to limit what is kept, and when
the file is read, to find something in it.

The run log is not the event log of the simulation
([engine-extension.md](engine-extension.md#core-types)). The event log is output of the game that
mods, co-op and replay depend on. The run log is for diagnosis: nothing in the simulation reads it,
and turning it off changes no result.

## What is built

| Part | State |
| --- | --- |
| Records with typed values, common keys, target and spans | Built |
| Reader and query language, `raul logs`, following a log while it is written | Built |
| A level per target, changeable while running | Built in `nvdiag-log`. No program offers it to the player yet. This is the filter for what is written. It refuses a span or a field value; the query language for reading, below, has both. |
| Writer thread, bounded queue, segments, counts of equal records | Built |
| One run id for all programs of a run | Built in `nvdiag-log`. So far only `nvmod` writes a log; `nvengine-app` may (D20) and does not yet (#233). |
| The last debug records after an error or a crash | Built |
| A limit per mod, a mark on lines a script logged, the log window, the support bundle by query | Not built |

## The record

```json
{"ts":"2026-12-23T14:02:11.482Z","seq":1042,"level":"warn","target":"nvengine_codemod::host",
 "run_id":"20261223T140101Z-4711","tick":88120,"mod":"better-doors",
 "spans":["run","tick","deliver"],"msg":"hook over budget",
 "fields":{"hook":"weapon_damage","spent_us":412,"budget_us":250}}
```

(Wrapped here for reading; in the file it is one line.)

- The first line of each segment is a header: `log_schema`, `run_id`, program, version, and the
  operating system, architecture and graphics card. It never holds the name of the machine or the
  user. This shape is `log_schema` 2; the reader also reads 1.
- `msg` is a constant text. Values go in `fields`, so equal messages can be counted. Numbers are
  recorded as numbers; a value recorded only through `Debug` is text and cannot be compared as one.
- A field name holds no dot and is not the name of a common key, so `fields.a` is never ambiguous.
  The writer changes a name that breaks this. A query puts a name in quotes when it holds
  anything but letters, digits, `_` and `-`:
  `fields."cpu/ms"`.
- Text that a mod or a script logs is `fields.line` under a constant `msg`. It is cut to a length,
  its control characters are escaped, and it cannot set any other key.
- `session`, `tick`, `mod`, `form`, `peer`, `op`, `step`, `tool`, `tool_version`, `exit_code` and
  `duration_ms` are common keys with one meaning everywhere. They are left out when they do not
  apply, and are inherited from the enclosing spans.
- `seq` orders the records of one program, also when two have the same time.
- Every string value, in `fields` too, passes the redactor before it reaches the file. `Debug`
  escaping is undone first, or a Windows path with doubled backslashes would slip through. A field
  that is named after a secret, such as `password`, is masked whole, because its value stands alone
  and does not look like a secret. On standard error only clear secrets are masked: an assigned
  value, a key with a known start, a field named after a secret. Folders and file names stay
  readable there, because the person at the screen needs them to act on a message. (P15)
- Our own code names a form or message by its id and never logs text from the game (rule 5 of
  [AGENTS.md](../../AGENTS.md)). A script or mod can still log such text on the player's machine,
  so those lines are marked and stay out of the support bundle unless the player adds them.

## Types

```mermaid
classDiagram
  direction LR
  class LogRecord {
    <<nvdiag-contract>>
    +ts: Timestamp
    +seq: u64
    +level: Level
    +target: String
    +run_id: RunId
    +common: CommonKeys
    +spans: Vec~String~
    +msg: String
    +fields: Map~String, Value~
  }
  class LogHeader {
    <<nvdiag-contract>>
    +log_schema: u32
    +run_id: RunId
    +program: String
    +version: String
  }
  class LogQuery {
    <<nvdiag-core>>
    +parse(text: &str) Result~LogQuery, QueryError~
    +matches(r: &LogRecord) bool
  }
  class Expr {
    <<enum>>
    And(Expr, Expr)
    Or(Expr, Expr)
    Not(Expr)
    Compare(Path, Op, Value)
    Range(Path, Value, Value)
    Has(Path)
  }
  class QueryError {
    +at: usize
    +problem: String
  }
  class Session {
    <<nvdiag-log, today>>
    +start(config: Config) Session
    +set_filter(f: WriteFilter)
    +finish(exit_code)
  }
  class WriteFilter {
    <<nvdiag-log>>
    +parse(directives: &str) Result~WriteFilter, FilterError~
  }
  class FileLayer {
    <<nvdiag-log, today>>
  }
  class SegmentWriter {
    <<nvdiag-log, own thread>>
    +push(r: LogRecord) Pushed
    +flush(limit: Duration) Result~(), WriterDead~
    +dropped() LossCount
  }
  class RecentBuffer {
    <<nvdiag-log>>
    +push(r: LogRecord)
    +drain() Vec~LogRecord~
  }
  class Redactor {
    <<nvdiag-log, today>>
    +apply(text) String
  }
  class LogReader {
    <<nvdiag-log>>
    +open(run: RunSelector) LogReader
    +records() Iter~ReadItem~
    +follow() Iter~ReadItem~
  }
  class ReadItem {
    <<enum>>
    Record(LogRecord)
    Malformed(line, reason)
  }
  class LogsJob {
    <<nvdiag-api>>
    +run(run: RunSelector, q: LogQuery, view: LogView)
  }

  Session *-- WriteFilter
  Session *-- FileLayer
  SegmentWriter --> Redactor
  FileLayer --> SegmentWriter
  SegmentWriter *-- RecentBuffer : debug kept in memory
  SegmentWriter ..> LogHeader : starts each segment
  SegmentWriter ..> LogRecord : writes
  LogReader ..> ReadItem : yields
  ReadItem --> LogRecord
  LogQuery *-- Expr
  LogQuery ..> QueryError
  LogQuery ..> LogRecord : tests
  LogsJob --> LogReader
  LogsJob --> LogQuery
```

Parsing and matching a query do no input or output, so they sit in the domain crate and are tested
with records made in the test. Library crates keep using the `tracing` macros and know none of
these types.

In the engine only the crates that are a program link `nvdiag-log` and start the session:
`nvengine-app` and, as it runs as a process of its own, the DLL host. Every other engine crate uses
the macros. (D20, P4) The amendment of ADR 0046 allows it.

## Flow

```mermaid
flowchart LR
  LIB[Library crates: tracing macros] --> WF{Capture level}
  MODS[Code mods: host log function] --> WF
  WF --> Q[Bounded queue]
  Q --> RED[Writer thread: redact, cut, collapse]
  RED --> FF{File filter}
  FF --> SEG[(NDJSON segments)]
  RED -- debug --> RB[Recent records in memory]
  RB -- on error or panic --> SEG
  RB -- every 2 seconds --> SIDE[(Recent file, fixed size)]
  RED --> ERR[Text on standard error]
  SEG --> RD[LogReader]
  RD --> LQ{LogQuery}
  LQ --> CLI[raul logs]
  LQ --> GUI[Log window]
  LQ --> LAB[Lab tool]
  LQ --> SB[Support bundle]
```

## Filtering when writing

Directives in the syntax of `tracing-subscriber`'s `EnvFilter`, from the settings, an environment
variable or `--log-filter`:

```
info,nvsim_script=debug,nvengine_render=warn,nvengine_codemod[deliver{mod=better-doors}]=trace
```

- There are two filters. The capture level decides what is recorded at all: `debug` in a release
  build. The file filter, on the writer thread, decides what goes into the segments.
- A release build writes `info` and above. The last seconds of `debug` stay in memory, bounded by
  size, and go to the file when an `error` is logged or the program panics. (D22)
- Many crashes run no panic hook: a fault in a graphics driver, an abort, a kill. So the records in
  memory, at most 30 seconds and 2 MiB of them, are also written every 2 seconds to a second file,
  `<name>.recent`, which the next start joins to the log of the crashed run (P5). `<name>.live` is
  locked while the program runs, and that tells a crashed run from one that goes on.
- Late records are written as one marked block, just before the `error` that caused them, with
  their original `ts` and `seq`.
- The filter is a setting that can change while the program runs: from the console, or from Raul
  over the channel by which it already controls the engine. It is never a command to the
  simulation.
- A directive that does not parse is an error that names it, not a silent default.
- A record that no level lets through costs one comparison. Redaction and formatting run on the
  writer thread, not on the thread that draws or steps.
- The queue holds at most 4 MiB. When it is full, `trace`, `debug` and `info` records are dropped.
  `warn` and `error` wait at most 50 ms and are then dropped too, so a stuck disk never stops the
  game. The writer states how many of each level were lost.
- Records that are equal in everything but `ts`, `seq` and `tick` are collapsed: the first is
  written at once, and one with a `repeated` count stands for the others, at least every 5 seconds
  and before an `error`. Two mods that log the same text stay apart.
- A line over a mod's limit is dropped and counted. It is never an error for the mod: otherwise the
  speed of the machine would decide whether a mod is disabled.
- The panic hook writes what is in memory and waits at most 2 seconds for the writer. When the
  writer itself has failed, the hook writes to the file directly.

## Runs, programs and files

Raul starts the engine, and the engine may start the DLL host. They share one run id, handed down
when a program is started. The program that begins the run writes `<run_id>.ndjson`, and one that
it starts writes `<run_id>.<program>-<pid>.ndjson`, because two writers in one file would mix their
lines. Only the program that made the run id removes old runs, and never one that a program still
writes. A segment is at most 8 MiB and the next one is named `.0001.ndjson` and so on. Above 32 MiB
the oldest segments of a program go, but never the first. The reader joins the files of a run by
`ts`; records that were kept back stay before their error. A session in co-op has an id of its own,
a common key `session`, so that logs of several players can be laid side by side.

## Filtering when reading

One small query language, the same in the command, the log window, the lab and the support bundle
(D21):

| Form | Example |
| --- | --- |
| Compare | `level >= warn`, `mod = "better-doors"`, `fields.spent_us > 300` |
| Below a target | `target: nvsim_script` (the target and everything under it) |
| Range, both ends included | `tick in 88000..88200` |
| Pattern (regular expression) | `msg ~ "budget"` |
| Present | `has peer` |
| Combine | `and`, `or`, `not`, parentheses |

```
raul logs --run last --filter 'level >= warn and has mod and not target: nvengine_render'
raul logs --since 10m --count-by mod --count-by msg
raul logs --run last --filter 'tick in 88000..88200' --json | jq '.records[].fields'
raul logs --follow --filter 'mod = "better-doors"'
```

- Levels compare by severity, numbers as numbers, times as times. A time is written as in the
  record, with its zone. `~` finds the pattern anywhere in the value. Comparing a key that a record
  lacks is false, and so is comparing values of different types.
- A query that does not parse is refused with the position and what was expected there.
- `--json` prints the outcome like every job: the runs, the matching records as they were written,
  the counts, and what could not be read.
- `--follow` shows the newest records and then each new one, also of runs that start later. A line
  that is only half written waits for its rest. With `--json` each record is then one line.
- `--count-by` adds up `repeated`, so collapsed records count in full.
- A line that is not a record, such as one cut off by a crash, is skipped, counted and reported. It
  never ends the read.
- Files are read as a stream; a large log does not have to fit in memory. Late records are shown
  where they were written, just before their error and with their own time.

## Tests

- Parser: a table of queries with the expected tree, refusals with their position, and a fuzz
  target, since the text comes from outside.
- Writer to reader: every field of a record survives the round trip with its type.
- Redaction: a secret and a home path inside `fields` never reach the file, and a clear secret
  never reaches standard error, also when the path is logged through `Debug` in the form of each
  system.
- Queue: with a blocked writer, a `warn` returns within its limit and the losses are counted.
- A writer thread that panics does not hang the program, and the panic is in the file.
- A program that is killed leaves its last seconds in the recent file.
- Two programs of one run give one readable log.
- Recent records reach the log after an `error` and after a panic, and not otherwise.
- A `log_schema` 1 file and a file with a cut last line can both be read.

## Open questions

None that blocks. Q-H to Q-J were answered as D20 to D22.
