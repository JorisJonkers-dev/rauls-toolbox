<!-- Ported-From: nvmod-rs@141f52e5ab966e10cbb69be7448505de7f4777b0 docs/nvse-usage.md -->
# `raul inspect nvse-usage`: extender opcode usage of an installed list

It turns a guessed ranking of missing extender commands into a measured one. It was made for the old engine nv-rs (G-01 of
its gap analysis), and came with the code from the repository `nvmod-rs`,
where it was `nvmod nvse-usage`.

## Do not run it on real data yet

The owner has not yet answered whether the scan may read the compiled scripts of the installed plugins (open
question 2 of that gap analysis). Until that answer is recorded, run it only on synthetic fixtures. The tests do.
Nothing in the repository or its CI runs it on game data.

## What it does

Read only. For the active plugins of one profile (`plugins.txt`), it reads the staged plugin files and extracts the
compiled script bytes (`SCDA`) of every record. It then walks the statements and expressions and counts the call
sites of every extender opcode. The source text (`SCTX`), form data and every other record content are never
returned from the reader and never reach the output. Nothing is written into the Instance or anywhere else.

The output holds only opcode numbers, command names taken from the list you name, call counts, a status and
plugin file names. A test plants a marker string in script source and asserts that it does not come out.

Opcode blocks, by owner, as each plugin registers them (opcode base and command count in its public source, or the
`SetOpcodeBase` and `RegisterCommand` lines of its log): xNVSE `0x1400..=0x1FFF`, MCM `0x21C0..=0x21C8`, JIP LN
`0x2200..=0x233A` and `0x2600..=0x2942`, JohnnyGuitar `0x3100..=0x329B`, kNVSE `0x3920..=0x3929`, ShowOff
`0x3C93..=0x3D74` (the allocated range; the plugin registers up to `0x3D69` for scripts). Anything else from `0x2000`
up is `unknown`: other plugins hold bases between these (for example `0x21D0`, `0x3600`, `0x3961`, `0x3F40`, `0x4008`),
and a gap is never given to the plugin below it. Opcodes below `0x1400`
are the game's own and are not reported.

Status of each row:

- `built`: the command is in the installed nv-rs's `capabilities.json` (`implemented_names` of its extender).
- `missing`: the list names the command and `capabilities.json` does not have it.
- `unchecked`: it could not be judged, because `capabilities.json` is missing or invalid (the field `capabilities` says
  which) or does not know the extender, or because the list does not name the opcode.

It also names each plugin that could not be read whole, with the reason and the byte.

The count is a lower bound. Commands are found as statements, in `Set`, `If` and `ElseIf` expressions, and in
expression arguments of a command; lambda bodies and arguments of other shapes are not followed.

## Invocation

The names are read at run time from a file that you name, so nothing is copied into this repository.

```
raul inspect nvse-usage [--instance <name>] [--profile <name>] [--names <file>] [--json]
```

The Profile must be staged (`raul profile stage`). `capabilities.json` is read from the folder `nv-rs/` of the Instance, when an nv-rs
was installed there. Without it, or without `--names`, every row is `unchecked`.

`--names <file>` has one `opcode<TAB>name` per line, the opcode in hex with or without `0x`. Lines starting with `#`,
lines that do not parse, empty names and extra columns are ignored. When a file names an opcode twice, the first name is
shown, and the command is `built` when nv-rs has one of the names.

Exit codes follow the other commands: 0 done, 2 refused (Instance, Profile, Staging tree or the
list of names not readable), 5 command line not understood. A plugin that cannot be read, or only in part, is named and
does not stop the scan.

The `--json` output has `capabilities` (`used`, `missing` or `invalid`), the counts of plugins and scripts, and `commands`,
a list sorted by `calls` (most first) of `{opcode, extender, name, in_nv_rs, calls, plugins}`; `in_nv_rs` is the status.
`raul schema inspect_nvse_usage` prints its JSON Schema.
