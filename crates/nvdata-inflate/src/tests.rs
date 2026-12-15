// Ported-From: nvforever/nvforever-inflate
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).
//
// Unit tests brought from NVForever 0.9.2 (crates/fnv-inflate/src/lib.rs, `mod tests`), adapted: the fixtures are
// the same kinds of stream, written from code; the limit and size tests are added here.

use std::io::{self, Read, Write};

use nvdata_testkit::{covers, ids};

use super::*;

fn deflate(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn pattern(len: u32) -> Vec<u8> {
    (0..len)
        .map(|i| u8::try_from(i.wrapping_mul(31) % 251).unwrap())
        .collect()
}

#[test]
fn prefix_matches_full_decompression_and_leaves_large_streams_unread() {
    covers(&[ids::formats::inflate::STREAM_PREFIX]);
    let data = pattern(256 * 1024);
    let stream = deflate(&data);
    let full = zlib_decompress(&stream, Some(data.len())).unwrap();
    for len in [0, 1, 20, 148, 4096, full.len()] {
        let mut reader = stream.as_slice();
        let mut prefix = vec![0; len];
        zlib_prefix(&mut reader, &mut prefix).unwrap();
        assert_eq!(prefix, full[..len]);
        if len == 0 {
            assert_eq!(reader.len(), stream.len());
        }
    }
    let stored = zlib_store(&data);
    let mut reader = stored.as_slice();
    let mut prefix = [0; 4096 + 20];
    zlib_prefix(&mut reader, &mut prefix).unwrap();
    assert_eq!(prefix, full[..prefix.len()]);
    // The reader went two chunks in: it was not read to its end.
    assert_eq!(stored.len() - reader.len(), 2 * 4096);
}

#[test]
fn prefix_buffers_underlying_reads() {
    struct Counting<'a> {
        stream: &'a [u8],
        reads: usize,
    }
    impl Read for Counting<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.reads += 1;
            self.stream.read(buf)
        }
    }
    let data = b"made-up prefix fixture".repeat(128);
    let stream = deflate(&data);
    let full = zlib_decompress(&stream, Some(data.len())).unwrap();
    let mut reader = Counting {
        stream: &stream,
        reads: 0,
    };
    let mut prefix = [0; 148];
    zlib_prefix(&mut reader, &mut prefix).unwrap();
    assert_eq!(prefix, full[..prefix.len()]);
    assert!(
        reader.reads <= 2,
        "read the prefix in {} calls",
        reader.reads
    );
}

#[test]
fn prefix_reports_errors_before_the_requested_bytes_are_available() {
    covers(&[ids::formats::inflate::HOSTILE_STREAM_BOUNDED]);
    let mut out = [0; 20];
    let stream = zlib_store(b"short");
    for end in [0, 1, 2, 8] {
        assert_eq!(
            zlib_prefix(&mut &stream[..end], &mut out),
            Err(InflateError::Truncated)
        );
    }
    assert_eq!(
        zlib_prefix(&mut stream.as_slice(), &mut out),
        Err(InflateError::SizeMismatch {
            expected: 20,
            actual: 5
        })
    );
    assert_eq!(
        zlib_prefix(&mut &[0x78, 0][..], &mut out),
        Err(InflateError::BadZlibHeader)
    );
    assert_eq!(
        zlib_prefix(&mut &[0x78, 0x20][..], &mut out),
        Err(InflateError::PresetDictionary)
    );
    assert!(matches!(
        zlib_prefix(&mut &[0x78, 0x01, 0x03, 0x02, 0, 0][..], &mut out),
        Err(InflateError::Corrupt(_))
    ));
}

#[test]
fn a_reader_that_fails_is_an_io_error_with_its_kind() {
    struct Failing;
    impl Read for Failing {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::from(io::ErrorKind::PermissionDenied))
        }
    }
    assert_eq!(
        zlib_prefix(&mut Failing, &mut [0; 4]),
        Err(InflateError::Io(io::ErrorKind::PermissionDenied))
    );
}

#[test]
fn bytes_after_the_checksum_are_reported_and_accepted() {
    let mut stream = zlib_store(b"abc");
    stream.extend_from_slice(&[0, 0]);
    assert_eq!(
        zlib_decompress_ex(&stream, Some(3)).unwrap(),
        (b"abc".to_vec(), Trailer::Extra { bytes: 2 })
    );
    assert_eq!(zlib_decompress(&stream, Some(3)).unwrap(), b"abc");
    assert_eq!(
        zlib_decompress_ex(&zlib_store(b"abc"), Some(3)).unwrap().1,
        Trailer::Verified
    );
}

#[test]
fn a_cut_checksum_is_an_error_and_no_checksum_is_a_missing_trailer() {
    let stream = zlib_store(b"abc");
    for keep in 1..4 {
        assert_eq!(
            zlib_decompress_ex(&stream[..stream.len() - keep], Some(3)),
            Err(InflateError::Truncated),
            "{keep} checksum bytes cut"
        );
    }
    assert_eq!(
        zlib_decompress_ex(&stream[..stream.len() - 4], Some(3))
            .unwrap()
            .1,
        Trailer::Missing
    );
}

#[test]
fn fixed_huffman_stream() {
    // The reference zlib of another language, level 9, on 23 bytes: a fixed Huffman block with an overlapping
    // back-reference. A stream written by hand, not by this crate's encoder.
    let stream: [u8; 16] = [
        0x78, 0xda, 0xcb, 0x48, 0xcd, 0xc9, 0xc9, 0x57, 0xc8, 0x40, 0x27, 0x01, 0x68, 0x03, 0x08,
        0xb1,
    ];
    assert_eq!(
        zlib_decompress(&stream, Some(23)).unwrap(),
        b"hello hello hello hello"
    );
}

