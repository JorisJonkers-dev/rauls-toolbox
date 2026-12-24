# nvdata-precedence

The rules of file precedence as plain values. Each is decided here and nowhere else.

Role: domain. It reads and writes nothing, so that a domain crate can use the rules without the services that read folders and archives.

| Item | Rule |
| --- | --- |
| `VPath`, `parts` | How a game path is folded, and which texts are refused. Two spellings of one file give equal `VPath`s |
| `ArchiveTier`, `ArchiveStrength` | Of two archives that hold the same file, the one loaded first wins. Not verified in the game |
| `SourceKind` | An archive, a folder of loose files, or the overwrite folder |
| `OverrideRank` | A number a caller may give a copy to put it in front of the usual order |

[`nvdata-vfs`](../nvdata-vfs/README.md) applies the rules to folders and archives and exports these types again. Its README gives the whole order, the folding rule and the source of each claim.

Used by `nvdata-vfs` and `nvmod-assets`.
