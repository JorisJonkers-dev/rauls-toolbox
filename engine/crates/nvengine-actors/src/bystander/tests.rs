// SPDX-License-Identifier: GPL-3.0-only

//! The people of a plugin in a game that runs, in an app without a window.

use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use bevy::math::Vec3;
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_assets::AssetPlugins;
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_render::{Figures, InstanceId, RenderPlugins, Scene};
use nvengine_settings::{SettingValue, Settings};
use nvengine_world::{CELLS_AROUND, CameraSpace, PlacedReference, WorldPlugins};
use nvsim_actors::commands::join;
use nvsim_actors::{ActorCommand, CharacterId, FIRST};
use nvsim_core::{CommandSource, Grants};
use nvsim_game::{Setup, Simulation};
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
const SOMEBODY: u32 = 9;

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
        position: Position::new([0.0; 3]).unwrap(),
        around: [0; 2],
    };
    let mut turned = |to| {
        bystander.turn(to);
        bystander.around
    };
    assert_eq!(turned(64_000), [0, 64_636]);
    assert_eq!(turned(64_000), [64_636, 64_000]);
    assert_eq!(turned(64_000), [64_000; 2]);
}

fn stands(local: u32, base: u32, x: f32, y: f32) -> RecordSpec {
    placed(local, base, [x, y, ground([x, y, 0.0])])
}

/// A game in which a plugin has put two people and a stone, and the player comes to the south of one of them.
fn game() -> RunningGame {
    // Too far away to look at anybody, and turned to the east.
    let place = [2500.0, 1500.0, 0.0, 0.0, 0.0, FRAC_PI_2].map(f32::to_le_bytes);
    let guard = RecordSpec::new(b"ACHR", GUARD)
        .sub(b"NAME", &SOMEBODY.to_le_bytes())
        .sub(b"DATA", &place.concat());
    let near = vec![
        stands(SMITH, SOMEBODY, 1000.0, 1500.0),
        stands(STONE, 7, 1100.0, 1500.0),
        RecordSpec {
            // It is switched off.
            flags: 0x800,
            ..stands(GONE, SOMEBODY, 1200.0, 1500.0)
        },
        guard,
    ];
    game_with(near, vec![stands(FAR, SOMEBODY, 9000.0, 1500.0)])
}

