// SPDX-License-Identifier: GPL-3.0-only
//! Reading a part of a texture file: where each size of each side lies, from the header alone, and reading only
//! the sizes asked for, from a given one downwards, never the whole file twice.

use std::io::{Cursor, Read, Seek, SeekFrom};

use nvdata_dds::{
    DdsError, EncodeOptions, Filter, Format, Image, PartialTexture, Quality, Sides, encode,
    level_places,
};
use nvdata_testkit::dds::{
    Layout, bc1_block, bc7_block, blocks_of_levels, coded_header, mark_cube, masked_file,
    newer_header,
};
use nvdata_testkit::image::gradient_rgba;
use nvdata_testkit::rng::Rng;

/// A reader that counts the bytes read through it.
struct Counted<R> {
    inner: R,
    bytes: u64,
}

impl<R: Read> Read for Counted<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let read = self.inner.read(buf)?;
        self.bytes += read as u64;
        Ok(read)
    }
}

impl<R: Seek> Seek for Counted<R> {
    fn seek(&mut self, from: SeekFrom) -> std::io::Result<u64> {
        self.inner.seek(from)
    }
}

fn counted(file: &[u8]) -> Counted<Cursor<&[u8]>> {
    Counted {
        inner: Cursor::new(file),
        bytes: 0,
    }
}

/// A made-up texture of 4096 pixels, BC1 with all thirteen sizes, written by the testkit.
fn big_file() -> Vec<u8> {
    let mut file = coded_header(4096, 4096, 13, *b"DXT1");
    file.extend(blocks_of_levels(4096, 4096, 13, |_| bc1_block(0xF800)));
    file
}

/// Bytes of one size of a 4096 BC1 texture: a block of 8 bytes for each four pixels begun.
fn bc1_level_bytes(level: u32) -> u64 {
    let side = u64::from((4096_u32 >> level.min(31)).max(1));
    side.div_ceil(4) * side.div_ceil(4) * 8
}

#[test]
fn every_size_of_every_side_has_its_place_from_the_header_alone() {
    let file = big_file();
    let places = level_places(&file).unwrap();
    assert_eq!(places.len(), 13);
    let mut at = 128_u64;
    for (index, place) in places.iter().enumerate() {
        let level = u32::try_from(index).unwrap();
        assert_eq!((place.side, place.level), (0, level));
        assert_eq!(place.at, at);
        assert_eq!(place.len as u64, bc1_level_bytes(level));
        at += place.len as u64;
    }
    assert_eq!(at, file.len() as u64);
}

#[test]
fn a_cube_has_the_places_of_all_six_sides() {
    let mut file = big_file();
    mark_cube(&mut file);
    // The cube marks say six sides, so the file must hold six: build it so.
    let side = file[128..].to_vec();
    for _ in 1..6 {
        file.extend_from_slice(&side);
    }
    let places = level_places(&file).unwrap();
    assert_eq!(places.len(), 6 * 13);
    let side_bytes = (file.len() - 128) as u64 / 6;
    for place in &places {
        let expected = 128
            + place.side as u64 * side_bytes
            + (0..place.level).map(bc1_level_bytes).sum::<u64>();
        assert_eq!(place.at, expected);
    }
    let last = places.last().unwrap();
    assert_eq!((last.side, last.level), (5, 12));
}

#[test]
fn the_newer_header_moves_the_places_behind_it() {
    let mut file = newer_header(64, 64, 7, 98);
    file.extend(blocks_of_levels(64, 64, 7, |_| bc7_block([1, 2, 3], 4)));
    let places = level_places(&file).unwrap();
    assert_eq!(places.len(), 7);
    assert_eq!(places[0].at, 148);
    assert_eq!(places[0].len, 16 * 16 * 16);
    assert_eq!(places[6].len, 16);
}

#[test]
fn plain_pixels_have_their_places_too() {
    let file = masked_file(8, 8, 4, &Layout::ARGB4444, |level, x, y| level + x + y);
    let places = level_places(&file).unwrap();
    let sizes: [(usize, usize); 4] = [(8, 8), (4, 4), (2, 2), (1, 1)];
    let mut at = 128_u64;
    for (place, (w, h)) in places.iter().zip(sizes) {
        assert_eq!(place.len, w * h * 2);
        assert_eq!(place.at, at);
        at += place.len as u64;
    }
    assert_eq!(at, file.len() as u64);
}

