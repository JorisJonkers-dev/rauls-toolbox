// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the texture reader of `nvdata-dds`, with both headers and every layout: arbitrary bytes never panic,
//! a header the reader accepts describes a data run that fits in the input, and decoding a side gives one image per level,
//! each of the size the header and the mip rule give. A side that is not there is an error.
//!
//! The input is read as it is and, again, behind the four magic bytes `DDS `: the committed seeds leave the magic out
//! (the data guard refuses any file that starts with it), so a seed is the header from its size field on.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nvdata_dds::Texture;

fn check(data: &[u8]) {
    if let Ok(texture) = Texture::read(data) {
        let header = texture.header();
        assert!(data.len() >= nvdata_dds::HEADER_LEN + header.data_bytes());
        for side in 0..7 {
            let Ok(levels) = texture.decode(side) else {
                assert!(side > 0, "an accepted file has its first side");
                break;
            };
            assert_eq!(levels.len(), header.mip_count as usize);
            for (n, level) in levels.iter().enumerate() {
                let (w, h) = nvdata_dds::mip_size(header.width, header.height, n as u32);
                assert_eq!((level.width(), level.height()), (w, h));
            }
        }
        if let Ok(older) = nvdata_dds::read_texture_header(data) {
            assert_eq!(older, *header);
        }
    }
    let _ = nvdata_dds::decode_texture(data);
    let _ = nvdata_dds::decode_image(data);
}

fuzz_target!(|data: &[u8]| {
    check(data);
    let mut with_magic = Vec::with_capacity(data.len() + 4);
    with_magic.extend_from_slice(b"DDS ");
    with_magic.extend_from_slice(data);
    check(&with_magic);
});
