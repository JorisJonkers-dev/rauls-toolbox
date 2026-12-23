# Logging

Status: draft for the owner's review, 2026-12-23, Task #114 of epic #113. Decisions D19 to D22 are in the
[README](README.md#decisions). It builds on
[ADR 0046](../adr/0046-one-component-for-diagnostics.md) (one component for diagnostics) and on
the crate `nvdiag-log`. A type marked `today` exists in the code; every other name is a proposal.

## The rule

**A log file is JSON, one record per line (NDJSON), and every value a person may want to filter on
is a field of its own.** Text for people is made from the records when they are shown; it is never
the stored form. Filtering happens twice: when a record is written, to limit what is kept, and
when the file is read, to find something in it.

The run log is not the event log of the simulation
([engine-extension.md](engine-extension.md#core-types)). The event log is output of the game that
mods, co-op and replay depend on. The run log is for diagnosis: nothing in the simulation reads
it, and turning it off changes no result.

## What exists and what changes

`nvdiag-log` already writes `logs/<run_id>.ndjson`, redacts at the writer, and keeps the last 20
runs or 50 MiB. Five things stand in the way of filtering and of use by the engine:

| Today | Target |
| --- | --- |
| A field without a column of its own is appended to `msg` as `key=value` | It stays a typed value under `fields` |
| The `target` and the span names are not written | Both are in every record |
| One level for the whole file | A level per target, span and field value, changeable while running |
| Nothing in the workspace reads the file back | One reader and one query language for every front end |
| Each record is written under a lock by the thread that logs; a run's file has no size limit | A bounded queue with a writer thread; a run is split into segments |

## The record

```json
{"ts":"2026-12-23T14:02:11.482Z","seq":1042,"level":"warn","target":"nvengine_codemod::host",
 "run_id":"20261223T140101Z-4711","tick":88120,"mod":"better-doors",
 "spans":["run","tick","deliver"],"msg":"hook over budget",
 "fields":{"hook":"weapon_damage","spent_us":412,"budget_us":250}}
```

(Wrapped here for reading; in the file it is one line.)

- The first line of each segment is a header: `log_schema`, `run_id`, program, version, system.
  This shape is `log_schema` 2; the reader also reads 1.
- `msg` is a constant text. Values go in `fields`, so equal messages can be counted.
- `tick`, `mod`, `form`, `peer`, `op`, `step`, `tool`, `tool_version`, `exit_code` and
  `duration_ms` are common keys with one meaning everywhere. They are left out when they do not
  apply, and are inherited from the enclosing spans.
- `seq` orders records of one run, also when two have the same time.
- Every string value, in `fields` too, passes the redactor before it reaches the file.
- A record names a form or message by its id. It never holds text from the game (rule 5 of
  [AGENTS.md](../../AGENTS.md)).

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
    +expected: Vec~Token~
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
    <<nvdiag-log>>
    +push(r: LogRecord)
    +flush()
    +dropped() u64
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
  FileLayer --> Redactor
  FileLayer --> SegmentWriter
  FileLayer *-- RecentBuffer : debug kept in memory
  RecentBuffer ..> SegmentWriter : on error or crash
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

In the engine only `nvengine-app`, the crate that wires the program, links `nvdiag-log` and starts
the session. Every other engine crate uses the macros. (D20) ADR 0046 now allows the engine the
contract crate only, so it needs an amendment before this is built.

## Flow

```mermaid
flowchart LR
  LIB[Library crates: tracing macros] --> WF{Write filter}
  MODS[Code mods: host log function] --> WF
  WF --> RED[Redactor]
  RED --> Q[Bounded queue]
  RED -- debug --> RB[Recent records in memory]
  RB -- on error or crash --> Q
  Q --> SEG[(NDJSON segments)]
  WF --> ERR[Text on standard error]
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

- A release build writes `info` and above. The last seconds of `debug` stay in memory, bounded by
  size, and go to the file when an `error` is logged or the program crashes; those records carry
  their original `ts` and `seq`. (D22)
- The console and the log window can change the filter while the program runs.
- A directive that does not parse is an error that names it, not a silent default.
- The queue is bounded, so a slow disk does not stall a frame. When it is full, `trace`, `debug`
  and `info` records are dropped and counted, and a record states how many. `warn` and `error`
  wait for room.
- A message repeated from the same place is collapsed into one record with a `repeated` count.
- A line logged by a code mod carries the mod's id and is limited in length and rate per mod.
- The panic hook writes the records held in memory and flushes the queue before the program ends.
  A crash that runs no panic hook, such as a kill by the system, loses what was in memory.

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
raul logs --follow --filter 'mod = "better-doors"'
raul logs --since 10m --count-by mod,msg
raul logs --run last --filter 'tick in 88000..88200' --format json | jq .fields
```

- Levels compare by severity, numbers as numbers, times as times. Comparing a key that a record
  lacks is false, and so is comparing values of different types.
- A query that does not parse is refused with the position and what was expected there.
- `--format json` prints the matching records unchanged, so other tools can read on.
- A line that is not a record, such as one cut off by a crash, is skipped, counted and reported.
  It never ends the read.
- Files are read as a stream; a large log does not have to fit in memory. Records written late
  from memory are put back in `seq` order.

## Tests

- Parser: a table of queries with the expected tree, refusals with their position, and a fuzz
  target, since the text comes from outside.
- Writer to reader: every field of a record survives the round trip with its type.
- Redaction: a secret and a home path inside `fields` never reach the file.
- Queue: with a blocked writer, low levels are dropped and counted and `warn` is not lost.
- Recent records: they reach the file after an `error` and after a panic, in `seq` order for the
  reader, and not otherwise.
- A `log_schema` 1 file and a file with a cut last line can both be read.

## Open questions

None. Q-H to Q-J were answered as D20 to D22.
