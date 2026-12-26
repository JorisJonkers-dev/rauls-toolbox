// SPDX-License-Identifier: GPL-3.0-only
//! Every kind of texture that is read comes back with its levels and its colours, from the older header and from the
//! newer one. The files are made by `nvdata_testkit::dds`, and the colours are worked out by hand.

use nvdata_dds::{
    BlockKind, DdsError, Image, Layout, Shape, Sides, Texture, decode_image, decode_texture,
    read_texture_header,
};
use nvdata_testkit::dds::{
    FLAG_LUMINANCE, HEADER_LEN, Layout as Plain, bc1_block, bc7_block, blocks_of_levels,
    channel_block, coded_header, mark_cube, masked_file, newer_header,
};
use nvdata_testkit::rng::Rng;
use nvdata_testkit::{covers, ids};

type Colour = [u8; 4];

/// A texture of blocks that has one colour in each of its four levels.
struct Blocks {
    kind: BlockKind,
    /// Its codes in the older header, and its numbers in the newer one.
    codes: &'static [&'static [u8; 4]],
    numbers: &'static [u32],
    block: fn(usize) -> Vec<u8>,
    colours: [Colour; 4],
}

/// Red, green, blue and white with 5, 6 and 5 bits.
const FULL: [u16; 4] = [0xF800, 0x07E0, 0x001F, 0xFFFF];
const FULL_READ: [[u8; 3]; 4] = [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255; 3]];
/// One channel, and as signed numbers, which are 128 lower.
const CHANNEL: [u8; 4] = [217, 150, 60, 3];
const CHANNEL_SIGNED: [i8; 4] = [89, 22, -68, -125];
const OTHER_CHANNEL: [u8; 4] = [11, 130, 33, 240];
const OTHER_CHANNEL_SIGNED: [i8; 4] = [-117, 2, -95, 112];

/// One channel with the first of its two values everywhere.
fn channel(value: u8) -> Vec<u8> {
    channel_block(value, 0, [0; 16])
}

fn signed(value: i8) -> Vec<u8> {
    channel_block(value.cast_unsigned(), 0x81, [0; 16])
}

fn blocks() -> [Blocks; 8] {
    let full = |alpha: [u8; 4]| {
        let mut level = 0;
        FULL_READ.map(|[red, green, blue]| {
            level += 1;
            [red, green, blue, alpha[level - 1]]
        })
    };
    let two = [0, 1, 2, 3].map(|level| [CHANNEL[level], OTHER_CHANNEL[level], 0, 255]);
    [
        Blocks {
            kind: BlockKind::Bc1,
            codes: &[b"DXT1"],
            numbers: &[71, 72],
            block: |level| bc1_block(FULL[level]),
            colours: full([255; 4]),
        },
        Blocks {
            kind: BlockKind::Bc2,
            codes: &[b"DXT3"],
            numbers: &[74, 75],
            // Two pixels of alpha in each byte. A value of 4 bits is widened by saying it twice.
            block: |level| {
                [
                    vec![[0xFF, 0x88, 0x44, 0][level]; 8],
                    bc1_block(FULL[level]),
                ]
                .concat()
            },
            colours: full([0xFF, 0x88, 0x44, 0]),
        },
        Blocks {
            kind: BlockKind::Bc3,
            codes: &[b"DXT5"],
            numbers: &[77, 78],
            block: |level| [channel(CHANNEL[level]), bc1_block(FULL[level])].concat(),
            colours: full(CHANNEL),
        },
        Blocks {
            kind: BlockKind::Bc4,
            codes: &[b"ATI1", b"BC4U"],
            numbers: &[80],
            block: |level| channel(CHANNEL[level]),
            colours: CHANNEL.map(|grey| [grey, grey, grey, 255]),
        },
        Blocks {
            kind: BlockKind::Bc4Signed,
            codes: &[b"BC4S"],
            numbers: &[81],
            block: |level| signed(CHANNEL_SIGNED[level]),
            colours: CHANNEL.map(|grey| [grey, grey, grey, 255]),
        },
        Blocks {
            kind: BlockKind::Bc5,
            codes: &[b"ATI2", b"BC5U"],
            numbers: &[83],
            block: |level| [channel(CHANNEL[level]), channel(OTHER_CHANNEL[level])].concat(),
            colours: two,
        },
        Blocks {
            kind: BlockKind::Bc5Signed,
            codes: &[b"BC5S"],
            numbers: &[84],
            block: |level| {
                [
                    signed(CHANNEL_SIGNED[level]),
                    signed(OTHER_CHANNEL_SIGNED[level]),
                ]
                .concat()
            },
            colours: two,
        },
        Blocks {
            kind: BlockKind::Bc7,
            codes: &[],
            numbers: &[98, 99],
            block: |level| {
                bc7_block(
                    [[100, 50, 25], [1, 2, 3], [127, 0, 64], [0; 3]][level],
                    CHANNEL[level],
                )
            },
            // Twice the value of 7 bits, and one more from 64 on.
            colours: [
                [201, 100, 50, 217],
                [2, 4, 6, 150],
                [255, 0, 129, 60],
                [0, 0, 0, 3],
            ],
        },
    ]
}

