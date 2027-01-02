// SPDX-License-Identifier: GPL-3.0-only

//! How much of what is new one frame takes in.

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use bevy::ecs::resource::Resource;

/// How many bytes reach the card in a microsecond. An RX 7900 XTX with a Ryzen 7 5800X3D took 86 ms for 138 MB of textures.
const BYTES: u32 = 1600;
/// The most bytes that one frame gives to the card. What is on its way to the card lies in the part of the card's memory that the
/// processor sees, which is 256 MiB on many machines, and up to three frames are on their way. When that part is full, every
/// frame takes several times as long.
const AT_ONCE: usize = 4 << 20;
/// Which part of the portion everybody has, also when others were there first.
const EACH: u32 = 4;

/// How long one frame may take in what is new, such as the cells of a place, the things in them and their files.
///
/// A place far away brings thousands of things at once. A frame that takes in all of them is late, so each frame takes in a
/// portion, the nearest first. All who take something in share the portion of a frame. Everybody has a part of it all the
/// same, and takes at least one thing in every frame, so that nothing waits for ever.
///
/// Much of what a new thing costs comes later in the frame, in another system or on the way to the card. Whoever takes it in
/// says how much that is with [`Taking::costs`], and for bytes on their way to the card with [`Portion::on_the_way`].
///
/// It is nothing at first, which means as long as it takes. So it is for a picture that has to be the same in every run.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Portion {
    most: Option<Duration>,
    /// How many nanoseconds of it this frame has used.
    used: Arc<AtomicU64>,
}

/// The time in which somebody takes something in. It ends when this goes.
#[derive(Debug)]
pub struct Taking(Option<Limit>);

#[derive(Debug)]
struct Limit {
    began: Instant,
    most: Duration,
    later: Cell<Duration>,
    used: Arc<AtomicU64>,
}

impl Portion {
    /// A whole one.
    #[must_use]
    pub fn of(most: Option<Duration>) -> Self {
        Self {
            most,
            used: Arc::default(),
        }
    }

    /// A new frame has all of it, and it is so much.
    pub fn renews(&mut self, most: Option<Duration>) {
        self.most = most;
        self.used.store(0, Ordering::Relaxed);
    }

    /// The time of whoever takes something in begins now.
    #[must_use]
    pub fn begins(&self) -> Taking {
        Taking(self.most.map(|most| {
            let used = Duration::from_nanos(self.used.load(Ordering::Relaxed));
            Limit {
                began: Instant::now(),
                most: most.saturating_sub(used).max(most / EACH),
                later: Cell::default(),
                used: Arc::clone(&self.used),
            }
        }))
    }

    /// Whether something can be left for the next frame.
    #[must_use]
    pub const fn is_limited(&self) -> bool {
        self.most.is_some()
    }

    /// How long one frame may take, when that has a limit.
    #[must_use]
    pub const fn most(&self) -> Option<Duration> {
        self.most
    }

    /// How long so many bytes are on their way to the card.
    #[must_use]
    pub fn on_the_way(bytes: usize) -> Duration {
        Duration::from_nanos(bytes as u64 * 1000 / u64::from(BYTES))
    }

    /// How many bytes reach the card in the time that one frame may take, but never more than 4 MiB.
    #[must_use]
    pub fn bytes(&self) -> Option<usize> {
        let bytes = self.most?.as_micros() * u128::from(BYTES);
        Some(usize::try_from(bytes).map_or(AT_ONCE, |bytes| bytes.min(AT_ONCE)))
    }
}

impl Taking {
    /// Whether the rest has to wait for the next frame. Ask after each thing.
    #[must_use]
    pub fn is_over(&self) -> bool {
        self.0
            .as_ref()
            .is_some_and(|limit| limit.spent() >= limit.most)
    }

