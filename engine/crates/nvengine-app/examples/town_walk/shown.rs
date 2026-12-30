// SPDX-License-Identifier: GPL-3.0-only

//! The engine with a game, for a window and for pictures in memory.
//!
//! A picture is the same each time: frames are counted and not timed, no time passes while files are on their way, and the
//! picture is taken so many ticks after the player came.

use std::time::Duration;

use bevy::app::{App, AppExit, PostStartup, PreUpdate};
use bevy::camera::{Camera, Camera3d};
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{Has, With};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Commands, Query, Res};
use bevy::ecs::world::World;
use bevy::image::Image as Texture;
use bevy::time::TimeUpdateStrategy;
use nvengine_app::{LetFallPlugin, Play, play};
use nvengine_assets::{
    Animation, EngineAsset, FaceColours, FaceShapes, Loads, Model, Skeleton, SkinnedModel,
};
use nvengine_looks::{LOOK, Look, LooksPlugins, QUALITY, Quality};
use nvengine_loop::RunningGame;
use nvengine_places::far::FarLand;
use nvengine_render_wgpu::{Picture, Target};
use nvengine_settings::{SettingValue, Settings};
use nvengine_ui::screens::start;
use nvengine_ui::{Owner, UiRequest};
use nvengine_ui_bevy::Menus;
use nvengine_wgpu_screen::ScreenPlugins;
use nvengine_wgpu_screen::eye::AdaptsAtOnce;
use nvsim_core::Grants;

use crate::guide::{Guide, GuidePlugin, Stop};
use crate::png::Image;
use crate::tour::{Round, Sight, TourPlugin};

/// How long a frame of a picture is. The game makes one tick in it.
pub const FRAME: Duration = Duration::from_nanos(16_666_667);
/// How many ticks go by between the arrival and the picture. Somebody who has a pose is in it by then, a lamp that flickers
/// does so.
const TICKS: usize = 90;
/// In how many of them the camera draws, so that the eye adapts to what it sees. They are few, because a software driver is slow,
/// and the eye adapts at once. That is as if somebody had stood there for a while, and no picture depends on the one before it.
const SEES: usize = 10;
/// So many frames in a row nothing may be on its way, because a file can ask for another one.
const QUIET: usize = 8;
/// After how many frames somebody who goes to a place has to be there.
const PATIENCE: usize = 60;

/// The program in which this game is played, with the two looks and what they put on the picture. Whoever plays goes to
/// places with [`Guide`].
pub fn program(game: Play, target: Target) -> App {
    let base = game.enters.base;
    let mut app = play(game, Some(target));
    // The engine does not list these two yet (#649).
    app.add_plugins((LooksPlugins, ScreenPlugins))
        .add_plugins((GuidePlugin, TourPlugin, LetFallPlugin))
        .insert_resource(Guide::new(base));
    app
}

