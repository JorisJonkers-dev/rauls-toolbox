// SPDX-License-Identifier: GPL-3.0-only

//! A made-up world goes the whole way: from a model and a texture in an archive and the plugin that
//! places them to the numbers of what was drawn.
//!
//! Joins `nvdata-nif`, `nvdata-vfs`, `nvsim-world` and `nvsim-game` with every plugin group of the
//! engine and with Bevy's renderer. No test of one of them can show that something is seen, and
//! where.
//!
//! Drivers round differently, so nothing here compares one pixel with a number: a thing is known by
//! its colour, and its edges have room for a pixel or two.
//!
//! It is four tests, each with steps on one app of its own: one for what is in the world and where,
//! one for the people, one for the light and the surfaces, and one for the pictures drawn before the scene.
//! A step finds the world as the one before it in the same test left it, and takes back what it set.
//!
//! A machine without a graphics driver has nothing to draw with. This program then has another test,
//! whose name says that everything is left out.

#[path = "picture/before.rs"]
mod before;
#[path = "picture/clouds.rs"]
mod clouds;
#[path = "picture/dome.rs"]
mod dome;
#[path = "picture/falls.rs"]
mod falls;
#[path = "picture/flow.rs"]
mod flow;
#[path = "picture/foot.rs"]
mod foot;
#[path = "picture/ground.rs"]
mod ground;
#[path = "picture/kept.rs"]
mod kept;
#[path = "picture/light.rs"]
mod light;
#[path = "../examples/first_picture/lit.rs"]
mod lit;
#[path = "picture/many.rs"]
mod many;
#[path = "picture/mixed.rs"]
mod mixed;
#[path = "../examples/first_picture/moon.rs"]
mod moon;
#[path = "picture/pages.rs"]
mod pages;
#[path = "picture/people.rs"]
mod people;
#[path = "picture/shapes.rs"]
mod shapes;
#[path = "picture/shot.rs"]
mod shot;
#[path = "picture/sky.rs"]
mod sky;
#[path = "picture/surfaces.rs"]
mod surfaces;
#[path = "picture/turned.rs"]
mod turned;
#[path = "picture/under_clouds.rs"]
mod under_clouds;
#[path = "../examples/first_picture/world.rs"]
mod world;

use std::process::ExitCode;
use std::time::Duration;

use bevy::app::App;
use bevy::image::Image;
use bevy::math::{Vec2, Vec3};
use bevy::render::error_handler::{RenderErrorHandler, RenderErrorPolicy};
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::settings::{WgpuFeatures, WgpuSettings};
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::TempDir;
use nvengine_assets::{AssetReport, FaceColours, FaceShapes, Loads, Model, Skeleton, SkinnedModel};
use nvengine_loop::{Frame, RunningGame};
use nvengine_render::{CameraState, RenderBackend, RenderCaps, Renderer, SceneFrame, Sky};
use nvengine_render_wgpu::{
    Picture, Target, adapter, renderer_with, request_adapter, with_disabled_features,
};
use nvengine_settings::Settings;
use nvengine_sky::REAL;
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::yard::{BOARD, BOX, POST};
use nvengine_testkit::places::{Hills, Place, Room, Size, Yard};
use nvengine_testkit::things::LOST;
use nvengine_wgpu_seam::pane::PanePlugin;
use nvsim_core::CommandSource;
use nvsim_testkit::id;
use nvsim_world::WorldCommand;
use nvsim_world::commands::place;

