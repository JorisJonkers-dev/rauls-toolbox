// SPDX-License-Identifier: GPL-3.0-only

//! The menus of a game that runs, as pictures: the first screen, the wait until somebody is in the world, the wrist computer, the
//! pause, the saved games and the settings.
//!
//! Somebody with a keyboard goes through them. What he saves on the way is real, and goes when the program ends.

use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::path::Path;
use std::time::Instant;

use bevy::app::App;
use bevy::input::keyboard::KeyCode;
use bevy::math::{Quat, Vec3};
use bevy::time::TimeUpdateStrategy;
use nvdata_resolve::FormId;
use nvdata_testkit::TempDir;
use nvengine_app::{Enters, InFront, Play};
use nvengine_assets::AssetSource;
use nvengine_looks::{Look, Quality};
use nvengine_loop::RunningGame;
use nvengine_render::CameraState;
use nvengine_render_wgpu::{Picture, Target};
use nvengine_ui::ENGLISH;
use nvengine_ui::screens::{load, pause, start, wrist};
use nvengine_ui_bevy::{LoadingScreen, Menus};
use nvengine_world::axes::to_plugin;
use nvsim_actors::FIRST;
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_core::{CommandSource, Grants};
use nvsim_items::commands::add;
use nvsim_items::{ItemCommand, Thing};

use crate::Words;
use crate::folder::{Town, around};
use crate::hands::{Hands, shows_the_menus};
use crate::places::Finder;
use crate::png::Image;
use crate::shown::{FRAME, choose, program};

/// How high the eyes are above the feet.
const EYES: f32 = 1.7;
/// So many pages has the menu of the settings at most.
const PAGES: usize = 12;
/// In so many directions somebody looks for something to take.
const LOOKS: u8 = 36;

/// The pictures, with a number before each name, so that they stand in the order in which they were taken.
struct Album<'a> {
    hands: Hands,
    folder: &'a Path,
    size: [u32; 2],
    taken: usize,
}

