// SPDX-License-Identifier: GPL-3.0-only

//! The loading screen of a made-up game: when it begins, and at a door between two places.
//!
//! Joins every plugin group that [`nvengine_app::play`] wires, because what is loaded is known by one crate, where the player is by
//! another one, and what is on the screen by a third. Nothing is drawn. So what draws has a stand-in here, which asks for the files
//! of a place at the same moment, and the door is one, too: it says that the camera is elsewhere.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

#[path = "../examples/first_walk/hands.rs"]
#[expect(dead_code, reason = "some of it is for pictures")]
mod hands;
#[path = "../examples/first_walk/saltwell.rs"]
mod saltwell;
#[path = "../examples/first_walk/walk.rs"]
#[expect(dead_code, reason = "this test does not play the quest")]
mod walk;

use std::io::ErrorKind;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bevy::app::{App, Update};
use bevy::asset::Handle;
use bevy::ecs::change_detection::DetectChanges as _;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::image::Image;
use bevy::input::keyboard::KeyCode;
use bevy::math::Vec3;
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::TempDir;
use nvengine_app::{Journey, Names, Notes, Play};
use nvengine_assets::{AssetLoader, Loads, TextureKind};
use nvengine_input::{ActionId, InputPlugins};
use nvengine_looks::{Looks, LooksPlugins};
use nvengine_loop::{LoopPlugins, RunningGame, Stage};
use nvengine_settings::{SettingValue, Settings, SettingsPlugins};
use nvengine_testkit::places::village::Village;
use nvengine_testkit::places::{Place as _, Size};
use nvengine_ui::screens::loading::hints::{HINTS, actions};
use nvengine_ui::screens::{load, loading, start};
use nvengine_ui::{PlainText, Theme};
use nvengine_ui_bevy::{LoadingScreen, Menus};
use nvengine_world::{CameraSpace, CameraSystems, Cells};
use nvsim_testkit::id;
use nvsim_world::Space;

use hands::{FRAME, Hands};
use saltwell::{Saltwell, saltwell};

/// A cellar that is made up. Nothing of it is in the simulation.
fn cellar() -> Space {
    Space::Inside(id(0, 0x7C0))
}

/// The place behind the door, while the camera is there.
#[derive(Resource, Default)]
struct Behind(Option<Space>);

/// The files of the places that were seen. They stay, so they are known when somebody comes back.
#[derive(Resource, Default)]
struct Seen(Vec<Handle<Image>>);

fn go(behind: Res<'_, Behind>, mut camera: ResMut<'_, CameraSpace>) {
    if let Some(space) = behind.0 {
        camera.0 = Some(space);
    }
}

fn ask(
    camera: Res<'_, CameraSpace>,
    mut pictures: AssetLoader<'_, Image>,
    mut seen: ResMut<'_, Seen>,
) {
    let files: &[&str] = match camera.0 {
        None => return,
        Some(Space::Inside(_)) => &["textures/land/rock.dds", "textures/land/there is none.dds"],
        Some(_) => &["textures/land/grass.dds"],
    };
    for file in files {
        let picture = pictures.load(file, TextureKind::Colour);
        if !seen.0.contains(&picture) {
            seen.0.push(picture);
        }
    }
}

fn begin(home: &TempDir) -> (Hands, Saltwell) {
    let small = Size {
        cells_around: 1,
        pixels: 16,
    };
    let mut village = saltwell(small, Village::MORNING, home.path());
    let Names(names) = &mut village.play.names;
    for (space, name) in [(Village.space(), "Saltwell"), (cellar(), "The dry cellar")] {
        let (Space::World(form) | Space::Inside(form)) = space;
        names.insert(form, name.to_owned());
    }
    let mut hands = Hands::on(village.play.clone(), None);
    hands
        .app
        .init_resource::<Behind>()
        .init_resource::<Seen>()
        .add_systems(
            Update,
            (
                go.after(CameraSystems).before(Stage::Present),
                ask.after(Stage::Present),
            ),
        );
    (hands, village)
}