type Test = (&'static str, fn());

const DRAWN_WORLD: Test = ("the_made_up_world_is_in_the_picture", world_steps);
const DRAWN_PEOPLE: Test = (
    "drawn::the_people_and_the_light_are_in_the_picture",
    people_steps,
);
const DRAWN_SURFACES: Test = (
    "drawn::the_light_and_the_surfaces_are_in_the_picture",
    surface_steps,
);
const DRAWN_MOVEMENT: Test = (
    "drawn::the_normals_and_the_movement_are_in_the_picture",
    movement_steps,
);
const DRAWN_NO_BUFFER_LISTS: Test = (
    "drawn::the_card_without_lists_of_buffers_draws_the_same",
    no_buffer_lists_steps,
);
const LEFT_OUT: Test = ("all_left_out_because_there_is_no_graphics_driver", say_why);

/// What a step proves, and how.
type Named = (&'static str, fn(&mut Shown));

/// The steps that share one app, and what each leaves behind is taken back before the next.
fn all_in_one(steps: &[Named]) {
    let mut shown = Shown::new();
    for (name, step) in steps {
        println!("{name}");
        step(&mut shown);
        shown.app.update();
        let world = shown.app.world();
        assert_eq!(world.resource::<Sky>().0, None, "the sky is plain again");
        assert!(!world.resource::<Settings>().get(REAL));
    }
}

/// What is in the world and where: things, the sky, the ground, and the camera that sees them.
fn world_steps() {
    all_in_one(&[
        ("each thing is where the plugin puts it", each_thing),
        (
            "the small picture for a save is what was seen",
            shot::is_what_was_seen,
        ),
        ("a thing that moved is somewhere else", what_moved),
        ("the picture is seen from the camera", another_camera),
        // Before the cube, which stays in the place and would lie where the shadows are.
        ("shadows lie away from the sun and the moon", sky::shadows),
        ("a model that is missing is a magenta cube", missing_model),
        (
            "a real sky that is off again leaves nothing",
            sky::off_again,
        ),
        ("the sun, the moon and a star are in place", sky::bodies),
        (
            "the sun and the moon are brighter than white for a camera that keeps it",
            sky::brighter_than_white,
        ),
        (
            "a bright star is wider than a faint one",
            sky::width_of_stars,
        ),
        ("the moon hides what is behind it", sky::hidden),
        ("the Milky Way is in place", sky::milky_way),
        ("the sky goes over into the fog", sky::in_the_fog),
        ("at the horizon the sky is the fog", sky::fog_at_the_horizon),
        (
            "no fog has an edge before the sky",
            sky::no_bank_at_the_horizon,
        ),
        ("the clouds are over the sky", clouds::over_the_sky),
        (
            "the sky of the original comes from its files",
            dome::of_the_original,
        ),
        (
            "a sun that is hidden has no glare",
            dome::the_glare_of_a_sun_that_is_hidden,
        ),
        ("rain and snow fall from the sky", falls::from_the_sky),
        ("the ground and things get wet in the rain", falls::wet),
        ("another picture is seen at once", sky::other_maps),
        ("the moon of 2021 is that of NASA", sky::year_of_nasa),
        (
            "the hills are where their rule has them",
            ground::hills_in_place,
        ),
        ("there is no hole between two cells", ground::no_hole),
        ("a cell that is far away is gone", ground::far_is_gone),
        ("a hill throws its shadow on the ground", ground::shadows),
        (
            "a low foot has its shadow, and a wall no stripes",
            foot::shadow,
        ),
        ("each point mixes the textures by itself", ground::mixed),
        ("the room has only what is in it", ground::room),
        ("an arrow points where it is solid", turned::arrows),
        (
            "a small and a large thing hold a body where they are drawn",
            turned::sizes,
        ),
        (
            "a thing is there as long as a part of it is seen",
            turned::at_the_edge,
        ),
        (
            "what comes, goes and changes is seen with bindings that are kept",
            kept::bindings,
        ),
        (
            "the ground behind a border is seen in its first frame",
            kept::over_a_border,
        ),
        ("another backend leaves nothing", another_backend),
    ]);
}

/// Who is in the world and how the light falls on them: people, lamps, and the surfaces of things.
fn people_steps() {
    all_in_one(&[
        ("somebody is there in every frame", people::comes_in),
        (
            "a skin is ready before the camera sees it",
            people::out_of_sight,
        ),
        ("an arm bends in the frame of its pose", people::bends),
        ("with wrong files somebody is there", people::wrong_files),
        (
            "a person has the hair, the skin and the face of the record",
            people::own_looks,
        ),
        (
            "a part hangs from the bone that its file names",
            people::hangs,
        ),
        ("who is not seen has nothing on the card", people::forty),
        ("people throw shadows", people::shadows),
        ("a place with 8,000 things is a few draws", many::few_draws),
        (
            "nobody sees 6,000 things that were left behind",
            many::left_behind,
        ),
        (
            "many things that are mixed are a few draws in their order",
            mixed::few_calls,
        ),
        (
            "a sheet with one side shares a draw with those that have two",
            mixed::one_side_and_two,
        ),
        (
            "sheets with one mesh lie over each other in every frame",
            mixed::one_mesh,
        ),
        (
            "smoke behind glass and before it is as it was",
            mixed::smoke_and_glass,
        ),
        ("there is room for the commands of a frame", flow::room),
        ("one thread draws", flow::one_thread),
        ("what is drawn beside the game is the same", flow::beside),
        ("so are shadows that are kept", flow::kept_shadows),
    ]);
}

/// How the light falls and what the surfaces are: lamps, shapes, textures and mixtures.
#[allow(
    clippy::too_many_lines,
    reason = "it is a list of what there is, without any rule"
)]
fn surface_steps() {
    all_in_one(&[
        (
            "a lamp gets darker by its radius and its exponent",
            light::falls_off,
        ),
        (
            "no lamp goes out because of another one",
            light::none_goes_out,
        ),
        (
            "many lamps light a place as few do",
            light::on_the_card_and_not,
        ),
        (
            "a lamp that is switched off is out at once",
            light::switched_off,
        ),
        ("a lamp can take light away", light::takes_light_away),
        ("a lamp throws a shadow when it is marked", light::spots),
        ("the light of a lamp ends on walls", light::walls),
        ("a shelf throws an even shadow", light::shelves),
        (
            "the light of a room is as bright as it says",
            light::of_a_room,
        ),
        (
            "the lights of a room are added in the numbers of a file",
            light::of_many_lamps,
        ),
        (
            "the light of a weather is added in the numbers of a file",
            light::of_a_weather,
        ),
        (
            "the light of a covered sky comes from above and not under a roof",
            light::under_a_covered_sky,
        ),
        (
            "what a colour shows is its number multiplied with that of the light",
            light::by_numbers,
        ),
        ("the fog grows from its near end to its far one", light::fog),
        ("a room has the lamps of its plugin", light::of_a_plugin),
        ("the ground leans as its textures say", shapes::leaning),
        ("the ground shines as its textures say", shapes::shining),
        ("a thing leans as its textures say", surfaces::leaning),
        ("a thing shines as its textures say", surfaces::shining),
        (
            "the gloss of a thing takes no light away",
            surfaces::in_a_weather,
        ),
        ("a thing glows in the dark", surfaces::glowing),
        (
            "a thing has the light that its place says",
            surfaces::from_outside,
        ),
        ("light in the air adds its number", surfaces::beams),
        ("a thing is mixed with what is behind it", surfaces::mixing),
        (
            "a mark lies on what is under it without flicker",
            surfaces::decals,
        ),
        (
            "a texture moves with the time of the game as its file says",
            surfaces::moving_textures,
        ),
        (
            "somebody goes into the next room and back, and both have textures that move",
            surfaces::to_the_next_room_and_back,
        ),
        (
            "a thing mirrors its surroundings as its file says",
            surfaces::mirrors,
        ),
        (
            "a mirror that fades gives back so much as the light of the room is of white",
            surfaces::mirrors_fade_with_the_light_of_the_room,
        ),
        (
            "a mirror reads its surroundings at the level that is asked for",
            surfaces::mirrors_read_the_level_that_is_asked,
        ),
        (
            "a mirror reads one level across an edge of the cube",
            surfaces::mirrors_read_one_level_across_an_edge_of_the_cube,
        ),
        (
            "a thing turns to the eye as its file says",
            surfaces::turning,
        ),
        (
            "a texture that comes into sight is current in its first frame",
            surfaces::moving_textures_in_the_first_frame_they_are_seen,
        ),
        (
            "a thing is turned where only its shadow is seen",
            surfaces::a_turning_part_where_only_its_shadow_is_seen,
        ),
        ("textures come in portions", pages::portions),
        (
            "600 textures of 600 sizes are one list and a draw or two",
            pages::odd_sizes,
        ),
        ("a texture ends where its file says", pages::edges),
        ("each texture has its own smaller levels", pages::own_levels),
        ("a texture that changes is another one", pages::changed),
        ("a thing that moves has its movement", before::of_a_thing),
    ]);
}

