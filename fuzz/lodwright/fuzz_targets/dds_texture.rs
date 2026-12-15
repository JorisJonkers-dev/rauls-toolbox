// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the texture reader of `nvdata-dds`, both kinds of layout: arbitrary bytes never panic, a header the
//! reader accepts describes a data run that fits in the input, and decoding gives one image per level, each of the
//! size the header and the mip rule give.
//!
//! The input is read as it is and, again, behind the four magic bytes `DDS `: the committed seeds leave the magic out
//! (the data guard refuses any file that starts with it), so a seed is the header from its size field on.

#![no_main]

use libfuzzer_sys::fuzz_target;

fn check(data: &[u8]) {
    if let Ok(header) = nvdata_dds::read_texture_header(data) {
        assert!(data.len() >= nvdata_dds::HEADER_LEN + header.data_bytes());
        let levels = nvdata_dds::decode_texture(data).expect("a header the reader accepts decodes");
        assert_eq!(levels.len(), header.mip_count as usize);
        for (n, level) in levels.iter().enumerate() {
            let (w, h) = nvdata_dds::mip_size(header.width, header.height, n as u32);
            assert_eq!((level.width(), level.height()), (w, h));
        }
    }
    let _ = nvdata_dds::decode_image(data);
}

fuzz_target!(|data: &[u8]| {
    check(data);
    let mut with_magic = Vec::with_capacity(data.len() + 4);
    with_magic.extend_from_slice(b"DDS ");
    with_magic.extend_from_slice(data);
    check(&with_magic);
});
