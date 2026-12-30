// SPDX-License-Identifier: GPL-3.0-only

//! Things with particles in an app without a window. Their files are made here, and their rows are handed in where the
//! simulation would give them.

#[allow(dead_code, reason = "only some of the effects are needed here")]
#[path = "../../../nvengine-particles/tests/effects/mod.rs"]
mod effects;

use bevy::math::{Quat, Vec3};
use bevy::time::TimeUpdateStrategy;
use nvdata_nif::model::Transform;
use nvdata_nif::particles::{Object, Particles};
use nvdata_testkit::TempDir;
use nvdata_testkit::modfolder::ModFolder;
use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers};
use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_render::RenderPlugins;
use nvengine_world::{CameraSpace, WorldPlugins};
use nvsim_core::{EventSeq, Grants, ProjectionDelta, Tick};
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{Plugins, id, schema};
use nvsim_world::{Position, Size, Space, Turn};

use super::*;

const FIRE: &str = "meshes\\made\\camp fire.nif";
const LAMP: &str = "meshes\\made\\lamp.nif";
const BOX: &str = "meshes\\made\\box.nif";

/// What the next frame gets in the place of what a simulation gives.
#[derive(Resource, Default)]
// state: presentation
struct Next(Vec<ProjectionDelta<ReferenceRow>>, Option<f32>);

fn hand_in(
    mut next: ResMut<'_, Next>,
    mut rows: ResMut<'_, Deltas<ReferenceRow>>,
    mut frame: ResMut<'_, nvengine_loop::Frame>,
) {
    let ticks = std::mem::take(&mut next.0);
    let is_first = ticks.first().is_some_and(|delta| delta.full);
    (rows.start, rows.ticks) = if is_first {
        (ticks.into_iter().next(), Vec::new())
    } else {
        (None, ticks)
    };
    if let Some(fraction) = next.1 {
        frame.fraction = fraction;
    }
}

fn node(number: Option<u32>, up: f32) -> Object {
    Object {
        name: "Place".to_owned(),
        parent: Some(0),
        transform: Transform {
            // What was east is north there.
            rotation: [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            translation: [70.0, 0.0, up],
            scale: 2.0,
        },
        addon: number,
        in_model: true,
        ..Object::default()
    }
}

/// A plugin with one addon node, of which there are at most 100 particles.
fn simulation() -> Simulation {
    let records = [RecordSpec::new(b"ADDN", 1)
        .sub(b"MODL", b"made\\steam.nif\0")
        .sub(b"DATA", &12_i32.to_le_bytes())
        .sub(b"DNAM", &[100, 0, 0, 0])];
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new(),
        systems: Vec::new(),
    };
    let (simulation, problems) = Simulation::start(setup, |plugin| plugins.open(plugin)).unwrap();
    assert_eq!(problems, []);
    simulation
}

struct Made {
    app: App,
    _dir: TempDir,
}

impl Made {
    fn new() -> Self {
        let dir = TempDir::new("emitters");
        let bytes = |particles: Particles| particles.to_file().unwrap().write().unwrap();
        let mut lamp = effects::file(&[]);
        lamp.objects.extend([
            node(Some(12), 70.0),
            node(Some(12), 140.0),
            node(Some(5), 0.0),
        ]);
        let folder = ModFolder::new(dir.path().join("Mod"))
            .file(FIRE, &bytes(effects::camp_fire()))
            .file(LAMP, &bytes(lamp))
            .file(BOX, &bytes(effects::file(&[])));
        let source = AssetSource::mount(&Layers {
            folders: vec![("Mod".to_owned(), folder.write())],
            ..Layers::default()
        });
        let mut app = App::new();
        app.add_plugins((
            LoopPlugins,
            MirrorPlugins,
            AssetPlugins,
            WorldPlugins,
            RenderPlugins,
        ));
        crate::time::register(&mut app);
        register(&mut app);
        app.insert_resource(GameFiles(Arc::new(source)))
            .insert_resource(RunningGame::new(simulation()))
            .insert_resource(CameraSpace(Some(Space::Inside(id(0, 9)))))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
            .init_resource::<Next>()
            .add_systems(Update, hand_in.after(Stage::Step).before(Stage::Mirror));
        Self { app, _dir: dir }
    }

    /// Hands in a tick, and gives the emitters when every file is there.
    fn tick(&mut self, delta: ProjectionDelta<ReferenceRow>) -> Vec<(u32, u16, EmitterState)> {
        self.app.world_mut().resource_mut::<Next>().0.push(delta);
        self.settle()
    }

    fn settle(&mut self) -> Vec<(u32, u16, EmitterState)> {
        // A thing is in the scene one frame before its emitters are.
        for _ in 0..3 {
            self.app.update();
        }
        for _ in 0..100_000 {
            if self.app.world().resource::<Emitters>().is_settled() {
                break;
            }
            std::thread::yield_now();
            self.app.update();
        }
        assert!(self.app.world().resource::<Emitters>().is_settled());
        let place = self.app.world().resource::<Place>();
        let all = place.emitters.iter();
        all.map(|(id, state)| (id.form.local().get(), id.number, state.clone()))
            .collect()
    }
}

/// A thing in the room of the camera, so many metres to the east.
fn thing(model: Option<&str>, metres: f32) -> ReferenceRow {
    ReferenceRow {
        base: id(0, 7),
        model: model.map(Into::into),
        position: Position::new([metres * 70.0, 0.0, 0.0]).unwrap(),
        turn: Turn::NONE,
        size: Size::ONE,
        space: Some(Space::Inside(id(0, 9))),
        is_disabled: model.is_none(),
    }
}

