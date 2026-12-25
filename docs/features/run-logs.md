# Run logs

Summary: show, filter and count what the programs wrote while they ran, with `raul logs`.

Every program of a run writes a log on this machine. `raul logs` reads the logs back, so you can find out what
happened without opening the files. Nothing is sent anywhere.

## State

Built: showing the last run, one run or all of them, the filter, the time limit, the counts, and following a log while
programs write it. Not built yet: the log window.

The commands of `raul` write logs, and so do Raul's window and the engine (`nvengine`), in the same form and folder
([logging](../design/logging.md)).

## How to use it

```sh
raul logs                                          # the last run
raul logs --filter 'level >= warn'                 # only what went wrong
raul logs --filter 'level >= warn and has mod and not target: nvengine_render'
raul logs --run all --since 2h --count-by mod --count-by msg    # what happens most often
raul logs --run 20261223T1401 --limit 1000         # one run, by the start of its id
raul logs --filter 'tick in 88000..88200' --json   # for other programs
raul logs --follow --filter 'level >= warn'        # go on while a program runs, until Ctrl+C
raul logs --filter 'tool = "the game"'             # what the game printed
raul doctor --log-level debug                      # show the log of this command while it runs
```

## What happens

- A record is one line: the time, how serious it is, the part of the program, what happened, and the values as
  `key=value`. Control characters are written out, so a log cannot change your terminal.
- The filter compares a key with a value:

  | Form | Example |
  | --- | --- |
  | `=`, `!=`, `<`, `<=`, `>`, `>=` | `level >= warn`, `fields.spent_us > 300` |
  | A module and all below it | `target: nvsim_script` |
  | A range, both ends included | `tick in 88000..88200` |
  | A pattern, found anywhere | `msg ~ "budget"` |
  | The key is there | `has peer` |
  | Combined | `and`, `or`, `not`, parentheses |

- `raul logs --help` lists the keys. A value that belongs to one kind of record is `fields.` and its name; a name with
  unusual characters goes in quotes, as in `fields."cpu/ms"`.
- Comparing a key that a record lacks is false. So `mod != "a"` shows the records of other mods, and `not mod = "a"`
  also shows those without a mod.
- A filter that cannot be read is refused with the position and what was expected there.
- `--since` takes a number and `s`, `m`, `h` or `d`. A record whose time cannot be read is then left out.
- At most 200 records or counts are shown unless `--limit` says otherwise. The newest records and the highest counts
  stay, and the number that is not shown is given. More than 100,000 different counts end the command; count by fewer
  keys then.
- A record that stands for several equal ones counts for all of them.
- `--follow` first shows the newest records, as many as `--limit` says, and then each new one. Runs that start later are
  shown too, unless `--run` names one. With `--json` each record is one line, and a line that is not a record is an
  object with the key `unreadable`. It cannot be used with `--count-by`.
- A line that is not a record, such as one that a crash cut off, is skipped and reported. The rest is still shown.
- The exit code is 0 when the logs were read, also when nothing matches, 2 when the run does not exist, and 5 when the
  filter or another option cannot be read.

- `raul` puts the name of the command in the log and never its values. `raul logs`, `raul schema` and `--help` write no
  log, so looking at the last run does not become the last run. A program that `raul` starts and that writes a log, such as
  `nvengine`, writes into the same run.
- The lines that the game prints while `raul play` waits for it are in the log of that run, with `output` as the part of the
  program. What the programs of `raul run` and `raul tools run` print is shown and not kept.
- `--log-level` works on every `raul` command and says what also goes to standard error: `off`, `error`, `warn` (the
  default), `info`, `debug` or `trace`. The variable `NVMOD_LOG` says the same when the option is not there. `debug` and
  `trace` put more into the file too.

## Limits and known faults

- The last 20 runs are kept, and at most 50 MB.
- Logs of the older layout are read too. In those, values are part of the message, so a filter on `fields` does not
  find them.
- Secrets and folders are masked when a log is written, not when it is read. `raul` writes `~` for the home folder,
  `$INSTANCE` for an Instance, `$GAME` for the folder of a game and `$GIVEN` for a path on the command line.
- The tool server for assistants does not offer this job.

## Where it lives

- Design: [logging](../design/logging.md).
- Component pages: [nvdiag](../components/nvdiag.md), [raul](../components/raul.md).
- Crates: [`nvdiag-api`](../../crates/nvdiag-api/) (the job), [`nvdiag-core`](../../crates/nvdiag-core/) (the filter),
  [`nvdiag-log`](../../crates/nvdiag-log/) (writing and reading), [`raul-jobs`](../../crates/raul-jobs/) (the command).
