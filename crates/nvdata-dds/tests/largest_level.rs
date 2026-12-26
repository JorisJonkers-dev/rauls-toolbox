// SPDX-License-Identifier: GPL-3.0-only
//! `decode_image` reads the largest level and nothing else, for every kind of texture; the texts of the errors.

use nvdata_dds::{
    DdsError, EncodeOptions, Filter, Format, HEADER_LEN, Image, Quality, decode, decode_image,
    decode_texture, encode, read_header,
};
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::image::gradient_rgba;
use nvdata_testkit::{covers, ids};

const FORMATS: [Format; 4] = [Format::Bc1, Format::Bc2, Format::Bc3, Format::Bc5];
/// The place of the level count in the header.
const LEVEL_COUNT: usize = 28;

fn put(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

/// 16 by 8 pixels with all five levels.
fn block_file(format: Format) -> Vec<u8> {
    let image = Image::new(16, 8, gradient_rgba(16, 8)).unwrap();
    encode(
        &image,
        &EncodeOptions {
            format,
            mips: true,
            filter: Filter::Box,
            quality: Quality::Fast,
        },
    )
    .unwrap()
}

/// 16 by 8 pixels of BC7 with a DX10 header. A block of zeros is one of a reserved kind, which reads as black.
fn dx10_file() -> Vec<u8> {
    let mut bytes = block_file(Format::Bc3);
    bytes.truncate(HEADER_LEN);
    bytes[84..88].copy_from_slice(b"DX10");
    for word in [98_u32, 3, 0, 1, 0] {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    // Eight blocks of the largest level, then two, one, one and one.
    bytes.resize(bytes.len() + 13 * 16, 0);
    bytes
}

/// Every kind of texture that is read, with the length of the file up to the end of its largest level.
fn every_kind() -> Vec<(String, Vec<u8>, usize)> {
    let mut kinds: Vec<_> = FORMATS
        .into_iter()
        .map(|f| {
            let end = HEADER_LEN + f.surface_bytes(16, 8);
            (format!("{f:?}"), block_file(f), end)
        })
        .collect();
    for layout in [Layout::ARGB8888, Layout::RGB888, Layout::RGB565] {
        let file = masked_file(16, 8, 5, &layout, |level, x, y| level + 16 * x + y);
        let end = HEADER_LEN + 16 * 8 * layout.bits as usize / 8;
        kinds.push((format!("{layout:?}"), file, end));
    }
    kinds.push(("DX10".to_owned(), dx10_file(), HEADER_LEN + 20 + 8 * 16));
    kinds
}

#[test]
fn the_largest_level_is_read_when_a_smaller_one_is_cut() {
    covers(&[ids::formats::meshes_and_images::DDS_READER]);
    for format in FORMATS {
        let whole = block_file(format);
        let largest = decode(&whole).unwrap().levels.remove(0);
        assert_eq!(decode_image(&whole), Ok(largest.clone()), "{format:?}");
        let mut cut = whole.clone();
        cut.pop();
        assert_eq!(decode_image(&cut), Ok(largest.clone()), "{format:?}");
        // Those that give every level refuse it.
        assert!(matches!(read_header(&cut), Err(DdsError::Truncated { .. })));
        assert!(decode(&cut).is_err() && decode_texture(&cut).is_err());
        // A level count that the size does not allow.
        let mut many = whole;
        put(&mut many, LEVEL_COUNT, 40);
        assert_eq!(decode_image(&many), Ok(largest), "{format:?}");
        assert_eq!(
            decode(&many),
            Err(DdsError::BadMipCount { count: 40, most: 5 })
        );
    }
}

#[test]
fn every_kind_of_texture_gives_its_largest_level_the_same_way() {
    covers(&[ids::formats::meshes_and_images::DDS_READER]);
    for (kind, whole, end) in every_kind() {
        let largest = decode_image(&whole).unwrap_or_else(|e| panic!("{kind}: {e}"));
        assert_eq!((largest.width(), largest.height()), (16, 8), "{kind}");
        // Nothing after it matters, and neither does the level count.
        assert_eq!(decode_image(&whole[..end]), Ok(largest.clone()), "{kind}");
        for count in [0, 1, 5, 6, u32::MAX] {
            let mut other = whole.clone();
            put(&mut other, LEVEL_COUNT, count);
            assert_eq!(decode_image(&other), Ok(largest.clone()), "{kind} {count}");
        }
        // One byte less is a cut in the level itself.
        let Err(DdsError::Truncated {
            part,
            at,
            needed,
            found,
        }) = decode_image(&whole[..end - 1])
        else {
            panic!("{kind}: a level that is cut off");
        };
        assert_eq!(part, "largest level", "{kind}");
        assert_eq!((at + needed, found), (end, needed - 1), "{kind}");
    }
}

#[test]
fn an_error_says_what_was_expected() {
    covers(&[ids::formats::meshes_and_images::DDS_HOSTILE_INPUT]);
    let text = |change: &dyn Fn(&mut Vec<u8>)| {
        let mut bytes = block_file(Format::Bc1);
        change(&mut bytes);
        decode_texture(&bytes).unwrap_err().to_string()
    };
    assert_eq!(
        text(&|b| b.truncate(100)),
        "the file is cut off: the header takes 128 bytes from offset 0, but only 100 follow"
    );
    assert_eq!(
        text(&|b| b.truncate(200)),
        "the file is cut off: the texture with all its levels takes 104 bytes from offset 128, but only 72 follow"
    );
    assert_eq!(
        text(&|b| b[0] = b'X'),
        "this is no DDS file: it does not begin with the letters `DDS`"
    );
    assert_eq!(
        text(&|b| put(b, 4, 100)),
        "the header size at offset 4 is 100, expected 124"
    );
    assert_eq!(
        text(&|b| put(b, 76, 24)),
        "the pixel format size at offset 76 is 24, expected 32"
    );
    assert_eq!(
        text(&|b| put(b, 16, 0)),
        "the size is 0 by 8 pixels, expected 1 to 16384 each way"
    );
    assert_eq!(
        text(&|b| put(b, LEVEL_COUNT, 6)),
        "the level count at offset 28 is 6, expected 5 at most for this size"
    );
    assert_eq!(
        text(&|b| b[84..88].copy_from_slice(b"DXT2")),
        "the pixel format at offset 84 is not one that is read: found DXT2, expected DXT1, DXT3, DXT5, ATI1, ATI2, BC4U, \
         BC4S, BC5U or BC5S"
    );
    // A code that has no name here is not repeated.
    assert_eq!(
        text(&|b| b[84..88].copy_from_slice(b"QQQQ")),
        "the pixel format at offset 84 is not one that is read: found a code this reader does not know, expected \
         DXT1, DXT3, DXT5, ATI1, ATI2, BC4U, BC4S, BC5U or BC5S"
    );
    // What the reader for the files of this crate refuses and the other one reads.
    let mut one_channel = block_file(Format::Bc1);
    one_channel[84..88].copy_from_slice(b"BC4U");
    assert!(decode_texture(&one_channel).is_ok());
    assert_eq!(
        read_header(&one_channel).unwrap_err().to_string(),
        "the pixel format at offset 84 is not one that is read: found BC4U, expected DXT1, DXT3, DXT5 or ATI2"
    );
    let mut plain = block_file(Format::Bc1);
    put(&mut plain, 80, 0x2_0000);
    put(&mut plain, 88, 8);
    assert_eq!(
        decode_image(&plain).unwrap_err().to_string(),
        "the pixel layout at offset 80 (flags 0x20000, 8 bits) is not one that is read: expected RGB of 16, 24 or \
         32 bits with a mask of its own for each colour, grey of 8 or 16 bits, or alpha of 8 bits"
    );
    assert_eq!(
        read_header(&plain).unwrap_err().to_string(),
        "the header gives no code for its pixel format (flags at offset 80, code at offset 84), expected DXT1, \
         DXT3, DXT5 or ATI2"
    );
}
