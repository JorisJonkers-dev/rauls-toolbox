// SPDX-License-Identifier: GPL-3.0-only

//! The bindings with which the card finds out what is seen stay as they are for as long as what they bind does.
//!
//! The card looks for what is in the picture and in each shadow by itself. For that it needs two or three bindings for every kind of
//! things in every list, some two hundred at a place outside. Bevy makes all of them anew for every picture, which took half a
//! millisecond. But they only say in which buffers something lies and how much of it there is.
//!
//! So Bevy makes only those that are others than before. Its system knows nothing of that: it does not get to see the lists whose
//! bindings are still good. Bevy has most of the buffers twice and changes between the two with every frame, so the bindings of two
//! frames are kept.

use std::any::TypeId;
use std::mem::{swap, take};

use bevy::app::App;
use bevy::core_pipeline::mip_generation::experimental::depth::ViewDepthPyramid;
use bevy::core_pipeline::prepass::PreviousViewUniforms;
use bevy::ecs::error::Result;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleCleanupPolicy};
use bevy::ecs::system::{Query, Res, ResMut, SystemParam, SystemState};
use bevy::ecs::world::World;
use bevy::pbr::{
    BinUnpackingBindGroups, BuildIndirectParametersBindGroups, MeshCullingDataBuffer,
    MeshInputUniform, MeshUniform, PhaseBuildIndirectParametersBindGroups,
    PhasePreprocessBindGroups, PreprocessBindGroups, UniformAllocationBindGroups,
    ViewPhaseBinUnpackingBindGroups, ViewPhaseUniformAllocationBindGroups,
    prepare_preprocess_bind_groups, prepare_preprocess_pipelines,
};
use bevy::platform::collections::HashMap;
use bevy::render::batching::gpu_preprocessing::{
    BatchedInstanceBuffers, IndirectParametersBuffers, IndirectParametersBuildJobs,
    PreprocessWorkItemBuffers, SceneUnpackingBuffers, SceneUnpackingBuffersKey, SceneUnpackingJob,
    UntypedPhaseIndirectParametersBuffers, ViewPhaseSceneUnpackingBuffers,
};
use bevy::render::render_resource::{Buffer, BufferId};
use bevy::render::view::{ExtractedView, RenderVisibilityRanges, RetainedViewEntity, ViewUniforms};
use bevy::render::{Render, RenderApp, RenderSystems};

/// All bindings that are kept.
#[derive(Resource, Default)]
// state: presentation
pub struct Bound {
    lists: HashMap<SceneUnpackingBuffersKey, Turns<OfList>>,
    /// One for the draws of each kind of list.
    draws: HashMap<TypeId, Turns<PhaseBuildIndirectParametersBindGroups>>,
    /// How many of all these were made.
    pub made: u64,
}

/// The bindings for the things of one kind in one list.
struct OfList {
    looks: Option<PhasePreprocessBindGroups>,
    things: Option<ViewPhaseBinUnpackingBindGroups>,
    rooms: Option<ViewPhaseUniformAllocationBindGroups>,
}

/// The bindings of two frames, and what each of them binds. Those that the card has now are not here.
struct Turns<T> {
    by: [Vec<By>; 2],
    kept: [Option<T>; 2],
    now: usize,
    is_new: bool,
    is_there: bool,
}

/// Something by which bindings differ. A buffer has the same size for as long as it is there.
#[derive(Debug, Clone, Copy, PartialEq)]
enum By {
    Buffer(Option<BufferId>),
    Count(usize),
}

impl<T> Default for Turns<T> {
    fn default() -> Self {
        Self {
            by: Default::default(),
            kept: [None, None],
            now: 0,
            is_new: true,
            is_there: false,
        }
    }
}

impl<T> Turns<T> {
    /// Takes back what the card had, and looks for what it gets in this frame.
    fn turn(&mut self, had: Option<T>, wanted: &mut Vec<By>) {
        self.is_there = true;
        self.kept[self.now] = had;
        let fits = |&at: &usize| self.kept[at].is_some() && self.by[at] == *wanted;
        let known = [0, 1].into_iter().find(fits);
        self.now = known.unwrap_or(1 - self.now);
        self.is_new = false;
        if known.is_none() {
            swap(&mut self.by[self.now], wanted);
            self.make();
        }
    }

