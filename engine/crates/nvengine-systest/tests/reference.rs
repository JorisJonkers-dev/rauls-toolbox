// SPDX-License-Identifier: GPL-3.0-only

//! One placed reference goes the whole way: from the record of a generated plugin to an entity of
//! the engine, through a command, a save and a load.
//!
//! Joins `nvdata-records`, `nvsim-world`, `nvsim-game` and `nvsim-save` (the simulation) with
//! `nvengine-loop`, `nvengine-mirror`, `nvengine-world` and `nvengine-app`. Each of them is tested
//! in its own crate with made-up input for what comes before it. Only this test shows that the
//! engine's own plugin list has every part of the way, and that the entity stands where the
//! simulation says after all of them.

use std::time::Duration;

use bevy::app::App;
use bevy::ecs::entity::Entity;
use bevy::math::Vec3;
use bevy::time::TimeUpdateStrategy;
use bevy::transform::components::Transform;
use nvengine_app::EnginePlugins;
use nvengine_loop::{Frame, RunningGame};
use nvengine_mirror::MirrorIndices;
use nvengine_world::PlacedReference;
use nvsim_core::{CommandSource, Grants, Origin, Precision};
use nvsim_game::{Setup, Simulation};
use nvsim_save::SaveFile;
use nvsim_testkit::{Plugins, id, object, placed, schema};
use nvsim_world::WorldCommand;
use nvsim_world::commands::move_;

/// A frame of three ticks. It ends right at a tick, two after that of a command which was sent
/// before it, so what the command moved is at rest.
const FRAME: Duration = Duration::from_millis(50);

/// The game of a generated plugin with one object and one reference to it.
fn game() -> RunningGame {
    let at = [70.0, 140.0, 210.0];
    let records = [object(7), placed(0x10, 7, at)];
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    let (simulation, problems) = started.unwrap();
    assert_eq!(problems, []);
    RunningGame::new(simulation)
}

fn running(app: &mut App) -> &mut RunningGame {
    app.world_mut().resource_mut::<RunningGame>().into_inner()
}

/// The lab moves the reference, and a frame shows it.
fn move_to(app: &mut App, to: [f32; 3]) {
    let reference = id(0, 0x10);
    let command = WorldCommand::from(move_::Command { reference, to });
    let seq = running(app).send(CommandSource::Lab, command).unwrap();
    app.update();
    let source = CommandSource::Lab;
    let events = &app.world().resource::<Frame>().events;
    let origins: Vec<_> = events.iter().map(|event| &event.origin).collect();
    assert_eq!(origins, [&Origin::Command { source, seq }]);
}

/// The one entity of a reference and where it stands.
fn shown(app: &mut App) -> (Entity, Vec3) {
    let mut all = app
        .world_mut()
        .query::<(Entity, &PlacedReference, &Transform)>();
    let (entity, reference, place) = all.single(app.world()).unwrap();
    let (id, base) = (id(0, 0x10), id(0, 7));
    assert_eq!(*reference, PlacedReference { id, base });
    let index = app.world().resource::<MirrorIndices>();
    assert_eq!(index.entity(id), Some(entity));
    (entity, place.translation)
}

#[test]
fn a_reference_is_loaded_moved_saved_and_loaded_again() {
    let mut app = App::new();
    app.add_plugins(EnginePlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(game());
    app.update();
    let (first, place) = shown(&mut app);
    assert_eq!(place, Vec3::new(1.0, 3.0, -2.0));

    move_to(&mut app, [350.0, 0.0, 0.0]);
    let saved_at = Vec3::new(5.0, 0.0, 0.0);
    assert_eq!(shown(&mut app), (first, saved_at));

    let save = running(&mut app).save().unwrap();
    let hash = running(&mut app).world().hash(Precision::Exact);
    move_to(&mut app, [0.0, 0.0, 70.0]);
    assert_eq!(shown(&mut app), (first, Vec3::Y));
    assert_ne!(running(&mut app).world().hash(Precision::Exact), hash);

    // The bytes of the file, so that nothing but the save carries the state over.
    let bytes = save.to_bytes().unwrap();
    let save = SaveFile::read(&bytes).unwrap();
    running(&mut app).load(save).unwrap();
    assert_eq!(running(&mut app).world().hash(Precision::Exact), hash);
    app.update();
    let (second, place) = shown(&mut app);
    assert_eq!(place, saved_at);
    assert_ne!(second, first);

    // The game goes on from there.
    move_to(&mut app, [0.0, 0.0, 140.0]);
    assert_eq!(shown(&mut app), (second, Vec3::Y * 2.0));
}