/// Chooses a look and a step of quality.
pub fn choose(world: &mut World, look: Look, quality: Quality) -> Result<(), String> {
    let mut settings = world.resource_mut::<Settings>();
    for (key, value) in [(LOOK, look.name()), (QUALITY, quality.name())] {
        let set = settings.set(key.name(), SettingValue::Text(value.to_owned()));
        set.map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Changes one setting. The words `true` and `false` and whole numbers are values of those kinds, and all others are text.
pub fn set(world: &mut World, name: &str, value: &str) -> Result<(), String> {
    let value = match (value.parse(), value.parse()) {
        (Ok(is_on), _) => SettingValue::Bool(is_on),
        (_, Ok(number)) => SettingValue::Integer(number),
        _ => SettingValue::Text(value.to_owned()),
    };
    let set = world.resource_mut::<Settings>().set(name, value);
    set.map(drop).map_err(|error| error.to_string())
}

/// Begins the game without the first screen, as if the player had chosen a new one there.
pub fn begins(world: &mut World) -> Result<(), String> {
    let starts = world.resource::<Play>().starts.clone();
    let game = starts(Grants::new())?;
    world.insert_resource(RunningGame::new(game));
    let mut menus = world.resource_mut::<Menus>();
    let close = UiRequest::Close(start::id());
    let closed = menus.0.handle(&Owner::Engine, close);
    closed.map(drop).map_err(|error| error.to_string())
}

/// Begins the game as soon as the program runs, with the places that somebody finds in it, and goes to the first one.
pub fn begins_with(
    app: &mut App,
    finds: impl Fn(&World) -> Result<Vec<Sight>, String> + Send + Sync + 'static,
) {
    app.add_systems(PostStartup, move |world: &mut World| {
        let found = begins(world).and_then(|()| finds(world));
        match found {
            Ok(sights) => {
                let first = sights.first().map(|sight| sight.stop);
                let mut round = Round::new(sights);
                if let Some(stop) = first {
                    round.is_at(0);
                    world.resource_mut::<Guide>().goes_to(stop);
                }
                world.insert_resource(round);
            }
            Err(why) => {
                eprintln!("The game cannot begin: {why}");
                world.write_message(AppExit::error());
            }
        }
    });
}

/// Begins the game at this place as soon as the program runs.
pub fn begins_at(app: &mut App, stop: Stop) {
    app.add_systems(PostStartup, move |world: &mut World| {
        // The first screen is open since `Startup`, and stays when there is no game.
        match begins(world) {
            Ok(()) => world.resource_mut::<Guide>().goes_to(stop),
            Err(why) => tracing::error!(why, "the game cannot begin"),
        }
    });
}

/// Whether the camera of a picture draws in each frame.
#[derive(Resource)]
// state: presentation
struct Draws(bool);

/// The camera of a picture is off until one is wanted. This turns it on after that, and its eye adapts at once.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn draw(
    draws: Res<'_, Draws>,
    mut eyes: Query<'_, '_, (Entity, &mut Camera, Has<AdaptsAtOnce>), With<Camera3d>>,
    mut commands: Commands<'_, '_>,
) {
    for (eye, mut camera, at_once) in &mut eyes {
        camera.is_active |= draws.0;
        if !at_once {
            commands.entity(eye).insert(AdaptsAtOnce);
        }
    }
}

/// How long each part of a drawing test takes, printed as `PART <test> <part> <seconds> <count>` (thrown away with the
/// measurement patch).
pub mod parts {
    #![allow(missing_docs, reason = "the measurement patch is thrown away again")]
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Instant;

    pub const START: usize = 0;
    pub const FRAMES: usize = 1;
    pub const FIXED: usize = 2;
    pub const WAIT: usize = 3;
    pub const READBACK: usize = 4;
    pub const WORLD: usize = 5;
    const ALL: [&str; 6] = ["start", "frames", "fixed", "wait", "readback", "world"];

    static NANOS: [AtomicU64; ALL.len()] = [const { AtomicU64::new(0) }; ALL.len()];
    static COUNTS: [AtomicU64; ALL.len()] = [const { AtomicU64::new(0) }; ALL.len()];

    pub fn begin() -> Instant {
        Instant::now()
    }

    pub fn end(part: usize, since: Instant) {
        NANOS[part].fetch_add(since.elapsed().as_nanos() as u64, Ordering::Relaxed);
        COUNTS[part].fetch_add(1, Ordering::Relaxed);
    }

    /// Says the parts of one test and makes the counters ready for the next one.
    pub fn said(test: &str) {
        for (part, name) in ALL.iter().enumerate() {
            let nanos = NANOS[part].swap(0, Ordering::Relaxed);
            let count = COUNTS[part].swap(0, Ordering::Relaxed);
            if nanos > 0 || count > 0 {
                println!("PART {test} {name} {:.3} {count}", nanos as f64 / 1e9);
            }
        }
    }
}

/// A game whose pictures go to memory.
pub struct Shown {
    pub app: App,
    size: [u32; 2],
}

impl Shown {
    /// Starts it, in this look. Nobody is in it yet.
    pub fn new(game: Play, size: [u32; 2], look: Look, quality: Quality) -> Result<Self, String> {
        Self::with(game, size, look, quality, |_| ())
    }

    /// Starts it like [`Shown::new`], with what somebody adds before the first frame.
    pub fn with(
        game: Play,
        [width, height]: [u32; 2],
        look: Look,
        quality: Quality,
        adds: impl FnOnce(&mut App),
    ) -> Result<Self, String> {
        let since = parts::begin();
        let shown = Self::build(game, [width, height], look, quality, adds)?;
        parts::end(parts::START, since);
        Ok(shown)
    }

    fn build(
        game: Play,
        [width, height]: [u32; 2],
        look: Look,
        quality: Quality,
        adds: impl FnOnce(&mut App),
    ) -> Result<Self, String> {
        let mut app = program(game, Target::Memory { width, height });
        adds(&mut app);
        choose(app.world_mut(), look, quality)?;
        app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
            .insert_resource(Draws(false))
            .add_systems(PreUpdate, draw);
        // What `App::run` does before the first frame.
        app.finish();
        app.cleanup();
        app.update();
        begins(app.world_mut())?;
        let size = [width, height];
        Ok(Self { app, size })
    }

    /// Goes to a place and lets time pass there until everything is loaded and moves.
    pub fn goes_to(&mut self, stop: Stop) -> Result<(), String> {
        self.app.world_mut().resource_mut::<Guide>().goes_to(stop);
        self.passes(FRAME);
        let is_there = |app: &App| app.world().resource::<Guide>().is_there();
        for _ in 0..PATIENCE {
            if is_there(&self.app) {
                break;
            }
            let frame = parts::begin();
            self.app.update();
            parts::end(parts::FRAMES, frame);
            if let Some(why) = self.app.world().resource::<Guide>().refused() {
                return Err(format!("the game does not go there: {why}"));
            }
        }
        if !is_there(&self.app) {
            return Err("the player never came there".to_owned());
        }
        // A frame may name what the last tick changed.
        let fixed = parts::begin();
        for _ in 0..4 {
            self.app.update();
        }
        parts::end(parts::FIXED, fixed);
        self.waits_for_files();
        // The eye adapts only in a frame that draws, and a frame draws the whole view only
        // once its shaders are made; before that it adapts to a picture that is not whole,
        // or not at all. One picture waits for every shader, and no time passes in it, so
        // the eye stands still until the frames that count begin, on every driver.
        self.passes(Duration::ZERO);
        let read = parts::begin();
        let _ = Picture::of(&mut self.app);
        parts::end(parts::READBACK, read);
        self.passes(FRAME);
        for tick in 0..TICKS {
            self.draws(tick + SEES >= TICKS);
            let frame = parts::begin();
            self.app.update();
            parts::end(parts::FRAMES, frame);
        }
        self.draws(false);
        self.waits_for_files();
        Ok(())
    }

    /// Whether the camera draws each frame from now on. Without this it only does for a picture.
    pub fn draws(&mut self, is_on: bool) {
        self.app.insert_resource(Draws(is_on));
    }

    /// How much time goes by in a frame from now on.
    pub fn passes(&mut self, time: Duration) {
        self.app
            .insert_resource(TimeUpdateStrategy::ManualDuration(time));
    }

    /// Lets the world stand still until every file that is needed here is loaded, however long the disk takes.
    pub fn waits_for_files(&mut self) {
        let wait = parts::begin();
        self.passes(Duration::ZERO);
        let mut quiet = 0;
        while quiet < QUIET {
            self.app.update();
            let is_there = self.has_all_files();
            quiet = if is_there { quiet + 1 } else { 0 };
            std::thread::sleep(Duration::from_millis(u64::from(!is_there)));
        }
        parts::end(parts::WAIT, wait);
    }

    /// Whether no file is on its way in this frame. The next one can ask for more.
    pub fn has_all_files(&self) -> bool {
        let world = self.app.world();
        let pending = pending::<Texture>(world)
            + pending::<Model>(world)
            + pending::<Skeleton>(world)
            + pending::<Animation>(world)
            + pending::<SkinnedModel>(world)
            + pending::<FaceShapes>(world)
            + pending::<FaceColours>(world);
        pending == 0 && world.resource::<FarLand>().is_settled()
    }

    /// What is seen now. No time passes for it.
    pub fn picture(&mut self) -> Image {
        self.passes(Duration::ZERO);
        let read = parts::begin();
        let picture = Picture::of(&mut self.app);
        parts::end(parts::READBACK, read);
        let pixels = picture
            .pixels()
            .map(|(_, [red, green, blue, _])| [red, green, blue]);
        Image {
            size: self.size,
            pixels: pixels.collect(),
        }
    }
}

/// How many files of one kind are on their way.
fn pending<A: EngineAsset>(world: &World) -> usize {
    world.get_resource::<Loads<A>>().map_or(0, Loads::pending)
}