/// The pictures of the normals and of the movement that are drawn before the scene.
fn movement_steps() {
    all_in_one(&[
        (
            "nothing changes when somebody asks for the normals and the movement",
            before::change_nothing,
        ),
        ("so has an arm that bends", before::of_people),
        ("so has the hair of one person", before::of_own_looks),
        ("the ground faces where it leans", before::of_the_ground),
        ("so do things", before::of_things),
        ("both pictures are gone", before::gone),
    ]);
}

/// A card with lists of textures but no lists of buffers, as Direct3D 12 at its third tier has.
/// Bevy asks each half of an extended material by itself, and without the repair in `adapter.rs`
/// the halves disagree: Bevy's half puts its textures into lists, the extension cannot put its
/// buffers into lists, and wgpu refuses the mix. The repair switches the lists of textures off
/// too, and the same things are in the picture as with both kinds of lists.
fn no_buffer_lists_steps() {
    let settings = WgpuSettings::default();
    let Some(adapter) = request_adapter(&settings) else {
        println!("no graphics driver was found, so nothing was drawn and nothing was checked");
        return;
    };
    let features = adapter.features();
    let limits = adapter.limits();
    // A driver with no lists of textures at all has nothing to switch off; there is only drawn.
    if !features.contains(WgpuFeatures::TEXTURE_BINDING_ARRAY) {
        println!("the card has no lists of textures, so nothing is switched off and only drawn");
        let mut shown = Shown::new();
        the_things_are_in_the_picture(&mut shown);
        return;
    }
    // Simulate the card: BUFFER_BINDING_ARRAY is switched off, as on Direct3D 12 tier 3.
    let simulated = WgpuSettings {
        disabled_features: Some(WgpuFeatures::BUFFER_BINDING_ARRAY),
        ..settings
    };
    // The deciding function must see the card without what is already switched off, and must
    // switch off TEXTURE_BINDING_ARRAY as well.
    let fixed = with_disabled_features(simulated, features, &limits);
    let disabled = fixed.disabled_features.unwrap_or_default();
    assert!(
        disabled.contains(WgpuFeatures::TEXTURE_BINDING_ARRAY),
        "the lists of textures must be switched off too, or the halves disagree"
    );
    // Draw the same world both ways. A material in a list and one by itself may round differently
    // on another driver, so the pictures are compared as the neighbours do: the same things must
    // be in both, with the same room for their edges.
    let mut reference = Shown::new();
    the_things_are_in_the_picture(&mut reference);
    let mut repaired = Shown::with_renderer(Some(renderer_with(fixed)));
    the_things_are_in_the_picture(&mut repaired);
}

