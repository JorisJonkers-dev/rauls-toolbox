// SPDX-License-Identifier: GPL-3.0-only

//! The people of a plugin in a game that runs, in an app without a window.

use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use bevy::app::Last;
use bevy::ecs::query::Changed;
use bevy::ecs::system::Query;
use bevy::math::Vec3;
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_assets::AssetPlugins;
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_render::{Figures, InstanceId, RenderPlugins, Scene};
use nvengine_settings::{SettingValue, Settings};
use nvengine_world::{CELLS_AROUND, CameraSpace, WorldPlugins};
use nvsim_actors::commands::join;
use nvsim_actors::{ActorCommand, CharacterId, FIRST};
use nvsim_core::{CommandSource, Grants};
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::looks::{CreatureSpec, creature};
use nvsim_testkit::records::{WORLD, ground, world};
use nvsim_testkit::{Plugins, id, object, placed, schema};
use nvsim_world::Space;

use super::*;
use crate::ActorPlugins;

const SMITH: u32 = 0x60;
/// Somebody in the last of the three cells of the made-up world.
const FAR: u32 = 0x61;
const STONE: u32 = 0x62;
const GONE: u32 = 0x63;
const GUARD: u32 = 0x64;
const GUN: u32 = 0x65;
const SOMEBODY: u32 = 9;
const CREATURE: u32 = 0xA;

#[test]
fn who_looks_at_a_place_is_turned_to_it_clockwise_from_north() {
    let looks = |east: f32, north: f32| {
        let to = [10.0 + east, 20.0 + north, 70.0];
        looks_at([10.0, 20.0, 5.0], to)
    };
    assert_eq!(looks(0.0, 100.0), Some(0));
    assert_eq!(looks(100.0, 0.0), Some(16_384));
    assert_eq!(looks(0.0, -100.0), Some(32_768));
    assert_eq!(looks(-100.0, 0.0), Some(49_152));
    // Too far away, and at the same place.
    assert_eq!((looks(400.0, 0.0), looks(0.0, 0.0)), (None, None));
}

#[test]
fn a_turn_takes_the_shorter_way_and_its_time() {
    let mut bystander = Bystander {
        entity: Entity::PLACEHOLDER,
        notices: true,
        position: Position::new([0.0; 3]).unwrap(),
        around: [0; 2],
        feet: None,
    };
    let mut turned = |to| {
        bystander.turn(to);
        bystander.around
    };
    assert_eq!(turned(64_000), [0, 64_636]);
    assert_eq!(turned(64_000), [64_636, 64_000]);
    assert_eq!(turned(64_000), [64_000; 2]);
}

/// A game in which a plugin has put two people, a creature and a stone, and the player comes to the south of one of them.
fn game() -> RunningGame {
    game_with(Vec::new())
}

