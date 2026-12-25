# Bug report bundle

Summary: write one zip with the versions, system, folders, Mod and plugin lists, Doctor report and recent logs for a bug report, and see where to report it (`raul report bundle`, `raul report bug`).

When something goes wrong, the bundle gives a person who helps you what they need without asking one question at a time.
Nothing is sent: the command writes a file and you decide where it goes.

## State

Built in the new `raul` program. The older commands `raul-legacy support-bundle` and `raul-legacy report bug` stay until
the two command lines merge.

## How to use it

```sh
raul report bug                              # what to do, step by step, and the address of the form
raul report bundle --dry-run                 # every file that would go in, with its size; writes nothing
raul report bundle --out ~/report.zip        # shows the same, asks, and writes the file
raul report bundle --hide-names --yes        # without the names of Mods and plugins, and without a question
```

| Old | New |
| --- | --- |
| `raul-legacy support-bundle` | `raul report bundle --dry-run` |
| `raul-legacy support-bundle --apply --out <file>`, `raul-legacy report bug -o <file>` | `raul report bundle --out <file>` |
| nothing | `raul report bug`, which says how to report a bug and writes nothing |

The older commands:

```sh
raul-legacy support-bundle --instance ~/raul/inst            # prints the plan: every item with its size; writes nothing
raul-legacy support-bundle --instance ~/raul/inst --apply --out ~/bundle.zip --hide-names
raul-legacy report bug -o ~/bundle.zip --hide-names          # the same, written at once
```

## What happens

- `raul report bug` prints the steps, the address of the form, and the version and the system that the form asks for. It opens
  no browser and sends nothing.
- `raul report bundle` shows every file that goes in, with its size, and asks before it writes. The files are:

  | File | Holds |
  | --- | --- |
  | `versions.json` | the version of Raul, the system and the processor |
  | `config.json` | what `raul config list` shows: the settings, and the Instances with their folders |
  | `mods.json`, `plugins.json` | what `raul mods list` and `raul plugins list` show for the Profile |
  | `doctor.json` | what `raul doctor` finds |
  | `logs/` | the logs of the newest five runs, and of the program that makes the bundle; the last megabyte of each |

  The three in the middle need an Instance: the current one, or the one that `--instance` names. When one of them cannot be read,
  its file says why. No file of the game or of a Mod is read or goes in.
- Out of every file go:
  - the home folder, which is written as `~`, and the name of the account where it is a folder in another path
    (`/media/<account>/disk`);
  - the Nexus key, and the value of anything that is called a token, a password, a secret or an authorization;
  - with `--hide-names`, the name of every Mod and plugin that Raul finds in the Instances. A word such as `mod-1f0c9a3e`
    stands in for it, the same one each time, so that a reader can still follow it.
- Without `--out` the file is `raul-report.zip` in the current folder. A file that is there already is never replaced
  (exit 2). The zip is written in one step, so a half-written one is never left. When it cannot be written, the exit code
  is 4.
- The older `support-bundle` replaces a file that is there, and masks nothing in the logs besides the home folder.

## Limits and known faults

- With `--hide-names` only the names of Mods and plugins are replaced; other text, such as the name of a Profile or of a
  file inside a Mod, is not. The names of an Instance whose folder is not there now, or of a Mod that is gone, are not known,
  so an old log may still have them.
- A folder outside of the home folder is written as it is.
- What a list or the Doctor leaves out is not in the bundle either.
- Nothing uploads the bundle. Check the zip before you attach it to an issue.

## Where it lives

- Component page: [raul](../components/raul.md); the Doctor is described in [doctor.md](doctor.md).
- Crates: [`raul-jobs`](../../crates/raul-jobs/src/report.rs) (`report`), [`raul-core`](../../crates/raul-core/src/bundle.rs) (`bundle`: what is taken out, the logs, the zip), [`raul-cli-legacy`](../../crates/raul-cli-legacy/src/support_bundle.rs), [`raul-drivers`](../../crates/raul-drivers/) (run log folder).
- Tests: unit tests at the end of `report.rs`, `bundle.rs` and `support_bundle.rs`.
