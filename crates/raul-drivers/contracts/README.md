# The documents of raul that are a contract

What a command of `raul` prints with `--json` has its schema in `raul schema`. This folder holds the other two kinds:

- `raul-journal.v1.json`, the schema of the file that a setup keeps in an Instance. It is generated from its Rust type
  in `raul-core`, and `fixtures/` holds examples of it. The test `crates/raul-core/tests/contracts.rs` keeps the schema
  equal to the type and checks every example against it;
  `RAUL_BLESS_CONTRACTS=1 cargo test -p raul-core --test contracts` writes the schema again after a change to the type.
- `snapshots/lodwright-rs/lodwright-request.v1.json`, the schema of the request that `raul` gives to the LOD generator.
  `raul` checks each request against it. The same test keeps it equal to the schema in `crates/lodwright-contract`.

A document carries an integer `schema_version` and a `contract` name. A reader accepts the version it knows and the one
before it, and refuses a newer one with a plain reason. Adding an optional field is not a new version; removing,
renaming or retyping one is.

## `raul-journal`

The setup job's resume journal, an on-disk document: `<instance>/.raul/setup-journal.json`. The setup writes it after each
step that finishes, so a setup that was interrupted continues at the first unfinished step, starts again, or is
removed from `raul`. Nothing is created in the Instance folder before the first step has made it.

| Field | Meaning |
| --- | --- |
| `schema_version`, `contract`, `raul_version` | the version (1), `raul-journal`, and the `raul` that last wrote the file |
| `plan` | the ids of the steps of the run that are not left out (an imported Instance keeps its order, so it has no `sort`), in order (`init`, `import-mo2`, `profile`, `engine`, `target`, `ttw`, `mod:<file name>`, `stage`, `sort`, `stamp`, `verify`) |
| `finished` | the ids of the steps that finished, in order; a Mod step is matched to the request by its file name |
| `complete` | every step of the plan finished |
| `request` | the setup request the run was started with (the request of `raul-core`'s setup job, without its list of finished steps), so `raul setup --resume` needs the Instance and nothing else; `null` before a run started, or for an `nvmod` state whose command line could not be read |
| `taken_over` | `null`, or where the journal came from: `from` is `nvmod-setup` and `version` the version that wrote that state |

Opening a journal of an older version migrates it after a copy was kept next to it (`setup-journal.json.v0.bak`,
never replacing an earlier copy); version 0 was the draft shape `{"schema_version": 0, "steps": [...]}`. A newer
version is refused with a plain reason and the file is left as it is. Every write goes to a temporary file that is
renamed over the journal, so an interrupted write leaves the old file whole. The setup job is the only writer; the
Toolbox has no Instance lock yet.

An Instance that holds an unfinished setup of the old `nvmod` (`.nvmod/setup.json`) and no journal is taken over once: its
finished steps become the journal's (its `nv-rs` step is `engine`), a copy of the file is kept as
`.raul/nvmod-setup.json.bak`, and the old file is not touched. The copy stops a later takeover after the journal was removed.

| Error `code` | Meaning |
| --- | --- |
| `newer_schema` | the file's `schema_version` is newer than this `raul` reads; nothing was written |
| `unreadable` | the file cannot be read or is not a journal; nothing was written |
| `write_failed` | the file or a copy could not be written; the old file is as it was |
| `takeover_refused` | the `nvmod` state cannot be read or is newer than this `raul` reads; it was left as it is |
| `plan_mismatch` | the request names a step twice (two Mod archives of one file name), or leaves out a step the journal holds as finished; nothing was run |
