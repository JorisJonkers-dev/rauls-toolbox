# nvsim-moddata

What code mods keep in the simulation. A code mod remembers nothing by itself: what has to last is here, so it is in the save and in the hash that two machines compare.

Role: `domain`. No file, no clock, no process, and nothing of a sandbox or a manifest: whoever runs the mods hands this crate their schemas. The design is in [code-mods.md](../../docs/design/code-mods.md), "Data that lasts".

| Folder or file | Holds |
| --- | --- |
| `src/schema.rs` | `Schema`: the version and the names that a mod declares, each with a kind (`Int`, `Float`, `Text`) and whether there is one value for the game or one for each form |
| `src/value.rs` | `DataValue`: one value |
| `src/data.rs` | `Data`: everything of one mod, with where the mod came from and its limits |
| `src/mods.rs` | `ModData`: the data of every mod by the id of the mod. `get` reads one value, and `after` shows what is kept once the commands that wait are applied |
| `src/limits.rs` | How much a mod can keep, and the longest name and text |
| `src/problem.rs` | `DataProblem`: every reason for a refusal, in words |
| `src/stores/` | `kept.rs`: the one store, with one value, and `change_data`, the only function that changes it |
| `src/commands/` | `open.rs`: a mod declares its data. `set.rs`: it gives a value. `remove.rs`: it takes one away. `clean_up.rs`: the player removes everything that a mod left behind |
| `src/events/` | `opened.rs`, `changed.rs` and `cleaned_up.rs` |
| `src/rows/` | `kept.rs`: what there is of every mod, without a value, for a page that lists it |
| `src/section.rs` | `save` and `load`: the section `mod-data`, with a part for each mod |
| `src/bytes.rs` | How the values are written into a save |

## Rules of this domain

- **A mod changes its own data.** Which mod a command is about is its source, and no command of a mod names a mod. The same holds for reading: whoever runs the mods says which mod asks.
- **What was not declared is refused**: another name, another kind of value, a form where there is one value for the game, no form where there is one for each, a form that does not exist and a value that is not a number. The sender gets the reason, and nothing is changed.
- **Each mod has its own limits**, so one that fills up its data takes nothing from another. A limit that was lowered takes nothing away: what is there can only shrink.
- **Data goes over to another schema in one step.** An `Open` command for data with another schema, or of a mod from somewhere else, has to bring the new values and the digest of the data that they were made from. When that data changed in between, the command is refused.
- **Only the player removes the data of a mod**, and in a session only the host. `ModData::clean_up` says what there is, how many forms of this game it is about and how many that are gone, and makes the command. Data that changed since is not removed. This crate does not know which mods run, so whoever runs them asks for a clean-up only of a mod that does not.
- **One order.** Everything is sorted by the id of the mod, by what the value is about and by its name, so the order in which mods were loaded changes no hash.
- **Both zeros are one number**, so equal values have equal hashes.
- **An event says that a value changed and not what it is.** Every mod can hear events, and the data is the mod's own.

## In a save

The section has one part for each mod, and a part is a small save of its own: with its own digests, its own version and its own names of plugins.

- **A part that nobody changed is written back byte for byte**, whichever plugins and mods are there now. So what a mod left behind waits as it was.
- **A form whose plugin is gone keeps its data asleep** (`Place::Gone`). Nobody can name it, it counts for the limits, and it is back with the plugin.
- **A damaged part costs that mod its data and no other.** `load` puts every whole part into the stores and names the damaged one. The player is asked, as for every section, and the bytes stay in the save. After a whole section failed its digest, `load` looks into the bytes that were left out and takes what is whole. Only a changed length or count costs more: nobody can tell where the parts behind it begin.
- **A part from a newer program is refused**, and is not taken for a damaged one.
- **A stranger's part is held to the limits**: at most 256 names, the largest limits (`DataLimits::MOST`), a short source, and only values that the schema in the part declares. A length that is only claimed reserves nothing.

## How to add a kind of value

A case in `Kind` and in `DataValue`, with its number in `HashState` and in `src/bytes.rs`. A program that does not know the number takes a part of a save with it for damaged, so it is also a new version of the part.

`cargo fmt` does not find the files in the folders. Format one with `rustfmt --edition 2024 <file>`.
