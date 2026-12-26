---
topic: texture-formats
system: dds
status: draft
---

# Texture files: the formats in use, size rules and mipmaps

## Scope

Which kinds of DDS texture Fallout 3 and New Vegas use in practice, what limits their size, and what mipmaps and cube maps need, as one public page of the editor's wiki states it. The layout of the file header is not on the GECK page; the claims C10 to C13 add the pixel format fields of uncompressed textures from Microsoft's public DDS pages. The claims C14 to C24 add what a mod can ship beyond that: the newer header, one and two channels, signed numbers, BC7 with all sizes, grey and alpha alone, and six sides. Advice on export tools is left out.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, DDS | https://geckwiki.com/index.php?title=DDS&oldid=36573 | 2026-11-21 |
| Microsoft Learn, DDS_PIXELFORMAT | https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-pixelformat | 2026-11-14 |
| Microsoft Learn, DDS file layout for textures | https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-file-layout-for-textures | 2026-11-14 |

These were read at their address on 2026-12-26 and are not in the archive.

| Page | Address |
| --- | --- |
| Microsoft Learn, Programming Guide for DDS | https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dx-graphics-dds-pguide |
| Microsoft Learn, DDS_HEADER | https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-header |
| Microsoft Learn, DDS_HEADER_DXT10 | https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-header-dxt10 |
| Microsoft Learn, DXGI_FORMAT | https://learn.microsoft.com/en-us/windows/win32/api/dxgiformat/ne-dxgiformat-dxgi_format |
| Microsoft Learn, DDS file layout for cubic environment maps | https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-file-layout-for-cubic-environment-maps |
| Microsoft Learn, Block Compression (Direct3D 10) | https://learn.microsoft.com/en-us/windows/win32/direct3d10/d3d10-graphics-programming-guide-resources-block-compression |
| Microsoft Learn, Texture Block Compression in Direct3D 11 | https://learn.microsoft.com/en-us/windows/win32/direct3d11/texture-block-compression-in-direct3d-11 |
| Microsoft Learn, BC7 Format | https://learn.microsoft.com/en-us/windows/win32/direct3d11/bc7-format |
| Microsoft Learn, Legacy Formats (Direct3D 10) | https://learn.microsoft.com/en-us/windows/win32/direct3d10/d3d10-graphics-programming-guide-resources-legacy-formats |
| Microsoft Learn, D3DFORMAT | https://learn.microsoft.com/en-us/windows/win32/direct3d9/d3dformat |
| Chuck Walbourn, The DDS File Format Lives (the text, not its code) | https://walbourn.github.io/the-dds-file-format-lives |
| Khronos, Data Format Specification 1.4, sections 19 and 20 | https://registry.khronos.org/DataFormat/specs/1.4/dataformat.1.4.html |

## Claims

### C1

- claim: Fallout 3 and New Vegas draw through Direct3D 9, which knows about 60 surface formats; five are in common use by the games and by mods: DXT1 without alpha, DXT1 with one bit of alpha, DXT3, DXT5 and uncompressed ARGB with 8 bits per channel.
- tag: documented
- source: https://geckwiki.com/index.php?title=DDS&oldid=36573
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A count of the texture formats in the archives shipped with New Vegas, read as data, in which a format outside these five is common.

### C2

- claim: The DXT formats store the picture in blocks of 4 by 4 pixels, each block taking 64 or 128 bits depending on the format, and they lose detail. Because of the blocks a compressed texture is at least 4 by 4 pixels and each side is a power of two; the sides need not be equal. A texture that breaks this can cause faults up to a crash.
- tag: documented
- source: https://geckwiki.com/index.php?title=DDS&oldid=36573
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A DXT texture of 3 by 3 pixels, or one with a side of 61 pixels, that the original game loads and draws without any fault.

### C3

- claim: DXT1 without alpha keeps red, green and blue at 5, 6 and 5 bits. DXT1 with alpha keeps the three at 5 bits each and uses the freed bit as alpha, on or off. DXT3 and DXT5 keep colour as DXT1 does and add 64 bits of alpha per block: DXT3 stores the alpha values as they are, DXT5 interpolates them and gives smoother gradients. ARGB keeps all four channels at 8 bits.
- tag: documented
- source: https://geckwiki.com/index.php?title=DDS&oldid=36573
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A DXT5 block that decodes to the right alpha when its alpha half is read as sixteen plain 4-bit values.

### C4

- claim: A texture cut out by alpha testing from DXT1 with alpha can show dark or black edges.
- tag: documented
- source: https://geckwiki.com/index.php?title=DDS&oldid=36573
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A side-by-side view in the original game of the same alpha-tested mesh with a DXT1 alpha texture and an ARGB one that shows identical edges at every distance.

### C5