    /// Lets Bevy make it.
    fn make(&mut self) {
        self.is_new = true;
        self.kept[self.now] = None;
    }
}

type Instances = BatchedInstanceBuffers<MeshUniform, MeshInputUniform>;

/// What Bevy makes the bindings from. A test fails when a new version of Bevy takes something else.
#[derive(SystemParam)]
struct Sources<'w, 's> {
    instances: ResMut<'w, Instances>,
    draws: ResMut<'w, IndirectParametersBuffers>,
    lists: ResMut<'w, SceneUnpackingBuffers>,
    jobs: Res<'w, IndirectParametersBuildJobs>,
    boxes: Res<'w, MeshCullingDataBuffer>,
    ranges: Res<'w, RenderVisibilityRanges>,
    eyes: Res<'w, ViewUniforms>,
    last_eyes: Res<'w, PreviousViewUniforms>,
    pyramids: Query<'w, 's, (), With<ViewDepthPyramid>>,
}

/// Where the bindings are that the card gets.
#[derive(SystemParam)]
struct Used<'w, 's> {
    views: Query<
        'w,
        's,
        (
            &'static ExtractedView,
            Option<&'static mut PreprocessBindGroups>,
        ),
    >,
    things: ResMut<'w, BinUnpackingBindGroups>,
    rooms: ResMut<'w, UniformAllocationBindGroups>,
    draws: Option<ResMut<'w, BuildIndirectParametersBindGroups>>,
}

type All = (
    ResMut<'static, Bound>,
    Sources<'static, 'static>,
    Used<'static, 'static>,
);

/// What Bevy does not see while it makes the bindings that are new.
#[derive(Default)]
struct Hidden {
    items: Vec<(TypeId, RetainedViewEntity, PreprocessWorkItemBuffers)>,
    lists: Vec<(SceneUnpackingBuffersKey, ViewPhaseSceneUnpackingBuffers)>,
    draws: Vec<(TypeId, UntypedPhaseIndirectParametersBuffers)>,
}

/// Lets Bevy make only the bindings that are others. Its own plugins must have added their systems before.
pub fn add(app: &mut App) {
    let Some(drawing) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    let world = drawing.world_mut();
    let removed = world.schedule_scope(Render, |world, schedule| {
        schedule.remove_systems_in_set(
            prepare_preprocess_bind_groups,
            world,
            ScheduleCleanupPolicy::RemoveSystemsOnlyAllowBreakages,
        )
    });
    // Without a card that can do this, Bevy has no such system.
    if removed.is_ok_and(|removed| removed > 0) {
        let binds = bind
            .run_if(resource_exists::<Instances>)
            .in_set(RenderSystems::PrepareBindGroups)
            .after(prepare_preprocess_pipelines);
        drawing.init_resource::<Bound>().add_systems(Render, binds);
    }
}

/// Gives the card its bindings for this frame. It has the world for itself, because nobody else may see it while things are hidden.
fn bind(world: &mut World, all: &mut SystemState<All>) -> Result {
    let (mut bound, mut sources, mut used) = all.get_mut(world)?;
    bound.turn(&sources, &mut used);
    let new = bound.to_make();
    bound.made += new;
    if new == 0 {
        bound.give(&sources, &mut used);
        return Ok(());
    }
    let hidden = sources.hide(&bound);
    let made = world.run_system_cached(prepare_preprocess_bind_groups);
    let (mut bound, mut sources, mut used) = all.get_mut(world)?;
    sources.show(hidden);
    bound.give(&sources, &mut used);
    Ok(made?)
}

