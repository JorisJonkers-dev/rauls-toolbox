// SPDX-License-Identifier: GPL-3.0-only

//! How often every script could not go on.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{Change, HashState, Start, StateHash, StoreKey};

use crate::ScriptEvent;
use crate::vm::{Stop, Why};

/// For every script that could not go on somewhere, how often that was, of all its references together.
///
/// It exists so that a script that fails in every tick does not fill the event log, and so that the log says the same
/// after a load as without one.
pub const STOPS: StoreKey<Stops> = StoreKey::new("script.stops");

/// The numbers of one script, by the number of the statement.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stops(pub(crate) BTreeMap<u32, u64>);

impl Stops {
    /// The number of every statement at which the script stopped, with how often.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (u32, u64)> {
        self.0.iter().map(|(place, times)| (*place, *times))
    }
}

impl HashState for Stops {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.len(self.0.len());
        for (place, times) in &self.0 {
            hash.put(place);
            hash.put(times);
        }
    }
}

/// A script could not go on. What it did before stays done, and it runs again in the next tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stopped {
    /// The script. The reference that it ran on is the origin of the event.
    pub script: FormId,
    /// Where, and why.
    pub stop: Stop,
    /// How often this script has stopped at this place, of all its references together.
    pub times: u64,
}

/// Adds the stores of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(STOPS, []);
}

/// Counts that a script stopped, and says it the first time, the tenth, the hundredth and so on. A script without a
/// program is counted and said once.
pub fn note<E: From<ScriptEvent>>(change: &mut Change<'_, E>, script: FormId, stop: Stop) {
    let there = change.read(STOPS).get(script);
    let known = there.and_then(|there| there.0.get(&stop.place).copied());
    if known.is_some() && matches!(stop.why, Why::NoProgram(_)) {
        return;
    }
    let times = known.unwrap_or(0).saturating_add(1);
    let is_there = there.is_some();
    let mut all = change.write(STOPS);
    if is_there && let Some(there) = all.get_mut(script) {
        there.0.insert(stop.place, times);
    } else {
        all.insert(script, Stops([(stop.place, times)].into()));
    }
    if 10_u64.pow(times.ilog10()) == times {
        let stopped = Stopped {
            script,
            stop,
            times,
        };
        change.emit(ScriptEvent::Stopped(stopped).into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Game, change};
    use crate::vm::NoProgram;
    use nvsim_testkit::id;

    #[test]
    fn a_script_that_always_stops_is_named_with_ever_larger_counts() {
        let mut stores = Game::new(&[("Base.esm", &[], &[])]).stores();
        let stop = |place, why: &Why| Stop {
            place,
            why: why.clone(),
        };
        let ((), said) = change(&mut stores, |change| {
            for _ in 0..1234 {
                note(change, id(0, 1), stop(3, &Why::Damaged));
            }
            note(change, id(0, 1), stop(4, &Why::Damaged));
            for _ in 0..3 {
                note(
                    change,
                    id(0, 2),
                    stop(0, &Why::NoProgram(NoProgram::NotCompiled)),
                );
            }
        });
        let said: Vec<_> = said
            .iter()
            .map(|event| match event {
                ScriptEvent::Stopped(it) => (it.script, it.stop.place, it.times),
                other => panic!("{other:?}"),
            })
            .collect();
        let (one, two) = (id(0, 1), id(0, 2));
        let of_one = [1, 10, 100, 1000].map(|times| (one, 3, times));
        assert_eq!(said[..4], of_one);
        assert_eq!(said[4..], [(one, 4, 1), (two, 0, 1)]);
        let counts: Vec<_> = stores.get(STOPS).get(one).unwrap().iter().collect();
        assert_eq!(counts, [(3, 1234), (4, 1)]);
    }
}