    /// Whether the rest of it is long enough for something that costs so much.
    #[must_use]
    pub fn has_room_for(&self, cost: Duration) -> bool {
        let fits = |limit: &Limit| limit.spent() + cost <= limit.most;
        self.0.as_ref().is_none_or(fits)
    }

    /// What was taken in costs so much more of this frame, after whoever took it in.
    pub fn costs(&self, later: Duration) {
        if let Some(limit) = &self.0 {
            limit.later.set(limit.later.get() + later);
        }
    }
}

impl Limit {
    fn spent(&self) -> Duration {
        self.began.elapsed() + self.later.get()
    }
}

impl Drop for Limit {
    fn drop(&mut self) {
        let spent = u64::try_from(self.spent().as_nanos()).unwrap_or(u64::MAX);
        self.used.fetch_add(spent, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: Duration = Duration::from_secs(3600);

    #[test]
    fn a_portion_ends_and_without_a_limit_it_never_does() {
        assert!(Portion::of(Some(Duration::ZERO)).begins().is_over());
        assert!(!Portion::of(Some(HOUR)).begins().is_over());
        assert!(!Portion::default().is_limited());
        let taking = Portion::default().begins();
        taking.costs(HOUR);
        assert!(!taking.is_over());
    }

    #[test]
    fn what_comes_later_counts_and_whoever_comes_after_it_has_the_rest_but_never_nothing() {
        let mut portion = Portion::of(Some(HOUR));
        let first = portion.begins();
        first.costs(HOUR / 2);
        assert!(!first.is_over());
        assert!(first.has_room_for(HOUR / 4) && !first.has_room_for(HOUR / 2));
        first.costs(HOUR / 4);
        assert!(!first.is_over());
        first.costs(HOUR / 4);
        assert!(first.is_over());
        drop(first);
        for _ in 0..2 {
            let next = portion.begins();
            next.costs(HOUR / 5);
            assert!(!next.is_over());
            next.costs(HOUR / 10);
            assert!(next.is_over());
        }
        portion.renews(Some(HOUR));
        let again = portion.begins();
        again.costs(HOUR / 2);
        assert!(!again.is_over());
    }

    #[test]
    fn the_card_gets_as_many_bytes_as_it_can_take_in_that_time() {
        let of = |micros| Portion::of(Some(Duration::from_micros(micros))).bytes();
        assert_eq!([of(0), of(250)], [Some(0), Some(400_000)]);
        assert_eq!(of(20_000), Some(4 << 20));
        assert_eq!(Portion::default().bytes(), None);
        assert_eq!(Portion::on_the_way(400_000), Duration::from_micros(250));
    }

    /// A cell with 8,000 things comes in while the camera moves, and every frame keeps its portion (#765). The work is
    /// counted, not the time: each thing costs a fixed share of an hour, and the real time that passes meanwhile is
    /// microseconds against an hour, so no machine is too slow for the test.
    #[test]
    fn a_cell_with_8000_things_comes_in_over_many_frames() {
        const THINGS: usize = 8_000;
        // A frame may take a hundredth of an hour, and each thing costs a thousandth, so ten things fit in a frame.
        let frame = HOUR / 100;
        let cost = HOUR / 1_000;
        let mut portion = Portion::of(Some(frame));
        let mut taken = 0;
        let mut frames = 0;
        while taken < THINGS {
            portion.renews(Some(frame));
            frames += 1;
            let taking = portion.begins();
            let before = taken;
            while taken < THINGS && taking.has_room_for(cost) {
                taking.costs(cost);
                taken += 1;
            }
            let in_this_frame = taken - before;
            // No frame took more than its share, and at least one thing came in, so nothing waits for ever.
            assert!(in_this_frame <= 10, "frame {frames} took {in_this_frame}");
            assert!(in_this_frame >= 1, "frame {frames} took none");
        }
        // 8,000 things at ten a frame take at least 800 frames.
        assert!(frames >= 800, "{frames} frames for {THINGS} things");
    }
}