/// A game with these references in the cell to which the player comes and in one that is far from there.
pub fn game_with(near: Vec<RecordSpec>, far: Vec<RecordSpec>) -> RunningGame {
    let others = [object(7), RecordSpec::new(b"NPC_", SOMEBODY)];
    let others = others.into_iter();
    let others = others.fold(GroupSpec::top(b"MISC"), GroupSpec::record);
    let world = world([near, Vec::new(), far]);
    let file = PluginFile::new().group(others).group(world);
    let plugins = Plugins::from_files(&[("Base.esm", file)]);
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

/// The engine as far as this crate needs it, with this game and its nearest cells.
pub fn app(game: RunningGame) -> App {
    let mut app = App::new();
    app.add_plugins((LoopPlugins, InputPlugins, MirrorPlugins, AssetPlugins))
        .add_plugins((WorldPlugins, RenderPlugins, ActorPlugins))
        .insert_resource(game);
    app.world_mut()
        .resource_mut::<Settings>()
        .set(CELLS_AROUND.name(), SettingValue::Integer(1))
        .unwrap();
    app
}

pub fn pass(app: &mut App, milliseconds: u64) {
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

#[test]
fn the_people_of_a_plugin_stand_near_the_player_and_look_at_who_comes() {
    let mut app = app(game());
    // The first tick brings the player. The camera is there in its frame, and what is near it in the next one.
    for milliseconds in [0, 17, 17] {
        pass(&mut app, milliseconds);
    }
    let space = app.world().resource::<CameraSpace>().0;
    assert_eq!(space, Some(Space::World(id(0, WORLD))));
    let [smith, guard] = [SMITH, GUARD].map(|local| InstanceId(id(0, local)));
    assert_eq!(drawn(&app), [smith, guard]);
    let state = app.world().resource::<Figures>().0[&smith].clone();
    let at = [1000.0, 1500.0, 0.0];
    assert_eq!(state.place, to_bevy([at[0], at[1], ground(at)]));
    // The player stands to the south.
    let looks = state.rotation * Vec3::NEG_Z;
    assert!(looks.distance(Vec3::Z) < 1e-3, "{looks}");

    let looks = app.world().resource::<Figures>().0[&guard].rotation * Vec3::NEG_Z;
    assert!(looks.distance(Vec3::X) < 1e-3, "{looks}");

    // The game is over, and nobody is there.
    app.world_mut().remove_resource::<RunningGame>();
    pass(&mut app, 17);
    assert_eq!(drawn(&app), []);
    let bystanders = app.world().resource::<Bystanders>();
    assert!(bystanders.near.is_empty() && bystanders.row(smith.0).is_none());
}

/// Everybody whom a query for people finds, as often as it finds them.
fn found(app: &mut App) -> Vec<FormId> {
    let mut people = app.world_mut().query::<&Person>();
    let mut found: Vec<_> = people.iter(app.world()).map(|person| person.0).collect();
    found.sort_unstable();
    found
}

/// How many things have an entity.
fn things(app: &mut App) -> usize {
    let mut things = app.world_mut().query::<&PlacedReference>();
    things.iter(app.world()).count()
}

#[test]
fn nobody_of_the_old_game_is_there_in_the_next_one_that_begins_while_its_things_still_go() {
    let [smith, guard, somebody] = [SMITH, GUARD, GONE].map(|local| id(0, local));
    let stones = (0..9_000).map(|number| stands(0x4000 + number, 7, 9000.0, 1500.0));
    let near = vec![
        stands(SMITH, SOMEBODY, 1000.0, 1500.0),
        stands(GUARD, SOMEBODY, 1200.0, 1500.0),
    ];
    let mut app = app(game_with(near, stones.collect()));
    // So many things come in parts. The player is a person too, which gets its number in play, and a thing like any other.
    let mut frames = 0;
    while (things(&mut app), found(&mut app).len()) != (9_003, 3) {
        assert!(frames < 100, "{} things", things(&mut app));
        pass(&mut app, 17);
        frames += 1;
    }
    let all = found(&mut app);
    assert_eq!((all.len(), &all[..2]), (3, &[smith, guard][..]));
    let player = all[2];

    app.world_mut().remove_resource::<RunningGame>();
    pass(&mut app, 17);
    assert_eq!((found(&mut app), drawn(&app)), (Vec::new(), Vec::new()));
    assert_eq!(app.world().resource::<Bystanders>().near.len(), 0);

    // In the next game the smith is far away, the guard stands elsewhere, and there is somebody else.
    let near = vec![
        stands(GUARD, SOMEBODY, 1400.0, 1500.0),
        stands(GONE, SOMEBODY, 1200.0, 1500.0),
    ];
    app.insert_resource(game_with(
        near,
        vec![stands(SMITH, SOMEBODY, 9000.0, 1500.0)],
    ));
    let mut frames = 0;
    while things(&mut app) != 4 {
        let waits = things(&mut app);
        pass(&mut app, 17);
        assert!(things(&mut app) < waits + 3, "the old things do not go");
        let now = found(&mut app);
        let is_new = |person: &FormId| [guard, somebody, player].contains(person);
        assert!(now.iter().all(is_new), "{now:?} in frame {frames}");
        assert!(now.windows(2).all(|two| two[0] != two[1]), "{now:?}");
        for InstanceId(person) in drawn(&app) {
            assert!(now.contains(&person));
        }
        let bystanders = &app.world().resource::<Bystanders>().near;
        assert!(bystanders.keys().all(|person| now.contains(person)));
        if let Some(state) = app.world().resource::<Figures>().0.get(&InstanceId(guard)) {
            assert_eq!(state.place.x, to_bevy([1400.0, 1500.0, 0.0]).x);
        }
        frames += 1;
    }
    assert!(frames > 2, "nothing was waiting when the next game began");
    assert_eq!(found(&mut app), [somebody, guard, player]);
}
