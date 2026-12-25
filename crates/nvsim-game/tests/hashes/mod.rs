// SPDX-License-Identifier: GPL-3.0-only

//! The committed hashes of a scenario: one file for each, with one line for each store.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use nvbase_digest::Sha256;
use nvdata_testkit::golden::assert_golden;
use nvsim_core::{Precision, ShardId, ShardMap};
use nvsim_game::Simulation;

/// After how many ticks a line gets one more number, so that a difference has a tick near it.
const EVERY: u32 = 10;

/// What every store was after every tick of a scenario.
///
/// A store has a line of its own, so a part that joins the game adds lines. When it changes one that was there, it has
/// changed what that store holds, and that needs a reason.
#[derive(Default)]
pub struct Hashes {
    ticks: u32,
    /// By the name of the store: the digest of all ticks up to now, and the text of the line.
    lines: BTreeMap<String, (Vec<u8>, String)>,
}

impl Hashes {
    /// Adds the state after a tick.
    pub fn add(&mut self, game: &Simulation) {
        self.ticks += 1;
        let is_told = self.ticks.is_multiple_of(EVERY);
        let stores = game.sim().world().stores();
        let digest_of = |store| Some((store, stores.digest_of(store, Precision::Exact)?));
        let mut now: Vec<_> = stores.ids().filter_map(digest_of).collect();
        // What is in no store: the forms that were made in play or changed by it.
        let all = ShardMap::new().hashes(stores);
        let forms = all.iter().find(|(shard, _)| *shard == ShardId::FORMS);
        now.extend(forms.map(|(shard, digest)| (shard.store, *digest)));
        for (store, digest) in now {
            let (all, line) = self.lines.entry(store.to_string()).or_default();
            all.extend_from_slice(digest.as_bytes());
            let digest = Sha256::of(all);
            *all = digest.as_bytes().to_vec();
            if is_told {
                write!(line, " {}", &digest.to_hex()[..16]).unwrap();
            }
        }
    }

    /// The lines. Each number is the digest of what the store was after every tick up to that one.
    pub fn text(&self) -> String {
        let mut text = "after tick".to_owned();
        for tick in (1..=self.ticks / EVERY).map(|number| number * EVERY) {
            write!(text, " {tick}").unwrap();
        }
        for (store, (_, line)) in &self.lines {
            write!(text, "\n{store}:{line}").unwrap();
        }
        text + "\n"
    }

    /// Compares the lines with those of this scenario in the repository.
    ///
    /// When a line changes, every machine of a session and every replay needs the new program. The merge queue compares
    /// them on Linux, macOS and Windows. After a change that is meant to change them, `UPDATE_GOLDEN=1` with the test
    /// writes the file again.
    pub fn compare(&self, scenario: &str) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
        assert_golden(&folder.join(format!("{scenario}.txt")), &self.text());
    }
}
