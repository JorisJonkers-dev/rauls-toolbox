---
topic: texture-formats
system: dds
status: draft
---

# Texture files: the formats in use, size rules and mipmaps

## Scope

Which kinds of DDS texture Fallout 3 and New Vegas use in practice, what limits their size, and what mipmaps and cube maps need, as one public page of the editor's wiki states it. The layout of the file header is not on the GECK page; the claims C10 to C13 add the pixel format fields of uncompressed textures from Microsoft's public DDS pages. Advice on export tools is left out.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, DDS | https://geckwiki.com/index.php?title=DDS&oldid=36573 | 2026-11-21 |
| Microsoft Learn, DDS_PIXELFORMAT | https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-pixelformat | 2026-11-14 |
| Microsoft Learn, DDS file layout for textures | https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-file-layout-for-textures | 2026-11-14 |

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

- claim: The reader refuses, with its own error kind, every uncompressed layout the pages do not describe in a way it can read: any bit count other than 16, 24 and 32; a pixel format without flag 0x40 and without a FourCC (luminance, alpha only and the other flag values); a colour mask that is zero, not one run of set bits, or wider than the bit count; two masks that share a bit. These are limits of the reader and not statements about the games.
- tag: hypothesis
- source: none
- method: none; reader choice
- tried: rung 1: the pages name the flags and masks and no rule on runs or overlap; rung 2: the observation of C8 found only the three layouts of C8 in the archives, so no other layout is needed to read them.
- date: 2026-12-15
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A texture of the games with a mask that is not one run of bits, or two masks that share a bit, that the original game draws.

## Open questions

- What exactly happens below 4 by 4 pixels or with a side that is not a power of two: which cases crash, which only draw wrongly? The page names the range of faults and no case.
- Is there an upper limit on the size of a texture? The page gives none.
- Do uncompressed textures have to be powers of two as well? The page ties the rule to block compression. The reader of nvdata-dds does not require it.
- The layout of the DDS header and which header variants the game accepts: not on any saved page of this group.
