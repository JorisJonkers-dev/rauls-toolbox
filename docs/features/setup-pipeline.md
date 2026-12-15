# Setting up an Instance in one run

Summary: turn a base copy into a modded, checked Instance with `raul-legacy setup`, resumable after an interruption.

`raul-legacy setup` makes an Instance from a base copy of the game, or from a Mod Organizer 2 profile, and runs the steps in
order: make the Instance and its first Profile, set the target, install Tale of Two Wastelands, install Mod archives,
build the Staging tree, sort the Load order and check the result. Every finished step is written to a journal in the
Instance, so an interrupted run can go on or be removed.

## State

The `raul` commands on this page are in `raul-legacy`, the old Toolbox command line, until it and `raul` merge.

Built in the old Toolbox command line (`raul-legacy setup`). The window's setup wizard reads the same `--json` event
stream. Not in the new `raul` program yet ([raul-commands.md](raul-commands.md)).

## How to use it

```sh
raul-legacy setup --base /path/to/nv-copy --instance ~/raul/inst --masterlist ~/raul/masterlist.yaml \
  --mod ~/Downloads/example-mod.zip --profile Default --dry-run     # prints the plan, writes nothing
raul-legacy setup --base /path/to/nv-copy --instance ~/raul/inst --masterlist ~/raul/masterlist.yaml \
  --mod ~/Downloads/example-mod.zip
raul-legacy setup --resume --instance ~/raul/inst                    # after an interruption
raul-legacy setup --restart --instance ~/raul/inst --yes             # remove an unfinished Instance
```

Other options: `--import-mo2 <dir>` (import a profile instead of making an empty Instance), `--fallout3 <dir>` with
`--package <file>` (also install TTW), `--answers <file>` (answers for installers), `--catalog <file>`, `--skip-nv-rs`,
`--sort` (sort an imported Instance too), `--copy` (copy instead of link), `--keep-partial`, `--json`.

## What happens

- The plan is, in order: `init` and `profile` (or `import-mo2`), `target` (unless `--skip-nv-rs`), `ttw` when a Fallout 3
  folder is given, one `mod:<file name>` per `--mod`, `stage`, `sort`, and `verify`. An imported Instance keeps its
  Mod Organizer 2 order: `sort` is skipped and a `stamp` step sets the plugin file times, unless `--sort` is given.
- Each step runs in this process and is written to `<instance>/.raul/setup-journal.json` after it ends, through a
  temporary file and a rename. A crash between the end of a step and its write repeats that step on a resume.
- A run is all or nothing: a failing step removes what the run made, and a run whose final check fails removes the
  Instance too, unless `--keep-partial` is given. A resume always keeps the Instance.
- Ctrl+C or SIGTERM stops the run before its next step; `--resume` continues at the first unfinished step. A resume takes the
  Instance lock and trusts the journal; it does not check the files of finished steps again.
- `--restart` removes the Instance only when it has an unfinished setup, and only with `--yes`. A finished Instance, a
  folder without a journal, or a missing `--yes` is refused.
- An unfinished `nvmod setup` in the Instance (`.nvmod/setup.json`) is taken over once into the journal.
- `--json` prints one event per line: `plan`, `step`, `resumed`, `skipped`, `finished`, each with `seq`.
- Exit codes: 0 done, 2 refused (nothing changed), 3 the final check found the Instance does not verify, 4 a step failed,
  5 the command line is not understood (`--resume` and `--restart` take the Instance and nothing else).

## Limits and known faults

- It needs a masterlist file; it does not fetch one (see [engines-and-versions.md](engines-and-versions.md) for `loot rules update`).
- A cancel that arrives while the last step runs is not seen; the run ends as done.
- A resume does not re-check the files that finished steps left behind.
- The sort step of an imported Instance reports no would-change counts.

## Where it lives

- Component pages: [raul](../components/raul.md), [nvmod](../components/nvmod.md).
- Crates: [`raul-core`](../../crates/raul-core/) (`setup`, `journal`), [`raul-cli-legacy`](../../crates/raul-cli-legacy/src/setup.rs),
  [`nvmod-api`](../../crates/nvmod-api/) for the steps. Related: [mod-install.md](mod-install.md), [ttw-install.md](ttw-install.md), [staging.md](staging.md).
- Tests: `crates/raul-cli-legacy/tests/setup.rs`, unit tests of `raul-core` (plan, args, journal).