#[test]
fn a_file_too_short_or_lying_is_an_error_and_never_a_panic() {
    let file = big_file();
    // A header cut off.
    assert!(matches!(
        level_places(&file[..100]),
        Err(DdsError::Truncated { .. })
    ));
    // The sizes cut off.
    assert!(matches!(
        level_places(&file[..128 + 1000]),
        Err(DdsError::Truncated { .. })
    ));
    // A cube whose sides are not all there.
    let mut cube = big_file();
    mark_cube(&mut cube);
    assert!(matches!(
        level_places(&cube),
        Err(DdsError::Truncated { .. })
    ));
    // The mark is not DDS.
    let mut bad = file.clone();
    bad[0] = b'X';
    assert!(matches!(
        level_places(&bad),
        Err(DdsError::BadHeader { .. })
    ));
    // The level count lies: 4096 pixels allow thirteen sizes, not fourteen.
    let mut lying = file.clone();
    lying[28..32].copy_from_slice(&14_u32.to_le_bytes());
    assert!(matches!(
        level_places(&lying),
        Err(DdsError::BadMipCount { .. })
    ));
    // The width lies: the header says 4096, the data is of 64.
    let mut small = coded_header(4096, 4096, 13, *b"DXT1");
    small.extend(blocks_of_levels(64, 64, 7, |_| bc1_block(0xF800)));
    assert!(matches!(
        level_places(&small),
        Err(DdsError::Truncated { .. })
    ));
    // A right file with a few numbers of its header made up is an error or a texture whose sizes all lie
    // inside the file, never a panic.
    let mut right = coded_header(64, 64, 7, *b"DXT1");
    let words = u32::try_from(right.len() / 4).unwrap();
    right.extend(blocks_of_levels(64, 64, 7, |_| bc1_block(0xF800)));
    let mut rng = Rng::new(686);
    let (mut refused, mut read) = (0, 0);
    for _ in 0..2_000 {
        let mut made_up = right.clone();
        for _ in 0..=rng.below(2) {
            let at = 4 + 4 * rng.below(words - 1) as usize;
            // Small numbers reach the checks behind the first one; large ones are the lies.
            let number = rng.below(u32::MAX) >> rng.below(32);
            made_up[at..at + 4].copy_from_slice(&number.to_le_bytes());
        }
        match level_places(&made_up) {
            Err(_) => refused += 1,
            Ok(places) => {
                read += 1;
                let end = made_up.len() as u64;
                assert!(
                    places
                        .iter()
                        .all(|place| place.at + place.len as u64 <= end)
                );
            }
        }
        let _ = PartialTexture::read(&mut Cursor::new(&made_up));
    }
    assert!(
        refused > 100 && read > 100,
        "{refused} refused, {read} read"
    );
}

#[test]
fn only_the_header_is_read_up_front() {
    let file = big_file();
    let mut reader = counted(&file);
    let partial = PartialTexture::read(&mut reader).unwrap();
    assert_eq!(reader.bytes, 128);
    assert_eq!(partial.header().width, 4096);
    assert_eq!(partial.header().mip_count, 13);
    assert_eq!(partial.sides(), Sides::One);
    assert_eq!(partial.places(), level_places(&file).unwrap());

    let mut dx10 = newer_header(64, 64, 7, 98);
    dx10.extend(blocks_of_levels(64, 64, 7, |_| bc7_block([1, 2, 3], 4)));
    let mut reader = counted(&dx10);
    let partial = PartialTexture::read(&mut reader).unwrap();
    assert_eq!(reader.bytes, 148);
    assert_eq!(partial.places()[0].at, 148);
}

#[test]
fn the_same_reader_can_be_read_again_from_wherever_it_stands() {
    let file = big_file();
    let mut reader = counted(&file);
    let first = PartialTexture::read(&mut reader).unwrap();
    // The read leaves the reader at the end of the file; reading a size moves it into the middle.
    let smallest = first.read_level(&mut reader, 0, 12).unwrap();
    assert_eq!(smallest, first.places()[12].slice(&file).unwrap());
    // A second read goes to the start first, wherever the reader stands, and gives the same texture.
    let second = PartialTexture::read(&mut reader).unwrap();
    assert_eq!(second.header(), first.header());
    assert_eq!(second.places(), first.places());
    // And a third, after the reader was left inside a size.
    let _ = second.read_level(&mut reader, 0, 0).unwrap();
    let third = PartialTexture::read(&mut reader).unwrap();
    assert_eq!(third.places(), first.places());
}

