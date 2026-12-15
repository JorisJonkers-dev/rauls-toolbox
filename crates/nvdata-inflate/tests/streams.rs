// Ported-From: nvforever/nvforever-inflate
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).
//
// Tests brought from NVForever 0.9.2 (crates/fnv-inflate/tests/vectors.rs), adapted: the streams are generated here
// at levels 0, 1, 6 and 9 instead of read from files, and the trailer cases and the mutation twins are added.

//! Streams at every compression level, every cut of a stream, and properties of the trailer report.

use std::io::Write;

use nvdata_inflate::{Trailer, adler32, zlib_decompress, zlib_decompress_ex, zlib_store};
use nvdata_testkit::rng::Rng;
use nvdata_testkit::{covers, ids};
use proptest::prelude::*;

fn deflate(data: &[u8], level: u32) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::new(level));
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

/// The three kinds of data of the original vectors: repeated words, noise, and both.
fn kinds() -> Vec<(&'static str, Vec<u8>)> {
    let words: [&[u8]; 4] = [b"made", b"up", b"words", b" and numbers 12345 "];
    let mut rng = Rng::new(7);
    let mut text = Vec::new();
    while text.len() < 40_000 {
        text.extend_from_slice(words[rng.below(4) as usize]);
    }
    let noise: Vec<u8> = (0..30_000)
        .map(|_| u8::try_from(rng.below(256)).unwrap())
        .collect();
    let mut mixed = Vec::new();
    for round in 0..40_u32 {
        mixed.extend_from_slice(&text[round as usize * 100..round as usize * 100 + 500]);
        mixed.extend_from_slice(&noise[round as usize * 50..round as usize * 50 + 300]);
    }
    vec![("text", text), ("noise", noise), ("mixed", mixed)]
}

#[test]
fn a_stream_of_every_kind_and_level_is_decoded_with_a_verified_trailer() {
    covers(&[ids::formats::inflate::STREAM_DECODED]);
    for (name, raw) in kinds() {
        for level in [0, 1, 6, 9] {
            let stream = deflate(&raw, level);
            let (out, trailer) = zlib_decompress_ex(&stream, Some(raw.len())).unwrap();
            assert_eq!(out, raw, "{name} level {level}");
            assert_eq!(trailer, Trailer::Verified, "{name} level {level}");
            assert_eq!(zlib_decompress(&stream, None).unwrap(), raw);
        }
    }
}

#[test]
fn a_wrong_declared_size_is_an_error_whichever_way_it_is_wrong() {
    covers(&[ids::formats::inflate::STREAM_DECODED]);
    let (_, raw) = kinds().remove(0);
    let stream = deflate(&raw, 6);
    for wrong in [0, 10, raw.len() - 1, raw.len() + 1, raw.len() * 2] {
        assert!(zlib_decompress(&stream, Some(wrong)).is_err(), "{wrong}");
    }
}

#[test]
fn every_cut_of_a_stream_is_an_error() {
    covers(&[ids::formats::inflate::HOSTILE_STREAM_BOUNDED]);
    let (_, raw) = kinds().remove(2);
    for level in [1, 6, 9] {
        let stream = deflate(&raw, level);
        for keep in 0..stream.len() {
            assert!(
                zlib_decompress(&stream[..keep], None).is_err(),
                "level {level} prefix {keep}"
            );
        }
    }
}

#[test]
fn the_stored_encoder_reads_back_at_every_block_boundary() {
    covers(&[ids::formats::inflate::STORED_ENCODER]);
    for len in [
        0_usize, 1, 100, 65_534, 65_535, 65_536, 131_070, 131_071, 200_000,
    ] {
        let data: Vec<u8> = (0..len)
            .map(|i| u8::try_from(i * 31 % 251).unwrap())
            .collect();
        let stream = zlib_store(&data);
        assert_eq!(
            zlib_decompress_ex(&stream, Some(len)).unwrap(),
            (data.clone(), Trailer::Verified),
            "{len}"
        );
        // Blocks of 65 535 bytes: two header bytes, five per block, four of checksum.
        let blocks = len.div_ceil(65_535).max(1);
        assert_eq!(stream.len(), 2 + blocks * 5 + len + 4, "{len}");
    }
}

