// SPDX-License-Identifier: GPL-3.0-only

//! Somebody who plays with a keyboard and a mouse, without a person: every key and every way of the mouse goes into the
//! engine as the window of a player gives it. Whoever plays this way looks at the game to know what to press next.

use std::time::{Duration, Instant};

use bevy::app::App;
use bevy::camera::Camera;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::image::Image;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput, NativeKey};
use bevy::input::mouse::MouseMotion;
use bevy::math::{Vec2, Vec3};
use bevy::time::TimeUpdateStrategy;
use bevy::ui::IsDefaultUiCamera;
use nvengine_app::{InFront, LetFallPlugin, Play, play};
use nvengine_assets::{
    Animation, EngineAsset, FaceColours, FaceShapes, Loads, Model, Skeleton, SkinnedModel,
};
use nvengine_loop::{RunningGame, Saves};
use nvengine_render::CameraState;
use nvengine_render_wgpu::Target;
use nvengine_ui_bevy::Menus;
use nvengine_world::axes::to_bevy;
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_core::PeerId;
use nvsim_world::stores::positions::POSITIONS;

/// How long a frame is. The game makes one tick in it.
pub const FRAME: Duration = Duration::from_nanos(16_666_667);
/// After how many frames something that has to happen has not.
const PATIENCE: usize = 900;
/// How long the disk may take to write a save.
const DISK: Duration = Duration::from_secs(60);
/// How far the view turns for one step of the mouse, in degrees: the setting as it starts.
const DEGREES: f32 = 0.06;

/// The engine with its player.
pub struct Hands {
    pub app: App,
}

impl Hands {
    /// Starts the game, up to its first screen.
    pub fn on(game: Play, target: Option<Target>) -> Self {
        let mut app = play(game, target);
        app.add_plugins(LetFallPlugin);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
        app.finish();
        app.cleanup();
        let mut hands = Self { app };
        hands.waits(2);
        hands.waits_for_the_saves();
        hands
    }

    /// One frame, and then the disk is as fast as nobody has one: every file that the frame asked for is read before the next one. So
    /// a visit takes the same number of frames, and of ticks, each time.
    fn frame(&mut self) {
        self.app.update();
        while files(&self.app).reading > 0 {
            std::thread::yield_now();
        }
    }

    /// Lets so many frames pass.
    pub fn waits(&mut self, frames: usize) {
        for _ in 0..frames {
            self.frame();
        }
    }

    /// Lets frames pass until the saves were read and none is being written, however long the disk takes.
    pub fn waits_for_the_saves(&mut self) {
        let is_through = |app: &App| {
            let saves = app.world().resource::<Saves>();
            saves.list().is_some() && !saves.is_writing()
        };
        while !is_through(&self.app) {
            self.app.update();
            std::thread::yield_now();
        }
        // The menus know of it.
        self.waits(2);
    }

    /// Lets frames pass until every file that is needed here is loaded, however long the disk takes.
    pub fn waits_for_files(&mut self) {
        // A file can need another one, and the next frame asks for it.
        let mut quiet = 0;
        while quiet < 10 {
            self.frame();
            let is_quiet = files(&self.app).pending == 0;
            quiet = if is_quiet { quiet + 1 } else { 0 };
            std::thread::yield_now();
        }
    }

    /// Lets frames pass until this is so. Frames in which the disk still writes a save do not count.
    #[track_caller]
    pub fn waits_until(&mut self, what: &str, is_so: impl Fn(&App) -> bool) {
        let begun = Instant::now();
        let mut frames = 0;
        while frames < PATIENCE {
            if is_so(&self.app) {
                return;
            }
            self.frame();
            let saves = self.app.world().get_resource::<Saves>();
            let is_saving = saves.is_some_and(Saves::is_writing);
            if !is_saving || begun.elapsed() > DISK {
                frames += 1;
            }
        }
        panic!("it never was so: {what}. {}", self.sees());
    }

    /// What is on the screen, for the text of a test that fails.
    fn sees(&self) -> String {
        let menus = &self.app.world().resource::<Menus>().0;
        let front = &self.app.world().resource::<InFront>().0;
        let feet = self.game().is_some().then(|| self.feet());
        format!(
            "menu: {:?}, focus: {:?}, in front: {front:?}, feet: {feet:?}",
            menus.top(),
            menus.focus()
        )
    }

    fn key(&mut self, key_code: KeyCode, state: ButtonState) {
        self.app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }

    /// Presses a key and lets it go.
    pub fn presses(&mut self, key: KeyCode) {
        self.key(key, ButtonState::Pressed);
        self.waits(1);
        self.key(key, ButtonState::Released);
        self.waits(1);
    }

    /// The game that runs.
    pub fn game(&self) -> Option<&RunningGame> {
        self.app.world().get_resource::<RunningGame>()
    }

