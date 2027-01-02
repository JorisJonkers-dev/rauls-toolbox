// SPDX-License-Identifier: GPL-3.0-only

//! The order of the screen: the one place that names where every pass that writes the picture joins the frame.
//!
//! Two passes that both call `post_process_write` flip the two picture textures of the camera between them. Without
//! an order Bevy chooses which one runs first, and the frames break, so every pass of this crate sits in the slot of
//! its place here, and [`add`] chains the slots in the order of [`ORDER`]. Bevy's own passes keep the order Bevy
//! gives them; the folders order themselves against those as they did before. A test reads the order back from the
//! built schedule and fails when a folder joins at another place.

use bevy::app::App;
use bevy::core_pipeline::schedule::Core3d;
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use bevy::render::RenderApp;

/// The places where a pass of this crate can join the frame, in their order. A folder puts the systems that write
/// the picture in the slot of its place with `.in_set(Slot::…)`.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Slot {
    /// The world drawn smaller and scaled up to the window, before every pass that writes the picture.
    Scale,
    /// The rays of the air, before the glow and before the blur of motion.
    Air,
    /// The flares of the lens, after the glow.
    Flares,
    /// The colours of the place, after the flares and before the tone curve.
    ImageSpace,
    /// The tones of a film of the eye, after the tone curve.
    Film,
    /// Grain, fringes and corners of the lens, after the film and before what smooths edges.
    Lens,
    /// The last step against bands of the eye, after what smooths edges.
    Dither,
}

/// One of Bevy's own passes that writes the picture. Bevy orders them itself; this crate only names them here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bevy {
    /// The blur of motion, which Bevy puts before the glow.
    MotionBlur,
    /// The glow.
    Bloom,
    /// The tone curve.
    Tonemapping,
    /// The smoothing of edges after the picture is made fit for a screen. Bevy leaves the two smoothers unordered
    /// against each other, for never both are on one camera.
    Fxaa,
    /// The other smoother of edges, an alternative to the one above.
    Smaa,
    /// The sharpening, which Bevy puts after both smoothers.
    Cas,
}

/// A place in the order of [`ORDER`]: a slot that the passes of this crate join, or one of Bevy's own passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Place {
    /// Every pass of this crate that joins at this place sits in the slot.
    Slot(Slot),
    /// One of Bevy's own passes.
    Bevy(Bevy),
}

/// The whole order of the passes that write the picture, from the world to the window. Each row names the pass and
/// the place it joins at; a row with two places names two passes that are alternatives and never both on one camera,
/// so nothing is asked of their order against each other. The test of this module reads the built schedule and asks
/// of every row that it comes after the row before it.
pub const ORDER: &[(&str, &[Place])] = &[
    (
        "the world scaled up to the window",
        &[Place::Slot(Slot::Scale)],
    ),
    ("rays of the air", &[Place::Slot(Slot::Air)]),
    ("blur of motion", &[Place::Bevy(Bevy::MotionBlur)]),
    ("bloom", &[Place::Bevy(Bevy::Bloom)]),
    ("flares", &[Place::Slot(Slot::Flares)]),
    ("colours of the place", &[Place::Slot(Slot::ImageSpace)]),
    ("tone curve", &[Place::Bevy(Bevy::Tonemapping)]),
    ("film", &[Place::Slot(Slot::Film)]),
    ("grain, fringes, corners", &[Place::Slot(Slot::Lens)]),
    (
        "edges smoothed",
        &[Place::Bevy(Bevy::Fxaa), Place::Bevy(Bevy::Smaa)],
    ),
    ("sharpening", &[Place::Bevy(Bevy::Cas)]),
    ("dither", &[Place::Slot(Slot::Dither)]),
];

/// Chains the slots in the order of [`ORDER`], so that no two passes that write the picture are left unordered.
pub fn add(app: &mut App) {
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render.configure_sets(
        Core3d,
        (
            Slot::Scale,
            Slot::Air,
            Slot::Flares,
            Slot::ImageSpace,
            Slot::Film,
            Slot::Lens,
            Slot::Dither,
        )
            .chain(),
    );
}

#[cfg(test)]
mod tests {
    use std::any::TypeId;
    use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

    use bevy::app::{App, SubApp, TaskPoolPlugin};
    use bevy::asset::AssetApp;
    use bevy::core_pipeline::core_3d::Core3dPlugin;
    use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
    use bevy::ecs::component::ComponentId;
    use bevy::ecs::schedule::graph::Direction;
    use bevy::ecs::schedule::{NodeId, ScheduleGraph, Schedules, SystemSet};
    use bevy::ecs::system::{IntoSystem, System};
    use bevy::render::RenderApp;
    use nvengine_app::EnginePlugins;
    use nvengine_assets::AssetPlugins;