/// A texture of plain pixels, 2 by 1 and then 1 by 1.
struct Pixels {
    /// Its layout in the older header, and its numbers in the newer one.
    older: Option<Plain>,
    numbers: &'static [u32],
    bytes: usize,
    stored: [u32; 2],
    colours: [Colour; 2],
}

const fn pixels(
    older: Option<Plain>,
    numbers: &'static [u32],
    bytes: usize,
    stored: [u32; 2],
    colours: [Colour; 2],
) -> Pixels {
    Pixels {
        older,
        numbers,
        bytes,
        stored,
        colours,
    }
}

const PIXELS: [Pixels; 15] = [
    pixels(
        Some(Plain::ARGB8888),
        &[87, 91],
        4,
        [0x8040_2010, 0x0102_0304],
        [[0x40, 0x20, 0x10, 0x80], [2, 3, 4, 1]],
    ),
    pixels(
        Some(Plain::XRGB8888),
        &[88, 93],
        4,
        [0x8040_2010, 0x0102_0304],
        [[0x40, 0x20, 0x10, 255], [2, 3, 4, 255]],
    ),
    pixels(
        None,
        &[28, 29],
        4,
        [0x8040_2010, 0x0102_0304],
        [[0x10, 0x20, 0x40, 0x80], [4, 3, 2, 1]],
    ),
    // Red 1023, green 0, blue 512 and alpha 3 of 3; then red 0, green 1023, blue 0 and alpha 1 of 3.
    pixels(
        None,
        &[24],
        4,
        [0xE000_03FF, 0x400F_FC00],
        [[255, 0, 127, 255], [0, 255, 0, 85]],
    ),
    pixels(
        Some(Plain::RGB888),
        &[],
        3,
        [0x0040_2010, 0x0002_0304],
        [[0x40, 0x20, 0x10, 255], [2, 3, 4, 255]],
    ),
    // Red 16 of 31, green 32 of 63 and blue 8 of 31; then blue alone.
    pixels(
        Some(Plain::RGB565),
        &[85],
        2,
        [0x8408, 0x001F],
        [[131, 129, 65, 255], [0, 0, 255, 255]],
    ),
    pixels(
        Some(Plain::ARGB1555),
        &[86],
        2,
        [0xFC00, 0x03E0],
        [[255, 0, 0, 255], [0, 255, 0, 0]],
    ),
    pixels(
        Some(Plain::ARGB4444),
        &[115],
        2,
        [0x8F05, 0x0120],
        [[0xFF, 0, 0x55, 0x88], [0x11, 0x22, 0, 0]],
    ),
    pixels(
        Some(Plain::L8),
        &[61],
        1,
        [0x55, 0xFE],
        [[0x55, 0x55, 0x55, 255], [0xFE, 0xFE, 0xFE, 255]],
    ),
    pixels(
        Some(Plain::L16),
        &[56],
        2,
        [0x8080, 0xFFFF],
        [[128, 128, 128, 255], [255; 4]],
    ),
    pixels(
        Some(Plain::A8L8),
        &[],
        2,
        [0x8055, 0x00FE],
        [[0x55, 0x55, 0x55, 0x80], [0xFE, 0xFE, 0xFE, 0]],
    ),
    // The table of the programming guide has it without the flag for alpha.
    pixels(
        Some(Plain {
            flags: FLAG_LUMINANCE,
            ..Plain::A8L8
        }),
        &[],
        2,
        [0x8055, 0x00FE],
        [[0x55, 0x55, 0x55, 0x80], [0xFE, 0xFE, 0xFE, 0]],
    ),
    pixels(
        Some(Plain::A4L4),
        &[],
        1,
        [0x8F, 0x01],
        [[255, 255, 255, 0x88], [0x11, 0x11, 0x11, 0]],
    ),
    pixels(
        Some(Plain::A8),
        &[65],
        1,
        [0x7F, 0xFF],
        [[0, 0, 0, 0x7F], [0, 0, 0, 255]],
    ),
    pixels(
        None,
        &[49],
        2,
        [0x2010, 0x0001],
        [[0x10, 0x20, 0, 255], [1, 0, 0, 255]],
    ),
];

