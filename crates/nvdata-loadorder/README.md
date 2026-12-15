# nvdata-loadorder

The load order as a list, and the two text files that store it: `plugins.txt` and `loadorder.txt`.

This crate reads, checks and writes the list. It does **not** sort. Sorting is a job of the mod manager (`nvmod-sort`), and an engine loads the order it is given.

| Item | Purpose |
| --- | --- |
| `PluginName` | A plugin file name. Two names that differ only in case are the same plugin. |
| `LoadOrder`, `Entry` | The list: every plugin once, in order, each active or not |
| `parse_plugins_txt`, `parse_loadorder_txt` | Read a file's text; problems are reported, not fatal |
| `LoadOrder::from_files` | Order from `loadorder.txt`, active state from `plugins.txt` |
| `write_plugins_txt`, `write_loadorder_txt` | Write a file's text |
| `masters_after_plugins` | A check: which masters come after a plugin that is not a master |

## What is settled and what is not

The claims below follow the project's tagging rule.

- `[documented: mod manager conventions]` `loadorder.txt` lists every plugin, one file name per line, in load order.
- `[documented: mod manager conventions]` A line that starts with `#` is a comment. Blank lines are ignored.
- `[hypothesis]` For this game, `plugins.txt` lists the **active** plugins only, one per line, with no marker. `PluginsStyle::Plain` reads and writes that form.
- `[hypothesis]` A `*` before a name marks an active plugin and a name without it an inactive one. That form belongs to later games; some tools write it for this game too. `PluginsStyle::Starred` reads and writes it. Which form the original game accepts needs a capture.
- `[hypothesis]` Whether a master must come before every plugin that is not a master is decided by the master flag in the plugin header, not by the file extension. `masters_after_plugins` therefore takes the decision as a function; `is_master_by_extension` is the approximation for callers that have no header.
- The files' text encoding is not handled here. Callers pass decoded text.

## Modules moved from `nvmod-formats`

`pluginlist` reads the `plugins.txt` that Mod Organizer 2 writes (names, comments, stars, a code page) and `lockedorder` reads and writes MO2's `lockedorder.txt`. Both are kept apart from `files` and `list`. `pluginlist` and `files` share the one rule for which lines of a plugin list count (trimmed, not blank, not a comment); beyond that they differ on purpose, and `tests/readers.rs` lists every difference with an example: `pluginlist` keeps duplicates, paths, a doubled star, control characters and a second byte order mark and silently skips a lone `*`, takes bytes, and gives names only; `files` takes text, checks each name, reports what it refuses and keeps whether a plugin is active. Callers of both depend on that, so neither was changed to match the other.