#[test]
fn a_huge_declared_size_does_not_preallocate() {
    covers(&[ids::formats::inflate::HOSTILE_STREAM_BOUNDED]);
    // A tiny stream claiming 4 GiB must fail cleanly, not abort on an allocation.
    let stream = zlib_store(b"abc");
    for claim in [u32::MAX as usize, usize::MAX, usize::MAX / 2] {
        assert!(matches!(
            zlib_decompress_ex(&stream, Some(claim)),
            Err(InflateError::SizeMismatch { .. })
        ));
    }
}

#[test]
fn output_past_the_limit_is_refused_and_exactly_the_limit_is_not() {
    covers(&[ids::formats::inflate::HOSTILE_STREAM_BOUNDED]);
    let zeros = deflate(&vec![0_u8; 1_000_000]);
    assert!(
        zeros.len() < 5_000,
        "a stream of zeros is the shape of a bomb"
    );
    let raw = &zeros[2..zeros.len() - 4];
    assert_eq!(inflate_raw(raw, 0, 999_999), Err(InflateError::OutputLimit));
    let (out, used) = inflate_raw(raw, 0, 1_000_000).unwrap();
    assert_eq!(out.len(), 1_000_000);
    assert_eq!(used, raw.len());
    // The same through the whole-stream call: a declared size is the limit.
    assert_eq!(
        zlib_decompress(&zeros, Some(10)),
        Err(InflateError::OutputLimit)
    );
}

#[test]
fn the_limit_of_a_stream_with_no_declared_size_is_fixed() {
    assert_eq!(MAX_UNSIZED_OUTPUT, 256 * 1024 * 1024);
    assert_eq!(zlib_decompress(&zlib_store(b"abc"), None).unwrap(), b"abc");
}

#[test]
fn rejects_a_bad_header() {
    covers(&[ids::formats::inflate::HOSTILE_STREAM_BOUNDED]);
    assert_eq!(
        zlib_decompress(&[0x78, 0x00, 0, 0, 0, 0], None),
        Err(InflateError::BadZlibHeader)
    );
    // Not deflate (method 8 is deflate), and a window larger than 32 KiB.
    assert_eq!(
        zlib_decompress(&[0x79, 0x00, 0, 0, 0, 0], None),
        Err(InflateError::BadZlibHeader)
    );
    assert_eq!(
        zlib_decompress(&[0x88, 0x1c, 0, 0, 0, 0], None),
        Err(InflateError::BadZlibHeader)
    );
    assert_eq!(
        zlib_decompress(&[0x78, 0x20, 0, 0, 0, 0], None),
        Err(InflateError::PresetDictionary)
    );
}

#[test]
fn a_wrong_checksum_is_an_error_without_a_declared_size_and_a_mismatch_with_one() {
    covers(&[ids::formats::inflate::WRONG_TRAILER_REPORTED]);
    let mut stream = zlib_store(b"abc");
    let last = stream.len() - 1;
    stream[last] ^= 1;
    assert!(matches!(
        zlib_decompress(&stream, None),
        Err(InflateError::ChecksumMismatch { .. })
    ));
    let (out, trailer) = zlib_decompress_ex(&stream, Some(3)).unwrap();
    assert_eq!(out, b"abc");
    assert_eq!(
        trailer,
        Trailer::Mismatch {
            stored: adler32(b"abc") ^ 1,
            computed: adler32(b"abc")
        }
    );
    assert!(zlib_decompress(&stream, Some(3)).is_err());
}

#[test]
fn a_missing_trailer_is_reported() {
    covers(&[ids::formats::inflate::MISSING_TRAILER_REPORTED]);
    // Deflate data for four bytes of text, then nothing: the shape of a stream with no Adler-32.
    let stream = [0x78, 0x9c, 0x73, 0x50, 0x56, 0x51, 0x05, 0x00];
    assert_eq!(
        zlib_decompress_ex(&stream, Some(4)).unwrap(),
        (b"@#$%".to_vec(), Trailer::Missing)
    );
    assert!(zlib_decompress(&stream, Some(4)).is_err());
}

#[test]
fn a_distance_before_the_start_of_the_output_is_corrupt() {
    covers(&[ids::formats::inflate::HOSTILE_STREAM_BOUNDED]);
    // A fixed-Huffman block whose first symbol copies from distance 1 of an empty output.
    let stream = [0x78, 0x01, 0x03, 0x02, 0x00, 0x00];
    assert!(matches!(
        zlib_decompress_ex(&stream, None),
        Err(InflateError::Corrupt(_))
    ));
    assert!(matches!(
        zlib_decompress_ex(&stream, Some(3)),
        Err(InflateError::Corrupt(_))
    ));
}

#[test]
fn a_cut_stream_is_an_error() {
    let stream = zlib_store(b"abcdef");
    assert!(zlib_decompress(&stream[..stream.len() - 6], None).is_err());
    assert_eq!(zlib_decompress(&[], None), Err(InflateError::Truncated));
    assert_eq!(
        zlib_decompress(&[0x78, 0x01], None),
        Err(InflateError::Truncated)
    );
}

#[test]
fn errors_say_what_happened() {
    assert_eq!(
        InflateError::ChecksumMismatch {
            expected: 1,
            actual: 0xAB
        }
        .to_string(),
        "adler32 mismatch: stored 00000001, computed 000000ab"
    );
    assert_eq!(
        InflateError::SizeMismatch {
            expected: 4,
            actual: 3
        }
        .to_string(),
        "decompressed size 3 != expected 4"
    );
}