    /// Where the feet of the player are in the game, in metres.
    pub fn feet(&self) -> Vec3 {
        let stores = self.game().expect("a game runs").world().stores();
        let body = body_of(stores.get(PLAYERS), PeerId(0));
        let position = body.and_then(|body| stores.get(POSITIONS).get(body));
        to_bevy(position.expect("the player is in the world").xyz())
    }

    /// Goes to the part of the menu whose name begins like this, with the arrows, and presses Enter.
    #[track_caller]
    pub fn chooses(&mut self, name: &str) {
        let has_it = |app: &App| {
            let menus = &app.world().resource::<Menus>().0;
            menus
                .focus()
                .is_some_and(|at| at.to_string().starts_with(name))
        };
        for key in [KeyCode::ArrowDown, KeyCode::ArrowUp] {
            for _ in 0..12 {
                if has_it(&self.app) {
                    return self.presses(KeyCode::Enter);
                }
                self.presses(key);
            }
        }
        panic!("nothing in the menu is called {name}. {}", self.sees());
    }

    /// Whether this menu is on top, or none when the name is empty.
    pub fn is_in(app: &App, menu: &str) -> bool {
        let menus = &app.world().resource::<Menus>().0;
        let top = menus.top().map(|(_, menu)| menu.to_string());
        top.unwrap_or_default() == menu
    }

    /// How far the look has to turn to be at this point, in degrees to the right and up.
    fn off(&self, point: Vec3) -> Vec2 {
        let camera = self.app.world().resource::<CameraState>();
        let angles = |way: Vec3| {
            let level = way.x.hypot(way.z);
            Vec2::new(way.x.atan2(-way.z), way.y.atan2(level))
        };
        let off = angles(point - camera.place) - angles(camera.rotation * Vec3::NEG_Z);
        let right = (off.x.to_degrees() + 180.0).rem_euclid(360.0) - 180.0;
        Vec2::new(right, off.y.to_degrees())
    }

    /// Looks at this point.
    #[track_caller]
    pub fn looks_at(&mut self, point: Vec3) {
        for _ in 0..60 {
            let off = self.off(point);
            if off.length() < 0.1 {
                return self.waits(1);
            }
            self.turns(off);
            self.waits(1);
        }
        panic!("{} is still beside the look", self.off(point));
    }

    /// Moves the mouse so that the look turns by so many degrees to the right and up.
    fn turns(&mut self, by: Vec2) {
        let delta = Vec2::new(by.x, -by.y) / DEGREES;
        self.app.world_mut().write_message(MouseMotion { delta });
    }

    /// Moves the mouse to the right, so that the next frame looks so many degrees further.
    pub fn turns_on(&mut self, degrees: f32) {
        self.turns(Vec2::new(degrees, 0.0));
    }

    /// Walks straight to this place, and looks ahead on the way.
    #[track_caller]
    pub fn walks_to(&mut self, place: Vec3) {
        let away = |hands: &Self| {
            let way = place - hands.feet();
            Vec2::new(way.x, way.z).length()
        };
        self.key(KeyCode::KeyW, ButtonState::Pressed);
        for _ in 0..PATIENCE {
            if away(self) < 0.15 {
                self.key(KeyCode::KeyW, ButtonState::Released);
                return self.waits(20);
            }
            let eyes = self.app.world().resource::<CameraState>().place;
            let off = self.off(Vec3::new(place.x, eyes.y, place.z));
            self.turns(off);
            self.waits(1);
        }
        panic!("{} metres are left. {}", away(self), self.sees());
    }
}

/// Shows the menus in a picture that goes to memory. Bevy shows them in a window by itself, and here it has to be told where.
pub fn shows_the_menus(app: &mut App) {
    let mut cameras = app.world_mut().query_filtered::<Entity, With<Camera>>();
    let camera = cameras.single(app.world());
    let camera = camera.expect("the engine has one camera");
    app.world_mut().entity_mut(camera).insert(IsDefaultUiCamera);
}

/// The files that are being loaded.
#[derive(Default)]
struct Files {
    /// How many are not there yet.
    pending: usize,
    /// How many of them another thread still reads.
    reading: usize,
}

impl Files {
    fn and<A: EngineAsset>(self, app: &App) -> Self {
        let Some(loads) = app.world().get_resource::<Loads<A>>() else {
            return self;
        };
        Self {
            pending: self.pending + loads.pending(),
            reading: self.reading + loads.reading(),
        }
    }
}

/// The files of every kind.
fn files(app: &App) -> Files {
    Files::default()
        .and::<Image>(app)
        .and::<Model>(app)
        .and::<Skeleton>(app)
        .and::<Animation>(app)
        .and::<SkinnedModel>(app)
        .and::<FaceShapes>(app)
        .and::<FaceColours>(app)
}
