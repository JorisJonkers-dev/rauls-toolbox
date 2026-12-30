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
    /// The diagnostic: in how many frames the bindings were turned. Never merged.
    pub frame: u64,
    /// The diagnostic: every binding made anew, and what is different from the last time. Never merged.
    pub diary: Vec<Anew>,
}

/// One binding made anew, for the diary of the diagnostic. This is never merged.
#[derive(Debug)]
pub struct Anew {
    /// The frame of the render app in which it was made.
    pub frame: u64,
    /// The pass whose binding it is.
    pub pass: String,
    /// For a list of one view or for the draws of the pass, and why it was made anew.
    pub kind: String,
    /// What is different from the last time, with the old and the new value.
    pub diffs: Vec<String>,
}

impl Anew {
    /// One line of the diary.
    pub fn show(&self) -> String {
        let different = if self.diffs.is_empty() {
            "no value changed".to_string()
        } else {
            self.diffs.join("; ")
        };
        format!(
            "{} {} (frame {}): {different}",
            self.pass, self.kind, self.frame
        )
    }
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
/// The name says what it is, for the diary of the diagnostic, which is never merged.
#[derive(Debug, Clone, Copy, PartialEq)]
struct By {
    name: &'static str,
    value: Value,
}

/// The value of one thing by which bindings differ.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Value {
    Buffer(Option<BufferId>),
    Count(usize),
}