- claim: Uncompressed ARGB costs far more memory, and many such textures in view at once can exhaust memory.
- tag: documented
- source: https://geckwiki.com/index.php?title=DDS&oldid=36573
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A measurement of the original game in which a scene with all textures as ARGB uses no more memory than the same scene with DXT textures.

### C6

- claim: A cube map is stored as DXT1 or as ARGB.
- tag: documented
- source: https://geckwiki.com/index.php?title=DDS&oldid=36573
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cube map among the textures shipped with New Vegas, read as data, in DXT5.

### C7

- claim: A texture may carry a chain of smaller copies of itself, mipmaps, used when it is seen from afar. A texture without them costs frame time, because the full picture has to be reduced on the fly. Textures of the interface are the exception: they are flat and need none.
- tag: documented
- source: https://geckwiki.com/index.php?title=DDS&oldid=36573
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A frame-time measurement of the original game in which a scene whose distant textures have no mipmaps is as fast as the same scene with them.

### C8

- claim: The textures in the archives of New Vegas and Fallout 3 are DXT1, DXT3, DXT5, ARGB8888, ARGB4444 and RGB888 only: 26,907 and 16,336 textures, with 29 and 22 uncompressed ones; no ATI2 and no extended header. Every block-compressed texture has power-of-two sides of at least 4, and the data length of every texture equals the surfaces its header describes.
- tag: observed
- source: observation:texture-headers-and-formats
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:texture-headers-and-formats.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A texture of another format in more than a few files, or a block-compressed texture whose side is not a multiple of 4.

### C9

- claim: Whenever the mip flag is set in a texture of the two games the chain is full (24,693 and 15,072 textures). The flag is absent in 2,214 and 1,264 textures, 1,774 and 1,159 of them in the interface folder. The cube maps are 6 and 4 textures, all DXT1.
- tag: observed
- source: observation:texture-headers-and-formats
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:texture-headers-and-formats.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A texture with the mip flag and a chain that is not full, or a cube map that is not DXT1.

### C10

- claim: The pixel format of a DDS header is eight 32-bit fields from file offset 76: size (32), flags, FourCC, RGB bit count, red mask, green mask, blue mask and alpha mask. Flag 0x1 says the alpha mask is valid, flag 0x4 that the FourCC is valid, flag 0x40 that the data is uncompressed RGB and that the bit count and the three RGB masks are valid. The pixel data of the first level follows the 128 bytes of magic and header.
- tag: documented
- source: https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-pixelformat
- method: read; the page is recorded as row dds-pixel-format-masks in notices/lodwright-rs/provenance/sources.toml
- tried: rung 1
- date: 2026-12-15
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file whose uncompressed pixels cannot be read with these fields in the original game while the same file is read by the page's rules.

### C11

- claim: The mip chain of a texture has, after the largest level, levels of half the size of the one before with a minimum of one pixel, down to 1 by 1; the levels follow one another in the file. The ARGB8888, ARGB4444 and RGB888 layouts of C8 are 32, 16 and 24 bits per pixel, so a level of an uncompressed texture is its width times its height times its bytes per pixel.
- tag: documented
- source: https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-file-layout-for-textures
- method: read; the page is recorded as row dds-mip-chain in notices/lodwright-rs/provenance/sources.toml; the bit counts of the three layouts are the observed ones of C8
- tried: rung 1
- date: 2026-12-15
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An uncompressed texture of the archives whose data length is not the sum of its levels computed this way.

### C12

- claim: The reader of nvdata-dds reads an uncompressed texture of 16, 24 or 32 bits as follows: a row has no padding beyond width times bytes per pixel; each channel is the bits under its mask, widened to 8 bits as value times 255 over the largest value the mask holds; an alpha mask the flags do not call valid, or a zero alpha mask, reads as opaque. The rows without padding agree with the observation of C8 (the data length of every texture equals its surfaces) and are a choice for every other file; the widening is a choice, not a statement of any page.
- tag: hypothesis
- source: none
- method: none; reader choice
- tried: rung 1: the pages of C10 and C11 do not state row padding or widening for uncompressed data; rung 2: observation:texture-headers-and-formats counted lengths only, so only the unpadded rows are supported there.
- date: 2026-12-15
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An uncompressed texture of the games whose data length is not width times height times bytes per pixel for the levels of its header, or a file whose widened colours differ from what the original game draws.

### C13

- claim: The reader refuses, with its own error kind, every uncompressed layout the pages do not describe in a way it can read. For colours that is any bit count other than 16, 24 and 32, and a colour mask that is missing; for grey (C20) any bit count other than 8 and 16; for alpha alone any other than 8. For all of them it is a mask that is not one run of set bits or is wider than the bit count, and two masks that share a bit. A pixel format without a FourCC and without one of the flags for colours, grey and alpha is refused too, and so is one with colours from a palette. These are limits of the reader and not statements about the games.
- tag: hypothesis
- source: none
- method: none; reader choice
- tried: rung 1: the pages name the flags and masks and no rule on runs or overlap; rung 2: the observation of C8 found only the three layouts of C8 in the archives, so no other layout is needed to read the games themselves.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A texture of the games with a mask that is not one run of bits, or two masks that share a bit, that the original game draws.

