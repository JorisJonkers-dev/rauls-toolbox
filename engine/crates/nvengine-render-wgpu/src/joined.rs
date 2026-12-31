// SPDX-License-Identifier: GPL-3.0-only

//! What is mixed with what is behind it is put together for the card: in its order, and in few calls.
//!
//! The card itself works out which things are seen, and writes the numbers of its own draws. For that it gets a list of the things,
//! each with the draw that it belongs to. A call is for all draws that follow each other and have the same shader, and whose data lie
//! together. Bevy makes these lists too, but in a way that is meant for things that hide each other:
//!
//! - Things with one mesh that follow each other are copies in one draw there. The card looks at many at once, and whichever is done
//!   first gets the first place. Of two bushes of one kind, one before the other, now the near one was drawn first and now the far one,
//!   and some of their pixels changed from frame to frame. Here each thing is a draw of its own, and the card goes through the draws of
//!   a call in their order.
//! - Water that bends what is behind it is a call for each sheet there, because Bevy can draw that list in several steps. The engine draws
//!   it in one. Each cell of a game has its own sheet, and a flooded street has more than two hundred.
//! - The card gets the draws ready call by call there, and finishes each call before it begins the next one, which takes 2 µs. A place
//!   outside has hundreds of them, so that took longer than all drawing. No call needs another one, so here it is one piece of work
//!   for a list.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::ops::Range;

use bevy::app::{App, SubApp};
use bevy::core_pipeline::core_3d::Transparent3d;
use bevy::ecs::query::Has;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleCleanupPolicy};
use bevy::ecs::system::{Query, ResMut, StaticSystemParam};
use bevy::pbr::{
    MeshInputUniform, MeshPipeline, MeshUniform, ScreenSpaceTransmission, Transmissive3d,
};
use bevy::render::batching::gpu_preprocessing::{
    BatchedInstanceBuffers, PhaseBatchedInstanceBuffers, PhaseIndirectParametersBuffers,
    PreprocessWorkItem, UntypedPhaseBatchedInstanceBuffers, batch_and_prepare_sorted_render_phase,
    get_or_create_work_item_buffer, init_work_item_buffers,
};
use bevy::render::batching::{GetBatchData, GetFullBatchData};
use bevy::render::occlusion_culling::OcclusionCulling;
use bevy::render::render_phase::{
    CachedRenderPipelinePhaseItem, PhaseItem, PhaseItemExtraIndex, SortedPhaseItem,
    SortedRenderPhase, ViewSortedRenderPhases,
};
use bevy::render::view::{ExtractedView, NoIndirectDrawing};
use bevy::render::{Render, RenderApp, RenderSystems};

/// Puts this in the place of what Bevy does. Its own plugins must have added their systems before.
pub fn add(app: &mut App) {
    if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
        replace::<Transparent3d>(drawing);
        replace::<Transmissive3d>(drawing);
    }
}

fn replace<P: CachedRenderPipelinePhaseItem + SortedPhaseItem>(drawing: &mut SubApp) {
    let removed = drawing
        .world_mut()
        .schedule_scope(Render, |world, schedule| {
            schedule.remove_systems_in_set(
                batch_and_prepare_sorted_render_phase::<P, MeshPipeline>,
                world,
                ScheduleCleanupPolicy::RemoveSystemsOnlyAllowBreakages,
            )
        });
    // Where the processor writes the places of all things, another system of Bevy puts them together, in their order.
    if removed.is_ok_and(|removed| removed > 0) {
        let puts = put_together::<P>
            .run_if(resource_exists::<BatchedInstanceBuffers<MeshUniform, MeshInputUniform>>)
            .in_set(RenderSystems::PrepareResourcesBatchPhases)
            .ambiguous_with(RenderSystems::PrepareResourcesBatchPhases);
        drawing.add_systems(Render, puts);
    }
}

/// What a camera says of how its lists are drawn.
type View = (
    &'static ExtractedView,
    Has<NoIndirectDrawing>,
    Has<OcclusionCulling>,
    Option<&'static ScreenSpaceTransmission>,
);

