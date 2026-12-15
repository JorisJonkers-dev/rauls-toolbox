// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3, joining `nvdata-esm` (the container) and `nvdata-records` (the record layouts) with the game's
//! plugins (`docs/testing.md`, "The game-data lane").
//!
//! Every record of a record type that a shipped layout covers is decoded with the layout of its game (the Fallout 3
//! root takes the Fallout 3 layouts, the others those of New Vegas). The lane counts, per record type, records that
//! decode in full (`ok`), decode with unknown or trailing bytes (`partial`) or fail (`failed`), and the fields that
//! keep unknown trailing bytes. It then writes every decoded subrecord back and compares the payload of every
//! record that decoded in full with the bytes it came from: a difference is a failure of the lane. Only counts,
//! record type codes, field signatures and error kinds are printed.

use std::sync::{Mutex, OnceLock};

use nvdata_esm::Plugin;
use nvdata_esm::container::visit_records;
use nvdata_records::decode::{Coverage, RecordOutcome, decode_record};
use nvdata_records::encode::reencode_payload;
use nvdata_records::{Game, Schema};
use nvdata_testkit::game_data::{
    self, Findings, Found, RootKind, Roots, Source, guarded, is_empty_file, note_caps, par_map,
};

/// Floor: the fewest plugins of the game root the lane must read. New Vegas has 10.
const FLOOR_PLUGINS: usize = 5;
/// A plugin larger than this is read with no other big one at the same time.
const BIG_PLUGIN_BYTES: u64 = 64 * 1024 * 1024;
static BIG_ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn plugins(roots: &Roots) -> &'static Found {
    static FOUND: OnceLock<Found> = OnceLock::new();
    FOUND.get_or_init(|| roots.found(&["esm", "esp"]))
}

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

fn text(sig: [u8; 4]) -> String {
    sig.iter()
        .map(|b| {
            if b.is_ascii_graphic() {
                char::from(*b)
            } else {
                '?'
            }
        })
        .collect()
}

fn read_one(source: &Source) -> (Findings, Coverage) {
    let mut findings = Findings::new();
    let mut coverage = Coverage::default();
    guarded(&mut findings, "records", source, |findings| {
        read_inner(findings, &mut coverage, source);
    });
    (findings, coverage)
}

fn read_inner(findings: &mut Findings, coverage: &mut Coverage, source: &Source) {
    findings.checked(source.root);
    if is_empty_file(findings, "records", source) {
        return;
    }
    let _big = (source.len() > BIG_PLUGIN_BYTES).then(|| {
        BIG_ONE_AT_A_TIME
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    });
    let Ok(bytes) = std::fs::read(&source.path) else {
        findings.fail("records.io", source, "");
        return;
    };
    let Ok(plugin) = Plugin::parse(&bytes) else {
        findings.fail("records.plugin_refused", source, "");
        return;
    };
    let game = if source.root == RootKind::Fallout3 {
        Game::Fallout3
    } else {
        Game::FalloutNewVegas
    };
    let schema = schema(game);
    visit_records(plugin.nodes(), &mut |record, _| {
        if !schema.records.contains_key(&record.header.sig) {
            findings.count("records.type_without_layout", 1);
            return;
        }
        let decoded = decode_record(schema, record, None);
        let outcome = coverage.add(&decoded);
        if outcome == RecordOutcome::Ok {
            // A record that decoded in full writes back to its own bytes.
            let same = match (reencode_payload(schema, record), record.payload()) {
                (Ok(again), Ok(original)) => again == *original,
                _ => false,
            };
            findings.count(
                if same {
                    "reencode.same"
                } else {
                    "reencode.differs"
                },
                1,
            );
            if !same {
                findings.fail(
                    &format!("records.reencode_differs.{}", text(record.header.sig)),
                    source,
                    "",
                );
            }
        }
    });
}

#[test]
fn game_data_every_record_of_a_covered_type_decodes_and_encodes_back() {
    let name = "game_data_every_record_of_a_covered_type_decodes_and_encodes_back";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = plugins(&roots);
    let mut findings = Findings::new();
    if let Some(any) = found.files.first() {
        note_caps(&mut findings, found, any);
    }
    let mut total = Coverage::default();
    for (part, coverage) in par_map(&found.files, read_one) {
        findings.merge(part);
        total.merge(&coverage);
    }
    for (sig, tally) in &total.by_record {
        let code = text(*sig);
        findings.count(&format!("records.{code}.ok"), tally.ok);
        findings.count(&format!("records.{code}.partial"), tally.partial);
        findings.count(&format!("records.{code}.failed"), tally.failed);
    }
    let (subs, ok, unknown, trailing, error) = total.totals();
    findings.count("subrecords", subs);
    findings.count("subrecords.ok", ok);
    findings.count("subrecords.unknown", unknown);
    findings.count("subrecords.trailing", trailing);
    findings.count("subrecords.error", error);
    for (kind, count) in &total.errors {
        findings.count(&format!("error.{kind}"), *count);
    }
    for ((rec, sub), tally) in &total.by_sub {
        if tally.error > 0 {
            findings.count(
                &format!("error_field.{}.{}", text(*rec), text(*sub)),
                tally.error,
            );
        }
    }
    for (rec, sub, count) in total.trailing_fields() {
        findings.count(&format!("trailing.{}.{}", text(rec), text(sub)), count);
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}