#[test]
fn the_sizes_from_a_given_one_downwards_are_read_once_each() {
    let file = big_file();
    let places = level_places(&file).unwrap();
    let mut reader = counted(&file);
    let partial = PartialTexture::read(&mut reader).unwrap();
    // The small sizes first: the three smallest in one ask.
    let small = partial.read_from(&mut reader, 0, 10).unwrap();
    assert_eq!(
        small.iter().map(|l| l.level).collect::<Vec<_>>(),
        [10, 11, 12]
    );
    assert_eq!(reader.bytes, 128 + 3 * 8);
    for level in small {
        let place = places[level.level as usize];
        assert_eq!(level.bytes, place.slice(&file).unwrap());
    }
    // A larger one when it is asked for, each exactly once.
    for level in (0..10).rev() {
        let bytes = partial.read_level(&mut reader, 0, level).unwrap();
        assert_eq!(bytes, places[level as usize].slice(&file).unwrap());
    }
    // Every byte of the file was read exactly once: never the whole file twice.
    assert_eq!(reader.bytes, file.len() as u64);
}

#[test]
fn a_size_read_through_the_reader_is_the_range_of_its_place() {
    let image = Image::new(64, 64, gradient_rgba(64, 64)).unwrap();
    let file = encode(
        &image,
        &EncodeOptions {
            format: Format::Bc1,
            mips: true,
            filter: Filter::Box,
            quality: Quality::Fast,
        },
    )
    .unwrap();
    let places = level_places(&file).unwrap();
    let mut reader = counted(&file);
    let partial = PartialTexture::read(&mut reader).unwrap();
    for place in &places {
        let bytes = partial
            .read_level(&mut reader, place.side, place.level)
            .unwrap();
        assert_eq!(bytes, place.slice(&file).unwrap());
        assert_eq!(bytes.len(), place.len);
    }
}

#[test]
fn a_side_or_size_that_is_not_there_is_an_error() {
    let file = big_file();
    let mut reader = counted(&file);
    let partial = PartialTexture::read(&mut reader).unwrap();
    assert!(matches!(
        partial.read_level(&mut reader, 1, 0),
        Err(DdsError::NoSide(1))
    ));
    assert!(matches!(
        partial.read_level(&mut reader, 0, 13),
        Err(DdsError::NoLevel(13))
    ));
    assert!(matches!(
        partial.read_from(&mut reader, 0, 13),
        Err(DdsError::NoLevel(13))
    ));
    assert!(matches!(
        partial.read_from(&mut reader, 6, 0),
        Err(DdsError::NoSide(6))
    ));
    // The places of a side that is not there are not given either.
    assert!(places_of_side(&partial, 1).is_none());
}

fn places_of_side(partial: &PartialTexture, side: usize) -> Option<Vec<nvdata_dds::LevelPlace>> {
    let places: Vec<_> = partial
        .places()
        .into_iter()
        .filter(|p| p.side == side)
        .collect();
    (!places.is_empty()).then_some(places)
}

#[test]
fn a_reader_that_fails_is_an_error_and_not_a_panic() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("broken"))
        }
    }
    impl Seek for Broken {
        fn seek(&mut self, _: SeekFrom) -> std::io::Result<u64> {
            Err(std::io::Error::other("broken"))
        }
    }
    let mut broken = Broken;
    assert!(matches!(
        PartialTexture::read(&mut broken),
        Err(DdsError::Io { .. })
    ));

    let file = big_file();
    let mut reader = counted(&file);
    let partial = PartialTexture::read(&mut reader).unwrap();
    let mut broken = Broken;
    assert!(matches!(
        partial.read_level(&mut broken, 0, 0),
        Err(DdsError::Io { .. })
    ));
}

#[test]
fn a_file_cut_short_after_the_header_is_refused_at_the_read() {
    let file = big_file();
    let short = &file[..128 + 1000];
    let mut reader = counted(short);
    assert!(matches!(
        PartialTexture::read(&mut reader),
        Err(DdsError::Truncated { .. })
    ));
    // Only the header was read before the refusal.
    assert_eq!(reader.bytes, 128);
}