### C14

- claim: When the FourCC is `DX10`, a second header of 20 bytes follows the 128 bytes of the first: five 32-bit numbers, which are the kind of pixels (a value of DXGI_FORMAT), the dimension (2 for a row, 3 for a flat texture, 4 for one with depth), other options (0x4 marks six sides), how many textures there are (for six sides how many cubes), and in the lowest 3 bits of the last one what the alpha is for. The pixels begin at byte 148. Size, count of levels and everything else stay in the first header.
- tag: documented
- source: https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-header-dxt10
- method: read, 2026-12-26; the numbers of the kinds are on the page of DXGI_FORMAT
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A file with that FourCC whose pixels begin elsewhere and that common programs show rightly.

### C15

- claim: In the first header, BC4 has the FourCC `BC4U` or `ATI1`, signed BC4 `BC4S`, BC5 `ATI2` or `BC5U`, and signed BC5 `BC5S`. BC7 has none and needs the second header. Some kinds have a number in place of four letters: 36 and 110 to 116 are kinds with 16 or 32 bits for each channel, and 117 is one for bumps.
- tag: documented
- source: https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dx-graphics-dds-pguide
- method: read, 2026-12-26; `ATI1` is in the table of Texture Block Compression in Direct3D 11, and that `BC5U` is in use is said by Chuck Walbourn
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A file with one of these codes whose blocks make sense only as another kind.

### C16

- claim: A block of BC4 has 8 bytes for 4 by 4 pixels of one channel: two values of 8 bits, then sixteen codes of 3 bits, the first pixel in the lowest bits. Code 0 is the first value and code 1 the second. When the first is larger than the second, the codes 2 to 7 are the six steps between them, each a seventh. Otherwise the codes 2 to 5 are four steps, each a fifth, 6 is the lowest value there is and 7 the highest. A block of BC5 is two of these, red and then green. It is the way in which BC3 keeps its alpha.
- tag: documented
- source: https://learn.microsoft.com/en-us/windows/win32/direct3d10/d3d10-graphics-programming-guide-resources-block-compression
- method: read, 2026-12-26; the order of the bits is in section 19.1 of the specification of Khronos
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A block of BC4 made by a common tool that reads as another picture by these rules.

### C17

- claim: In the signed kinds of BC4 and BC5 the two values are signed numbers of 8 bits, where 127 stands for 1, and -127 and -128 both for -1. The lowest value there is, code 6, is -1. All else is as in C16. Which of the two values is the larger one is not defined for the pair -127 and -128, and no tool should write it.
- tag: documented
- source: https://registry.khronos.org/DataFormat/specs/1.4/dataformat.1.4.html
- method: read, 2026-12-26, sections 19.2 and 19.4
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A signed block made by a common tool that a graphics card reads as another picture.

### C18

- claim: A cube has its six sides one after the other in the order positive X, negative X, positive Y, negative Y, positive Z, negative Z, and each side has all its levels before the next one begins. The first header marks it in its second word of capabilities, at byte 112: 0x200 for a cube, and 0x400 to 0x8000 for each side. With the second header it is the option 0x4 there, and the count of cubes is 1.
- tag: documented
- source: https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-file-layout-for-cubic-environment-maps
- method: read, 2026-12-26; the marks are on the page of DDS_HEADER
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A cube whose sides come in another order and that common programs show rightly.

### C19

- claim: A texture with depth has the mark 0x200000 in the same word of capabilities, and its depth is at byte 24. A list of textures needs the second header.
- tag: documented
- source: https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-header
- method: read, 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A texture with depth that lacks the mark and that common programs show rightly.

### C20

- claim: Pixels of grey have the flag 0x20000, their bit count, and their mask in the field of the red one: 8 or 16 bits of grey, 8 of grey with 8 of alpha, or 4 with 4. With alpha the flag 0x1 can be there too; the table of the programming guide names these two kinds without it. Pixels of alpha alone have the flag 0x2, 8 bits, and their mask in the field of the alpha.
- tag: documented
- source: https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-pixelformat
- method: read, 2026-12-26; the kinds are in the table of the programming guide
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A file with these flags whose grey is not under the red mask.

### C21

