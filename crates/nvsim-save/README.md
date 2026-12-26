# nvsim-save

The engine's save file, as bytes: a header, one section per part of the simulation, and keys for forms that outlast a load order. It is the engine's own format and has nothing to do with the save files of the original game, which `nvdata-fos` reads.

Role: `domain`. No file, no clock, no process: the file itself is behind the seam `SaveStore`. The design is in [docs/design/data-and-identity.md](../../docs/design/data-and-identity.md), Identity and Saves.

| Item | Is |
| --- | --- |
| `SaveFile` | The header and the sections. `to_bytes` and `read` are the whole file; `put` and `get` are the section of one part. `get_noting` also tells which forms made in play the section names, and `put_noting` which forms of plugins |
| `SaveSection` | The trait of a part: its name, its version, whether it can start empty, and how its state is written and read |
| `Upgrade` | One step from a version of a section to the next: a function that reads the old bytes and writes the new ones |
| `LeftOut` | A damaged section that a load went on without, with its bytes as they were found. `SaveFile::left_out` lists them |
| `SectionWriter`, `SectionReader` | The values of a section |
| `Packed` | A value inside a section that not every program can read: it has a version and the names of its plugins, so it can be carried on as it is. `open` gives an `Opened`, which also says which plugins it misses |
| `StableKey`, `SessionKeys` | The name of a form in a save, and the way between it and the `FormId` of this session |
| `SaveStore`, `save`, `load` | The seam for the file, and the steps in their order: write a new file, then give it the name of the old one |

## Rules

- **A form is stored as a `StableKey`.** The writer has no function for a `FormId`, a `FormId` does not become a key by itself, and the key of a form made in play comes from `SessionKeys` only. One thing the compiler cannot see: a section that writes the bare number of a `FormId` with `u64`. Do not do that.
- **A section stands alone.** The names of the plugins of its forms are in the section and not in the header. So a section that no part of this program knows keeps its meaning when it is carried into a save with other plugins (`take_unknown`, then `insert`).
- **Reading changes nothing.** `SaveSection::read` gives a new state. The caller replaces the old one when every section has been read.
- **The same state gives the same bytes.** Sections are in the order of their names. A list needs an order of its own.
- **Every version since 1.0 is read.** A change of the layout is a new version of that section, and a change of the file around it is a new version of the file. `saves/` has a save of every version, and a test reads each. What was read from an older version is written in the present one. Of the present version, the bytes that `read` accepts are those that `to_bytes` writes again.
- **An older version is brought up one step at a time.** A change of a layout raises `VERSION` and adds one function to the end of `UPGRADES`; the crate does not build when the two do not fit. The steps run one after another, each on the bytes that the one before it made, and `read` gets the present version only. The section in the save stays as it is, so a step that fails has changed nothing. An older step is never changed again.
- **A damaged section is refused by name, and its bytes are never thrown away.** `SaveFile::read_without` reads the file without the sections that the caller names, when they are damaged. Their bytes go to the section `damaged` and are in every later save until somebody takes that section out. Whether a game can go on without a section is said by its part (`CAN_START_EMPTY`) and enforced by `nvsim-game`, because this crate does not know the parts.
- **The bytes can come from anyone.** A length is compared with the bytes that are left before memory is used for it, a file has at most 1 GiB, and there is a [fuzz workspace](fuzz/README.md).

## The file

Numbers are little-endian. A text and a list have their length before them as a `u32`: for a text its bytes in UTF-8, for a list its items.

| Bytes | What |
| --- | --- |
| 8 | `NVENSAVE` |
| 4 | The version of the file, 2 |
| 4 | The length of the head |
| | The head: the last tick (`u64`), the list of the plugins (texts), and the list of the sections. For a section: its name (text), its version (`u32`), the length of its body (`u32`) and the SHA-256 of its body |
| 32 | The SHA-256 of everything before it |
| | The bodies of the sections, one after another, in the order of the list |

Every byte is under a digest or has one allowed value. A changed byte, a file that was cut off and a file that goes on after its end are refused, and the error names the head or the section.

The head of version 1 has 32 bytes more at its start, the digest of a launch plan. They are passed over, and nobody reads them.

A form in a section is a `u32`, then for a new plugin its name, then the local id as a `u32`. The first number is 0 for a form made in play, and otherwise the number of the plugin in this section, counted from 1 in the order in which they appear.

The section `damaged` belongs to this crate and is there only when a load went on without something. It is a list, the oldest first: the name of the section (text), its version (`u32`), the SHA-256 that was written for it, and the bytes that were found, with their length.

The section `core` belongs to `nvsim-core` and holds what the loop of the simulation needs to go on.