/// A file with what comes out of it.
struct Made {
    name: String,
    file: Vec<u8>,
    size: (u32, u32),
    colours: Vec<Colour>,
}

/// Every kind with every header.
fn every_file() -> Vec<Made> {
    let mut made = Vec::new();
    for one in blocks() {
        let data = blocks_of_levels(8, 4, 4, one.block);
        let older = one.codes.iter().map(|code| coded_header(8, 4, 4, **code));
        let newer = one
            .numbers
            .iter()
            .map(|number| newer_header(8, 4, 4, *number));
        made.extend(older.chain(newer).map(|header| Made {
            name: format!("{:?} {:?}", one.kind, &header[84..]),
            file: [header, data.clone()].concat(),
            size: (8, 4),
            colours: one.colours.to_vec(),
        }));
    }
    for one in PIXELS {
        let stored = |level: usize| one.stored[level].to_le_bytes()[..one.bytes].to_vec();
        let data = [stored(0), stored(0), stored(1)].concat();
        let older = one.older.map(|plain| {
            let file = masked_file(2, 1, 2, &plain, |level, _, _| one.stored[level as usize]);
            assert_eq!(file[HEADER_LEN..], data);
            file
        });
        let newer = one.numbers.iter();
        let newer = newer.map(|number| [newer_header(2, 1, 2, *number), data.clone()].concat());
        made.extend(older.into_iter().chain(newer).map(|file| Made {
            name: format!("{:?} {:?}", one.older, one.numbers),
            file,
            size: (2, 1),
            colours: one.colours.to_vec(),
        }));
    }
    // Codes and numbers of the blocks, then layouts and numbers of the plain pixels.
    assert_eq!(made.len(), 9 + 12 + 12 + 14);
    made
}

/// Whether a level is of this size and has this colour everywhere.
fn assert_level(level: &Image, size: (u32, u32), colour: Colour, name: &str) {
    assert_eq!((level.width(), level.height()), size, "{name}");
    let pixels = level.rgba().as_chunks::<4>().0;
    assert!(
        pixels.iter().all(|pixel| *pixel == colour),
        "{name}: {pixels:?}, expected {colour:?}"
    );
}

#[test]
fn every_kind_comes_back_with_its_levels_and_its_colours() {
    covers(&[ids::formats::meshes_and_images::DDS_READER]);
    for Made {
        name,
        file,
        size,
        colours,
    } in every_file()
    {
        let texture = Texture::read(&file).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(texture.sides(), Sides::One, "{name}");
        assert_eq!(texture.header().mip_count as usize, colours.len(), "{name}");
        let levels = texture.decode(0).unwrap();
        assert_eq!(levels.len(), colours.len(), "{name}");
        for ((level, colour), shrunk) in levels.iter().zip(&colours).zip(0..) {
            let size = ((size.0 >> shrunk).max(1), (size.1 >> shrunk).max(1));
            assert_level(level, size, *colour, &name);
        }
        assert_eq!(decode_image(&file).unwrap(), levels[0], "{name}");
        // Those for the older header alone read the same, or say that it is the newer one.
        if file[84..88] == *b"DX10" {
            assert_eq!(read_texture_header(&file), Err(DdsError::Dx10Header));
            assert_eq!(decode_texture(&file), Err(DdsError::Dx10Header));
        } else {
            assert_eq!(read_texture_header(&file).as_ref(), Ok(texture.header()));
            assert_eq!(decode_texture(&file), Ok(levels), "{name}");
        }
    }
}

