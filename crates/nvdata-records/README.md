# nvdata-records

Record layouts as data, and the typed decode and encode of subrecords with them.

A layout says what the bytes of a subrecord are: fields, types, the names of enum values and flag bits. Layouts are JSON files, one per record type, in `layouts/fnv/` (New Vegas) and `layouts/fo3/` (the record types whose layout differs in Fallout 3; a replacement is whole). The build embeds the folders, so nobody keeps a list of record types. Every subrecord states a confidence (`documented`, `observed`, `hypothesis`) and an origin (`xedit`, `fopdoc`, `own_reading`); the loader refuses a subrecord without either. Where the two sources of the data disagree the main layout and the other one are both kept (`alternatives`) with a lower confidence.

Ported from NVForever (ledger `nvforever-records-schema`) and NVRE (ledger `nvre-record-schemas`), GPL-3.0-or-later for those parts, so this crate states a combined licence. It reads bytes only; no I/O.

| Module | Purpose |
| --- | --- |
| `schema` | The model (`Schema`, `TypeDef`, `SubDef`, `Confidence`, `Origin`), the loader (`merge_str`, `overlay_str`) and `validate`. Duplicate JSON keys are refused |
| `builtin` | `Schema::builtin(Game)`: the shipped layouts of New Vegas or Fallout 3 |
| `decode` | `decode_sub`, `decode_record`: bytes to a `Value`, with `SubStatus` (ok, unknown, trailing, error), `RecordOutcome` and a `Coverage` statement. Limits: type depth 32, a count must leave a byte per element, 1 048 576 values for one subrecord (`MAX_VALUES`) and twice that for all of one record; over a limit the subrecord is an error that names the element, and its bytes stay with the caller |
| `encode` | `encode_type`, `encode_sub`, `round_trip`, `reencode_payload`: a value back to bytes; what decodes encodes to the same bytes. Form ids go through a map the caller gives |
| `value` | `Value`: unsigned, signed, floats (keeping their bits), `FormId(RawFormId)`, text, bytes, struct, array, enum, flags |
| `table` | From the plugin files of a load order to one `RecordTable` of `nvdata-resolve`: every version of every record, and the problems of damaged plugins (below) |

Resolving form ids is the caller's: use a `MasterMap` of `nvdata-resolve`. Text is Windows-1252 through `nvdata-text`.

What is not here: the `edit` module of the source, the layouts of NVRE that need `count_field`, `switch_on` or `expose` (PERK `DATA`, `EPFD`, `PRKE`; NAVI `NVMI`), the other games of NVRE, and the interface pages.

## The record table

`table` builds the one table of all versions of all records. `scan_plugin` walks a file (anything that reads and seeks) and
keeps the offset of each record, on any thread; `TableLoader` joins the scans; `BodyReader` reads the body of one version
when it is asked for. The same files give the same table and the same problems in any order of reading. Which version
counts is decided in `nvdata-resolve`, not here.

A record does not say in which cell or worldspace it is; only the group around it does. The walk keeps where those groups
are, and `LoadedTable::cell_of` and `world_of` answer for one version. A persistent reference of a worldspace is a child of the
one cell that stands for the whole worldspace, so only its position says where it stands. `LoadedTable::topic_of` says the
same of a line of dialogue and its topic.

A damaged plugin does not stop the rest. Each `Problem` names the plugin and says what is left out:

| What is wrong | What is kept |
| --- | --- |
| The header cannot be read, or names more than 255 masters | Nothing of the plugin: without its master list its ids mean nothing |
| A record or group says a size that cannot be right, or the file is cut | Everything before it, and everything after the group that holds it |
| Groups nest deeper than 16, or the plugin holds more than 4 million records and groups | Everything outside the deep group; the first 4 million |
| A master is not in the load order | The records of the plugin that do not belong to that master |
| An id counts to a master that the plugin does not have ([#33](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/33)) | Every other record |
| An id of a master that does not define it, an id twice in one plugin, or a record that changes its type | All of it; the problem is only told |
| A group of children names a cell, a worldspace or a topic that is no such record | Every record in it, and nothing says to which one it belongs |
| The load order holds more than 16 million versions | The plugins before the one that passes the limit |

One limit is known: the walk takes four capitals, digits or underscores for a record type. After a size that is too small,
the bytes of a subrecord can look like that. Then a made-up record can enter the table when its size fits too.

Records with the id 0 have no identity; they are in `LoadedTable::nameless`, and nothing says which of them counts.

### How fast

`examples/record_table.rs`, release build, on generated plugins with 1,000,000 records together; median of 5 runs on a
Ryzen 7 5800X3D that was busy with other work, with the files in the system's cache (2026-12-24). A first read from the disk
was not measured.

| | 250 plugins, 173 MB | 5,000 plugins, 180 MB |
| --- | --- | --- |
| Table on 1 thread | 0.11 s | 0.29 s |
| Table on 16 threads | 0.08 s | 0.16 s |
| Largest memory of the process | 53 MB | 80 MB |
| Look up 830,000 records in jumps | 0.42 s | 1.1 s |
| Read and inflate the body of every winner, 128 MB | 0.22 s | 0.33 s |

A version takes 32 bytes in the table.
