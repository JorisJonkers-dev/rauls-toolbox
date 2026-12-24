# Reading textures

Summary: read the header and every mip level of a DDS texture, block-compressed or uncompressed (16, 24 and 32 bits), with `nvdata-dds`.

`nvdata-dds` is the library that reads and writes the DDS textures of the LOD tools and the real-file lane. It reads the
legacy 128-byte header. Block-compressed textures (DXT1, DXT3, DXT5 and ATI2) were always read; the uncompressed
pixel layouts described by colour masks are read since the owner's decision of 2026-12-15, because the real-file lane
found some of them in the archives of both games ([observation](../../specs/observations/texture-headers-and-formats.md)).

## State

Built: `read_texture_header` and `decode_texture` read both kinds of layout. The older `read_header` and `decode` stay
block-only, and `decode_image` reads the largest level of either kind (it also reads BC7 with a DX10 header) and looks
at nothing else, which takes about 70 percent of the time of all levels.

## How to use it

```rust
let header = nvdata_dds::read_texture_header(&bytes)?; // width, height, mip count, layout
let levels = nvdata_dds::decode_texture(&bytes)?;      // every level as RGBA, largest first
let largest = nvdata_dds::decode_image(&bytes)?;       // the largest level alone
```

## What happens

Uncompressed layouts that are read (the pixel format flag 0x40 is set, no `FourCC`):

| Bits | Masks | Example names |
| --- | --- | --- |
| 32 | four colour masks, alpha optional | ARGB8888, XRGB8888 |
| 24 | three colour masks | RGB888 |
| 16 | three or four colour masks | ARGB4444, RGB565, ARGB1555 |

- The channel of each mask is widened to 8 bits as `value * 255 / (2^n - 1)`. A missing alpha mask, or an alpha mask the
  flags do not call valid (flag 0x1 unset), reads as opaque.
- A row has `width * bits / 8` bytes and a level follows the one before it with no padding; a chain has the levels the
  header counts, each half the size of the one before, down to 1 by 1. The data must be at least as long as all the
  levels, or the file is refused as truncated before anything is allocated.
- `decode_image` needs the header and the largest level only. A texture whose smaller levels are cut off, or whose level
  count is wrong, still gives it; `decode` and `decode_texture` refuse such a file.
- A texture smaller than 4 by 4 is read; the block rules apply to block-compressed formats only.
- A cube map's extra faces are not read: only the first face's chain is (the header's face flags are ignored, as for
  block-compressed files).

Refused with `DdsError::UnsupportedPixelLayout { flags, bits }`: any bit count other than 16, 24 and 32; a pixel format
without the RGB flag (luminance, alpha only, YUV, bump maps and everything else the documentation lists beyond RGB); a
colour mask that is zero, not one run of set bits, or outside the bit count; two masks that share a bit. Refused with
their own kinds as before: a `DX10` header (`Dx10Header`), a `FourCC` of another format (`UnsupportedFormat`), a bad
magic or size (`BadHeader`), too little data (`Truncated`, also for a file that ends inside its header), a bad mip
count, a size over the cap. The message says what was expected and what was found, with the place in the file: "the file
is cut off: the largest level takes 128 bytes from offset 128, but only 72 follow".

## Limits and known faults

- Tags of the claims behind this are in [specs/dds/texture-formats.md](../../specs/dds/texture-formats.md) (claims C10
  to C13): the pixel format fields are documented; the widening, the unpadded rows and the refusal of masks that are not
  runs are choices of this reader and are `[hypothesis]` until a page or an observation says more.
- `decode_image` now refuses overlapping or non-contiguous masks (it used to read them, with meaningless channels).
- Whether the original game draws such a texture the same way is not measured.

## Where it lives

- Crate [`nvdata-dds`](../../crates/nvdata-dds/) (`src/masked.rs`), component [nvdata](../components/nvdata.md).
- Generator: `nvdata_testkit::dds`. Tests: `crates/nvdata-dds/tests/masked.rs` and `largest_level.rs`. Fuzz: target
  `dds_texture` in `fuzz/lodwright/`, seeds in `fuzz/lodwright/seeds/dds_texture/`.
- Lane: `crates/nvdev-systest/tests/game_data_observed_textures.rs` counts, per error kind, what the reader still
  refuses ([the real-file lane](game-data-lane.md)).