impl Album<'_> {
    /// Takes one when everything that the menu shows is there.
    fn take(&mut self, name: &str) -> Result<(), String> {
        self.hands.waits_for_files();
        // Its pictures come up softly, and an answer counts after a moment.
        self.hands.waits(90);
        self.take_now(name)
    }

    /// Takes one of this frame.
    fn take_now(&mut self, name: &str) -> Result<(), String> {
        let picture = Picture::of(&mut self.hands.app);
        let pixels = picture.pixels().map(|(_, [r, g, b, _])| [r, g, b]);
        let pixels: Vec<_> = pixels.collect();
        self.taken += 1;
        let file = self.folder.join(format!("{:02}-{name}.png", self.taken));
        let size = self.size;
        let written = Image { size, pixels }.write(&file);
        written.map_err(|error| format!("{}: {error}", file.display()))
    }

    /// The loading screen as soon as it is there, and when the game behind it is.
    fn take_the_wait(&mut self, name: &str) -> Result<(), String> {
        let is_seen = |app: &App| app.world().resource::<LoadingScreen>().is_seen();
        self.hands
            .waits_until("the loading screen is there", is_seen);
        self.take_now(name)?;
        self.hands.waits(15);
        if is_seen(&self.hands.app) {
            self.take_now(&format!("{name}-later"))?;
        }
        self.hands.waits_for_files();
        self.hands
            .waits_until("the game goes on", |app| Hands::is_in(app, ""));
        self.hands.waits(30);
        Ok(())
    }

    /// Saves. Only what is drawn can be the picture of a save, and here a frame is drawn when somebody asks for it.
    fn saves(&mut self, does: impl FnOnce(&mut Hands)) {
        does(&mut self.hands);
        for _ in 0..8 {
            let _ = Picture::at_once(&mut self.hands.app);
        }
        self.hands.waits_for_the_saves();
    }

    /// Looks all around and takes what lies in reach, so that there is something in the lists. After that he looks ahead again.
    fn takes_what_is_near(&mut self) {
        let camera = *self.hands.app.world().resource::<CameraState>();
        let ahead = camera.place + camera.rotation * Vec3::NEG_Z;
        for step in 0..LOOKS {
            let turn = Quat::from_rotation_y(TAU * f32::from(step) / f32::from(LOOKS));
            self.hands
                .looks_at(camera.place + turn * Vec3::new(0.0, -0.5, -1.0));
            let front = &self.hands.app.world().resource::<InFront>().0;
            if front
                .as_ref()
                .is_some_and(|front| front.does == ENGLISH.use_take)
            {
                self.hands.presses(KeyCode::KeyE);
                self.hands.waits(4);
            }
        }
        self.hands.looks_at(ahead);
    }

    /// The player gets these things, whether they lie anywhere or not.
    fn carries(&mut self, things: &[(FormId, u32)]) -> Result<(), String> {
        let mut game = self.hands.app.world_mut().resource_mut::<RunningGame>();
        let stores = game.world().stores();
        let holder = body_of(stores.get(PLAYERS), FIRST).ok_or("nobody is in the world")?;
        for &(thing, count) in things {
            let thing = Thing::plain(thing);
            let add = add::Command {
                holder,
                thing,
                count,
            };
            let sent = game.send(CommandSource::Input, ItemCommand::from(add));
            sent.map_err(|error| error.to_string())?;
        }
        self.hands.waits(10);
        Ok(())
    }

    /// Presses a key that opens a page, and says how long the four frames around it take beside four in which nothing happens.
    fn times(&mut self, what: &str, key: KeyCode) {
        self.hands.waits_for_files();
        let mut lasts = |does: fn(&mut Hands, KeyCode)| {
            // The card has nothing left to do then, so no frame waits for it.
            let _ = Picture::of(&mut self.hands.app);
            let began = Instant::now();
            does(&mut self.hands, key);
            self.hands.waits(2);
            1000.0 * began.elapsed().as_secs_f64()
        };
        let quiet = lasts(|hands, _| hands.waits(2));
        let opens = lasts(Hands::presses);
        println!("{what}: {opens:.1} ms for four frames, and {quiet:.1} ms before it");
    }

    /// Every page of the wrist computer, in all three sections. The second round has no pictures: it says what a section costs that
    /// was open before.
    fn take_the_wrist_computer(&mut self) -> Result<(), String> {
        self.goes_through_the_wrist_computer(true)?;
        self.goes_through_the_wrist_computer(false)
    }

    fn goes_through_the_wrist_computer(&mut self, is_first: bool) -> Result<(), String> {
        let when = if is_first { "first" } else { "later" };
        for section in wrist::Section::ALL {
            let is_there = |app: &App| Hands::is_in(app, section.id().as_str());
            let is_closed = Hands::is_in(&self.hands.app, "");
            if is_closed {
                self.times(&format!("The wrist computer opens, {when}"), KeyCode::Tab);
            }
            if !is_there(&self.hands.app) {
                self.goes_to(&format!("section {}", section.word()));
                let what = format!("Its section {} opens, {when}", section.word());
                self.times(&what, KeyCode::Enter);
            }
            if !is_first {
                continue;
            }
            self.hands.waits_until("this section is there", is_there);
            for _ in 0..PAGES {
                let before = page(&self.hands.app);
                let name = before.as_deref().unwrap_or("page").replace(' ', "-");
                // The first row says what stands beside a list. Below a page without rows are the names of the sections.
                if focus(&self.hands.app) == before {
                    self.hands.presses(KeyCode::ArrowDown);
                    if focus(&self.hands.app).is_some_and(|at| at.starts_with("section ")) {
                        self.hands.presses(KeyCode::ArrowUp);
                    }
                }
                self.take(&format!("wrist-{}-{name}", section.word()))?;
                self.hands.presses(KeyCode::PageDown);
                self.hands.waits(2);
                if page(&self.hands.app) == before {
                    break;
                }
            }
        }
        self.goes_back_to("")
    }

    /// Goes down to the lowest row of the wrist computer and along it until the word for a section has the focus.
    fn goes_to(&mut self, name: &str) {
        let lowest = |at: Option<String>| {
            at.is_some_and(|at| at.starts_with("section ") || at.as_str() == "sort")
        };
        for _ in 0..200 {
            if lowest(focus(&self.hands.app)) {
                break;
            }
            self.hands.presses(KeyCode::ArrowDown);
        }
        for key in [KeyCode::ArrowLeft, KeyCode::ArrowRight] {
            for _ in 0..4 {
                if focus(&self.hands.app).is_some_and(|at| at == name) {
                    return;
                }
                self.hands.presses(key);
                if !lowest(focus(&self.hands.app)) {
                    self.hands.presses(KeyCode::ArrowDown);
                }
            }
        }
    }

    /// Goes back until this menu is on top, or none when the name is empty.
    fn goes_back_to(&mut self, menu: &str) -> Result<(), String> {
        for _ in 0..12 {
            if Hands::is_in(&self.hands.app, menu) {
                self.hands.waits(30);
                return Ok(());
            }
            self.hands.presses(KeyCode::Escape);
            self.hands.waits(5);
        }
        Err(format!("nothing leads back to `{menu}`"))
    }
}

/// The part with the focus.
fn focus(app: &App) -> Option<String> {
    let menus = &app.world().resource::<Menus>().0;
    menus.focus().map(ToString::to_string)
}

/// The page of the menu on top.
fn page(app: &App) -> Option<String> {
    let menus = &app.world().resource::<Menus>().0;
    menus.page().map(ToString::to_string)
}