#[test]
fn a_twin_for_the_trailer_report_each_fault_gives_its_own_answer() {
    // Breaking the trailer check on purpose (reading `Mismatch` as `Verified`, or `Missing` as an error) fails here.
    covers(&[
        ids::formats::inflate::WRONG_TRAILER_REPORTED,
        ids::formats::inflate::MISSING_TRAILER_REPORTED,
    ]);
    let data = b"twin twin twin twin";
    let good = deflate(data, 6);
    let answer =
        |stream: &[u8]| zlib_decompress_ex(stream, Some(data.len())).map(|(_, trailer)| trailer);
    assert_eq!(answer(&good), Ok(Trailer::Verified));

    let mut wrong = good.clone();
    *wrong.last_mut().unwrap() ^= 0x55;
    assert_eq!(
        answer(&wrong),
        Ok(Trailer::Mismatch {
            stored: adler32(data) ^ 0x55,
            computed: adler32(data)
        })
    );
    assert!(zlib_decompress(&wrong, Some(data.len())).is_err());

    let missing = &good[..good.len() - 4];
    assert_eq!(answer(missing), Ok(Trailer::Missing));
    assert!(zlib_decompress(missing, Some(data.len())).is_err());

    let mut extra = good.clone();
    extra.extend_from_slice(&[1, 2, 3]);
    assert_eq!(answer(&extra), Ok(Trailer::Extra { bytes: 3 }));
    assert_eq!(zlib_decompress(&extra, Some(data.len())).unwrap(), data);
}

proptest! {
    #[test]
    fn arbitrary_input_is_rejected_or_decoded(
        data in prop::collection::vec(any::<u8>(), 0..300),
        hint in prop::option::of(0_usize..5000),
    ) {
        covers(&[ids::formats::inflate::HOSTILE_STREAM_BOUNDED]);
        let _ = zlib_decompress_ex(&data, hint);
    }

    #[test]
    fn a_stream_with_a_zlib_header_in_front_of_noise_does_not_panic(
        data in prop::collection::vec(any::<u8>(), 0..300),
        hint in prop::option::of(0_usize..5000),
    ) {
        let mut stream = vec![0x78, 0x9c];
        stream.extend_from_slice(&data);
        let _ = zlib_decompress_ex(&stream, hint);
    }

    #[test]
    fn compressed_streams_round_trip(
        data in prop::collection::vec(0_u8..4, 0..20_000),
        level in 0_u32..10,
    ) {
        covers(&[ids::formats::inflate::STREAM_DECODED, ids::formats::inflate::STORED_ENCODER]);
        let stream = deflate(&data, level);
        prop_assert_eq!(
            zlib_decompress_ex(&stream, Some(data.len())).unwrap(),
            (data.clone(), Trailer::Verified)
        );
        prop_assert_eq!(zlib_decompress(&stream, None).unwrap(), data.clone());
        prop_assert_eq!(zlib_decompress(&zlib_store(&data), Some(data.len())).unwrap(), data);
    }

    /// A corrupted stream is refused, or its output has the declared size and the report is what the stored checksum
    /// says. (Adler-32 is weak: a corruption that keeps it cannot be seen by any reader.)
    #[test]
    fn a_corrupted_stream_reports_its_trailer(
        data in prop::collection::vec(0_u8..4, 1..5000),
        at in any::<prop::sample::Index>(),
        flip in 1_u8..=255,
    ) {
        covers(&[ids::formats::inflate::WRONG_TRAILER_REPORTED]);
        let mut stream = deflate(&data, 6);
        let index = at.index(stream.len());
        stream[index] ^= flip;
        if let Ok((out, trailer)) = zlib_decompress_ex(&stream, Some(data.len())) {
            // A corruption can end the deflate data early, so the trailer is not necessarily the last four bytes.
            prop_assert_eq!(out.len(), data.len());
            let computed = adler32(&out);
            let present = stream.windows(4).any(|window| window == computed.to_be_bytes());
            match trailer {
                Trailer::Verified | Trailer::Extra { .. } => prop_assert!(present),
                Trailer::Mismatch { stored, computed: found } => {
                    prop_assert_eq!(found, computed);
                    prop_assert_ne!(stored, found);
                }
                _ => {}
            }
        }
    }
}
