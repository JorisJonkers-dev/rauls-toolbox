# nvdata-records

Record layouts as data, and the typed decode and encode of subrecords with them.

A layout says what the bytes of a subrecord are: fields, types, the names of enum values and flag bits. Layouts are JSON files, one per record type, in `layouts/fnv/` (New Vegas) and `layouts/fo3/` (the record types whose layout differs in Fallout 3; a replacement is whole). The build embeds the folders, so nobody keeps a list of record types. Every subrecord states a confidence (`documented`, `observed`, `hypothesis`) and an origin (`xedit`, `fopdoc`, `own_reading`); the loader refuses a subrecord without either. Where the two sources of the data disagree the main layout and the other one are both kept (`alternatives`) with a lower confidence.

Ported from NVForever (ledger `nvforever-records-schema`) and NVRE (ledger `nvre-record-schemas`), GPL-3.0-or-later for those parts, so this crate states a combined licence. It reads bytes only; no I/O.

| Module | Purpose |
| --- | --- |
| `schema` | The model (`Schema`, `TypeDef`, `SubDef`, `Confidence`, `Origin`), the loader (`merge_str`, `overlay_str`) and `validate`. Duplicate JSON keys are refused |
| `builtin` | `Schema::builtin(Game)`: the shipped layouts of New Vegas or Fallout 3 |
| `decode` | `decode_sub`, `decode_record`: bytes to a `Value`, with `SubStatus` (ok, unknown, trailing, error), `RecordOutcome` and a `Coverage` statement. Limits: type depth 32, a count must leave a byte per element |
| `encode` | `encode_type`, `encode_sub`, `round_trip`, `reencode_payload`: a value back to bytes; what decodes encodes to the same bytes. Form ids go through a map the caller gives |
| `value` | `Value`: unsigned, signed, floats (keeping their bits), `FormId(RawFormId)`, text, bytes, struct, array, enum, flags |

Resolving form ids is the caller's: use a `MasterMap` of `nvdata-resolve`. Text is Windows-1252 through `nvdata-text`.

What is not here: the `edit` module of the source, the layouts of NVRE that need `count_field`, `switch_on` or `expose` (PERK `DATA`, `EPFD`, `PRKE`; NAVI `NVMI`), the other games of NVRE, and the interface pages.