- claim: Every level of a compressed texture is stored in whole blocks, also one that is smaller than 4 by 4 pixels, and this holds for BC4, BC5 and BC7 as for the older kinds. A block of BC7 has 16 bytes. So the levels of BC7 lie as those of BC3 do.
- tag: documented
- source: https://learn.microsoft.com/en-us/windows/win32/direct3d11/bc7-format
- method: read, 2026-12-26; the bytes of a level are on the page of C11 and in the programming guide
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A texture of BC7 with all levels whose length is not the sum of its levels computed so.

### C22

- claim: Kinds that do not hold red, green, blue and alpha are read as follows. One channel, of grey or of BC4, is grey: red, green and blue have it, and alpha is full. Two channels, of BC5 or of the kind R8G8, are red and green, blue is 0 and alpha is full. Alpha alone has black for its colour. Signed numbers are moved up by 128, so that 0 is 128 as in the usual texture of directions; -128 gives 0 and -127 gives 1, and the lowest value of a block, code 6, gives 0. Channels of 10 and 16 bits are cut down to 8. What the second header says of sRGB and of its alpha is not used: whoever uses the texture knows whether it is a colour.
- tag: hypothesis
- source: none
- method: none; reader choice
- tried: rung 1: Legacy Formats says that grey in Direct3D 9 has the same number in all three colours, D3DFORMAT that alpha alone has black and that other channels that are missing are 1, and the specification of Khronos that BC4 is red and BC5 red and green. For two channels and for BC4 under Direct3D 9 no page says what a shader of the games gets.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mod for these games with a texture of one of these kinds that the original game draws otherwise.

### C23

- claim: The reader refuses by name what it does not read: the kinds DXT2 and DXT4, whose colours are multiplied with their alpha already; BC6H and everything with numbers in floating point; two or four channels of 16 bits; signed numbers without blocks; kinds without a type; colours from a palette; textures with depth, in one row, or in a list. A dimension or a count of 0 in the second header counts as a flat texture and as one of them. The mark for six sides counts in either header.
- tag: hypothesis
- source: none
- method: none; reader choice
- tried: rung 1: the pages say how these are stored, not whether a tool for these games writes them.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A pack for New Vegas or Fallout 3 with a texture of one of these kinds.

### C24

- claim: The engine gives a texture of blocks to the graphics card as it is stored, with all levels. It unpacks one whose width or height is not a multiple of four, because a card takes no such texture, and one of BC4 that is used as a colour, because a card would show it in red. The values of signed blocks are moved as in C22 without unpacking them, by the highest bit of the two values at the start of each. Grey of 8 bits that is no colour stays one channel. All other plain pixels are unpacked to 32 bits.
- tag: hypothesis
- source: none
- method: none; engine choice
- tried: rung 1: that sides are a multiple of four is a rule of the graphics interface that the engine uses (WebGPU, texture compression BC); the rest is a choice
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A graphics card that shows a signed block moved in this way other than the unpacked picture.

## What is read

The numbers are those of DXGI_FORMAT in the second header. "Older" is the FourCC or the kind of D3DFORMAT in the first one.

| Kind | Older | Number | Read as |
| --- | --- | --- | --- |
| BC1 | `DXT1` | 71, 72 | Colour, alpha on or off |
| BC2 | `DXT3` | 74, 75 | Colour and alpha |
| BC3 | `DXT5` | 77, 78 | Colour and alpha |
| BC4 | `ATI1`, `BC4U` | 80 | Grey |
| BC4, signed | `BC4S` | 81 | Grey, 128 higher |
| BC5 | `ATI2`, `BC5U` | 83 | Red and green |
| BC5, signed | `BC5S` | 84 | Red and green, 128 higher |
| BC7 | none | 98, 99 | Colour and alpha |
| 32 bits | A8R8G8B8, X8R8G8B8 and any masks of C13 | 28, 29, 87, 88, 91, 93, and 24 with 10 bits for each colour | Colour and alpha |
| 24 bits | R8G8B8 and any masks | none | Colour |
| 16 bits | A4R4G4B4, R5G6B5, A1R5G5B5 and any masks | 115, 85, 86 | Colour and alpha |
| Grey | L8, L16, A8L8, A4L4 | 61, 56 | Grey, with alpha where there is one |
| Alpha alone | A8 | 65 | Black with alpha |
| Two channels of 8 bits | none | 49 | Red and green |

## Open questions

- What exactly happens below 4 by 4 pixels or with a side that is not a power of two: which cases crash, which only draw wrongly? The page names the range of faults and no case.
- Is there an upper limit on the size of a texture? The page gives none.
- Do uncompressed textures have to be powers of two as well? The page ties the rule to block compression. The reader of nvdata-dds does not require it.
- Which header variants and which of the kinds of C14 to C20 the original game accepts: not on any page. The page D3DFORMAT has no BC7 among the formats of Direct3D 9, so a pack that has them needs an engine that reads them.
- What a shader of the original game gets for the channels that BC4 and BC5 do not have (C22).
