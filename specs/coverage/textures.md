---
topic: textures
system: coverage
status: draft
---

# Specs: Textures (dds)

## Scope

The spec files of this group, counted by the rule of [the map](README.md#how-the-counts-are-made): 1 spec files, 13 claims (9 documented, 2 observed, 0 analysed, 2 hypothesis, 0 refuted). Counts, names, ids and the files' own question sentences only; what a claim says is in its spec file. Open questions are quoted from the spec files and the observation files; none is answered here.

## Spec files

| Spec file | Claims | documented | observed | analysed | hypothesis | refuted | Open questions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [dds/texture-formats.md](../dds/texture-formats.md) | 13 | 9 | 2 | 0 | 2 | 0 | 4 |
| **Total** | 13 | 9 | 2 | 0 | 2 | 0 | 4 |

## Pages cited

Pages the spec files of this group name in their Sources tables; the saved date is the one the spec file states. A page counts as covered in [the map](README.md) when its address is the source of a claim.

| Page | Address | Saved | Cited by |
| --- | --- | --- | --- |
| GECK Wiki, DDS | https://geckwiki.com/index.php?title=DDS&oldid=36573 | 2026-11-21 | texture-formats |
| Microsoft Learn, DDS_PIXELFORMAT | https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-pixelformat | 2026-11-14 | texture-formats |
| Microsoft Learn, DDS file layout for textures | https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-file-layout-for-textures | 2026-11-14 | texture-formats |

## Observation files

| Observation | Status | Date | Question | First sentence of the result |
| --- | --- | --- | --- | --- |
| [texture-headers-and-formats](../observations/texture-headers-and-formats.md) | done | 2026-12-14 | Which pixel formats and header variants do the textures of the two games use, do block-compressed textures follow the 4 by 4 block rules, which have a full mip chain, and how many are cube maps? | Supported. |

## Open contradictions

Statements of two pages that a spec file keeps side by side (the file says both are kept or that the matter is not settled). Quoted by their opening words; the file holds the full text.

| Spec file | Open question | Opening words |
| --- | --- | --- |
| - | - | - |

## Questions left for the running game and for the next pages

Every bullet under "Open questions" in the spec files, by file and number, as the file asks it (a bullet that opens with a statement is shown by its question sentence, or by its opening words when it has none).

| Spec file | Q | Question |
| --- | ---: | --- |
| [dds/texture-formats.md](../dds/texture-formats.md) | 1 | What exactly happens below 4 by 4 pixels or with a side that is not a power of two: which cases crash, which only draw wrongly? |
| [dds/texture-formats.md](../dds/texture-formats.md) | 2 | Is there an upper limit on the size of a texture? |
| [dds/texture-formats.md](../dds/texture-formats.md) | 3 | Do uncompressed textures have to be powers of two as well? |
| [dds/texture-formats.md](../dds/texture-formats.md) | 4 | "The layout of the DDS header and ..." |

## Still hypothesis

2 claims of this group are tagged hypothesis.

| Spec file | Claim ids |
| --- | --- |
| [dds/texture-formats.md](../dds/texture-formats.md) | C12, C13 |
