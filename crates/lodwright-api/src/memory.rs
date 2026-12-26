// SPDX-License-Identifier: GPL-3.0-only
//! Holding `limits.memory_cap_mib`, the limit for the memory of the whole run.
//!
//! A run with a limit finds out what it needs before it writes anything: it reads the plugins, puts the worlds together,
//! and counts for every step what that will hold beside them (`lodwright_gen::Needs`). When one thread is too much for
//! the limit, it is refused with the least that it needs. Otherwise each step gets as many threads as fit, which never
//! changes a byte of the output.
//!
//! What the process holds is read on Linux (`VmRSS`), so there a test can measure that the limit is kept. Elsewhere the
//! same counts stand in for it. `docs/components/lodwright/contracts.md` says what is counted.

use std::cell::Cell;

use lodwright_gen::Needs;

use crate::Error;

const MIB: u64 = 1024 * 1024;
/// A program that has done nothing yet, where the system does not say what it holds.
const PROGRAM: u64 = 32 * MIB;
/// The most that an allocator keeps of what a thread has given back (glibc's largest threshold for giving it to the
/// system).
const KEPT_PER_THREAD: u64 = 64 * MIB;

/// What the counts leave out: small allocations, stacks, and what the allocator keeps.
fn with_margin(bytes: u64) -> u64 {
    bytes + bytes / 16 + 32 * MIB
}

/// A need as a person is told it: in steps of 16 MiB, so that the same run needs the same number a second time.
fn told(bytes: u64) -> u64 {
    bytes.div_ceil(16 * MIB) * 16
}

/// The parts of a run that a limit looks at, in the order in which a world goes through them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    LandTextures,
    ShippedTiles,
    TerrainBlocks,
    Objects,
    Trees,
}

impl Part {
    fn text(self) -> &'static str {
        match self {
            Self::LandTextures => "the land textures",
            Self::ShippedTiles => "the comparison with the game's own land",
            Self::TerrainBlocks => "the terrain blocks",
            Self::Objects => "the objects and their atlases",
            Self::Trees => "the trees and their atlas",
        }
    }
}

/// One part of the run with what it will hold.
struct Step {
    world: String,
    part: Part,
    needs: Needs,
}

/// The limit of a run, and the parts it still has to do.
pub(crate) struct Cap {
    limit: Option<u64>,
    /// What the run is known to hold, for a system that does not say.
    counted: Cell<u64>,
    steps: Vec<Step>,
}

impl Cap {
    pub(crate) fn new(limit_mib: Option<u64>) -> Self {
        Self {
            limit: limit_mib.map(|mib| mib.saturating_mul(MIB)),
            counted: Cell::new(PROGRAM),
            steps: Vec::new(),
        }
    }

    /// Whether the run has a limit. Without one, nothing is counted and nothing is refused.
    pub(crate) fn is_set(&self) -> bool {
        self.limit.is_some()
    }

    /// Notes that the run holds `bytes` more from now on.
    pub(crate) fn holds(&self, bytes: u64) {
        self.counted.set(self.counted.get() + bytes);
    }

    fn held(&self) -> u64 {
        crate::budget::resident_mib().map_or_else(|| self.counted.get(), |mib| mib * MIB)
    }

    /// Refuses the run when `more` bytes do not fit beside what it holds. Nothing is known yet of what comes after them,
    /// so the number is not the whole need.
    ///
    /// # Errors
    /// `memory_limit`.
    pub(crate) fn room_for(&self, more: u64, what: &str) -> Result<(), Error> {
        let Some(limit) = self.limit else {
            return Ok(());
        };
        let need = with_margin(self.held() + more);
        if need <= limit {
            return Ok(());
        }
        Err(refusal(
            &format!("this run needs more than {} MiB of memory", told(need)),
            None,
            limit,
            format!("{what} alone need that much, and the LOD itself comes after them"),
        ))
    }

    /// Adds a part that the run will do.
    pub(crate) fn expect(&mut self, world: &str, part: Part, needs: Needs) {
        self.steps.push(Step {
            world: world.to_owned(),
            part,
            needs,
        });
    }

    /// Refuses the run when one of its parts does not fit with one thread, with the least that the run needs. The number
    /// that is said to be enough has the margin once more: the next try can begin in a program that holds more than this
    /// one does now, if only what this try leaves behind.
    ///
    /// # Errors
    /// `memory_limit`.
    pub(crate) fn check(&self) -> Result<(), Error> {
        let (Some(limit), Some(most)) =
            (self.limit, self.steps.iter().max_by_key(|s| s.needs.at(1)))
        else {
            return Ok(());
        };
        let need = with_margin(self.held() + most.needs.at(1));
        if need <= limit {
            return Ok(());
        }
        Err(refusal(
            &format!("this run needs {} MiB of memory", told(need)),
            Some(told(with_margin(need))),
            limit,
            format!(
                "the most is held for {} of {}",
                most.part.text(),
                most.world
            ),
        ))
    }