impl By {
    /// How the diary shows this: its name and its value.
    fn show(&self) -> String {
        match self.value {
            Value::Buffer(id) => format!("{}={:?}", self.name, id),
            Value::Count(number) => format!("{}={number}", self.name),
        }
    }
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
    /// Takes back what the card had, and looks for what it gets in this frame. Gives what is
    /// different from the last time when it is made anew, formatted for the diary.
    fn turn(&mut self, had: Option<T>, wanted: &mut Vec<By>) -> Vec<String> {
        self.is_there = true;
        self.kept[self.now] = had;
        let fits = |&at: &usize| self.kept[at].is_some() && self.by[at] == *wanted;
        let known = [0, 1].into_iter().find(fits);
        // The generation of the frame before: what the last time was.
        let last = self.now;
        self.now = known.unwrap_or(1 - self.now);
        self.is_new = false;
        if known.is_none() {
            let different = differences(&self.by[last], wanted);
            swap(&mut self.by[self.now], wanted);
            self.make();
            return different;
        }
        Vec::new()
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
    bound.frame += 1;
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
                let different = turns.turn(had, &mut wanted);
                if turns.is_new {
                    self.diary.push(Anew {
                        frame: self.frame,
                        pass: pass_name(list.phase),
                        kind: format!("list {:?}", list.view),
                        diffs: different,
                    });
                }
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
                let different = turns.turn(had, &mut wanted);
                if turns.is_new {
                    self.diary.push(Anew {
                        frame: self.frame,
                        pass: pass_name(*phase),
                        kind: "draws".to_string(),
                        diffs: different,
                    });
                }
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
                .filter_map(|(list, turns)| (list.phase == *phase).then_some((list, turns)))
                .collect();
            if lists.iter().any(|(_, list)| list.is_new) {
                let was_new = draws.is_new;
                draws.make();
                if !was_new {
                    self.diary.push(Anew {
                        frame: self.frame,
                        pass: pass_name(*phase),
                        kind: "draws, together with a new list".to_string(),
                        diffs: Vec::new(),
                    });
                }
            } else if draws.is_new {
                for (key, list) in lists {
                    let was_new = list.is_new;
                    list.make();
                    if !was_new {
                        self.diary.push(Anew {
                            frame: self.frame,
                            pass: pass_name(key.phase),
                            kind: format!("list {:?}, together with new draws", key.view),
                            diffs: Vec::new(),
                        });
                    }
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
            id("eyes", self.eyes.uniforms.buffer()),
            id("last_eyes", self.last_eyes.uniforms.buffer()),
            id("boxes", self.boxes.buffer()),
            id("ranges", self.ranges.buffer().buffer()),
            id(
                "current_input",
                self.instances.current_input_buffer.buffer().buffer(),
            ),
            id(
                "previous_input",
                self.instances.previous_input_buffer.buffer(),
            ),
            id(
                "uniform_allocation_metadata",
                self.lists.uniform_allocation_metadata.buffer(),
            ),
            id(
                "bin_unpacking_metadata",
                self.lists.bin_unpacking_metadata.buffer(),
            ),
            id(
                "data",
                instances.and_then(|instances| instances.data_buffer.buffer()),
            ),
        ]);
        if let Some(draws) = self.draws.get(&list.phase) {
            by.extend([
                id("draws_indexed_metadata", draws.indexed.metadata_buffer()),
                id(
                    "draws_non_indexed_metadata",
                    draws.non_indexed.metadata_buffer(),
                ),
            ]);
        }
        match items {
            Some(PreprocessWorkItemBuffers::Direct(items)) => {
                by.extend([id("items", items.buffer()), count("items_len", items.len())]);
            }
            Some(PreprocessWorkItemBuffers::Indirect {
                indexed,
                non_indexed,
                ..
            }) => by.extend([
                id("indexed_items", indexed.buffer()),
                count("indexed_items_len", indexed.len()),
                id("non_indexed_items", non_indexed.buffer()),
                count("non_indexed_items_len", non_indexed.len()),
            ]),
            None => {}
        }
        if let Some(jobs) = jobs {
            for (name, jobs) in [
                ("indexed_jobs", &jobs.indexed_unpacking_jobs),
                ("non_indexed_jobs", &jobs.non_indexed_unpacking_jobs),
            ] {
                by.push(count(name, jobs.len()));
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
            id("jobs", self.jobs.buffer()),
            id(
                "current_input",
                self.instances.current_input_buffer.buffer().buffer(),
            ),
            id("indexed_data", indexed.data_buffer()),
            id("indexed_metadata", indexed.metadata_buffer()),
            id("indexed_batch_sets", indexed.batch_sets_buffer()),
            count("indexed_batch_count", indexed.batch_count()),
            id("non_indexed_data", other.data_buffer()),
            id("non_indexed_metadata", other.metadata_buffer()),
            id("non_indexed_batch_sets", other.batch_sets_buffer()),
            count("non_indexed_batch_count", other.batch_count()),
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

/// A buffer as one thing a binding depends on, named for the diary.
fn id(name: &'static str, buffer: Option<&Buffer>) -> By {
    By {
        name,
        value: Value::Buffer(buffer.map(Buffer::id)),
    }
}

/// A count as one thing a binding depends on, named for the diary.
fn count(name: &'static str, number: usize) -> By {
    By {
        name,
        value: Value::Count(number),
    }
}

/// What is different between the row of the last time and the new one, formatted for the diary.
fn differences(old: &[By], new: &[By]) -> Vec<String> {
    let most = old.len().max(new.len());
    (0..most)
        .filter_map(|at| {
            let before = old.get(at);
            let after = new.get(at);
            (before != after).then(|| {
                let show = |by: Option<&By>| by.map_or_else(|| "-".to_string(), By::show);
                format!("{at} {} -> {}", show(before), show(after))
            })
        })
        .collect()
}

/// The name of a pass, for the diary of the diagnostic.
fn pass_name(phase: TypeId) -> String {
    use bevy::core_pipeline::core_3d::{AlphaMask3d, Opaque3d, Transparent3d};
    use bevy::core_pipeline::prepass::{AlphaMask3dPrepass, Opaque3dPrepass};
    use bevy::pbr::{Shadow, Transmissive3d};
    let known = [
        ("Opaque3d", TypeId::of::<Opaque3d>()),
        ("AlphaMask3d", TypeId::of::<AlphaMask3d>()),
        ("Transparent3d", TypeId::of::<Transparent3d>()),
        ("Opaque3dPrepass", TypeId::of::<Opaque3dPrepass>()),
        ("AlphaMask3dPrepass", TypeId::of::<AlphaMask3dPrepass>()),
        ("Shadow", TypeId::of::<Shadow>()),
        ("Transmissive3d", TypeId::of::<Transmissive3d>()),
    ];
    known
        .iter()
        .find(|(_, id)| *id == phase)
        .map_or_else(|| format!("{phase:?}"), |(name, _)| (*name).to_string())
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
        mesh_instance_count: instances,
        bin_count,
    } = job;
    let number = |name: &'static str, number: u32| count(name, number as usize);
    [
        id("job_things", Some(things)),
        id("job_bins", Some(bins)),
        id("job_fan", Some(fan)),
        id("job_numbers", Some(numbers)),
        number("job_unpacks_offset", unpacks.uniform_offset()),
        number("job_allocates_offset", allocates.uniform_offset()),
        number("job_instances", *instances),
        number("job_bins_count", *bin_count),
    ]
}

#[cfg(test)]
#[path = "kept/tests.rs"]
mod tests;