/// The loading screen as text, when it is there. The menus say only what is new, so it is asked once for each.
fn screen(app: &mut App) -> Option<String> {
    let mut text = PlainText::default();
    let mut menus = app.world_mut().resource_mut::<Menus>();
    if menus.0.top().map(|(_, menu)| menu) != Some(&loading::id()) {
        return None;
    }
    menus.0.show(&mut text, &Theme::CALM);
    Some(text.text().to_owned())
}

fn pending(app: &App) -> usize {
    app.world().resource::<Loads<Image>>().pending()
}

/// Lets frames pass until the loading screen is gone, however long the disk takes, and says for how many it was there.
fn until_it_is_gone(hands: &mut Hands) -> u32 {
    let mut frames = 0;
    while screen(&mut hands.app).is_some() {
        hands.waits(1);
        frames += 1;
        std::thread::yield_now();
    }
    // It went because everything is there, and only now the world comes out of the dark.
    assert_eq!(pending(&hands.app), 0);
    hands.waits_until("nothing of it is left", |app| {
        !app.world().resource::<LoadingScreen>().is_there()
    });
    frames
}

fn begins(hands: &mut Hands, entry: &str) {
    let first = start::id().to_string();
    hands.waits_until("the first screen is there", |app| Hands::is_in(app, &first));
    hands.chooses(entry);
    walk::goes_through_the_pages(hands);
}

#[test]
fn a_new_game_begins_behind_the_loading_screen() {
    let home = TempDir::new("arrive-new");
    let (mut hands, _village) = begin(&home);
    begins(&mut hands, "new-game");
    let shown = screen(&mut hands.app).unwrap();
    assert!(shown.contains("# Saltwell"), "{shown}");
    assert!(shown.contains("Next hint"), "{shown}");
    // Nothing that takes long begins before the player can see it.
    assert!(hands.game().is_none());
    let frames = until_it_is_gone(&mut hands);
    assert!(hands.game().is_some());
    assert!(Hands::is_in(&hands.app, ""));
    // Half a second at least.
    assert!(frames >= 30, "{frames}");
}

#[test]
fn the_loading_screen_goes_on_while_a_game_is_made() {
    let home = TempDir::new("arrive-made");
    let (mut hands, _village) = begin(&home);
    // The plugins of this game are read for as long as the test wants.
    let (begun, has_begun) = channel();
    let (goes_on, may_go_on) = channel();
    let both = Mutex::new((begun, may_go_on));
    let mut play = hands.app.world_mut().resource_mut::<Play>();
    let starts = Arc::clone(&play.starts);
    play.starts = Arc::new(move |grants| {
        let both = both.lock().unwrap();
        both.0.send(()).unwrap();
        both.1.recv().unwrap();
        starts(grants)
    });
    begins(&mut hands, "new-game");
    // Somebody plays, and nobody counts the frames.
    hands.app.insert_resource(TimeUpdateStrategy::Automatic);
    while has_begun.try_recv().is_err() {
        hands.waits(1);
    }
    let since = Instant::now();
    for _ in 0..30 {
        hands.waits(1);
        assert!(hands.game().is_none());
        assert!(hands.app.world().resource::<LoadingScreen>().covers());
    }
    // As many frames as there can be would only take time from the thread that makes the game.
    let shown = since.elapsed();
    assert!(shown >= Duration::from_millis(240), "{shown:?}");
    goes_on.send(()).unwrap();
    while hands.game().is_none() {
        hands.waits(1);
    }
    hands
        .app
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
    until_it_is_gone(&mut hands);
    assert!(Hands::is_in(&hands.app, ""));
}