/// Where a new game begins: at the place that the words name, or at one that is found. Without either it is where the folder says.
fn begins(play: &Play, words: &Words) -> Result<Enters, String> {
    if words.game.is_none() && words.at.is_none() {
        return Ok(play.enters);
    }
    let game = RunningGame::new((play.starts)(Grants::new())?);
    let files = AssetSource::mount(&play.files);
    let mut finder = Finder::new(game.world().stores().forms(), &files);
    let stop = if let Some(at) = &words.at {
        at.stop(&mut finder, 10.0)?
    } else {
        let found = finder.places(1, &[10.0]);
        let first = found
            .first()
            .ok_or("nothing in this game says where to begin")?;
        first.stop
    };
    Ok(Enters {
        space: stop.space,
        at: to_plugin(stop.eye - EYES * Vec3::Y),
        around: around(stop.looks_at - stop.eye),
        ..play.enters
    })
}

/// How many files for menus each folder and each archive gives, of those that win.
fn origins(files: &AssetSource) -> String {
    let mut all: BTreeMap<_, BTreeMap<_, usize>> = BTreeMap::new();
    for path in files.paths() {
        let path = path.as_str().to_lowercase().replace('\\', "/");
        let kinds = ["menus/", "textures/interface/", "textures/fonts/"];
        let kind = kinds.into_iter().find(|kind| path.starts_with(kind));
        let from = files.provider(&path);
        if let (Some(kind), Some(from)) = (kind, from) {
            *all.entry(kind)
                .or_default()
                .entry(from.to_string())
                .or_default() += 1;
        }
    }
    let lines = all.iter().map(|(kind, from)| {
        let from = from
            .iter()
            .map(|(from, count)| format!("{count} of {from}"));
        format!("{kind}: {}\n", from.collect::<Vec<_>>().join(", "))
    });
    lines.collect()
}

/// Goes through the menus of this game and writes a picture of each into the folder of the words.
pub fn write(town: &Town, words: &Words) -> Result<(), String> {
    let folder = words.sheet.as_deref();
    let folder = folder.ok_or("nobody said where the pictures go")?;
    std::fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let home = TempDir::new("town-walk-menus");
    let free = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nvengine-ui-bevy/assets/pictures");
    let mut play = town.play.clone();
    play.enters = begins(&play, words)?;
    play.saves = home.path().join("saves");
    play.pictures = Some(free);
    print!("{}", origins(&AssetSource::mount(&play.files)));

    let size = words.size();
    let [width, height] = size;
    let mut app = program(play, Target::Memory { width, height });
    let look = words.style.unwrap_or(Look::Beautiful);
    choose(
        app.world_mut(),
        look,
        words.quality.unwrap_or(Quality::High),
    )?;
    words.sets(app.world_mut())?;
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
    app.finish();
    app.cleanup();
    let mut hands = Hands { app };
    hands.waits(2);
    shows_the_menus(&mut hands.app);
    hands.waits_for_the_saves();
    let mut album = Album {
        hands,
        folder,
        size,
        taken: 0,
    };

    let is_first = |app: &App| Hands::is_in(app, start::id().as_str());
    album
        .hands
        .waits_until("the first screen is there", is_first);
    album.take("start")?;
    album.hands.chooses("new-game");
    album.take("new-character")?;
    album.hands.chooses("begin");
    album.take_the_wait("wait")?;
    if !words.wrist {
        for _ in 0..2 {
            album.saves(|hands| hands.presses(KeyCode::F5));
        }
    }
    album.takes_what_is_near();
    album.carries(&words.carry)?;
    album.take_the_wrist_computer()?;
    if words.wrist {
        return Ok(());
    }

    album.hands.presses(KeyCode::Escape);
    let is_paused = |app: &App| Hands::is_in(app, pause::id().as_str());
    album.hands.waits_until("the pause is there", is_paused);
    album.take("pause")?;
    album.saves(|hands| hands.chooses("save"));
    album.hands.chooses("load");
    album.take("characters")?;
    album.hands.chooses("character");
    album.take("saves")?;
    album.hands.chooses("save");
    album.take("save")?;
    album.hands.chooses("rename");
    album.take("name")?;
    // Each question about a save is in the place of the one before it.
    album.goes_back_to(load::id_of_saves().as_str())?;
    album.hands.chooses("save");
    album.hands.waits(30);
    album.hands.chooses("delete");
    album.take("delete")?;
    album.goes_back_to(pause::id().as_str())?;
    album.hands.chooses("first-screen");
    album.take("leave")?;
    album.goes_back_to(pause::id().as_str())?;

    album.hands.chooses("settings");
    album.take("settings")?;
    let focus = |app: &App| app.world().resource::<Menus>().0.focus().cloned();
    for _ in 1..PAGES {
        let before = focus(&album.hands.app);
        album.hands.presses(KeyCode::PageDown);
        album.hands.waits(2);
        // Each page has options of its own, and on the last one nothing follows.
        if focus(&album.hands.app) == before {
            break;
        }
        album.take("settings")?;
    }
    album.goes_back_to("")?;
    album.hands.presses(KeyCode::F9);
    album.take_the_wait("wait-of-the-key")
}
