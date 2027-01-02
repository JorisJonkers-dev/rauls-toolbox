// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-dds
//! DDS output for the LOD pipeline: an image buffer, box and Lanczos resampling, mip chains, BC1, BC3 and BC5
//! encoding through the permissively licensed `texpresso` crate, and the `ddsfile` crate for the container.
//!
//! [`Texture`] reads what a mod can ship: BC1 to BC5 and BC7, colours, grey and alpha in plain pixels, the older header
//! and the newer one, with every level and all six sides of a cube.
//!
//! Files are written with the 128-byte legacy header only (`DXT1`, `DXT5` and `ATI2` `FourCC`s); a `DX10` header is
//! never written, and [`decode`], which is for what this crate writes, refuses it. Gamma and brightness/contrast are pure functions on [`Image`].
//! Everything is bounded by [`MAX_DIMENSION`].
//!
//! Layout facts come from the rows in `provenance/sources.toml` named in the `source:` comments (Microsoft's
//! public DDS documentation).

#![forbid(unsafe_code)]

mod bc7;
mod blocks;
mod dds;
mod error;
mod image;
mod masked;
mod newer;
mod partial;
mod resize;
mod texture;

pub use blocks::BlockKind;
pub use dds::{
    Decoded, EncodeOptions, Format, HEADER_LEN, Header, Quality, decode, encode,
    encode_with_threads, psnr, read_header,
};
pub use error::{DdsError, Result, Shape};
pub use image::{Image, MAX_DIMENSION, adjust_brightness_contrast, apply_gamma, check_dimensions};
pub use masked::Masks;
pub use partial::{LevelPlace, PartialTexture, StoredLevel, level_places};
pub use resize::{
    Filter, mip_chain, mip_chain_with_threads, mip_count, mip_size, resize, resize_with_threads,
};
pub use texture::{
    Layout, Sides, Texture, TextureHeader, decode_image, decode_texture, read_texture_header,
};