#[test]
fn the_loading_screen_stays_until_the_first_ticks_need_no_file() {
    let home = TempDir::new("arrive-ready");
    let (mut hands, _village) = begin(&home);
    // The thread that reads the models of the game beforehand gets them when the test wants.
    let (goes_on, may_go_on) = channel::<()>();
    let may_go_on = Arc::new(Mutex::new(may_go_on));
    let mut play = hands.app.world_mut().resource_mut::<Play>();
    let starts = Arc::clone(&play.starts);
    play.starts = Arc::new(move |grants| {
        let may_go_on = Arc::clone(&may_go_on);
        let game = starts(grants)?.with_models(move |_| {
            if std::thread::current().name() == Some("ahead") {
                // It is an error as soon as the test has let go.
                let _ = may_go_on.lock().unwrap().recv();
            }
            Err(ErrorKind::NotFound.into())
        });
        Ok(game)
    });
    begins(&mut hands, "new-game");
    // Somebody plays, so frames have a limit.
    hands.app.insert_resource(TimeUpdateStrategy::Automatic);
    let is_there = |app: &App| app.world().resource::<LoadingScreen>().is_there();
    while hands.game().is_none() {
        hands.waits(1);
    }
    // Nothing else is missing after so long.
    let since = Instant::now();
    while since.elapsed() < Duration::from_millis(1500) {
        hands.waits(1);
        assert!(is_there(&hands.app), "after {:?}", since.elapsed());
    }
    assert_eq!(pending(&hands.app), 0);
    drop(goes_on);
    while is_there(&hands.app) {
        hands.waits(1);
        std::thread::yield_now();
    }
    let made = |hands: &Hands| hands.game().map(RunningGame::made_in_ticks);
    let before = made(&hands);
    hands
        .app
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
    hands.waits(60);
    assert_eq!(made(&hands), before);
}

#[test]
fn a_door_opens_the_loading_screen_until_the_place_behind_it_is_there() {
    let home = TempDir::new("arrive-door");
    let (mut hands, _village) = begin(&home);
    begins(&mut hands, "new-game");
    until_it_is_gone(&mut hands);
    hands.waits(60);
    assert_eq!(screen(&mut hands.app), None);

    let go = |hands: &mut Hands, space| {
        hands.app.world_mut().resource_mut::<Behind>().0 = space;
        // It is dark in the frame in which the door opens, and the screen is there in the next one.
        hands.waits(1);
        assert_eq!(screen(&mut hands.app), None);
        let is_there = hands.app.world().resource::<LoadingScreen>().is_there();
        hands.waits(1);
        let shown = screen(&mut hands.app);
        assert_eq!(shown.is_some(), is_there);
        shown
    };
    let shown = go(&mut hands, Some(cellar())).unwrap();
    assert!(shown.contains("# The dry cellar"), "{shown}");
    assert!(shown.contains("January 2000"), "{shown}");
    until_it_is_gone(&mut hands);

    // Its files are known now, and so are those of the village: both places are there at once.
    assert_eq!(go(&mut hands, None), None);
    assert_eq!(go(&mut hands, Some(cellar())), None);
}

#[test]
fn whoever_goes_far_waits_behind_the_loading_screen_until_the_place_is_ready() {
    let home = TempDir::new("arrive-far");
    let (mut hands, _village) = begin(&home);
    begins(&mut hands, "new-game");
    until_it_is_gone(&mut hands);
    hands.waits(2);
    let is_ready = |hands: &mut Hands| {
        let mut journey = hands.app.world_mut().resource_mut::<Journey>();
        journey.is_ready_for(cellar(), Vec3::X * 10.0)
    };
    // Every frame of this test is as long as it says, so nothing comes in portions and nobody waits.
    assert!(is_ready(&mut hands));

    hands.app.insert_resource(TimeUpdateStrategy::Automatic);
    hands.waits(2);
    assert!(!is_ready(&mut hands));
    let begun = Instant::now();
    while !is_ready(&mut hands) {
        hands.waits(1);
        assert!(begun.elapsed() < Duration::from_secs(60), "it never is");
    }
    // Nobody sees the world any more when he is sent, and the loading screen stays until the new place is there.
    assert!(hands.app.world().resource::<LoadingScreen>().covers());
    assert!(screen(&mut hands.app).is_some());
    hands.waits(5);
    assert!(screen(&mut hands.app).is_some());
    hands.app.world_mut().resource_mut::<Behind>().0 = Some(cellar());
    // The curtain opens by the clock, and by the real one that is more frames than anybody waits for.
    hands
        .app
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
    until_it_is_gone(&mut hands);
}

fn saves(hands: &mut Hands) {
    walk::pauses_and(hands, "save");
    hands.waits_until("the game is saved", |app| {
        let notes = app.world().resource::<Notes>();
        notes.texts().any(|text| text.contains("Game saved"))
    });
}

