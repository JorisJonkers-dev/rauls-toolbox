// SPDX-License-Identifier: GPL-3.0-only

//! Things that name a lamp or a region, in an app without a window.

use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_loop::{Deltas, LoopPlugins};
use nvengine_mirror::MirrorPlugins;
use nvengine_render::RenderPlugins;
use nvengine_world::{CameraSpace, WorldPlugins};
use nvsim_core::{EventSeq, Grants, ProjectionDelta, Tick};
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{CellSpec, Plugins, cell, id, inner_cells, object, placed, schema};
use nvsim_weather::forms::weather::ColorKind;
use nvsim_world::rows::reference::ReferenceRow;
use nvsim_world::{Position, Size, Space, Turn};

use super::*;

const LAMP: u32 = 0x10;
const BRIGHT: u32 = 0x11;
const SUNNY: u32 = 0x20;
const REGION: u32 = 0x30;
const BARE: u32 = 0x31;
/// Things that name the lamp, the bright one, the region, the region without a weather, a box, and nothing.
const OF_A_LAMP: u32 = 0x40;
const OF_THE_BRIGHT: u32 = 0x41;
const OF_A_REGION: u32 = 0x42;
const OF_THE_BARE: u32 = 0x43;
const OF_A_BOX: u32 = 0x44;
const PLAIN: u32 = 0x45;
const ALL: [u32; 6] = [
    OF_A_LAMP,
    OF_THE_BRIGHT,
    OF_A_REGION,
    OF_THE_BARE,
    OF_A_BOX,
    PLAIN,
];
const BOX: u32 = 0x50;
const ROOM: fn() -> Space = || Space::Inside(id(0, 0x60));

/// A lamp of this colour with this fade.
fn lamp(local: u32, [red, green, blue]: [u8; 3], fade: f32) -> RecordSpec {
    let numbers = [
        (-1_i32).to_le_bytes(),
        512_u32.to_le_bytes(),
        [red, green, blue, 0],
        [0; 4],
        1.0_f32.to_le_bytes(),
        90.0_f32.to_le_bytes(),
        [0; 4],
        [0; 4],
    ];
    RecordSpec::new(b"LIGH", local)
        .sub(b"DATA", &numbers.concat())
        .sub(b"FNAM", &fade.to_le_bytes())
}

/// A weather with this light of the sun at all six times of the day, and black in all else.
fn weather(light: [u8; 3]) -> RecordSpec {
    let [red, green, blue] = light;
    let kinds = (0..10).flat_map(|kind| {
        let is_sun = kind == ColorKind::Sunlight as usize;
        let colour = if is_sun {
            [red, green, blue, 0]
        } else {
            [0; 4]
        };
        [colour; 6].concat()
    });
    RecordSpec::new(b"WTHR", SUNNY)
        .sub(b"NAM0", &kinds.collect::<Vec<u8>>())
        .sub(b"FNAM", &[0; 24])
        .sub(b"DATA", &[0; 15])
}