/// The same with more things near the player.
fn game_with(more: Vec<RecordSpec>) -> RunningGame {
    let stands = |local, base, x: f32, y: f32| placed(local, base, [x, y, ground([x, y, 0.0])]);
    let to_the_east = |kind, local, base: u32, x: f32| {
        let place = [x, 1500.0, 0.0, 0.0, 0.0, FRAC_PI_2].map(f32::to_le_bytes);
        let record = RecordSpec::new(kind, local).sub(b"NAME", &base.to_le_bytes());
        record.sub(b"DATA", &place.concat())
    };
    // Too far away to look at anybody.
    let guard = to_the_east(b"ACHR", GUARD, SOMEBODY, 2500.0);
    // As near as the smith.
    let gun = to_the_east(b"ACRE", GUN, CREATURE, 900.0);
    let mut near = vec![
        stands(SMITH, SOMEBODY, 1000.0, 1500.0),
        stands(STONE, 7, 1100.0, 1500.0),
        RecordSpec {
            // It is switched off.
            flags: 0x800,
            ..stands(GONE, SOMEBODY, 1200.0, 1500.0)
        },
        guard,
        gun,
    ];
    near.extend(more);
    let creature = creature(CREATURE, &CreatureSpec::default());
    let others = [object(7), RecordSpec::new(b"NPC_", SOMEBODY), creature];
    let others = others.into_iter();
    let others = others.fold(GroupSpec::top(b"MISC"), GroupSpec::record);
    let far = vec![stands(FAR, SOMEBODY, 9000.0, 1500.0)];
    let world = world([near, Vec::new(), far]);
    let file = PluginFile::new().group(others).group(world);
    let plugins = Plugins::from_files(&[("Base.esm", file)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    let (simulation, problems) = started.unwrap();
    assert!(problems.is_empty(), "{problems:?}");
    let mut game = RunningGame::new(simulation);
    let join = join::Command {
        player: FIRST,
        character: CharacterId(1),
        base: id(0, SOMEBODY),
        space: Space::World(id(0, WORLD)),
        at: [1000.0, 1300.0, ground([1000.0, 1300.0, 0.0])],
        around: 0,
    };
    let sent = game.send(CommandSource::Lab, ActorCommand::from(join));
    assert_eq!(sent, Ok(1));
    game
}

fn pass(app: &mut App, milliseconds: u64) {
    let wall = Duration::from_millis(milliseconds);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(wall));
    app.update();
}

/// Everybody who is drawn.
fn drawn(app: &App) -> Vec<InstanceId> {
    let scene = app.world().resource::<Scene>().frame().figures.keys();
    let drawn: Vec<_> = scene.collect();
    let figures = &app.world().resource::<Figures>().0;
    assert!(figures.keys().eq(&drawn));
    drawn
}

/// How many people were told where they stand in the last frame.
#[derive(Resource, Default)]
// state: presentation
struct Told(usize);

#[test]
fn whoever_stands_still_is_told_only_once_where_that_is() {
    let row = |number: u16| {
        [
            100.0 + 200.0 * f32::from(number % 19),
            2500.0 + 200.0 * f32::from(number / 19),
        ]
    };
    let stands = |number: u16| {
        let [x, y] = row(number);
        placed(
            0x100 + u32::from(number),
            SOMEBODY,
            [x, y, ground([x, y, 0.0])],
        )
    };
    let mut app = App::new();
    app.add_plugins((LoopPlugins, InputPlugins, MirrorPlugins, AssetPlugins))
        .add_plugins((WorldPlugins, RenderPlugins, ActorPlugins))
        .insert_resource(game_with((0..114).map(stands).collect()))
        .init_resource::<Told>()
        .add_systems(
            Last,
            |told: Query<'_, '_, &PlayedBy, Changed<Transform>>, mut number: ResMut<'_, Told>| {
                number.0 = told.iter().filter(|player| player.0.is_none()).count();
            },
        );
    let mut told = Vec::new();
    for milliseconds in [0, 17, 17, 17, 5, 17, 17, 5] {
        pass(&mut app, milliseconds);
        told.push(app.world().resource::<Told>().0);
    }
    // The three of the plugin and its creature are there too.
    assert_eq!(told, [0, 0, 118, 0, 0, 0, 0, 0]);
}

#[test]
fn the_people_of_a_plugin_stand_near_the_player_and_look_at_who_comes_and_a_creature_does_not() {
    let mut app = App::new();
    app.add_plugins((LoopPlugins, InputPlugins, MirrorPlugins, AssetPlugins))
        .add_plugins((WorldPlugins, RenderPlugins, ActorPlugins))
        .insert_resource(game());
    app.world_mut()
        .resource_mut::<Settings>()
        .set(CELLS_AROUND.name(), SettingValue::Integer(1))
        .unwrap();
    // The first tick brings the player. The camera is there in its frame, and what is near it in the next one.
    for milliseconds in [0, 17, 17] {
        pass(&mut app, milliseconds);
    }
    let space = app.world().resource::<CameraSpace>().0;
    assert_eq!(space, Some(Space::World(id(0, WORLD))));
    let [smith, guard, gun] = [SMITH, GUARD, GUN].map(|local| InstanceId(id(0, local)));
    assert_eq!(drawn(&app), [smith, guard, gun]);
    let state = app.world().resource::<Figures>().0[&smith].clone();
    let at = [1000.0, 1500.0, 0.0];
    assert_eq!(state.place, to_bevy([at[0], at[1], ground(at)]));
    // The player stands to the south.
    let looks = state.rotation * Vec3::NEG_Z;
    assert!(looks.distance(Vec3::Z) < 1e-3, "{looks}");

    for still in [guard, gun] {
        let looks = app.world().resource::<Figures>().0[&still].rotation * Vec3::NEG_Z;
        assert!(looks.distance(Vec3::X) < 1e-3, "{still:?} {looks}");
    }

    // The game is over, and nobody is there.
    app.world_mut().remove_resource::<RunningGame>();
    pass(&mut app, 17);
    assert_eq!(drawn(&app), []);
    let bystanders = app.world().resource::<Bystanders>();
    assert!(bystanders.near.is_empty() && bystanders.row(smith.0).is_none());
}
