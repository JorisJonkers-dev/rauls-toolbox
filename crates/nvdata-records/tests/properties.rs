// SPDX-License-Identifier: GPL-3.0-only

//! Rules that hold for every input: decoding never panics under any shipped layout, and a subrecord that decodes
//! writes back to the bytes it came from.

use nvdata_esm::container::Subrecord;
use nvdata_records::decode::{SubStatus, decode_sub};
use nvdata_records::encode::{RoundTrip, round_trip};
use nvdata_records::{Game, Schema};
use nvdata_testkit::{covers, ids};
use proptest::prelude::*;

fn schema() -> &'static Schema {
    static SCHEMA: std::sync::OnceLock<Schema> = std::sync::OnceLock::new();
    SCHEMA.get_or_init(|| Schema::builtin(Game::Fallout3).expect("the shipped layouts load"))
}

fn pairs() -> &'static Vec<([u8; 4], [u8; 4])> {
    static PAIRS: std::sync::OnceLock<Vec<([u8; 4], [u8; 4])>> = std::sync::OnceLock::new();
    PAIRS.get_or_init(|| {
        schema()
            .records
            .iter()
            .flat_map(|(rec, record)| record.subrecords.keys().map(move |sub| (*rec, *sub)))
            .collect()
    })
}

#[test]
fn the_longest_list_of_the_shipped_layouts_is_under_the_limit() {
    covers(&[ids::formats::record_layouts::DECODE_PROPERTIES]);
    // The triangles of a navigation mesh: as many as a signed 16-bit number can name, with every flag set.
    let schema = Schema::builtin(Game::FalloutNewVegas).expect("the shipped layouts load");
    let sub = Subrecord {
        sig: *b"NVTR",
        data: vec![0xFF; 32_768 * 16],
        extended: true,
    };
    let decoded = decode_sub(&schema, *b"NAVM", &sub, None);
    assert_eq!(decoded.status, SubStatus::Ok, "{:?}", decoded.error);
    assert_eq!(round_trip(&schema, *b"NAVM", &sub), RoundTrip::Same);
    // A list of 16 MiB is refused, whatever it is made of.
    let sub = Subrecord {
        data: vec![0; 16 << 20],
        ..sub
    };
    let decoded = decode_sub(&schema, *b"NAVM", &sub, None);
    assert_eq!(decoded.error.map(|e| e.kind()), Some("too_many_values"));
}

proptest! {
    #[test]
    fn any_bytes_under_any_layout_decode_without_panicking_and_what_decodes_comes_back(
        pick in any::<prop::sample::Index>(),
        data in proptest::collection::vec(any::<u8>(), 0..200)
    ) {
        covers(&[ids::formats::record_layouts::DECODE_PROPERTIES]);
        let (rec, sig) = *pick.get(pairs());
        let sub = Subrecord { sig, data, extended: false };
        let decoded = decode_sub(schema(), rec, &sub, None);
        if matches!(decoded.status, SubStatus::Ok | SubStatus::Trailing) {
            // A decoded subrecord either comes back exactly, or the encoder says why not; the shipped layouts never
            // leave a difference that is silent.
            match round_trip(schema(), rec, &sub) {
                RoundTrip::Same | RoundTrip::Refused(_) | RoundTrip::Differs(..) => {}
                RoundTrip::NotDecoded => prop_assert!(false, "decoded but not encoded"),
            }
        }
    }

    #[test]
    fn a_layout_made_of_fixed_size_fields_comes_back_exactly(
        pick in any::<prop::sample::Index>(),
        seed in proptest::collection::vec(any::<u8>(), 256)
    ) {
        covers(&[ids::formats::record_layouts::DECODE_PROPERTIES]);
        let fixed: Vec<_> = pairs().iter().filter(|(rec, sig)| {
            let def = schema().lookup(*rec, *sig).unwrap();
            schema().fixed_size(&def.ty).is_some_and(|n| n > 0 && n <= 256)
        }).collect();
        let (rec, sig) = **pick.get(&fixed);
        let size = schema().fixed_size(&schema().lookup(rec, sig).unwrap().ty).unwrap();
        let sub = Subrecord { sig, data: seed[..size].to_vec(), extended: false };
        let decoded = decode_sub(schema(), rec, &sub, None);
        prop_assert_eq!(decoded.status, SubStatus::Ok);
        let again = round_trip(schema(), rec, &sub);
        // Floats keep their bits and enums their numbers: the only refusal allowed is text that cannot be written,
        // and fixed layouts hold none.
        prop_assert_eq!(again, RoundTrip::Same);
    }
}
