// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;
use nvdata_inflate::{
    Trailer, adler32, zlib_decompress, zlib_decompress_ex, zlib_prefix, zlib_store,
};

/// The output limit the target gives a stream that declares a size, so that a bomb costs little here.
const DECLARED_LIMIT: usize = 1 << 20;

// The first byte picks the mode: bit 0 gives the stream a declared size (the next two bytes, little endian), bit 1
// puts a plain zlib header in front of the rest, so that the input reaches the deflate decoder and the trailer check.
fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else {
        return;
    };
    let (declared, rest) = if pick & 1 == 1 && rest.len() >= 2 {
        (
            Some(usize::from(u16::from_le_bytes([rest[0], rest[1]]))),
            &rest[2..],
        )
    } else {
        (None, rest)
    };
    let mut stream = Vec::new();
    if pick & 2 == 2 {
        stream.extend_from_slice(&[0x78, 0x9c]);
    }
    stream.extend_from_slice(rest);

    if let Ok((out, trailer)) = zlib_decompress_ex(&stream, declared) {
        if let Some(size) = declared {
            assert_eq!(out.len(), size);
        }
        assert!(out.len() <= nvdata_inflate::MAX_UNSIZED_OUTPUT.max(DECLARED_LIMIT));
        // A verified trailer is the checksum of the output, and the strict call accepts exactly the streams whose
        // trailer is verified or followed by extra bytes.
        match trailer {
            Trailer::Verified | Trailer::Extra { .. } => {
                assert_eq!(zlib_decompress(&stream, declared).as_deref(), Ok(&out[..]));
                let at = stream.len()
                    - match trailer {
                        Trailer::Extra { bytes } => bytes + 4,
                        _ => 4,
                    };
                assert_eq!(stream[at..at + 4], adler32(&out).to_be_bytes());
            }
            _ => assert!(zlib_decompress(&stream, declared).is_err()),
        }
        // The prefix reader agrees with the whole decoder on the bytes it is asked for.
        let want = out.len().min(64);
        let mut prefix = vec![0; want];
        if zlib_prefix(&mut stream.as_slice(), &mut prefix).is_ok() {
            assert_eq!(prefix, out[..want]);
        }
    }

    // What the stored encoder writes, every decoder reads back: the input as data.
    let stored = zlib_store(rest);
    assert_eq!(
        zlib_decompress_ex(&stored, Some(rest.len())).as_ref(),
        Ok(&(rest.to_vec(), Trailer::Verified))
    );
});
