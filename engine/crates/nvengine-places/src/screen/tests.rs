// SPDX-License-Identifier: GPL-3.0-only

//! The look of the screen in an app without a window, from made-up records.

use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_render::RenderPlugins;
use nvengine_world::WorldPlugins;
use nvsim_core::Grants;
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{CellSpec, Plugins, id, inner_cells, schema, worldspace};

use super::*;

const IMAGE_SPACE: u32 = 0x10;
/// The modifiers of a day and of a night. The first one has a brightness of 2, the other one a tint.
const DAY: u32 = 0x20;
const NIGHT: u32 = 0x21;
/// A weather that names both and nothing for noon and midnight, and one that names nothing.
const WARM: u32 = 0x30;
const PLAIN: u32 = 0x31;
const WORLD: u32 = 0x40;
const ROOM: u32 = 0x50;
const BARE: u32 = 0x51;

fn numbers(numbers: &[f32]) -> Vec<u8> {
    numbers.iter().flat_map(|one| one.to_le_bytes()).collect()
}

/// An image space whose numbers are all different ones, as far as they are read.
fn image_space() -> RecordSpec {
    let mut all = [0.0; 38];
    // The eye and the glow.
    (all[0], all[1], all[4], all[5], all[6], all[7]) = (0.5, 7.0, 1.4, 0.9, 2.0, 0.6);
    // The colours: how strong, the middle of the contrast, the contrast, the brightness, and the tint.
    all[25..33].copy_from_slice(&[0.8, 0.25, 1.5, 0.75, 0.25, 0.5, 1.0, 0.125]);
    RecordSpec::new(b"IMGS", IMAGE_SPACE).sub(b"DNAM", &numbers(&all))
}

fn weather(local: u32, screens: [Option<u32>; 4]) -> RecordSpec {
    let mut record = RecordSpec::new(b"WTHR", local);
    for (time, screen) in (0..).zip(screens) {
        if let Some(screen) = screen {
            record = record.sub(&[time, b'I', b'A', b'D'], &screen.to_le_bytes());
        }
    }
    record
        .sub(b"NAM0", &[0; 10 * 6 * 4])
        .sub(b"FNAM", &[0; 6 * 4])
        .sub(b"DATA", &[0; 15])
}

fn simulation() -> Simulation {
    let modifier =
        |local| RecordSpec::new(b"IMAD", local).sub(b"DNAM", &[0, 0, 0, 0, 0, 0, 128, 63]);
    let modifiers = [
        modifier(DAY)
            .sub(b"\x14IAD", &numbers(&[0.0, 0.0]))
            .sub(b"TIAD", &numbers(&[0.0, 2.0])),
        modifier(NIGHT).sub(b"TNAM", &numbers(&[0.0, 0.0, 0.25, 0.5, 0.5])),
    ];
    let weathers = [
        weather(WARM, [None, Some(DAY), None, Some(NIGHT)]),
        weather(PLAIN, [None; 4]),
    ];
    let cell = |local| RecordSpec::new(b"CELL", local).sub(b"DATA", &[1]);
    let room = cell(ROOM).sub(b"XCIM", &IMAGE_SPACE.to_le_bytes());
    let land = RecordSpec::new(b"WRLD", WORLD).sub(b"INAM", &IMAGE_SPACE.to_le_bytes());
    let bare = |record| CellSpec::new(record, Vec::new());
    let group = |name, records: &[RecordSpec]| {
        let records = records.iter().cloned();
        records.fold(GroupSpec::top(name), GroupSpec::record)
    };
    let file = PluginFile::new()
        .group(group(b"IMGS", &[image_space()]))
        .group(group(b"IMAD", &modifiers))
        .group(group(b"WTHR", &weathers))
        .group(inner_cells(vec![bare(room), bare(cell(BARE))]))
        .group(worldspace(
            land,
            bare(RecordSpec::new(b"CELL", 0x48)),
            Vec::new(),
        ));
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
    let (simulation, problems) =
        Simulation::start(setup, |plugin| plugins.open(plugin)).expect("the plugin is sound");
    assert_eq!(problems, []);
    simulation
}