fn simulation() -> Simulation {
    let head = [3, 0, 0, 0, 0, 0, 0, 0];
    let chances = [SUNNY, 100, 0].map(u32::to_le_bytes).concat();
    let regions = GroupSpec::top(b"REGN")
        .record(
            RecordSpec::new(b"REGN", REGION)
                .sub(b"RDAT", &head)
                .sub(b"RDWT", &chances),
        )
        .record(RecordSpec::new(b"REGN", BARE));
    let sources = [
        Some(LAMP),
        Some(BRIGHT),
        Some(REGION),
        Some(BARE),
        Some(BOX),
        None,
    ];
    let things = ALL.into_iter().zip(sources).map(|(local, source)| {
        let thing = placed(local, BOX, [0.0; 3]);
        match source {
            Some(source) => thing.sub(b"XEMI", &source.to_le_bytes()),
            None => thing,
        }
    });
    let file = PluginFile::new()
        .group(
            GroupSpec::top(b"LIGH")
                .record(lamp(LAMP, [255, 51, 0], 0.5))
                .record(lamp(BRIGHT, [102, 51, 0], 5.0)),
        )
        .group(GroupSpec::top(b"WTHR").record(weather([255, 204, 0])))
        .group(regions)
        .group(GroupSpec::top(b"STAT").record(object(BOX)))
        .group(inner_cells(vec![CellSpec::new(
            cell(0x60, None),
            things.collect(),
        )]));
    let plugins = Plugins::from_files(&[("Base.esm", file)]);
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

/// What the next frame gets in the place of what a simulation gives.
#[derive(Resource, Default)]
// state: presentation
struct Next(Option<ProjectionDelta<ReferenceRow>>);

fn hand_in(mut next: ResMut<'_, Next>, mut rows: ResMut<'_, Deltas<ReferenceRow>>) {
    let delta = next.0.take();
    (rows.start, rows.ticks) = match delta {
        Some(delta) if delta.full => (Some(delta), Vec::new()),
        delta => (None, delta.into_iter().collect()),
    };
}

struct Made(App);

impl Made {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins((LoopPlugins, MirrorPlugins, WorldPlugins, RenderPlugins))
            .init_resource::<TheSun>();
        register(&mut app);
        app.insert_resource(RunningGame::new(simulation()))
            .insert_resource(CameraSpace(Some(ROOM())))
            .init_resource::<Next>()
            .add_systems(Update, hand_in.after(Stage::Step).before(Stage::Mirror));
        Self(app)
    }

    /// The things with a light and the numbers of it after this change, with 1 for 255.
    fn glows(&mut self, full: bool, added: &[u32], removed: &[u32]) -> Vec<(u32, Vec3)> {
        let row = ReferenceRow {
            base: id(0, BOX),
            model: Some("meshes\\made\\box.nif".into()),
            position: Position::new([0.0; 3]).unwrap(),
            turn: Turn::NONE,
            size: Size::ONE,
            space: Some(ROOM()),
            is_disabled: false,
        };
        self.0.world_mut().resource_mut::<Next>().0 = Some(ProjectionDelta {
            tick: Tick(1),
            events: EventSeq(0),
            full,
            added: added.iter().map(|one| (id(0, *one), row.clone())).collect(),
            changed: Vec::new(),
            removed: removed.iter().map(|one| id(0, *one)).collect(),
        });
        // A thing is in the scene one frame before its light is.
        self.0.update();
        self.0.update();
        let place = self.0.world().resource::<Place>();
        let all = place.glows.iter().map(|(id, glow)| {
            let number = glow.colour.powf(1.0 / 2.2);
            (id.0.local().get(), (number * 100.0).round() / 100.0)
        });
        all.collect()
    }
}

#[test]
fn a_thing_has_the_light_of_the_lamp_or_of_the_sun_over_the_region_that_it_names() {
    let mut made = Made::new();
    // The colour of the lamp times its fade, also when that is more than white, and the sun of the weather. What names something else has
    // no light of its own.
    let lamp = (OF_A_LAMP, Vec3::new(0.5, 0.1, 0.0));
    let bright = (OF_THE_BRIGHT, Vec3::new(2.0, 1.0, 0.0));
    let sun = (OF_A_REGION, Vec3::new(1.0, 0.8, 0.0));
    assert_eq!(made.glows(true, &ALL, &[]), [lamp, bright, sun]);
    assert_eq!(made.glows(false, &[], &[]), [lamp, bright, sun]);
    // What is gone has none, and what comes back has it again.
    assert_eq!(
        made.glows(false, &[], &[OF_A_REGION, OF_THE_BRIGHT]),
        [lamp]
    );
    let regions = &made.0.world().resource::<Glows>().regions;
    assert!(!regions.contains_key(&id(0, REGION)), "nobody asks for it");
    assert_eq!(made.glows(false, &[OF_A_REGION], &[]), [lamp, sun]);
    // Without a game nothing is left of it.
    made.0.world_mut().remove_resource::<RunningGame>();
    assert_eq!(made.glows(false, &[], &[OF_A_LAMP, OF_A_REGION]), []);
}
