---
topic: archive-layout
system: bsa
status: draft
---

# The layout of an archive file

## Scope

The header, the folder and file records, the name block, the file data, the sort order and the byte order of an archive (BSA), as public pages state them. One page describes version 104 and says that Fallout 3 and New Vegas use it; another describes version 103 of Oblivion. Claims say which version they are about. A third page states how a path is prepared before its hash is taken; the arithmetic of the hash is not in this file (see the open questions). Which archive wins when two hold the same path is not on these pages.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| UESP, Skyrim Mod:Archive File Format | https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605 | 2026-11-21 |
| UESP, Oblivion Mod:BSA File Format | https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format | 2026-11-21 |
| UESP, Oblivion Mod:Hash Calculation | https://en.uesp.net/wiki/Oblivion_Mod:Hash_Calculation | 2026-11-21 |

## Claims

**Versions**

### C1

- claim: The version number in the header tells the variants apart: 103 is Oblivion, 104 is Fallout 3, New Vegas and the first edition of Skyrim, 105 is the special edition of Skyrim. Versions 103 and 104 are nearly the same layout.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An archive shipped with New Vegas whose version field is not 104.

**The parts in order**

### C2

- claim: An archive is five parts one after another: the header; one folder record per folder; one block per folder holding the name of the folder and the records of its files; the block of file names; the file data.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A version 104 archive in which the folder records do not start directly after the header.

### C3

- claim: The header is 36 bytes: the three characters BSA and a zero byte; the version; the position of the folder records, which is always 36; the archive flags; the number of folders; the number of files; the summed length of all folder names; the summed length of all file names; and the file-type flags. Each of the seven numbers before the last takes 32 bits. The length of the folder names counts their terminators and not their length bytes; the length of the file names counts their terminators.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A version 104 archive whose third header number is not 36.

### C4

- claim: In version 104 the file-type flags are 16 bits followed by 16 bits of padding; the page on version 103 gives them as one 32-bit number. The bits are 0x1 meshes, 0x2 textures, 0x4 menus, 0x8 sounds, 0x10 voices, 0x20 shaders, 0x40 trees, 0x80 fonts, 0x100 miscellaneous.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An archive of New Vegas that holds only textures and has a file-type value other than 0x2 in its low 16 bits.

**Archive flags**

### C5

- claim: The archive flags of version 104 are: 0x1 the archive holds folder names; 0x2 it holds file names; 0x4 files are compressed unless a file says otherwise; 0x8 keep folder names; 0x10 keep file names; 0x20 keep the offsets of file names; 0x40 the archive is for the Xbox 360; 0x80 keep strings during start-up; 0x100 each file's data starts with its own path; 0x200 a compression used on the Xbox 360 only, valid only together with 0x4.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A version 104 archive with flag 0x100 clear whose file data begins with a path string.

### C6

- claim: The flags 0x8, 0x10, 0x20 and 0x80 change nothing in the layout of the file; the pages take them for hints to the game.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two version 104 archives of the same content that differ only in one of these four flags and differ in any byte other than the flag field.

### C7

- claim: Every archive shipped by the publisher has the flags 0x1 and 0x2 set, and the pages warn that the game may refuse an archive in which one of them is clear.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An archive without folder names or without file names whose files the original game loads.

### C8

- claim: For version 103 the page gives the flags 0x1, 0x2, 0x4 and 0x40 the same meaning as in version 104, does not know what 0x8, 0x10, 0x20, 0x80, 0x100, 0x200 and 0x400 do there, and says that 0x100, 0x200 and 0x400 are set in every archive shipped with Oblivion.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An archive shipped with Oblivion in which flag 0x400 is clear.

**Folder and file records**

### C9

- claim: A folder record of versions 103 and 104 is 16 bytes: the 64-bit hash of the folder path, the 32-bit number of files in the folder and a 32-bit offset to the folder's block of file records. The offset is too large by the summed length of all file names: that header value has to be taken off to get the position in the file.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A version 104 archive in which a folder offset minus the summed file name length does not point at the length byte of that folder's name.

### C10

- claim: In version 105 a folder record has two more 32-bit fields of padding, one after the file count and one after the offset, which makes it 24 bytes.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A version 105 archive whose folder records are 16 bytes apart.

### C11

- claim: The block of a folder starts with the folder's name when flag 0x1 is set: one length byte, the characters, one zero byte. Then come the file records of the folder, as many as the folder record says, each 16 bytes: the 64-bit hash of the file name, a 32-bit size and a 32-bit offset to the file's data counted from the first byte of the archive.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A version 104 archive in which a file offset, taken from the start of the archive, does not point at that file's data.

### C12

- claim: Bit 0x40000000 of a file's size field is not part of the size: when it is set, the file is stored the other way round from the archive's default, uncompressed in an archive that compresses by default and compressed in one that does not.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file with the bit set in an archive with flag 0x4 whose data inflates as a zlib stream after its size prefix.

### C13

- claim: The page on version 103 adds that the top bit of the size field, 0x80000000, is not part of the size either and is kept for the program's own bookkeeping.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file record in an archive shipped with Oblivion whose size only fits the data when the top bit is counted.

**Names and data**

### C14

- claim: The block of file names is there only when flag 0x2 is set. It holds the name of every file in lower case, without its folder, each closed by a zero byte, in the same order as the file records.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A version 104 archive whose n-th name in the block hashes to something other than the hash of the n-th file record.

