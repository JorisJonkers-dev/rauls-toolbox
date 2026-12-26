// SPDX-License-Identifier: GPL-3.0-only
//! The kinds of texture that were read before the newer header, BC4, signed values and grey came in (#599) give the same
//! bytes as before. The sums below were made with the reader of before that change.

use nvdata_dds::{
    EncodeOptions, Filter, Format, Image, Quality, decode_image, decode_texture, encode,
};
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::image::noise_rgba;
use nvdata_testkit::rng::Rng;
use nvdata_testkit::{covers, ids};

/// FNV-1a over the sizes and the pixels of all levels.
fn sum(levels: &[Image]) -> u64 {
    let mut sum = 0xcbf2_9ce4_8422_2325_u64;
    let mut add = |byte: u8| sum = (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    for level in levels {
        let size = [level.width(), level.height()];
        size.into_iter()
            .flat_map(u32::to_le_bytes)
            .for_each(&mut add);
        level.rgba().iter().copied().for_each(&mut add);
    }
    sum
}

#[test]
fn blocks_of_the_older_header_give_the_same_bytes() {
    covers(&[ids::formats::meshes_and_images::DDS_READER]);
    let sums = [Format::Bc1, Format::Bc2, Format::Bc3, Format::Bc5].map(|format| {
        let image = Image::new(37, 19, noise_rgba(37, 19, 3)).unwrap();
        let options = EncodeOptions {
            format,
            mips: true,
            filter: Filter::Box,
            quality: Quality::Fast,
        };
        sum(&decode_texture(&encode(&image, &options).unwrap()).unwrap())
    });
    let before = [
        0xb0f6_4f88_f337_0a6d,
        0x38df_1ef3_c045_f8ec,
        0xa6be_ca24_8f19_061b,
        0xf5b9_c94d_30cb_8402,
    ];
    assert_eq!(sums, before);
}

#[test]
fn plain_pixels_give_the_same_bytes() {
    covers(&[ids::formats::meshes_and_images::DDS_READER]);
    let layouts = [
        Layout::ARGB8888,
        Layout::XRGB8888,
        Layout::RGB888,
        Layout::ARGB4444,
        Layout::RGB565,
        Layout::ARGB1555,
    ];
    let sums = layouts.map(|layout| {
        let pixel = |level: u32, x: u32, y: u32| {
            (level + 1)
                .wrapping_mul(x + 7)
                .wrapping_mul(y + 13)
                .wrapping_mul(0x9E37_79B1)
        };
        sum(&decode_texture(&masked_file(13, 6, 4, &layout, pixel)).unwrap())
    });
    let before = [
        0xd248_10ca_af13_9818,
        0xfdf7_d42e_fd17_00ee,
        0xfdf7_d42e_fd17_00ee,
        0x9ae4_82f6_984c_ec6d,
        0xe560_01ca_9af4_d7d7,
        0x2c59_a95a_3ca4_0a18,
    ];
    assert_eq!(sums, before);
}

#[test]
fn the_largest_level_of_bc7_gives_the_same_bytes() {
    covers(&[ids::formats::meshes_and_images::DDS_READER]);
    let mut file = vec![0_u8; 148];
    file[..4].copy_from_slice(b"DDS ");
    file[84..88].copy_from_slice(b"DX10");
    for (at, value) in [
        (4, 124_u32),
        (12, 30),
        (16, 50),
        (76, 32),
        (80, 4),
        (128, 98),
        (132, 3),
        (140, 1),
    ] {
        file[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    let mut rng = Rng::new(599);
    for number in 0..13 * 8 {
        // Every mode in turn, and the rest of the block at random.
        let mut block = [0_u8; 16].map(|_| u8::try_from(rng.below(256)).unwrap());
        block[0] = (block[0] | 1) << (number % 8);
        file.extend_from_slice(&block);
    }
    assert_eq!(sum(&[decode_image(&file).unwrap()]), 0x6e2c_c7c1_3635_84f4);
}