/// The ground and the things of the yard are in the picture, as `each_thing` checks them. Fails
/// when the ground or a thing is missing.
fn the_things_are_in_the_picture(shown: &mut Shown) {
    let picture = shown.picture();
    let camera = *shown.app.world().resource::<CameraState>();
    let there = |colour: fn([f32; 3]) -> bool| area(&picture, colour).unwrap();
    for (area, thing) in [
        (there(red), BOX),
        (there(blue), POST),
        (there(yellow), BOARD),
    ] {
        assert!(
            is_block(&area, &camera, thing.middle, thing.sides),
            "{area:?}"
        );
        assert!(area.full() > 0.85, "{area:?}");
    }
    let ground = there(green);
    assert!(ground.from.y > 96.0 && ground.to.y > 190.0, "{ground:?}");
}

fn say_why() {
    println!("no graphics driver was found, so nothing was drawn and nothing was checked");
}

/// The part of the interface of Rust's test programs that a test runner uses.
fn main() -> ExitCode {
    let tests: &[Test] = if adapter().is_some() {
        &[
            DRAWN_WORLD,
            DRAWN_PEOPLE,
            DRAWN_SURFACES,
            DRAWN_MOVEMENT,
            DRAWN_NO_BUFFER_LISTS,
        ]
    } else {
        &[LEFT_OUT]
    };
    let words: Vec<String> = std::env::args().skip(1).collect();
    let has = |word: &str| words.iter().any(|one| one == word);
    if has("--list") {
        // It is not one that has to be asked for.
        if !has("--ignored") {
            for (name, _) in tests {
                println!("{name}: test");
            }
        }
        return ExitCode::SUCCESS;
    }
    let names: Vec<&String> = words.iter().filter(|word| !word.starts_with('-')).collect();
    if names.is_empty() {
        for (_, test) in tests {
            test();
        }
    } else {
        for (name, test) in tests {
            if names.iter().any(|one| name.contains(one.as_str())) {
                test();
            }
        }
    }
    ExitCode::SUCCESS
}