#[test]
fn the_bytes_of_a_side_are_given_as_they_are_stored() {
    covers(&[ids::formats::meshes_and_images::DDS_READER]);
    for Made { name, mut file, .. } in every_file() {
        let start = if file[84..88] == *b"DX10" {
            HEADER_LEN + 20
        } else {
            HEADER_LEN
        };
        let stored = file[start..].to_vec();
        file.extend_from_slice(b"more");
        let texture = Texture::read(&file).unwrap();
        assert_eq!(texture.stored(0), Ok(&stored[..]), "{name}");
        assert_eq!(texture.header().data_bytes(), stored.len(), "{name}");
        assert_eq!(texture.stored(1), Err(DdsError::NoSide(1)), "{name}");
    }
}

/// The codes 0 to 7, twice.
const CODES: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7];

#[test]
fn the_values_between_the_two_of_a_channel_are_the_documented_ones() {
    covers(&[ids::formats::meshes_and_images::DDS_READER]);
    // The first is the larger one: 210 lies between them, so each step is a seventh of it, 30.
    let sevenths = [217, 7, 187, 157, 127, 97, 67, 37];
    // The first is the smaller one: 100 lies between them, in steps of 20, then the lowest and the highest value.
    let fifths = [10, 110, 30, 50, 70, 90, 0, 255];
    for (first, second, expected) in [(217, 7, sevenths), (10, 110, fifths)] {
        for (kind, lower) in [("BC4U", 0), ("BC4S", 0x80)] {
            let code: [u8; 4] = kind.as_bytes().try_into().unwrap();
            let block = channel_block(first ^ lower, second ^ lower, CODES);
            let file = [coded_header(4, 4, 1, code), block].concat();
            let image = decode_image(&file).unwrap();
            let read: Vec<u8> = image.rgba().iter().copied().step_by(4).collect();
            assert_eq!(
                read,
                [expected, expected].concat(),
                "{kind} {first} {second}"
            );
        }
    }
}

#[test]
fn signed_blocks_can_be_made_unsigned_and_others_stay_as_they_are() {
    for one in blocks() {
        let mut block = (one.block)(0);
        one.kind.make_unsigned(&mut block);
        let expected = match one.kind {
            BlockKind::Bc4Signed => [217, 1, 0, 0, 0, 0, 0, 0].to_vec(),
            BlockKind::Bc5Signed => [217, 1, 0, 0, 0, 0, 0, 0, 11, 1, 0, 0, 0, 0, 0, 0].to_vec(),
            _ => (one.block)(0),
        };
        assert_eq!(block, expected, "{:?}", one.kind);
    }
}

/// A cube of 4 by 4 pixels with three levels. The colour of each side is another level of the block.
fn cube(header: Vec<u8>, block: fn(usize) -> Vec<u8>) -> Vec<u8> {
    let sides = (0..6).map(|side| blocks_of_levels(4, 4, 3, |_| block(side % 4)));
    let mut file = header;
    mark_cube(&mut file);
    file.extend(sides.flatten());
    file
}

#[test]
fn a_cube_gives_each_of_its_six_sides_from_either_header() {
    covers(&[ids::formats::meshes_and_images::DDS_READER]);
    for one in blocks() {
        let older = one.codes.iter().map(|code| coded_header(4, 4, 3, **code));
        let newer = one
            .numbers
            .iter()
            .map(|number| newer_header(4, 4, 3, *number));
        for header in older.chain(newer) {
            let file = cube(header, one.block);
            let texture = Texture::read(&file).unwrap();
            assert_eq!(texture.sides(), Sides::Six);
            for side in 0..6 {
                let levels = texture.decode(side).unwrap();
                assert_eq!(levels.len(), 3);
                for (level, width) in levels.iter().zip([4, 2, 1]) {
                    let name = format!("{:?} {side}", one.kind);
                    assert_level(level, (width, width), one.colours[side % 4], &name);
                }
            }
            assert_eq!(texture.decode(6), Err(DdsError::NoSide(6)));
        }
    }
    // Plain pixels too.
    let mut file = newer_header(1, 1, 1, 28);
    mark_cube(&mut file);
    file.extend(0..24);
    let texture = Texture::read(&file).unwrap();
    assert_eq!(texture.decode(5).unwrap()[0].rgba(), [20, 21, 22, 23]);
}

