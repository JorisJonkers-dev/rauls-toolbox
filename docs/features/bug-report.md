# Bug report bundle

Summary: write one zip with the versions, system, folders, Mod and plugin lists, Doctor report and recent logs for a bug report (`raul-legacy support-bundle`, `raul-legacy report bug`).

When something goes wrong, the bundle gives a person who helps you what they need without asking one question at a time.
Nothing is sent: the command writes a file and you decide where it goes.

## State

The `raul` commands on this page are in `raul-legacy`, the old Toolbox command line, until it and `raul` merge.

Built in the old Toolbox command line (`raul-legacy support-bundle`, `raul-legacy report bug`). Not in the new `raul`
program ([raul-commands.md](raul-commands.md)).

## How to use it

```sh
raul-legacy support-bundle --instance ~/raul/inst            # prints the plan: every item with its size; writes nothing
raul-legacy support-bundle --instance ~/raul/inst --apply --out ~/bundle.zip --hide-names
raul-legacy report bug -o ~/bundle.zip --hide-names          # the same, written at once
```

## What happens

- The items are `versions.txt` (Toolbox version, system and processor), `config.txt` (the folders of `raul-legacy config`), and,
  when an Instance is given or configured, `mods.json`, `plugins.json` and `doctor.json`, then the newest five run logs
  (the last megabyte of each). Without `--out` the file is `raul-support-bundle.zip` in the current folder.
- `support-bundle` without `--apply` prints the plan only. `report bug` always writes, and needs `-o <file>`.
- The zip is written to a temporary file next to the target and renamed, so a half-written bundle is never left. The
  same inputs give the same zip. A target that cannot be written exits 4.
- The home folder is written as `~` in every item. With `--hide-names` every Mod and plugin name is replaced by a
  stable hash.
- No game file's contents are read, and the Nexus key is not in the bundle.
- `--json` prints the plan as one document with `hide_names`, `written` and the `items`.
- A command line that cannot be understood exits 5.

## Limits and known faults

- With `--hide-names` only the names of Mods and plugins are replaced; other text, such as file names in a log, is not.
- The Doctor, Mod and plugin items are made by running the `doctor`, `mods list` and `plugins list` commands, so they are
  as complete as those commands are.
- Nothing uploads the bundle. Check the zip before you attach it to an issue.

## Where it lives

- Component page: [raul](../components/raul.md); the Doctor is described in [doctor.md](doctor.md).
- Crates: [`raul-cli-legacy`](../../crates/raul-cli-legacy/src/support_bundle.rs), [`raul-drivers`](../../crates/raul-drivers/) (run log folder).
- Tests: unit tests at the end of `support_bundle.rs` (the zip, the plan, hidden names, `report bug`).