    /// The threads for a part that starts now: at most `threads`, and as many as fit, also beside what their memory
    /// leaves for the parts after this one.
    ///
    /// # Errors
    /// `memory_limit` when the run holds more than was foreseen, so that one thread is too much.
    pub(crate) fn threads(&self, world: &str, part: Part, threads: usize) -> Result<usize, Error> {
        let threads = threads.max(1);
        let (Some(limit), Some(at)) = (
            self.limit,
            self.steps
                .iter()
                .position(|s| s.part == part && s.world == world),
        ) else {
            return Ok(threads);
        };
        let needs = &self.steps[at].needs;
        let later = self.steps[at + 1..].iter().map(|s| s.needs.at(1)).max();
        fitting(limit, self.held(), needs, later.unwrap_or(0), threads).ok_or_else(|| {
            let need = told(with_margin(self.held() + needs.at(1)));
            refusal(
                &format!(
                    "this run holds more memory than was foreseen, and needs {need} MiB to go on"
                ),
                None,
                limit,
                format!(
                    "before {} of {world}; the finished blocks are kept for the next run",
                    part.text()
                ),
            )
        })
    }
}

/// The most threads, up to `threads`, with which a part stays below `limit`; `None` when one is too much.
fn fitting(limit: u64, held: u64, needs: &Needs, later: u64, threads: usize) -> Option<usize> {
    let kept = needs.per_thread().min(KEPT_PER_THREAD);
    let fits = |t: usize| {
        with_margin(held + needs.at(t)) <= limit
            && with_margin(held + kept.saturating_mul(t as u64) + later) <= limit
    };
    (2..=threads)
        .rev()
        .find(|t| fits(*t))
        // the margin is there to be used: one thread may go on as long as what is counted fits
        .or_else(|| (held + needs.at(1) <= limit).then_some(1))
}

fn refusal(need: &str, enough_mib: Option<u64>, limit: u64, detail: String) -> Error {
    Error::new(
        "memory_limit",
        format!("{need}, and the request allows {} MiB", limit / MIB),
    )
    .with_detail(detail)
    .with_memory("limits.memory_cap_mib", enough_mib)
}

#[cfg(test)]
mod tests {
    use super::{Cap, KEPT_PER_THREAD, MIB, Part, fitting, with_margin};
    use lodwright_gen::Needs;
    use lodwright_testkit::{covers, ids};

    #[test]
    fn a_part_gets_as_many_threads_as_fit() {
        covers(&[ids::generate::memory::MEMORY_CAP_OPTION]);
        let needs = Needs::of(100 * MIB, 50 * MIB);
        let limit = |bytes: u64| with_margin(bytes);
        assert_eq!(fitting(limit(1000 * MIB), 0, &needs, 0, 8), Some(8));
        assert_eq!(fitting(limit(300 * MIB), 0, &needs, 0, 8), Some(4));
        assert_eq!(fitting(limit(300 * MIB), 100 * MIB, &needs, 0, 8), Some(2));
        assert_eq!(fitting(limit(150 * MIB), 0, &needs, 0, 8), Some(1));
        // what the threads leave behind must not take the room of a later part
        assert_eq!(fitting(limit(600 * MIB), 0, &needs, 450 * MIB, 8), Some(3));
        const { assert!(50 * MIB < KEPT_PER_THREAD) };
        // the margin may be used by one thread, and then it ends
        assert_eq!(fitting(151 * MIB, 0, &needs, 0, 8), Some(1));
        assert_eq!(fitting(149 * MIB, 0, &needs, 0, 8), None);
    }

    #[test]
    fn a_run_without_a_limit_is_never_held_back() {
        covers(&[ids::generate::memory::MEMORY_CAP_OPTION]);
        let mut cap = Cap::new(None);
        cap.expect("W", Part::Objects, Needs::of(u64::MAX / 4, 0));
        assert!(!cap.is_set() && cap.check().is_ok());
        assert!(cap.room_for(u64::MAX / 4, "x").is_ok());
        assert_eq!(cap.threads("W", Part::Objects, 6).unwrap(), 6);
    }

    #[test]
    fn a_refusal_says_the_least_that_is_needed_and_for_what() {
        covers(&[ids::generate::memory::MEMORY_CAP_OPTION]);
        let mut cap = Cap::new(Some(100));
        cap.expect("Small", Part::LandTextures, Needs::of(MIB, MIB));
        cap.expect("Big", Part::Objects, Needs::of(4000 * MIB, 500 * MIB));
        let refused = cap.check().unwrap_err();
        assert_eq!(refused.code, "memory_limit");
        assert!(
            refused.summary.ends_with("the request allows 100 MiB"),
            "{refused}"
        );
        let detail = refused.detail.unwrap();
        assert!(
            detail.contains("the objects and their atlases of Big"),
            "{detail}"
        );
        let need = refused.memory.unwrap();
        assert_eq!(need.limit, "limits.memory_cap_mib");
        let enough = need.enough_mib.unwrap();
        let least = refused.summary.split(' ').find_map(|w| w.parse().ok());
        let least: u64 = least.expect("a number");
        assert_eq!(enough, super::told(with_margin(least * MIB)));
        // a program that holds more by the time of the next try, by less than the margin, is not refused again
        let mut next = Cap::new(Some(enough));
        next.expect("Big", Part::Objects, Needs::of(4000 * MIB, 500 * MIB));
        assert!(next.check().is_ok());
        next.expect("Big", Part::Objects, Needs::of(4200 * MIB, 500 * MIB));
        assert!(next.check().is_ok());
        next.expect("Big", Part::Objects, Needs::of(4600 * MIB, 500 * MIB));
        assert!(next.check().is_err());
        // nothing is known of what comes after the plugins, so no number is called enough
        let early = cap.room_for(4000 * MIB, "the plugins").unwrap_err();
        assert_eq!(early.memory.unwrap().enough_mib, None);
        assert!(early.summary.contains("needs more than"), "{early}");
    }
}
