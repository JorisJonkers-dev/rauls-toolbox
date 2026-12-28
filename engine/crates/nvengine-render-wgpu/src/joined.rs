// SPDX-License-Identifier: GPL-3.0-only

//! The card gets the draws of what is mixed ready in one go.
//!
//! The card itself works out how many of each thing are seen, and writes the numbers of its own draws. Bevy starts that work once for
//! every draw of a list, and does it before the depth and again before the picture. Between two of them the card finishes the first
//! one, which takes 2 µs. What is mixed with what is behind it is drawn in its order, so nearly each of its things is a draw of its
//! own, and a place outside has 300 to 500 of them. Then the card spent more time on getting ready than on drawing. What bends the
//! light, as water does, is never drawn together, and a town at a river has more than a hundred sheets of water.
//!
//! The parts of a list lie one behind the other, and no part needs another one. So this makes one part of them.

use std::any::TypeId;
use std::ops::Range;

use bevy::app::App;
use bevy::core_pipeline::core_3d::Transparent3d;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Res, ResMut};
use bevy::pbr::Transmissive3d;
use bevy::render::batching::gpu_preprocessing::{
    BuildIndirectParametersMetadata, IndirectParametersBuildJobs,
    MeshClassBuildIndirectParametersMetadata as Part,
};
use bevy::render::render_phase::{
    PhaseItem, PhaseItemExtraIndex, SortedPhaseItem, SortedRenderPhase, ViewSortedRenderPhases,
};
use bevy::render::renderer::RenderQueue;
use bevy::render::{Render, RenderApp, RenderSystems};

/// Lets the card get what is mixed ready in one go.
pub fn add(app: &mut App) {
    if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
        // Bevy has written its own parts by then, and the card reads them later.
        let joins = (join::<Transparent3d>, join::<Transmissive3d>)
            .chain()
            .in_set(RenderSystems::PrepareBindGroups)
            .run_if(resource_exists::<BuildIndirectParametersMetadata>)
            .run_if(resource_exists::<IndirectParametersBuildJobs>);
        drawing.add_systems(Render, joins);
    }
}

/// Makes one part of all parts of a list.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn join<P: SortedPhaseItem>(
    lists: Res<'_, ViewSortedRenderPhases<P>>,
    written: Res<'_, IndirectParametersBuildJobs>,
    mut parts: ResMut<'_, BuildIndirectParametersMetadata>,
    queue: Res<'_, RenderQueue>,
) {
    let Some(written) = written.buffer() else {
        return;
    };
    for (view, parts) in parts.iter_mut() {
        let parts = parts.get_mut(&TypeId::of::<P>());
        let (Some(list), Some(parts)) = (lists.get(view), parts) else {
            continue;
        };
        for (indexed, parts) in [(true, &mut parts.indexed), (false, &mut parts.non_indexed)] {
            let ranges = calls(list).filter(|item| item.indexed() == indexed);
            let ranges = ranges.filter_map(|item| match PhaseItem::extra_index(item) {
                PhaseItemExtraIndex::IndirectParametersIndex { range, .. } => Some(range),
                _ => None,
            });
            if let Some((all, one)) = whole(ranges, parts) {
                let range = [all.start.to_le_bytes(), all.end.to_le_bytes()];
                queue.write_buffer(written, one.uniform_offset.into(), range.as_flattened());
                *parts = vec![one];
            }
        }
    }
}

/// The things of a list that stand for a call. Such a call can be for several things that follow each other, and what the others
/// say of themselves is from an earlier frame.
pub fn calls<P: SortedPhaseItem>(list: &SortedRenderPhase<P>) -> impl Iterator<Item = &P> {
    let mut at = 0;
    std::iter::from_fn(move || {
        loop {
            let (_, item) = list.items.get_index(at)?;
            let things = PhaseItem::batch_range(item).len();
            at += things.max(1);
            if things > 0 {
                return Some(item);
            }
        }
    })
}

/// The range of all parts and the one part for it. Nothing when there is nothing to join, or when the ranges are not those of the
/// parts one behind the other.
fn whole(ranges: impl Iterator<Item = Range<u32>>, parts: &[Part]) -> Option<(Range<u32>, Part)> {
    let [first, _, ..] = parts else {
        return None;
    };
    let mut all: Option<Range<u32>> = None;
    let mut count = 0;
    for range in ranges {
        let part = parts.get(count)?;
        let start = all.as_ref().map_or(range.start, |all| all.start);
        let follows = all.is_none_or(|all| all.end == range.start);
        if !follows || part.batch_count != range.end.checked_sub(range.start)? {
            return None;
        }
        all = Some(start..range.end);
        count += 1;
    }
    let all = all.filter(|_| count == parts.len())?;
    let one = Part {
        uniform_offset: first.uniform_offset,
        batch_count: all.end - all.start,
    };
    Some((all, one))
}

#[cfg(test)]
mod tests {
    use std::iter;

    use super::*;

    fn parts(counts: &[u32]) -> Vec<Part> {
        let offsets = (0..).map(|number| 1024 + 256 * number);
        let parts = offsets.zip(counts).map(|(uniform_offset, count)| Part {
            uniform_offset,
            batch_count: *count,
        });
        parts.collect()
    }

    #[test]
    fn parts_one_behind_the_other_are_one() {
        let ranges = [70..71, 71..75, 75..76];
        let (all, one) = whole(ranges.into_iter(), &parts(&[1, 4, 1])).unwrap();
        assert_eq!(all, 70..76);
        assert_eq!((one.uniform_offset, one.batch_count), (1024, 6));
    }

    #[test]
    fn a_single_part_stays_as_it_is() {
        assert!(whole(iter::once(3..4), &parts(&[1])).is_none());
        assert!(whole(iter::empty(), &parts(&[])).is_none());
    }

    #[test]
    fn what_does_not_belong_together_stays_as_it_is() {
        let two = parts(&[1, 1]);
        // A gap, the other way round, and too few, too many and other ranges than there are parts.
        for ranges in [
            vec![[0, 1], [2, 3]],
            vec![[1, 2], [0, 1]],
            vec![[0, 1]],
            vec![[0, 1], [1, 2], [2, 3]],
            vec![[0, 1], [1, 3]],
        ] {
            let all = ranges.iter().map(|[start, end]| *start..*end);
            assert!(whole(all, &two).is_none(), "{ranges:?}");
        }
    }
}
