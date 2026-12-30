// SPDX-License-Identifier: GPL-3.0-only

//! What each pass of the graphics card took, as the recorder of Bevy has it.

use bevy::diagnostic::DiagnosticsStore;
use bevy::ecs::world::World;
use bevy::platform::time::Instant;

use crate::table::middle;

/// A pass, by its name. One that is inside another has the name of that one before its own.
#[derive(Debug, Clone, PartialEq)]
pub struct Pass {
    pub name: String,
    /// What it took in the frame in the middle, in milliseconds, all times of one frame together.
    pub took: f64,
}

impl Pass {
    /// Whether another one has its time too.
    pub fn is_inside(&self) -> bool {
        self.name.contains('/')
    }
}

/// Every pass that was drawn since then, the longest first.
pub fn since(world: &World, since: Instant) -> Vec<Pass> {
    let store = world.resource::<DiagnosticsStore>();
    let passes = store.iter().filter_map(|of_pass| {
        let path = of_pass.path().as_str();
        let name = path.strip_prefix("render/")?.strip_suffix("/elapsed_gpu")?;
        // A pass can be drawn more than once in a frame. Then all its times came at the same moment.
        let mut frames: Vec<(Instant, f64)> = Vec::new();
        for time in of_pass.measurements().filter(|time| time.time >= since) {
            match frames.last_mut() {
                Some((at, sum)) if *at == time.time => *sum += time.value,
                _ => frames.push((time.time, time.value)),
            }
        }
        // The oldest frame may have lost some of its times.
        let mut times: Vec<_> = frames.into_iter().skip(1).map(|(_, sum)| sum).collect();
        (!times.is_empty()).then(|| Pass {
            name: name.to_owned(),
            took: middle(&mut times),
        })
    });
    let mut passes: Vec<_> = passes.collect();
    passes.sort_by(|one, other| other.took.total_cmp(&one.took));
    passes
}
