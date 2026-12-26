# Reading textures

Summary: every kind of DDS texture that a pack for the two games can hold is read, with all its sizes and all six sides of a cube, by the tools and by the engine.

`nvdata-dds` is the library that reads and writes the DDS textures of the LOD tools, of the engine and of the report on
real files. A texture has an older header of 128 bytes, and some have a newer one behind it. Both are read.

## State

Built: `Texture::read` reads both headers and every kind below. `read_texture_header` and `decode_texture` do the same
for files with the older header alone and refuse the newer one. The strict `read_header` and `decode` are for what
this library writes itself. `decode_image` reads the largest level of any kind and looks at nothing else, which takes
about 70 percent of the time of all levels.

The engine reads its textures through it. That a direction with two channels gets its third number, and that large
packs stay within the memory of a graphics card, is not built yet.

## How to use it

A player does nothing: a texture of a mod is read when the engine or a tool needs it. In code:

```rust
let texture = nvdata_dds::Texture::read(&bytes)?;  // both headers, and every level of the first side is there
let header = texture.header();                     // width, height, mip count, layout
let levels = texture.decode(0)?;                   // every level of the first side as RGBA, largest first
let blocks = texture.stored(5)?;                   // the bytes of the sixth side as they are in the file
let largest = nvdata_dds::decode_image(&bytes)?;   // the largest level alone
```

## What happens

| Kind | In the file as | Read as |
| --- | --- | --- |
| BC1, BC2, BC3 | DXT1, DXT3, DXT5, or the newer header | Colour and alpha |
| BC4, unsigned and signed | ATI1, BC4U, BC4S, or the newer header | Grey |
| BC5, unsigned and signed | ATI2, BC5U, BC5S, or the newer header | Red and green, blue is 0 |
| BC7 | the newer header | Colour and alpha |
| Plain colours of 16, 24 and 32 bits | masks, or the newer header | Colour and alpha |
| Grey of 8 and 16 bits, with or without alpha | masks, or the newer header | Grey |
| Alpha alone, 8 bits | a mask, or the newer header | Black with alpha |

- Signed numbers are moved up by 128, so that 0 is in the middle as in any other texture of directions.
- Plain pixels: the channel of each mask is widened to 8 bits as `value * 255 / (2^n - 1)`. A missing alpha mask, or for
  colours an alpha mask the flags do not call valid (flag 0x1 unset), reads as opaque. A row has `width * bits / 8` bytes
  with no padding.
- A level follows the one before it; a chain has the levels the header counts, each half the size of the one before, down
  to 1 by 1. The data must be at least as long as all the levels of the first side, or the file is refused as truncated
  before anything is allocated.
- `decode_image` needs the headers and the largest level only. A texture whose smaller levels are cut off, or whose level
  count is wrong, still gives it; all others refuse such a file.
- A texture smaller than 4 by 4 is read; the block rules apply to block-compressed formats only.
- A cube gives each of its six sides. One that says that it has fewer gives those, and its first side is always there.

**In the engine** blocks go to the graphics card as they are stored, with all levels, so a texture of BC7 does not flicker
in the distance. Unpacked to 32 bits are: a texture of blocks whose width or height is no multiple of four, one of BC4
that is used as a colour, and all plain pixels but grey of 8 bits that is used as a value. The surroundings that a part
mirrors need all six sides; anywhere else a cube is its first side. A texture with the newer header whose smaller levels
are cut off or miscounted is shown by its largest level alone, and one with the older header is then refused.

**What is refused** says so by name, with what was expected and the place in the file: "the DX10 header at offset 128 names
the pixel format 95 (BC6H_UF16), which is not one that is read".

| Refused | As |
| --- | --- |
| DXT2 and DXT4, numbers in floating point and channels of 16 bits with a code | `UnsupportedFormat` |
| BC6H, floating point, channels of 16 bits and signed numbers without blocks in the newer header | `UnsupportedDxgiFormat` |
| Colours from a palette, YUV, other bit counts, and masks that are missing, have gaps, lie outside or share a bit | `UnsupportedPixelLayout` |
| A texture with depth, a single row, or a list of textures | `UnsupportedShape` |
| A bad mark or size of a header, too little data, more levels than the size allows, a side over 16,384 pixels | `BadHeader`, `Truncated`, `BadMipCount`, `BadDimensions` |

## Limits and known faults

- Tags of the claims behind this are in [specs/dds/texture-formats.md](../../specs/dds/texture-formats.md) (claims C10
  to C24): how each kind is stored is documented; the widening, the unpadded rows, what stands in a channel that a kind
  does not have, and what is refused are choices of this reader and are `[hypothesis]` until a page or an observation
  says more.
- The engine takes for granted that the graphics card reads blocks, as it did before for the older kinds. Every kind can
  be unpacked, but nothing chooses that for a card that needs it.
- `decode_image` now refuses overlapping or non-contiguous masks (it used to read them, with meaningless channels).
- Whether the original game draws such a texture the same way is not measured.

## Where it lives

- Crate [`nvdata-dds`](../../crates/nvdata-dds/) (`src/texture.rs`, with `blocks.rs`, `masked.rs` and `newer.rs`),
  component [nvdata](../components/nvdata.md). In the engine `engine/crates/nvengine-assets/src/convert/dds.rs`.
- Generator: `nvdata_testkit::dds`. Tests: `crates/nvdata-dds/tests/every_kind.rs`, `masked.rs` and
  `largest_level.rs`; `same_as_before.rs` holds what was read before the newer kinds came. Fuzz:
  target `dds_texture` in `fuzz/lodwright/`, seeds in `fuzz/lodwright/seeds/dds_texture/`.
- Lane: `crates/nvdev-systest/tests/game_data_observed_textures.rs` counts, per error kind, what the reader still
  refuses ([the real-file lane](game-data-lane.md)).