    use super::{Bevy, ORDER, Place, Slot};

    /// Builds the schedule of the frame as the app builds it, without a graphics card: the render sub-app is there,
    /// and the pipelines of Bevy are only made when the schedule runs, not when it is built. The tone curve and the
    /// final copy to the window are added here because no folder adds them; the backend does, and this test stands
    /// in for the backend.
    fn built() -> App {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), EnginePlugins, AssetPlugins));
        // The shaders are assets too; the backend initializes them, and this test stands in for the backend.
        app.init_asset::<bevy::shader::Shader>();
        app.insert_sub_app(RenderApp, SubApp::new());
        app.add_plugins(Core3dPlugin);
        crate::register(&mut app);
        super::add(&mut app);
        app
    }

    /// The systems that Bevy's own plugins bring into the frame, read from a small app without the folders of this
    /// crate. The functions themselves are not named outside their crates, so they cannot be listed here one by
    /// one; no pass of this crate is among them, for no plugin of Bevy adds it. The plugins are the ones the
    /// folders add: the glow and the exposure of the eye, the blur of motion of the lens, and the smoothers and
    /// the sharpening of the sharp.
    fn bevy_systems() -> HashSet<TypeId> {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), EnginePlugins, AssetPlugins));
        app.init_asset::<bevy::shader::Shader>();
        app.insert_sub_app(RenderApp, SubApp::new());
        app.add_plugins(Core3dPlugin);
        app.add_plugins((
            bevy::post_process::bloom::BloomPlugin,
            bevy::post_process::auto_exposure::AutoExposurePlugin,
            bevy::post_process::motion_blur::MotionBlurPlugin,
            bevy::anti_alias::fxaa::FxaaPlugin,
            bevy::anti_alias::smaa::SmaaPlugin,
            bevy::anti_alias::contrast_adaptive_sharpening::CasPlugin,
        ));
        let render = app.get_sub_app_mut(RenderApp).expect("the render sub-app");
        let world = render.world_mut();
        let mut schedules = world.remove_resource::<Schedules>().expect("the schedules");
        let schedule = schedules.remove(Core3d).expect("the schedule of the frame");
        schedule
            .graph()
            .systems
            .iter()
            .map(|(_, system, _)| system.system_type())
            .collect()
    }

    /// The type of a system, which is the type of the function itself.
    fn of_system<F, Marker>(f: F) -> TypeId
    where
        F: IntoSystem<(), (), Marker>,
        F::System: System,
    {
        IntoSystem::into_system(f).system_type()
    }

    /// The type of the system that draws one of Bevy's own passes, which is the type of the function itself.
    fn type_of(pass: Bevy) -> TypeId {
        match pass {
            Bevy::MotionBlur => of_system(bevy::post_process::motion_blur::motion_blur),
            Bevy::Bloom => of_system(bevy::post_process::bloom::bloom),
            Bevy::Tonemapping => of_system(bevy::core_pipeline::tonemapping::tonemapping),
            Bevy::Fxaa => of_system(bevy::anti_alias::fxaa::fxaa),
            Bevy::Smaa => of_system(bevy::anti_alias::smaa::smaa),
            Bevy::Cas => of_system(bevy::anti_alias::contrast_adaptive_sharpening::cas),
        }
    }

    /// The systems of the schedule by the type of the function that draws them. The names of systems are not
    /// compiled in, so the type is what names them here.
    fn systems_by_type(graph: &ScheduleGraph) -> HashMap<TypeId, NodeId> {
        let mut by_type = HashMap::new();
        for (key, system, _) in graph.systems.iter() {
            by_type.insert(system.system_type(), NodeId::System(key));
        }
        by_type
    }

    /// The systems that sit directly in a slot, from the hierarchy of the graph.
    fn members(graph: &ScheduleGraph, slot: Slot) -> Vec<NodeId> {
        let Some(key) = graph.system_sets.get_key(slot.intern()) else {
            return Vec::new();
        };
        let set = NodeId::Set(key);
        graph
            .hierarchy()
            .graph()
            .neighbors(set)
            .filter(|node| matches!(node, NodeId::System(_)))
            .collect()
    }

    /// The sets that a node sits in, directly and through sets within sets, from the hierarchy of the graph.
    fn ancestors(graph: &ScheduleGraph, node: NodeId) -> HashSet<NodeId> {
        let mut seen = HashSet::new();
        let mut stack = vec![node];
        while let Some(node) = stack.pop() {
            for parent in graph
                .hierarchy()
                .graph()
                .neighbors_directed(node, Direction::Incoming)
            {
                if seen.insert(parent) {
                    stack.push(parent);
                }
            }
        }
        seen
    }

    /// Whether `before` runs before `after` in the built schedule: a path of dependencies from `before` or from a
    /// set that holds it to `after` or to a set that holds it. A set orders what it holds against what the sets
    /// around it are ordered against, so the sets at the two ends count as the systems themselves; a path of no
    /// steps does not, for two passes in one set are not ordered by it.
    fn runs_before(graph: &ScheduleGraph, before: NodeId, after: NodeId) -> bool {
        let dependency = graph.dependency().graph();
        let starts: Vec<NodeId> = std::iter::once(before)
            .chain(ancestors(graph, before))
            .collect();
        let ends: HashSet<NodeId> = std::iter::once(after)
            .chain(ancestors(graph, after))
            .collect();
        let mut seen: HashSet<NodeId> = starts.iter().copied().collect();
        let mut queue: VecDeque<(NodeId, usize)> =
            starts.into_iter().map(|node| (node, 0)).collect();
        while let Some((node, steps)) = queue.pop_front() {
            if steps > 0 && ends.contains(&node) {
                return true;
            }
            for next in dependency.neighbors(node) {
                if seen.insert(next) {
                    queue.push_back((next, steps + 1));
                }
            }
        }
        false
    }

    /// Every pass of [`ORDER`] comes after the one before it in the built schedule, forced by an edge and not left
    /// to the choice of Bevy. The schedule is also built, for Bevy reports a circle when the graph is built and the
    /// rows above cannot see one, and every system of the post-process sits in a slot or comes from a plugin of
    /// Bevy itself.
    #[test]
    fn every_pass_joins_at_its_named_place() {
        let mut app = built();
        let render = app.get_sub_app_mut(RenderApp).expect("the render sub-app");
        let world = render.world_mut();
        // The schedules are taken out of the world for a moment, because initializing the systems and
        // building the graph need the world itself.
        let mut schedules = world.remove_resource::<Schedules>().expect("the schedules");
        let mut schedule = schedules.remove(Core3d).expect("the schedule of the frame");
        schedule.graph_mut().initialize(world);
        {
            let graph = schedule.graph();
            let by_type = systems_by_type(graph);
            // The systems of each row: the members of a slot, or the one system of Bevy's own pass.
            let rows: Vec<Vec<NodeId>> = ORDER
                .iter()
                .map(|(name, places)| {
                    let mut nodes = Vec::new();
                    for place in *places {
                        match place {
                            Place::Slot(slot) => nodes.extend(members(graph, *slot)),
                            Place::Bevy(pass) => {
                                let Some(node) = by_type.get(&type_of(*pass)) else {
                                    panic!("no system draws `{name}`");
                                };
                                nodes.push(*node);
                            }
                        }
                    }
                    assert!(
                        !nodes.is_empty(),
                        "no pass joins at `{name}`; a folder joined at another place than {ORDER:?}"
                    );
                    nodes
                })
                .collect();
            for (index, pair) in ORDER.windows(2).enumerate() {
                let (before, after) = (&rows[index], &rows[index + 1]);
                for &one in before {
                    for &other in after {
                        assert!(
                            runs_before(graph, one, other),
                            "a pass of `{}` does not come before a pass of `{}` in the built schedule; \
                             one of them joined at another place than {ORDER:?}",
                            pair[0].0,
                            pair[1].0,
                        );
                    }
                }
            }
            // Every system that joins the post-process of the frame sits in a slot of ORDER or is one of the
            // systems that Bevy's own plugins bring. A pass of this crate that joined no slot would run in an
            // order that Bevy chooses, and the rows above would not see it.
            let post = NodeId::Set(
                graph
                    .system_sets
                    .get_key(Core3dSystems::PostProcess.intern())
                    .expect("the post-process set"),
            );
            let bevy = bevy_systems();
            let slotted: HashSet<NodeId> = ORDER
                .iter()
                .flat_map(|(_, places)| places.iter())
                .filter_map(|place| match place {
                    Place::Slot(slot) => Some(*slot),
                    Place::Bevy(_) => None,
                })
                .flat_map(|slot| members(graph, slot))
                .collect();
            for (key, system, _) in graph.systems.iter() {
                let node = NodeId::System(key);
                if !ancestors(graph, node).contains(&post) {
                    continue;
                }
                assert!(
                    slotted.contains(&node) || bevy.contains(&system.system_type()),
                    "a system joins the post-process of the frame without a place in {ORDER:?}"
                );
            }
        }
        // The schedule must build: Bevy reports a circle when the graph is built, and a path exists
        // in a circle too, so the rows above cannot see one.
        let result = schedule
            .graph_mut()
            .build_schedule(world, &BTreeSet::<ComponentId>::new());
        assert!(
            result.is_ok(),
            "the schedule of the frame cannot be built: {:?}",
            result.err()
        );
        schedules.insert(schedule);
        world.insert_resource(schedules);
    }
}