#[test]
fn a_load_keeps_the_land_that_is_there() {
    let home = TempDir::new("arrive-loaded");
    let (mut hands, _village) = begin(&home);
    begins(&mut hands, "new-game");
    until_it_is_gone(&mut hands);
    let land = |hands: &Hands| hands.app.world().resource_ref::<Cells>().last_changed();
    let tick = |hands: &Hands| hands.app.world().resource::<RunningGame>().world().tick();
    let before = land(&hands);
    saves(&mut hands);
    hands.presses(KeyCode::Escape);
    hands.waits(300);
    let played = tick(&hands);
    walk::pauses_and(&mut hands, "load");
    walk::goes_through_the_pages(&mut hands);
    until_it_is_gone(&mut hands);
    // It is the game of the save again.
    assert!(tick(&hands) < played);
    assert_eq!(land(&hands), before);
}

#[test]
fn a_save_that_cannot_be_read_leads_back_to_where_it_was_chosen() {
    let home = TempDir::new("arrive-broken");
    let (mut hands, _village) = begin(&home);
    begins(&mut hands, "new-game");
    until_it_is_gone(&mut hands);
    saves(&mut hands);
    drop(hands);
    // What it says about itself is whole, so it is in the list. The state behind that is not.
    let folders = std::fs::read_dir(home.path().join("saves")).unwrap();
    let files = folders.flat_map(|folder| std::fs::read_dir(folder.unwrap().path()).unwrap());
    for file in files {
        let file = file.unwrap().path();
        let mut bytes = std::fs::read(&file).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        std::fs::write(file, bytes).unwrap();
    }

    let (mut hands, _village) = begin(&home);
    begins(&mut hands, "load");
    assert!(screen(&mut hands.app).is_some());
    until_it_is_gone(&mut hands);
    assert!(hands.game().is_none());
    let notes = hands.app.world().resource::<Notes>();
    assert!(
        notes.texts().any(|text| text.contains("cannot be loaded")),
        "{notes:?}"
    );
    // The player can take another save, or go back to the first screen.
    for page in [load::id_of_save(), load::id_of_saves(), load::id()] {
        assert!(Hands::is_in(&hands.app, &page.to_string()), "{page}");
        hands.chooses("back");
        hands.waits(2);
    }
    assert!(Hands::is_in(&hands.app, &start::id().to_string()));
}

#[test]
fn every_line_of_the_looks_is_about_a_setting_of_a_game() {
    let home = TempDir::new("arrive-looks");
    let (hands, _village) = begin(&home);
    let mut looks = App::new();
    looks.add_plugins((SettingsPlugins, LoopPlugins, InputPlugins, LooksPlugins));
    let table = looks.world().resource::<Looks>().table();
    let faults = table.faults(hands.app.world().resource::<Settings>());
    // A crate that does not know the looks is known there by the name of its setting alone.
    assert_eq!(faults, []);
}

#[test]
fn every_action_and_every_setting_of_a_hint_is_there_in_a_game() {
    let home = TempDir::new("arrive-hints");
    let (hands, _village) = begin(&home);
    let settings = hands.app.world().resource::<Settings>();
    let all: Vec<_> = HINTS.iter().flat_map(|hint| actions(hint.text)).collect();
    assert!(all.len() >= 4, "{all:?}");
    for action in all {
        let keys = settings.value(&ActionId::new(action).setting_name());
        // Whoever changes the name of an action changes the hint, or no player ever sees it.
        assert!(
            matches!(keys, Some(SettingValue::Text(keys)) if keys.contains("key:")),
            "{action}: {keys:?}"
        );
    }
    // And a hint about a setting is there only when a player can find that setting.
    let of_a_setting = HINTS.iter().map(|hint| hint.from);
    let of_a_setting = of_a_setting.filter(|from| from.contains('.') && !from.contains('/'));
    let none: Vec<_> = of_a_setting
        .filter(|name| settings.value(name).is_none())
        .collect();
    assert_eq!(none, Vec::<&str>::new());
}
