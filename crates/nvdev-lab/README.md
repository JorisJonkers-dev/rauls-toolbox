# nvdev-lab

The development lab as a library. It runs checks for developers and their agents and keeps
what it finds in a store outside the repository. The module `jobs` makes each request a job of
Raul's registry, and a build of [raul](../raul) with the feature `lab` adds them: as commands
(`cargo xtask lab …`) and as tools (`raul mcp --tools lab`). No release build has the feature
([ADR 0056](../../docs/adr/0056-one-interface-raul.md)). The design is section 14 of
[docs/PLAN.md](../../docs/PLAN.md).

## Requests

| Request | Does | Makes a run |
| --- | --- | --- |
| `status` | Reports the store, the run count, and whether an engine and game data are configured | no |
| `runs_list` | Lists the stored runs, oldest first | no |
| `fixture_generate` | Writes a synthetic plugin with made-up content into the store and reads it back | yes |
| `engine_check` | Asks the engine program to describe itself and compares its verbs with the protocol | yes |

A new request is a variant of `Request`, an entry in `RequestKind::ALL` and a job in `jobs`. A
test fails until the job is there.

## Rules the code keeps

- **Ids, not paths.** A request names a fixture or a run by id. The store and the engine program
  are paths, so a job takes them from the command line and never from a tool. `Sandbox` turns a name into a
  path below the store and refuses `..`, absolute paths and symbolic links.
- **The store is outside the repository.** `Store::open` refuses a folder inside a git
  repository. The default is `$XDG_STATE_HOME/raul-lab`; `RAUL_LAB_STORE` overrides it.
- **Redaction at the writer.** `Store::log` replaces the home folder, the user name, email
  addresses and account-like numbers before a line reaches the disk.
- **Nothing an engine prints passes through.** `engine_check` keeps only the words that are
  verbs of the protocol and counts the rest.
- **Game data stays local.** Every value that leaves the lab is a `Classified` value.
  `Class::LocalOnly` (frames, anything derived from game data) is released to a local session
  and to nothing else; `Class::Private` is never released. What `raul mcp` answers goes to
  `Destination::Remote`. The four requests above give only shareable results.
- **The canary test** (`tests/canary.rs`) plants a made-up byte string in a fake game file,
  in an engine's output and in request parameters, and asserts that it reaches no result, no
  error message and no stored file.

## Not here yet

Jobs, locks, the supervisor, test runs, logs, benchmarks, frames and parity. They arrive with
the lab phases L0 to L6 of the plan.
