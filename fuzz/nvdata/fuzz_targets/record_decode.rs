// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;
use nvdata_esm::container::Subrecord;
use nvdata_records::decode::{SubStatus, decode_sub};
use nvdata_records::encode::{RoundTrip, round_trip};
use nvdata_records::{Game, Schema};
use std::sync::OnceLock;

fn schema(game: Game) -> &'static Schema {
    static NEW_VEGAS: OnceLock<Schema> = OnceLock::new();
    static FALLOUT_3: OnceLock<Schema> = OnceLock::new();
    let cell = if game == Game::Fallout3 {
        &FALLOUT_3
    } else {
        &NEW_VEGAS
    };
    cell.get_or_init(|| Schema::builtin(game).expect("the shipped layouts load"))
}

// Input: the first byte picks the game, the next two the layout (a subrecord of a record type), the rest are the bytes
// of the subrecord. Decoding never panics, and a subrecord that decodes comes back through the encoder.
fuzz_target!(|data: &[u8]| {
    let [pick, low, high, rest @ ..] = data else {
        return;
    };
    let game = if pick & 1 == 0 {
        Game::FalloutNewVegas
    } else {
        Game::Fallout3
    };
    let schema = schema(game);
    let pairs: Vec<_> = schema
        .records
        .iter()
        .flat_map(|(rec, record)| record.subrecords.keys().map(move |sig| (*rec, *sig)))
        .collect();
    let Some(&(rec, sig)) =
        pairs.get(usize::from(u16::from_le_bytes([*low, *high])) % pairs.len().max(1))
    else {
        return;
    };
    let sub = Subrecord {
        sig,
        data: rest.to_vec(),
        extended: false,
    };
    let decoded = decode_sub(schema, rec, &sub, None);
    if matches!(decoded.status, SubStatus::Ok | SubStatus::Trailing) {
        assert_ne!(round_trip(schema, rec, &sub), RoundTrip::NotDecoded);
    }
});