const WIDTH: u32 = 256;
const HEIGHT: u32 = 192;
/// The room for the edges of a thing, in pixels.
const ROOM: f32 = 2.0;

struct Shown {
    app: App,
    _folder: TempDir,
}

impl Shown {
    fn new() -> Self {
        Self::with_renderer(None)
    }

    /// Builds the app with a renderer made from other settings of the card, for a drawing test
    /// that simulates a card.
    fn with_renderer(renderer: Option<bevy::render::RenderPlugin>) -> Self {
        let mut app = App::new();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        let target = Target::Memory {
            width: WIDTH,
            height: HEIGHT,
        };
        let size = Size {
            cells_around: ground::AROUND,
            // Fewer pixels take less time, and no test looks at them.
            pixels: 64,
        };
        let made_up = MadeUpWorld::of(&[&Yard, &Hills, &Room]).size(size);
        let made_up = made_up.and("After.esp", ground::chart());
        let made_up = made_up.and("Lit.esp", lit::plugin());
        let made_up = made_up.and("Turned.esp", turned::plugin());
        let made_up = made_up.and("Light.esp", light::plugin());
        let made_up = made_up.and("Shape.esp", shapes::plugin());
        let made_up = made_up.and("Surface.esp", surfaces::plugin());
        let made_up = made_up.and("Many.esp", many::plugin());
        let made_up = made_up.and("Mixed.esp", mixed::plugin());
        let made_up = made_up.and("Foot.esp", foot::plugin());
        let made_up = made_up.and("Pages.esp", pages::plugin());
        let files = people::files().into_iter().chain(turned::files());
        let files = files.chain(light::files()).chain(lit::files());
        let files = files.chain(shapes::files()).chain(surfaces::files());
        let files = files.chain(many::files()).chain(mixed::files());
        let files = files.chain(foot::files()).chain(pages::files());
        let files = files.chain(clouds::files()).chain(dome::files());
        let made_up = made_up.with_files(files);
        let folder = match renderer {
            Some(renderer) => {
                world::show_with_renderer(&mut app, target, &made_up, &Yard, Some(renderer))
            }
            None => world::show(&mut app, target, &made_up, &Yard),
        };
        // Else the picture stays empty on a card that refuses something, and nobody reads why.
        app.insert_resource(RenderErrorHandler(|error, _, _| {
            println!("{:?} error of the card: {}", error.ty, error.description);
            RenderErrorPolicy::StopRendering
        }));
        app.add_plugins(PanePlugin);
        mixed::orders(&mut app);
        // What `App::run` does before the first frame.
        app.finish();
        app.cleanup();
        let info = app.world().resource::<RenderAdapterInfo>();
        println!("drawn with {} ({})", info.name, info.backend);
        let mut shown = Self {
            app,
            _folder: folder,
        };
        // The first steps compare with the plain sky. The real one is on for a player.
        shown.real_sky(false);
        shown
    }

    /// One frame that takes this long. All others take no time, so the game stands still in them.
    fn pass(&mut self, time: Duration) {
        self.app
            .insert_resource(TimeUpdateStrategy::ManualDuration(time));
        self.app.update();
        self.app
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    }

    /// Lets the rest of the tick pass that the frames of a step left on the clock of the loop, so
    /// that the next step finds a whole tick. A frame may take less time than a tick, and what is
    /// left of it moves what the next step draws. Does nothing when nothing is left.
    fn finish_tick(&mut self) {
        if self.app.world().resource::<Frame>().fraction == 0.0 {
            return;
        }
        let left = {
            let world = self.app.world();
            let game = world.resource::<RunningGame>();
            // The smallest wall time that makes due the tick that the clock is in.
            let (mut low, mut high) = (0_u64, 1_000_000_000_u64);
            while low < high {
                let mid = low.midpoint(high);
                if game.ticks_due(Duration::from_nanos(mid)) > 0 {
                    high = mid;
                } else {
                    low = mid + 1;
                }
            }
            low
        };
        self.pass(Duration::from_nanos(left));
    }

