---
topic: zlib-streams
system: inflate
status: draft
---

# The zlib streams in plugin records, archives and saves

## Scope

How a zlib stream is laid out and what a reader does with a stream whose trailer is missing or wrong. The crate
`nvdata-inflate` is written from this. Where the compressed streams sit (a record body, an archive entry, a save
section) is in the specs of those formats; the record body is in `specs/esm/container.md`.

## Claims

### C1

- claim: A zlib stream starts with two header bytes: the low four bits of the first are the method (8 is deflate), its high four bits are the window size exponent minus 8 (at most 7), and the two bytes read as one big-endian number are a multiple of 31.
- tag: documented
- source: https://www.rfc-editor.org/rfc/rfc1950
- method: read
- tried: rung 1
- date: 2026-12-14
- by: porter
- confidence: medium
- falsified-by: A zlib stream accepted by a reference decoder whose first two bytes break one of the three rules.

### C2

- claim: The second header byte has a flag (0x20) that says a preset dictionary follows; a stream with it set needs a dictionary that is not in the stream.
- tag: documented
- source: https://www.rfc-editor.org/rfc/rfc1950
- method: read
- tried: rung 1
- date: 2026-12-14
- by: porter
- confidence: medium
- falsified-by: A reference decoder that inflates a stream with that flag set and no dictionary.

### C3

- claim: After the final deflate block the stream holds an Adler-32 checksum of the uncompressed data, four bytes, most significant byte first; the checksum is two sums modulo 65521 that start at 1 and 0.
- tag: documented
- source: https://www.rfc-editor.org/rfc/rfc1950
- method: read
- tried: rung 1
- date: 2026-12-14
- by: porter
- confidence: medium
- falsified-by: A stream from a reference encoder whose trailer is not the checksum of its output in that byte order.

### C4

- claim: A stored deflate block is one byte (final flag in the lowest bit, block type 0 in the next two), then its length and the bitwise complement of its length as two little-endian 16-bit numbers, then that many raw bytes; one block holds at most 65535 bytes.
- tag: documented
- source: https://www.rfc-editor.org/rfc/rfc1951
- method: read
- tried: rung 1
- date: 2026-12-14
- by: porter
- confidence: medium
- falsified-by: A reference decoder that refuses a stored block written this way, or an encoder that writes a longer one.

### C5

- claim: A back-reference that reaches before the start of the output is invalid data and a reader refuses it.
- tag: documented
- source: https://www.rfc-editor.org/rfc/rfc1951
- method: read
- tried: rung 1
- date: 2026-12-14
- by: porter
- confidence: medium
- falsified-by: A reference decoder that inflates a block whose first symbol copies from a distance greater than the output so far.

### C6

- claim: Some compressed streams in the game's own files have no Adler-32 after the last deflate block, and a reader that follows the game has to accept them and say so.
- tag: observed
- source: observation:archive-layout-and-compression
- method: counted in the owner's data files, read as data and never decoded for content; the lane tests and the numbers are in the observation
- tried: earlier: rung 1: the stream documents say a trailer is part of the stream and say nothing of the game's files. Rung 2 and 3: not tried yet. Rung 2: observation:archive-layout-and-compression.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A scan of the compressed streams of the player's own plugins and archives that finds every one with a trailer.

### C7

- claim: At least one compressed record in the game's own plugins ends in an Adler-32 that is not the checksum of its output, while the deflate data ends cleanly and gives exactly the declared size.
- tag: observed
- source: observation:plugin-record-compression
- method: counted in the owner's data files, read as data and never decoded for content; the lane tests and the numbers are in the observation
- tried: earlier: rung 1: nothing public found. Rung 2 and 3: not tried yet. Rung 2: observation:plugin-record-compression.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A scan of the player's plugins in which the checksum of every record's output matches its trailer.

### C8

- claim: The game accepts a compressed stream that has bytes after its Adler-32.
- tag: hypothesis
- source: lead:nvforever@fe9e966b4c576b2809a0fd732417b2bf523808e7:crates/fnv-inflate/src/lib.rs
- method: read the lead
- tried: rung 1: nothing public found. Rung 2 and 3: not tried yet. The lead itself says the game's reader is not known to refuse them.
- date: 2026-12-14
- by: porter
- confidence: low
- falsified-by: A run of the original game on a plugin with a compressed record that has extra bytes after its checksum, in which that record is refused or the plugin fails to load.

## Open questions

- Which of C6 to C8 the player's files show: an observation request that scans the streams of the player's plugins and archives and prints counts only.