impl Bound {
    /// Takes back all that the card had, and looks which of it is good for this frame.
    fn turn(&mut self, sources: &Sources<'_, '_>, used: &mut Used<'_, '_>) {
        if !sources.pyramids.is_empty() {
            // They add more bindings than are listed here. Nothing in the engine has one.
            self.lists.clear();
            self.draws.clear();
        }
        let mut wanted = Vec::new();
        for (view, mut had) in &mut used.views {
            let view = view.retained_view_entity;
            for phase in sources.instances.phase_instance_buffers.keys() {
                let list = SceneUnpackingBuffersKey {
                    phase: *phase,
                    view,
                };
                wanted.clear();
                if !sources.list(list, &mut wanted) {
                    continue;
                }
                let turns = self.lists.entry(list).or_default();
                let had = had.as_mut().map(|had| OfList {
                    looks: had.remove(phase),
                    things: used.things.remove(&list),
                    rooms: used.rooms.remove(&list),
                });
                if had.is_none() {
                    // It is a new view.
                    *turns = Turns::default();
                }
                turns.turn(had, &mut wanted);
            }
            if let Some(had) = &mut had {
                had.clear();
            }
        }
        self.lists.retain(|_, turns| take(&mut turns.is_there));
        used.things.clear();
        used.rooms.clear();

        for phase in sources.draws.keys() {
            if self.lists.keys().any(|list| list.phase == *phase) {
                wanted.clear();
                sources.draws(*phase, &mut wanted);
                let had = used.draws.as_mut().and_then(|had| had.remove(phase));
                let turns = self.draws.entry(*phase).or_default();
                turns.turn(had, &mut wanted);
            }
        }
        self.draws.retain(|_, turns| take(&mut turns.is_there));
        if let Some(had) = &mut used.draws {
            had.clear();
        }
        self.together();
    }

    /// Bevy makes the bindings for the draws of a kind only together with some for a list, and the other way round.
    fn together(&mut self) {
        for (phase, draws) in &mut self.draws {
            let lists = self.lists.iter_mut();
            let lists: Vec<_> = lists
                .filter_map(|(list, turns)| (list.phase == *phase).then_some(turns))
                .collect();
            if lists.iter().any(|list| list.is_new) {
                draws.make();
            } else if draws.is_new {
                for list in lists {
                    list.make();
                }
            }
        }
    }

    /// How many of them Bevy has to make.
    fn to_make(&self) -> u64 {
        let lists = self.lists.values().filter(|turns| turns.is_new);
        let draws = self.draws.values().filter(|turns| turns.is_new);
        (lists.count() + draws.count()) as u64
    }

    /// Gives the card what was kept, beside what Bevy made.
    fn give(&mut self, sources: &Sources<'_, '_>, used: &mut Used<'_, '_>) {
        for (view, looks) in &mut used.views {
            let Some(mut looks) = looks else {
                continue;
            };
            let view = view.retained_view_entity;
            for phase in sources.instances.phase_instance_buffers.keys() {
                let list = SceneUnpackingBuffersKey {
                    phase: *phase,
                    view,
                };
                let turns = self.lists.get_mut(&list);
                if let Some(kept) = turns.and_then(|turns| turns.kept[turns.now].take()) {
                    looks.extend(kept.looks.map(|looks| (*phase, looks)));
                    used.things.extend(kept.things.map(|things| (list, things)));
                    used.rooms.extend(kept.rooms.map(|rooms| (list, rooms)));
                }
            }
        }
        if let Some(used) = &mut used.draws {
            for (phase, turns) in &mut self.draws {
                let kept = turns.kept[turns.now].take();
                used.extend(kept.map(|kept| (*phase, kept)));
            }
        }
    }
}

impl Sources<'_, '_> {
    /// Everything that is bound for this list. Gives whether there is such a list.
    fn list(&self, list: SceneUnpackingBuffersKey, by: &mut Vec<By>) -> bool {
        let instances = self.instances.phase_instance_buffers.get(&list.phase);
        let items = instances.and_then(|instances| instances.work_item_buffers.get(&list.view));
        let jobs = self.lists.view_phase_buffers.get(&list);
        by.extend([
            id(self.eyes.uniforms.buffer()),
            id(self.last_eyes.uniforms.buffer()),
            id(self.boxes.buffer()),
            id(self.ranges.buffer().buffer()),
            id(self.instances.current_input_buffer.buffer().buffer()),
            id(self.instances.previous_input_buffer.buffer()),
            id(self.lists.uniform_allocation_metadata.buffer()),
            id(self.lists.bin_unpacking_metadata.buffer()),
            id(instances.and_then(|instances| instances.data_buffer.buffer())),
        ]);
        if let Some(draws) = self.draws.get(&list.phase) {
            by.extend([
                id(draws.indexed.metadata_buffer()),
                id(draws.non_indexed.metadata_buffer()),
            ]);
        }
        match items {
            Some(PreprocessWorkItemBuffers::Direct(items)) => {
                by.extend([id(items.buffer()), By::Count(items.len())]);
            }
            Some(PreprocessWorkItemBuffers::Indirect {
                indexed,
                non_indexed,
                ..
            }) => by.extend([
                id(indexed.buffer()),
                By::Count(indexed.len()),
                id(non_indexed.buffer()),
                By::Count(non_indexed.len()),
            ]),
            None => {}
        }
        if let Some(jobs) = jobs {
            for jobs in [
                &jobs.indexed_unpacking_jobs,
                &jobs.non_indexed_unpacking_jobs,
            ] {
                by.push(By::Count(jobs.len()));
                by.extend(jobs.iter().flat_map(job));
            }
        }
        items.is_some() || jobs.is_some()
    }