    fn send(&mut self, command: WorldCommand) {
        let mut game = self.app.world_mut().resource_mut::<RunningGame>();
        game.send(CommandSource::Lab, command).unwrap();
    }

    /// The picture of the game as it is now, with everything that it needs loaded.
    fn picture(&mut self) -> Picture {
        self.reads();
        Picture::of(&mut self.app)
    }

    /// Goes on until every file that is wanted has been read.
    fn reads(&mut self) {
        // The first frame asks for the models.
        self.app.update();
        while self.wanted() > 0 {
            self.app.update();
        }
    }

    /// So many files are wanted and have not been read yet.
    fn wanted(&self) -> usize {
        let world = self.app.world();
        world.resource::<Loads<Model>>().pending()
            + world.resource::<Loads<Image>>().pending()
            + world.resource::<Loads<Skeleton>>().pending()
            + world.resource::<Loads<SkinnedModel>>().pending()
            + world.resource::<Loads<FaceShapes>>().pending()
            + world.resource::<Loads<FaceColours>>().pending()
    }
}

/// The smallest rectangle around some pixels, and how many there are.
#[derive(Debug)]
struct Area {
    from: Vec2,
    to: Vec2,
    pixels: usize,
}

impl Area {
    fn middle(&self) -> Vec2 {
        self.from.midpoint(self.to)
    }

    /// How much of the rectangle is full, from 0 to 1.
    #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    fn full(&self) -> f32 {
        self.pixels as f32 / ((self.to.x - self.from.x) * (self.to.y - self.from.y))
    }
}

/// Where the pixels of one colour are.
fn area(picture: &Picture, colour: impl Fn([f32; 3]) -> bool) -> Option<Area> {
    let mut area: Option<Area> = None;
    for ([x, y], [r, g, b, _]) in picture.pixels() {
        if colour([r, g, b].map(f32::from)) {
            #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
            let from = Vec2::new(x as f32, y as f32);
            let to = from + Vec2::ONE;
            let area = area.get_or_insert(Area {
                from,
                to,
                pixels: 0,
            });
            area.from = area.from.min(from);
            area.to = area.to.max(to);
            area.pixels += 1;
        }
    }
    area
}

fn red([r, g, b]: [f32; 3]) -> bool {
    r > 2.0 * g && r > 2.0 * b
}
fn blue([r, g, b]: [f32; 3]) -> bool {
    b > 1.5 * r && b > 1.5 * g
}
fn yellow([r, g, b]: [f32; 3]) -> bool {
    r > 2.0 * b && g > 2.0 * b
}
fn green([r, g, b]: [f32; 3]) -> bool {
    g > 1.2 * r && g > 1.2 * b
}
fn magenta([r, g, b]: [f32; 3]) -> bool {
    r > 2.0 * g && b > 2.0 * g
}
fn white([r, g, b]: [f32; 3]) -> bool {
    r.min(g).min(b) > 1.1 * r.max(g).max(b) - 30.0 && r > 100.0
}

/// Where a place is in the picture of this camera.
fn seen(camera: &CameraState, place: Vec3) -> Vec2 {
    let ahead = camera.rotation.inverse() * (place - camera.place);
    #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    let size = Vec2::new(WIDTH as f32, HEIGHT as f32);
    let scale = size.y / 2.0 / (camera.field_of_view / 2.0).tan();
    size / 2.0 + Vec2::new(ahead.x, -ahead.y) / -ahead.z * scale
}

/// Whether the edges of the area are those of a block of this size around this place.
fn is_block(area: &Area, camera: &CameraState, middle: Vec3, sides: Vec3) -> bool {
    let corners = (0..8_u8).map(|number| {
        let side = |bit: u8| if number & bit == 0 { -0.5 } else { 0.5 };
        seen(
            camera,
            middle + sides * Vec3::new(side(1), side(2), side(4)),
        )
    });
    let corners: Vec<Vec2> = corners.collect();
    let from = corners.iter().copied().reduce(Vec2::min).unwrap();
    let to = corners.iter().copied().reduce(Vec2::max).unwrap();
    area.from.distance(from) < ROOM && area.to.distance(to) < ROOM
}