#[test]
fn a_cube_without_all_its_sides_says_so() {
    covers(&[ids::formats::meshes_and_images::DDS_HOSTILE_INPUT]);
    let mut file = cube(coded_header(4, 4, 3, *b"DXT1"), |_| bc1_block(FULL[0]));
    // The first five sides are there and the last one is cut off.
    let cut = &file[..file.len() - 1];
    let texture = Texture::read(cut).unwrap();
    assert!((0..5).all(|side| texture.decode(side).is_ok()));
    assert_eq!(
        texture.decode(5),
        Err(DdsError::Truncated {
            part: "side with all its levels",
            at: 128 + 5 * 24,
            needed: 24,
            found: 23,
        })
    );
    // It has the marks for two of them, or none.
    for (marks, sides, count) in [(0x4600_u32, 2, 2), (0x200, 0, 1)] {
        file[112..116].copy_from_slice(&marks.to_le_bytes());
        let texture = Texture::read(&file).unwrap();
        assert_eq!(texture.sides(), Sides::Missing(sides));
        assert!(texture.decode(count - 1).is_ok());
        assert_eq!(texture.decode(count), Err(DdsError::NoSide(count)));
    }
}

fn put(file: &mut [u8], at: usize, value: u32) {
    file[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

#[test]
fn what_is_no_picture_is_refused_with_its_shape() {
    covers(&[ids::formats::meshes_and_images::DDS_HOSTILE_INPUT]);
    let whole = [newer_header(4, 4, 1, 98), vec![0; 16]].concat();
    let refused = |at: usize, value: u32| {
        let mut file = whole.clone();
        put(&mut file, at, value);
        // The largest level is a picture all the same, as it always was.
        assert!(decode_image(&file).is_ok());
        Texture::read(&file).unwrap_err()
    };
    for (at, value, shape, text) in [
        (132, 2, Shape::Row, "a single row of pixels"),
        (132, 4, Shape::Depth, "a texture with depth"),
        (132, 9, Shape::Unknown(9), "of a shape with the number 9"),
        (140, 2, Shape::List(2), "a list of 2 textures"),
        (
            140,
            u32::MAX,
            Shape::List(u32::MAX),
            "a list of 4294967295 textures",
        ),
    ] {
        let error = refused(at, value);
        assert_eq!(error, DdsError::UnsupportedShape(shape));
        let expected =
            format!("the file is {text}, expected a flat texture or the six sides of a cube");
        assert_eq!(error.to_string(), expected);
    }
    // A header that says nothing of its shape is a flat one.
    let mut file = whole;
    put(&mut file, 132, 0);
    put(&mut file, 140, 0);
    assert_eq!(Texture::read(&file).unwrap().sides(), Sides::One);
    // The older header has a mark for depth, and it counts only with more than one picture.
    let mut file = [coded_header(4, 4, 1, *b"DXT1"), bc1_block(1)].concat();
    put(&mut file, 112, 0x20_0000);
    put(&mut file, 24, 1);
    assert!(Texture::read(&file).is_ok());
    put(&mut file, 24, 2);
    assert_eq!(
        Texture::read(&file).unwrap_err(),
        DdsError::UnsupportedShape(Shape::Depth)
    );
}

#[test]
fn a_kind_that_is_not_read_is_named() {
    covers(&[ids::formats::meshes_and_images::DDS_HOSTILE_INPUT]);
    let text = |file: &[u8]| {
        let error = Texture::read(file).unwrap_err();
        assert_eq!(decode_image(file).unwrap_err(), error);
        error.to_string()
    };
    let newer = |number| [newer_header(4, 4, 1, number), vec![0; 64]].concat();
    assert_eq!(
        text(&newer(95)),
        "the DX10 header at offset 128 names the pixel format 95 (BC6H_UF16), which is not one that is read: expected \
         BC1 to BC5, BC7, or plain colours, grey or alpha"
    );
    assert!(text(&newer(10)).contains("format 10 (R16G16B16A16_FLOAT), which"));
    assert!(text(&newer(5000)).contains("format 5000, which"));
    // Every number is one or the other, and one that is read has no name among those that are not.
    let read = (0..200).filter(|number| Texture::read(&newer(*number)).is_ok());
    assert_eq!(read.count(), 12 + 14);

    let older = |code| [coded_header(4, 4, 1, code), vec![0; 64]].concat();
    assert_eq!(
        text(&older(*b"DXT4")),
        "the pixel format at offset 84 is not one that is read: found DXT4, expected DXT1, DXT3, DXT5, ATI1, ATI2, BC4U, \
         BC4S, BC5U or BC5S"
    );
    // Some codes are numbers.
    assert!(text(&older(113_u32.to_le_bytes())).contains("found A16B16G16R16F, expected"));
}

#[test]
fn a_wrong_count_of_levels_is_refused() {
    covers(&[ids::formats::meshes_and_images::DDS_HOSTILE_INPUT]);
    for Made {
        name,
        mut file,
        colours,
        ..
    } in every_file()
    {
        let most = u32::try_from(colours.len()).unwrap();
        for count in [most + 1, u32::MAX] {
            put(&mut file, 28, count);
            let error = Texture::read(&file).unwrap_err();
            assert_eq!(error, DdsError::BadMipCount { count, most }, "{name}");
        }
        // One that says nothing has its largest level.
        put(&mut file, 28, 0);
        assert_eq!(
            Texture::read(&file).unwrap().decode(0).unwrap().len(),
            1,
            "{name}"
        );
    }
}

#[test]
fn a_file_that_is_cut_off_anywhere_is_refused() {
    covers(&[ids::formats::meshes_and_images::DDS_HOSTILE_INPUT]);
    for Made { name, file, .. } in every_file() {
        for end in 0..file.len() {
            let error = Texture::read(&file[..end]).unwrap_err();
            assert!(
                matches!(error, DdsError::Truncated { .. }),
                "{name} {end}: {error}"
            );
        }
    }
}

#[test]
fn a_size_that_no_memory_holds_is_refused_before_anything_is_made() {
    covers(&[ids::formats::meshes_and_images::DDS_HOSTILE_INPUT]);
    for Made { name, mut file, .. } in every_file() {
        // The largest that there may be, with all its levels, and far too little data.
        for at in [12, 16] {
            put(&mut file, at, 16384);
        }
        put(&mut file, 28, 15);
        for error in [
            Texture::read(&file).unwrap_err(),
            decode_image(&file).unwrap_err(),
        ] {
            assert!(
                matches!(error, DdsError::Truncated { .. }),
                "{name}: {error}"
            );
        }
        put(&mut file, 16, 16385);
        let error = Texture::read(&file).unwrap_err();
        assert!(
            matches!(error, DdsError::BadDimensions { .. }),
            "{name}: {error}"
        );
    }
}

#[test]
fn damaged_files_never_stop_the_program() {
    covers(&[ids::formats::meshes_and_images::DDS_HOSTILE_INPUT]);
    let mut rng = Rng::new(599);
    let mut files: Vec<_> = every_file().into_iter().map(|made| made.file).collect();
    files.extend(blocks().map(|one| cube(newer_header(4, 4, 3, one.numbers[0]), one.block)));
    for whole in files {
        for _ in 0..400 {
            let mut file = whole.clone();
            for _ in 0..=rng.below(3) {
                // Mostly in the headers.
                let end = if rng.below(4) == 0 {
                    whole.len()
                } else {
                    148.min(whole.len())
                };
                let at = rng.below(u32::try_from(end).unwrap()) as usize;
                file[at] = u8::try_from(rng.below(256)).unwrap();
            }
            let _ = decode_image(&file);
            let Ok(texture) = Texture::read(&file) else {
                continue;
            };
            let header = texture.header();
            for side in 0..7 {
                let Ok(levels) = texture.decode(side) else {
                    continue;
                };
                assert_eq!(levels.len(), header.mip_count as usize);
                assert_eq!(
                    (levels[0].width(), levels[0].height()),
                    (header.width, header.height)
                );
            }
        }
    }
}

#[test]
fn a_layout_of_the_newer_header_is_that_of_the_older_one() {
    let layout = |file: &[u8]| Texture::read(file).unwrap().header().layout;
    for one in PIXELS {
        let Some(plain) = one.older else { continue };
        let older = layout(&masked_file(1, 1, 1, &plain, |_, _, _| 0));
        for number in one.numbers {
            let newer = [newer_header(1, 1, 1, *number), vec![0; 4]].concat();
            assert_eq!(layout(&newer), older, "{number}");
        }
        let Layout::Masked(masks) = older else {
            panic!("plain pixels")
        };
        assert_eq!(masks.is_grey(), plain.flags & FLAG_LUMINANCE != 0);
    }
}