type Rows<'a> = &'a [(u32, ReferenceRow)];

fn delta(
    full: bool,
    added: Rows<'_>,
    changed: Rows<'_>,
    removed: &[u32],
) -> ProjectionDelta<ReferenceRow> {
    let rows = |rows: Rows<'_>| {
        let rows = rows.iter().map(|(local, row)| (id(0, *local), row.clone()));
        rows.collect()
    };
    ProjectionDelta {
        tick: Tick(1),
        events: EventSeq(0),
        full,
        added: rows(added),
        changed: rows(changed),
        removed: removed.iter().map(|local| id(0, *local)).collect(),
    }
}

#[test]
fn a_fire_gives_particles_where_it_stands_and_a_box_gives_none() {
    let mut made = Made::new();
    let rows = [
        (1, thing(Some(FIRE), 2.0)),
        (2, thing(Some(BOX), 0.0)),
        (3, thing(None, 0.0)),
        (4, thing(Some("meshes\\made\\missing.nif"), 0.0)),
    ];
    let there = made.tick(delta(true, &rows, &[], &[]));
    let expected = EmitterState {
        model: FIRE.into(),
        place: Vec3::X * 2.0,
        rotation: Quat::IDENTITY,
        size: 1.0,
        seed: there[0].2.seed,
        born: Duration::ZERO,
        limit: None,
        share: 1.0,
    };
    assert_eq!(there, [(1, 0, expected)]);
    // Another one like it burns differently.
    let two = made.tick(delta(false, &[(5, thing(Some(FIRE), 3.0))], &[], &[]));
    assert_eq!(two.len(), 2);
    assert_ne!(two[0].2.seed, two[1].2.seed);
    // Switched off, and gone.
    let left = made.tick(delta(false, &[], &[(1, thing(None, 2.0))], &[]));
    assert_eq!(left.len(), 1);
    assert_eq!(made.tick(delta(false, &[], &[], &[5])), []);
}

#[test]
fn a_fire_that_moves_is_between_its_last_two_places() {
    let mut made = Made::new();
    made.tick(delta(true, &[(1, thing(Some(FIRE), 0.0))], &[], &[]));
    made.app.world_mut().resource_mut::<Next>().1 = Some(0.25);
    let moved = made.tick(delta(false, &[], &[(1, thing(Some(FIRE), 4.0))], &[]));
    assert_eq!(moved[0].2.place, Vec3::X);
    // At rest after the next tick.
    let nothing = delta(false, &[], &[], &[]);
    assert_eq!(made.tick(nothing)[0].2.place, Vec3::X * 4.0);
}

#[test]
fn what_is_switched_on_in_play_begins_then_and_everything_else_was_there() {
    let mut made = Made::new();
    let rows = [(1, thing(Some(FIRE), 0.0)), (2, thing(None, 0.0))];
    made.tick(delta(true, &rows, &[], &[]));
    // The world goes on for a while.
    let strategy = TimeUpdateStrategy::ManualDuration(Duration::from_millis(100));
    made.app.insert_resource(strategy);
    for _ in 0..20 {
        made.app.update();
    }
    made.app
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    made.app.update();
    let now = made.app.world().resource::<Place>().time;
    assert!((1.0..3.0).contains(&now.as_secs_f32()), "{now:?}");
    let new = [(3, thing(Some(FIRE), 0.0))];
    let there = made.tick(delta(false, &new, &[(2, thing(Some(FIRE), 0.0))], &[]));
    let born: Vec<_> = there
        .iter()
        .map(|(local, _, state)| (*local, state.born))
        .collect();
    assert_eq!(born, [(1, Duration::ZERO), (2, now), (3, now)]);
    // The camera goes away and comes back.
    made.app
        .insert_resource(CameraSpace(Some(Space::Inside(id(0, 8)))));
    assert_eq!(made.settle(), []);
    made.app
        .insert_resource(CameraSpace(Some(Space::Inside(id(0, 9)))));
    assert_eq!(made.settle(), there);
}

#[test]
fn a_model_fastens_an_addon_node_by_its_number_and_all_share_one_limit() {
    let mut made = Made::new();
    let there = made.tick(delta(true, &[(1, thing(Some(LAMP), 10.0))], &[], &[]));
    // The third node has a number that no record has.
    let numbers: Vec<_> = there.iter().map(|(_, number, _)| *number).collect();
    assert_eq!(numbers, [1, 2]);
    let first = &there[0].2;
    assert_eq!(&*first.model, "meshes\\made\\steam.nif");
    assert!(
        first.place.abs_diff_eq(Vec3::new(11.0, 1.0, 0.0), 1e-5),
        "{first:?}"
    );
    assert_eq!((first.size, first.limit), (2.0, Some(50)));
    // East becomes north, which is away from the viewer.
    assert!((first.rotation * Vec3::X).abs_diff_eq(Vec3::NEG_Z, 1e-5));
    let two = made.tick(delta(false, &[(2, thing(Some(LAMP), 0.0))], &[], &[]));
    let limits: Vec<_> = two.iter().map(|(.., state)| state.limit).collect();
    assert_eq!(limits, [Some(25); 4]);
    let one = made.tick(delta(false, &[], &[], &[2]));
    assert_eq!(one[0].2.limit, Some(50));
}