    /// Everything that is bound for the draws of this kind.
    fn draws(&self, phase: TypeId, by: &mut Vec<By>) {
        let Some(draws) = self.draws.get(&phase) else {
            return;
        };
        let (indexed, other) = (&draws.indexed, &draws.non_indexed);
        by.extend([
            id(self.jobs.buffer()),
            id(self.instances.current_input_buffer.buffer().buffer()),
            id(indexed.data_buffer()),
            id(indexed.metadata_buffer()),
            id(indexed.batch_sets_buffer()),
            By::Count(indexed.batch_count()),
            id(other.data_buffer()),
            id(other.metadata_buffer()),
            id(other.batch_sets_buffer()),
            By::Count(other.batch_count()),
        ]);
    }

    /// Takes everything away for which there are bindings.
    fn hide(&mut self, bound: &Bound) -> Hidden {
        let is_new = |list| bound.lists.get(&list).is_some_and(|turns| turns.is_new);
        let mut hidden = Hidden::default();
        for (phase, instances) in &mut self.instances.phase_instance_buffers {
            let phase = *phase;
            let items = &mut instances.work_item_buffers;
            let items = items
                .extract_if(|view, _| !is_new(SceneUnpackingBuffersKey { phase, view: *view }));
            hidden
                .items
                .extend(items.map(|(view, items)| (phase, view, items)));
        }
        let lists = &mut self.lists.view_phase_buffers;
        hidden
            .lists
            .extend(lists.extract_if(|list, _| !is_new(*list)));
        let draws = &bound.draws;
        let is_kept = |phase: &TypeId| draws.get(phase).is_some_and(|turns| !turns.is_new);
        let draws = self.draws.extract_if(|phase, _| is_kept(phase));
        hidden.draws.extend(draws);
        hidden
    }

    /// Puts it back.
    fn show(&mut self, hidden: Hidden) {
        for (phase, view, items) in hidden.items {
            if let Some(instances) = self.instances.phase_instance_buffers.get_mut(&phase) {
                instances.work_item_buffers.insert(view, items);
            }
        }
        self.lists.view_phase_buffers.extend(hidden.lists);
        self.draws.extend(hidden.draws);
    }
}

fn id(buffer: Option<&Buffer>) -> By {
    By::Buffer(buffer.map(Buffer::id))
}

/// What is bound for the things that are drawn together in one list.
fn job(job: &SceneUnpackingJob) -> [By; 8] {
    let SceneUnpackingJob {
        render_binned_mesh_instance_buffer: things,
        bin_metadata_buffer: bins,
        fan_buffer: fan,
        bin_index_to_bin_metadata_index_buffer: numbers,
        bin_unpacking_metadata_index: unpacks,
        uniform_allocation_metadata_index: allocates,
        mesh_instance_count: count,
        bin_count,
    } = job;
    let number = |number: u32| By::Count(number as usize);
    [
        id(Some(things)),
        id(Some(bins)),
        id(Some(fan)),
        id(Some(numbers)),
        number(unpacks.uniform_offset()),
        number(allocates.uniform_offset()),
        number(*count),
        number(*bin_count),
    ]
}

#[cfg(test)]
#[path = "kept/tests.rs"]
mod tests;