/// Gives the card the things of every list, and each call its draws.
fn put_together<P: CachedRenderPipelinePhaseItem + SortedPhaseItem>(
    views: Query<'_, '_, View>,
    mut lists: ResMut<'_, ViewSortedRenderPhases<P>>,
    mut copies: ResMut<'_, PhaseBatchedInstanceBuffers<P, MeshUniform>>,
    mut draws: ResMut<'_, PhaseIndirectParametersBuffers<P>>,
    meshes: StaticSystemParam<'_, '_, <MeshPipeline as GetBatchData>::Param>,
) {
    let UntypedPhaseBatchedInstanceBuffers {
        data_buffer: places,
        work_item_buffers: work,
        late_indexed_indirect_parameters_buffer: late,
        late_non_indexed_indirect_parameters_buffer: late_without_indices,
    } = &mut copies.buffers;
    let draws = &mut draws.buffers;
    for (view, is_direct, hides, transmission) in &views {
        let view = view.retained_view_entity;
        let Some(list) = lists.get_mut(&view) else {
            continue;
        };
        let work = get_or_create_work_item_buffer::<P>(work, view, is_direct, hides);
        init_work_item_buffers(work, late, late_without_indices);
        // A call may not go over the end of a step.
        let is_one_step = P::AUTOMATIC_BATCHING || transmission.is_none_or(|how| how.steps < 2);
        // The draws of this list: those with indices and those without.
        let mut all: [Option<Range<u32>>; 2] = [None, None];
        // The first thing of the call, and what all of it have in common.
        let mut call = None;
        for at in 0..list.items.len() {
            let thing = &list.items[at];
            let has_indices = thing.indexed();
            let Some((number, known)) =
                MeshPipeline::get_index_and_compare_data(&meshes, thing.main_entity())
            else {
                // It is no mesh, and whoever put it there has said how it is drawn.
                call = None;
                continue;
            };
            let how = (thing.cached_pipeline(), thing.draw_function());
            // Without draws that the card writes, a call has one mesh.
            let kind = known
                .filter(|_| is_one_step)
                .map(|(set, mesh)| (how, set, is_direct.then_some(mesh)));

            #[expect(
                clippy::cast_possible_truncation,
                reason = "nothing has so many things"
            )]
            let place = places.add() as u32;
            let draw = (!is_direct).then(|| draws.allocate(has_indices, 1));
            if let Some(draw) = draw {
                MeshPipeline::write_batch_indirect_parameters_metadata(
                    has_indices,
                    place,
                    None,
                    draws,
                    draw,
                );
                let all = all[usize::from(has_indices)].get_or_insert(draw..draw);
                all.end = draw + 1;
            }
            work.push(
                has_indices,
                PreprocessWorkItem {
                    input_index: number.into(),
                    output_or_indirect_parameters_index: draw.unwrap_or(place),
                },
            );

            if let Some((first, of_call)) = &call
                && kind.is_some()
                && kind == *of_call
            {
                goes_on(&mut list.items[*first], place, draw);
            } else {
                begins(&mut list.items[at], place, draw);
                call = Some((at, kind));
            }
        }
        for (has_indices, all) in [false, true].into_iter().zip(all) {
            if let Some(all) = all {
                draws.add_batch_set(has_indices, &view, all);
            }
        }
    }
}

/// Makes a thing the first one of a call.
fn begins(thing: &mut impl PhaseItem, place: u32, draw: Option<u32>) {
    let (places, draws) = thing.batch_range_and_extra_index_mut();
    *places = place..place + 1;
    *draws = draw.map_or(PhaseItemExtraIndex::None, |draw| {
        PhaseItemExtraIndex::IndirectParametersIndex {
            range: draw..draw + 1,
            batch_set_index: None,
        }
    });
}

/// Adds one more to the call of its first thing. Whoever draws the list passes over it.
fn goes_on(first: &mut impl PhaseItem, place: u32, draw: Option<u32>) {
    let (places, draws) = first.batch_range_and_extra_index_mut();
    places.end = place + 1;
    if let (PhaseItemExtraIndex::IndirectParametersIndex { range, .. }, Some(draw)) = (draws, draw)
    {
        range.end = draw + 1;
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