### C15

- claim: The data of an uncompressed file is its bytes. The data of a compressed file is a 32-bit number, the size once inflated, followed by the compressed bytes; the size in the file record counts those four bytes too. The compression is zlib in versions 103 and 104 and LZ4 in version 105.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A compressed file of a New Vegas archive whose record size equals the compressed bytes alone, without the four bytes of the prefix.

### C16

- claim: With flag 0x100 set, the data of every file, compressed or not, starts with the full path of the file as one length byte and the characters, with no terminator; the real data comes directly after it.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A version 104 archive with flag 0x100 set in which the first byte of a file's data is not the length of the path that follows.

**Order and byte order**

### C17

- claim: Folders are stored in rising order of their hash, compared as an unsigned 64-bit number, and the files of each folder in rising order of theirs; the files of one folder stay together.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An archive shipped with New Vegas with two neighbouring folder records whose hashes fall.

### C18

- claim: With flag 0x40 clear every number of the archive, the 64-bit hashes included, is stored low byte first. With the flag set the numbers after the header and the hashes are stored high byte first.
- tag: documented
- source: https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:BSA_File_Format (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An archive of the PC edition of New Vegas whose folder count reads sensibly only high byte first.

**Preparing a path for its hash**

### C19

- claim: Before a hash is taken the path is put in lower case and every forward slash becomes a backslash. A folder is hashed as its whole path without a separator at the start or the end, and a dot inside a folder path does not start an extension. A file is hashed from its name alone, without folders; the name without its extension and the extension, the dot included, enter the calculation as two separate parts. The same hash serves the archives of Oblivion and of Skyrim.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Hash_Calculation
- method: read; page saved 2026-11-21; also read https://en.uesp.net/w/index.php?title=Skyrim_Mod:Archive_File_Format&oldid=3098605 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A folder record of a shipped archive whose stored hash is reproduced only when the path is hashed with a trailing backslash or in mixed case.

### C20

- claim: Every archive of the New Vegas and Fallout 3 roots is version 104 (21 and 16 archives). The folder records start at 36, the folder records and the file records are 16 bytes, the counts equal the header, every folder block lies where its record says, the folder-name length counts the terminators and the file data follows the block of file names. Three archives differ from claim C14: their block of file names has extra zero bytes after the names. In 9 archives the 16 bits after the file-type flags are not zero, which differs from claim C4.
- tag: observed
- source: observation:archive-layout-and-compression
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:archive-layout-and-compression.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An archive of the player's whose folder block does not lie where its folder record says.

### C21

- claim: In the archives of the two games the flag 0x4 predicts compression: 41,803 of 41,804 and 26,573 of 26,574 files in archives with 0x4 inflate to their stated length, none of about 273,000 files in archives without it does, and every stream starts with 0x78 0x9C. The size bit 0x40000000 and the bit 0x80000000 are set in no file, so claims C12 and C13 are neither supported nor refuted by this data. The flag 0x40 is set in no archive, so claim C18 about the high-byte-first reading is not observed.
- tag: observed
- source: observation:archive-layout-and-compression
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:archive-layout-and-compression.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file in an archive with 0x4 set that does not inflate (other than an empty compressed entry), or one in an archive without 0x4 that does.

### C22

- claim: With flag 0x100 set the path stored before the data of every file equals the folder and the file name in 22,075 of 22,075 files (New Vegas, 2 archives) and 12,280 of 12,280 files (Fallout 3, 1 archive), as claim C16 says.
- tag: observed
- source: observation:archive-layout-and-compression
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:archive-layout-and-compression.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file in an archive with 0x100 whose embedded path is not its folder and file name.

### C23

- claim: The stored hash of every folder and file of the archives equals the result of the hash function of this repository's reader when the name is prepared as claim C19 says: 4,584 and 2,923 folders and 182,177 and 159,155 files, none unequal, none out of order and none equal to its neighbour, as claim C17 says.
- tag: observed
- source: observation:archive-name-hash-prose
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:archive-name-hash-prose.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A name whose stored hash differs from the computed one, or a neighbour pair out of order.

## Open questions

- The arithmetic of the 64-bit hash. The hash page states it only as program listings taken from other projects' tools, one of them under a licence notice. A listing is not documentation by the research method, so no claim is written from them here; a page that states the arithmetic in prose is wanted.
- The page on version 103 says in its table of the file data that the data is compressed when the second bit of the archive flags is set, while its own flag table gives compression to the third bit, 0x4, and file names to the second, 0x2. The two statements of the one page are kept side by side; the version 104 page ties compression to 0x4 and the size bit only.
- The page on version 103 says that all numbers of a file with flag 0x40 are high byte first; the page on version 104 says the numbers after the header. Whether the header of such a file is itself high byte first is not settled. It does not matter for the PC files.
- What does flag 0x80 do in version 103? The page ties it loosely to the settings bInvalidateOlderFiles and bCheckRuntimeCollisions and to flag 0x4 without saying how.
- Which archive flags and file-type flags does New Vegas itself act on, and does it refuse an archive without 0x1 or 0x2? The pages say only that it may.
- Does any archive shipped with New Vegas set 0x100? The version 104 page takes its example from Skyrim.
- How do archive files and loose files rank against each other, and archives among themselves? Not on these pages.