fn each_thing(shown: &mut Shown) {
    let picture = shown.picture();
    let camera = *shown.app.world().resource::<CameraState>();
    let there = |colour: fn([f32; 3]) -> bool| area(&picture, colour).unwrap();
    for (area, thing) in [
        (there(red), BOX),
        (there(blue), POST),
        (there(yellow), BOARD),
    ] {
        assert!(
            is_block(&area, &camera, thing.middle, thing.sides),
            "{area:?}"
        );
        assert!(area.full() > 0.85, "{area:?}");
    }
    // Half of the fence is holes, through which the ground is seen, and the box hides a part.
    let fence = there(white);
    assert!((0.3..0.6).contains(&fence.full()), "{fence:?}");
    // The ground ends below the middle of the picture, and nothing is above the board.
    let ground = there(green);
    assert!(ground.from.y > 96.0 && ground.to.y > 190.0, "{ground:?}");
    let sky = picture.pixels().filter(|([_, y], _)| *y < 60);
    let colours: std::collections::BTreeSet<_> = sky.map(|(_, colour)| colour).collect();
    assert_eq!(colours.len(), 1, "{colours:?}");
    let report = shown.app.world().resource::<AssetReport>();
    assert_eq!(report.problems().count(), 0);
}

fn what_moved(shown: &mut Shown) {
    let camera = *shown.app.world().resource::<CameraState>();
    let is_red_box = |picture: &Picture, at: Vec3| {
        let area = area(picture, red).unwrap();
        assert!(is_block(&area, &camera, at, BOX.sides), "{area:?} {at}");
        area.middle()
    };
    let to = BOX.middle + Vec3::new(1.0, 1.0, 0.0);
    let first = is_red_box(&shown.picture(), BOX.middle);
    shown.send(BOX.moved_to(to));
    // A tick and a half: the box is on its way, half between its two places.
    shown.pass(Duration::from_millis(25));
    let between = is_red_box(&shown.picture(), BOX.middle.midpoint(to));
    shown.pass(Duration::from_millis(25));
    let picture = shown.picture();
    let last = is_red_box(&picture, to);
    assert!(first.x + 10.0 < between.x && between.x + 10.0 < last.x);
    assert!(first.y > between.y + 10.0 && between.y > last.y + 10.0);
    // Nothing else moved.
    let post = area(&picture, blue).unwrap();
    assert!(is_block(&post, &camera, POST.middle, POST.sides));
}

fn another_camera(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let camera = CameraState {
        place: Vec3::new(4.5, 1.0, 0.0),
        rotation: bevy::math::Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        field_of_view: 1.0,
    };
    shown.app.insert_resource(camera);
    let post = area(&shown.picture(), blue).unwrap();
    assert!(
        is_block(&post, &camera, POST.middle, POST.sides),
        "{post:?}"
    );
    shown.app.insert_resource(before);
}

fn missing_model(shown: &mut Shown) {
    assert!(area(&shown.picture(), magenta).is_none());
    let place = Vec3::new(0.0, 0.5, 1.0);
    let (base, at) = (id(0, LOST), nvengine_world::axes::to_plugin(place));
    let space = Yard.space();
    shown.send(place::Command { base, space, at }.into());
    shown.pass(Duration::from_millis(50));
    let camera = *shown.app.world().resource::<CameraState>();
    let cube = area(&shown.picture(), magenta).unwrap();
    assert!(is_block(&cube, &camera, place, Vec3::ONE), "{cube:?}");
    let report = shown.app.world().resource::<AssetReport>();
    let paths: Vec<_> = report.problems().map(|problem| &problem.path).collect();
    assert_eq!(paths, ["meshes/made/lost.nif"]);
}

/// Takes frames and draws nothing.
struct Blind;

impl RenderBackend for Blind {
    fn capabilities(&self) -> RenderCaps {
        RenderCaps::default()
    }
    fn submit(&mut self, _: &SceneFrame) {}
}

fn another_backend(shown: &mut Shown) {
    let colours = |shown: &mut Shown| {
        let picture = shown.picture();
        let colours = picture.pixels().map(|(_, colour)| colour);
        colours.collect::<std::collections::BTreeSet<_>>().len()
    };
    assert!(colours(shown) > 1);
    let mut renderer = shown.app.world_mut().resource_mut::<Renderer>();
    renderer.switch_to(Blind);
    assert_eq!(colours(shown), 1);
}