struct Made(App);

impl Made {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins((LoopPlugins, MirrorPlugins, WorldPlugins, RenderPlugins));
        register(&mut app);
        app.insert_resource(RunningGame::new(simulation()));
        Self(app)
    }

    /// The look in this space with these weathers.
    fn screen(&mut self, space: Space, now: &[(u32, TimeOfDay, f32)]) -> Option<ScreenState> {
        let now = now
            .iter()
            .map(|(weather, time, share)| (id(0, *weather), *time, *share));
        self.0
            .insert_resource(CameraSpace(Some(space)))
            .insert_resource(WeatherNow(now.collect()))
            .update();
        self.0.world().resource::<Place>().screen.clone()
    }
}

const OUTSIDE: fn() -> Space = || Space::World(id(0, WORLD));

#[test]
fn a_place_has_every_number_of_its_image_space() {
    let mut made = Made::new();
    let screen = made.screen(Space::Inside(id(0, ROOM)), &[]).unwrap();
    let cover = |colour: [f32; 3], share| CoverState {
        colour: colour.into(),
        share,
    };
    let expected = ScreenState {
        eye: EyeState {
            speed: 0.5,
            goal: 1.4,
            most: 0.9,
        },
        bloom: BloomState {
            radius: 7.0,
            from: 0.6,
            strength: 2.0,
        },
        saturation: 0.8,
        contrast: 1.5,
        contrast_middle: 0.25,
        brightness: 0.75,
        tint: cover([0.25, 0.5, 1.0], 0.125),
        fade: cover([0.0; 3], 0.0),
        blur: 0.0,
        double: 0.0,
        from_middle: None,
        focus: None,
    };
    assert_eq!(screen, expected);
    assert_eq!(made.screen(OUTSIDE(), &[]), Some(expected));
}

#[test]
fn a_weather_changes_it_at_its_time_of_the_day() {
    let mut made = Made::new();
    let mut seen = |now: &[(u32, TimeOfDay, f32)]| {
        let ScreenState {
            brightness, tint, ..
        } = made.screen(OUTSIDE(), now).unwrap();
        (brightness, tint.colour.to_array(), tint.share)
    };
    let own = (0.75, [0.25, 0.5, 1.0], 0.125);
    let day = (2.0, own.1, own.2);
    let night = (0.75, [0.0, 0.25, 0.5], 0.5);
    for (time, expected) in [
        (TimeOfDay::Sunrise, own),
        (TimeOfDay::Day, day),
        // It names none for these two.
        (TimeOfDay::Noon, day),
        (TimeOfDay::Night, night),
        (TimeOfDay::Midnight, night),
    ] {
        assert_eq!(seen(&[(WARM, time, 1.0)]), expected, "{time:?}");
        assert_eq!(seen(&[(PLAIN, time, 1.0)]), own, "{time:?}");
    }
    let half = |weather, time| (weather, time, 0.5);
    let (brightness, ..) = seen(&[half(WARM, TimeOfDay::Day), half(PLAIN, TimeOfDay::Day)]);
    assert!((brightness - 1.375).abs() < 1e-6, "{brightness}");
}

#[test]
fn a_place_without_an_image_space_has_no_look_and_leaves_that_of_a_program() {
    let mut made = Made::new();
    let bare = Space::Inside(id(0, BARE));
    let own = made.screen(OUTSIDE(), &[]);
    assert!(own.is_some());
    // The look of the last place goes with it.
    assert_eq!(made.screen(bare, &[]), None);
    made.0
        .world_mut()
        .resource_mut::<Place>()
        .screen
        .clone_from(&own);
    assert_eq!(made.screen(bare, &[]), own);
}
