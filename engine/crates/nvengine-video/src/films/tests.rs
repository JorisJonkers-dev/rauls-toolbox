// SPDX-License-Identifier: GPL-3.0-only

//! Films in the engine, with made-up files, devices and sounds, and with a time that the test makes.

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};

use bevy::ecs::entity::Entity;
use bevy::ecs::message::Messages;
use bevy::input::ButtonState;
use bevy::input::gamepad::{GamepadButton, GamepadButtonChangedEvent, GamepadEvent};
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
use bevy::input::mouse::{MouseButton, MouseButtonInput};
use bevy::time::{TimePlugin, TimeUpdateStrategy};
use nvdata_testkit::TempDir;
use nvengine_assets::{AssetPlugins, AssetSource, Layers};
use nvengine_audio::{AudioPlugins, Ear, SoundBackend, SoundFile, Speaker, VoiceState};
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_settings::SettingsPlugins;
use nvengine_ui::PlayerId;
use nvengine_ui_bevy::{Menus, MenusPlugin, Playing, open_pause};
use nvengine_world::WorldPlugins;
use nvsim_core::{CommandSource, Grants};
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{Plugins, object, schema};
use nvsim_time::stores::pause::{PAUSE, is_paused};

use super::*;
use crate::colours::{ColourFilm, FIELDS};
use crate::files::tests::Made;
use crate::player::tests::Device;
use crate::source::{FilmInfo, Piece};
use crate::world::tell as pause;

/// A sound device that is made up. It plays live sounds as far as the test says.
#[derive(Clone, Default)]
struct Room(Arc<Mutex<Plays>>);

#[derive(Default)]
struct Plays {
    film: Option<(VoiceId, Device, Duration)>,
    others: usize,
    stopped: Vec<VoiceId>,
}

impl SoundBackend for Room {
    fn start(
        &mut self,
        voice: VoiceId,
        file: &SoundFile,
        _: VoiceState,
        _: bool,
    ) -> Result<(), String> {
        let mut room = self.0.lock().unwrap();
        match file.live() {
            Some(live) => room.film = Some((voice, Device::new(Arc::clone(live)), Duration::ZERO)),
            None => room.others += 1,
        }
        Ok(())
    }

    fn change(&mut self, _: VoiceId, _: VoiceState) {}

    fn stop(&mut self, voice: VoiceId) {
        let mut room = self.0.lock().unwrap();
        room.film.take_if(|(film, ..)| *film == voice);
        room.stopped.push(voice);
    }

    fn ended(&mut self) -> Vec<VoiceId> {
        Vec::new()
    }

    fn position(&self, voice: VoiceId) -> Option<Duration> {
        let room = self.0.lock().unwrap();
        let film = room.film.as_ref().filter(|(film, ..)| *film == voice);
        film.map(|(.., at)| *at)
    }

    fn listen(&mut self, _: Ear) {}
}

/// Reads any file as the film of coloured fields, and tells when a film lets go of it.
struct Colours(Mutex<Sender<()>>);

struct Read {
    film: ColourFilm,
    _file: Box<dyn crate::FilmBytes>,
    goes: Sender<()>,
}

impl Drop for Read {
    fn drop(&mut self) {
        // At the end of a test nobody asks any more.
        let _ = self.goes.send(());
    }
}

impl FilmSource for Read {
    fn info(&self) -> FilmInfo {
        self.film.info()
    }

    fn next(&mut self, now: Duration) -> Result<Option<Piece>, String> {
        self.film.next(now)
    }
}

impl FilmReader for Colours {
    fn ending(&self) -> &'static str {
        "colours"
    }

    fn open(&self, file: FilmFile) -> Result<Box<dyn FilmSource>, String> {
        Ok(Box::new(Read {
            film: ColourFilm::new([16, 9], &FIELDS[..3]),
            _file: file.open()?,
            goes: self.0.lock().unwrap().clone(),
        }))
    }
}

const COLOURS: &str = "video/made up.colours";

struct Played {
    app: App,
    room: Room,
    /// Gets an answer when a film lets go of its file.
    goes: Receiver<()>,
    over: Vec<(FilmId, FilmEnd)>,
}

const fn ms(count: u64) -> Duration {
    Duration::from_millis(count)
}

fn played(plugins: impl FnOnce(&mut App)) -> Played {
    let mut app = App::new();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(ms(20)));
    plugins(&mut app);
    app.add_plugins(FilmsPlugin);
    let (sender, goes) = channel();
    let mut films = app.world_mut().resource_mut::<Films>();
    films.add_reader(Colours(Mutex::new(sender)));
    films.use_files(
        Made::default()
            .with(COLOURS, *b"")
            .with("video/broken.film", *b"[[slide]]\nseconds = \"long\"")
            .with("video/other.bik", *b"")
            .with("video/short.film", *b"[[slide]]\nseconds = 0.3\nfade = 0.0"),
    );
    let room = Room::default();
    if let Some(mut speaker) = app.world_mut().get_resource_mut::<Speaker>() {
        speaker.switch_to(room.clone());
    }
    Played {
        app,
        room,
        goes,
        over: Vec::new(),
    }
}

/// A game in which the player may pause the world.
fn game() -> RunningGame {
    let plugins = Plugins::new(&[("Base.esm", &[], &[object(7)])]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new().with(CommandSource::Input, nvsim_time::RUN),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    RunningGame::new(started.unwrap().0)
}

/// The engine with everything that a film has to do with, but nothing that draws.
fn engine() -> Played {
    let mut played = played(|app| {
        app.add_plugins((
            SettingsPlugins,
            LoopPlugins,
            InputPlugins,
            MirrorPlugins,
            WorldPlugins,
        ))
        .add_plugins((AssetPlugins, AudioPlugins))
        .add_plugins(MenusPlugin {
            player: PlayerId(0),
        });
    });
    played.app.finish();
    // What the player does counts from the next frame on.
    played.frame(ms(20));
    played.frame(ms(20));
    played
}

impl Played {
    fn films(&mut self) -> bevy::ecs::change_detection::Mut<'_, Films> {
        self.app.world_mut().resource_mut::<Films>()
    }

    fn play(&mut self, path: &str) -> FilmId {
        self.films().play(FilmRequest::new(path))
    }

    /// A frame after this much time, in which the sound went on as well. The thread of the film was fast enough.
    fn frame(&mut self, passed: Duration) {
        self.films().settle();
        if let Some((_, device, at)) = &mut self.room.0.lock().unwrap().film {
            *at = device.play(passed);
        }
        self.app
            .insert_resource(TimeUpdateStrategy::ManualDuration(passed));
        self.app.update();
        let mut over = self.app.world_mut().resource_mut::<Messages<FilmOver>>();
        self.over
            .extend(over.drain().map(|over| (over.id, over.end)));
    }

    fn frames(&mut self, count: usize) {
        (0..count).for_each(|_| self.frame(ms(20)));
    }

    /// The films that are over since the last time.
    fn over(&mut self) -> Vec<(FilmId, FilmEnd)> {
        std::mem::take(&mut self.over)
    }

    /// The number of the field that is seen.
    fn field(&self) -> Option<usize> {
        let seen = self.app.world().resource::<Films>().seen()?;
        let pixels = seen.frame?.picture.pixels();
        FIELDS
            .iter()
            .position(|field| pixels.starts_with(&field.colour))
    }

    /// Whether the player is told to press again.
    fn asks(&self) -> bool {
        let seen = self.app.world().resource::<Films>().seen();
        seen.is_some_and(|seen| seen.asks)
    }

    /// Presses something and lets it go in the next frame.
    fn press(&mut self, press: Press) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            let (window, world) = (Entity::PLACEHOLDER, self.app.world_mut());
            match press {
                Press::Key(key_code) => {
                    world.write_message(KeyboardInput {
                        key_code,
                        logical_key: Key::Character("x".into()),
                        state,
                        text: None,
                        repeat: false,
                        window,
                    });
                }
                Press::Mouse(button) => {
                    world.write_message(MouseButtonInput {
                        button,
                        state,
                        window,
                    });
                }
                Press::Pad(button) => {
                    let value = if state == ButtonState::Pressed {
                        1.0
                    } else {
                        0.0
                    };
                    let change = GamepadButtonChangedEvent::new(window, button, state, value);
                    world.write_message(GamepadEvent::Button(change));
                }
            }
            self.frame(ms(20));
            if state == ButtonState::Pressed {
                // No menu below the film gets it, also not the one that ends the film.
                assert_eq!(*self.app.world().resource::<Hands>(), Hands::default());
                let steps = self.app.world().resource::<MenuSteps>();
                assert_eq!(steps.0, []);
            }
        }
    }

    fn context(&self) -> InputContext {
        self.app.world().resource::<Controls>().context()
    }

    /// Somebody else than a film pauses the world, or lets it go on.
    fn pause(&mut self, on: bool) {
        let mut game = self.app.world_mut().resource_mut::<RunningGame>();
        let next = game.next_tick();
        pause(&mut game, next, on);
    }

    fn rests(&self) -> bool {
        let game = self.app.world().resource::<RunningGame>();
        is_paused(game.world().stores().get(PAUSE))
    }

    fn menu_is_open(&self) -> bool {
        self.app.world().resource::<Menus>().0.is_open()
    }
}

#[derive(Debug, Clone, Copy)]
enum Press {
    Key(KeyCode),
    Mouse(MouseButton),
    Pad(GamepadButton),
}

/// The time that a file has to be let go of. The thread of the film does it when it has a moment.
const SOON: Duration = Duration::from_secs(4);

#[test]
fn what_is_seen_and_what_is_heard_belong_together_also_after_a_frame_that_took_too_long() {
    let mut played = engine();
    let film = played.play(COLOURS);
    let (mut compared, mut over) = (0, Vec::new());
    for number in 0..200 {
        played.frame(if number == 60 { ms(430) } else { ms(20) });
        over.extend(played.over());
        if !over.is_empty() {
            break;
        }
        let room = Arc::clone(&played.room.0);
        let room = room.lock().unwrap();
        let Some((_, device, at)) = &room.film else {
            continue;
        };
        // Away from a change, so that the tones of one field fill what is listened to.
        if (120..940).contains(&(at.as_millis() % 1000)) {
            assert_eq!(played.field(), device.field(), "at {at:?}");
            compared += 1;
        }
    }
    assert_eq!(over, [(film, FilmEnd::Whole)]);
    assert!(compared > 90, "{compared} frames were compared");
}

#[test]
fn the_first_press_asks_and_the_second_one_ends_it_with_every_device() {
    let mut played = engine();
    played.app.insert_resource(game());
    played.frames(2);
    for press in [
        Press::Key(KeyCode::Escape),
        Press::Key(KeyCode::Space),
        Press::Mouse(MouseButton::Left),
        Press::Pad(GamepadButton::South),
        Press::Pad(GamepadButton::Start),
    ] {
        let film = played.play(COLOURS);
        played.frames(5);
        assert_eq!(played.context(), InputContext::Film);
        assert!(played.field().is_some() && !played.asks(), "{press:?}");
        played.press(press);
        assert!(played.asks() && played.over().is_empty(), "{press:?}");
        // The thread still has the file, and somebody plays the sound.
        assert!(played.goes.try_recv().is_err());
        assert!(played.room.0.lock().unwrap().film.is_some());

        played.press(press);
        assert_eq!(played.over(), [(film, FilmEnd::Ended)]);
        played.goes.recv_timeout(SOON).expect("the file is let go");
        let room = std::mem::take(&mut *played.room.0.lock().unwrap());
        assert!(room.film.is_none() && !room.stopped.is_empty());
        // Neither press opened the pause of the game, and the player plays again.
        assert!(!played.menu_is_open());
        assert_eq!(played.context(), InputContext::Play);
    }
    // Two keys in one frame are one press.
    let film = played.play(COLOURS);
    played.frames(3);
    let acts = Acts(vec![Act::Change(id(), ActionChange::Pressed); 2]);
    assert!(!played.films().on.as_mut().unwrap().hear(&acts));
    assert!(played.films().on.as_mut().unwrap().hear(&acts));
    played.films().end(film);
    played.frame(ms(20));
    assert_eq!(played.over(), [(film, FilmEnd::Ended)]);
    // One that comes late is a first one again.
    played.play(COLOURS);
    played.frames(3);
    played.press(Press::Key(KeyCode::Enter));
    let film_waits = |films: &mut Films| films.on.as_mut().unwrap().asks = Duration::from_millis(1);
    film_waits(&mut played.films());
    played.frame(ms(20));
    assert!(!played.asks());
    played.press(Press::Key(KeyCode::Enter));
    assert!(played.asks() && played.over().is_empty());
}

#[test]
fn a_film_that_a_script_forbids_to_end_ends_only_by_itself_or_by_the_engine() {
    let mut played = engine();
    let request = crate::names::of_a_script("made up.colours", None);
    let film = played.films().play(request);
    played.frames(5);
    for _ in 0..3 {
        played.press(Press::Key(KeyCode::Escape));
    }
    assert!(played.field().is_some() && !played.asks());
    played.films().end(film);
    played.frame(ms(20));
    assert_eq!(played.over(), [(film, FilmEnd::Ended)]);
}

#[test]
fn a_film_that_is_missing_unknown_or_damaged_costs_nothing_and_the_next_one_is_shown() {
    let mut played = engine();
    let names = [
        "video/none.film",
        "video/other.bik",
        "../made up.colours",
        "video/broken.film",
    ];
    let bad = names.map(|name| played.play(name));
    let good = played.play("video/short.film");
    played.frames(60);
    let over = played.over();
    let refused = |end: &FilmEnd| matches!(end, FilmEnd::Refused(_));
    let ids: Vec<_> = over.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, [&bad[..], &[good]].concat());
    assert!(over[..4].iter().all(|(_, end)| refused(end)), "{over:?}");
    assert_eq!(over[4].1, FilmEnd::Whole);
    let why = |number: usize| format!("{:?}", over[number].1);
    assert!(why(0).contains("no such file") && why(1).contains("nothing reads"));
    assert!(why(3).contains("line 2"));
    assert_eq!(played.context(), InputContext::Play);
    assert!(!played.films().is_on());
}

#[test]
fn whoever_asks_for_one_film_too_many_hears_that_it_is_left_out() {
    let mut played = engine();
    let films: Vec<_> = (0..=MOST_WAITING).map(|_| played.play(COLOURS)).collect();
    played.frame(ms(20));
    let [(film, FilmEnd::Refused(why))] = &*played.over() else {
        panic!("one is left out");
    };
    assert_eq!(film, films.last().unwrap());
    assert!(why.contains("too many"));
}

#[test]
fn the_world_rests_while_a_film_is_on_and_goes_on_after_it() {
    let mut played = engine();
    // A film before the game keeps the world at rest that begins during it.
    let film = played.play(COLOURS);
    played.frames(2);
    played.app.insert_resource(game());
    played.frames(2);
    assert!(played.rests());
    played.films().end(film);
    played.frames(2);
    assert!(!played.rests());

    // The film holds it also when somebody lets it go on, as another game that is loaded would.
    let film = played.play(COLOURS);
    played.frames(4);
    assert!(played.rests());
    played.pause(false);
    played.frames(4);
    assert!(played.rests());
    played.films().end(film);
    played.frames(2);
    assert!(!played.rests());

    // Who had paused it goes on with that afterwards.
    played.pause(true);
    played.frames(2);
    assert!(played.rests());
    played.play("video/short.film");
    played.frames(30);
    assert_eq!(played.over().len(), 3);
    assert!(played.rests());
}

#[test]
fn a_menu_that_opens_during_a_film_waits_for_it_and_hears_nothing() {
    let mut played = engine();
    let film = played.play(COLOURS);
    played.frames(3);
    let playing = played.app.world().resource::<Playing>().clone();
    open_pause(
        &mut played.app.world_mut().resource_mut::<Menus>(),
        &playing,
    );
    played.frame(ms(20));
    // It would close by this.
    played.press(Press::Key(KeyCode::Escape));
    assert!(played.menu_is_open());
    assert_eq!(played.context(), InputContext::Film);
    played.films().end(film);
    played.frames(2);
    assert_eq!(played.context(), InputContext::Menu);
    assert!(played.menu_is_open());
}

#[test]
fn a_film_needs_neither_sounds_nor_menus_nor_a_game() {
    let mut played = played(|app| {
        app.add_plugins((TimePlugin, SettingsPlugins));
    });
    let first = played.play(COLOURS);
    let [second, third] = [(); 2].map(|()| played.play("video/short.film"));
    played.films().end(second);
    played.frames(250);
    let over = played.over();
    let ended = (second, FilmEnd::Ended);
    let whole = [first, third].map(|film| (film, FilmEnd::Whole));
    assert_eq!(over, [ended, whole[0].clone(), whole[1].clone()]);
}

#[test]
fn a_mod_can_bring_its_own_film_in_the_place_of_ours() {
    let mut played = engine();
    let folder = TempDir::new("films-of-a-mod");
    std::fs::create_dir(folder.path().join("video")).unwrap();
    let file = folder.path().join("video").join("short.film");
    std::fs::write(
        file,
        "[[slide]]\nseconds = 9.0\nfade = 0.0\nwords = \"mine\"",
    )
    .unwrap();
    let layers = Layers {
        folders: vec![("Mine".to_owned(), folder.path().to_owned())],
        ..Layers::default()
    };
    let files = GameFiles(Arc::new(AssetSource::mount(&layers)));
    played.app.insert_resource(files);
    played.play("Video/Short.film");
    played.frames(4);
    let words = |played: &Played| {
        let seen = played.app.world().resource::<Films>().seen();
        seen.and_then(|seen| seen.frame?.words.clone())
    };
    assert_eq!(words(&played).as_deref(), Some("mine"));
    // What the mod does not have is that of the engine.
    let ours = played.play("films/none.film");
    played.films().end(ours);
    played.frame(ms(20));
    assert_eq!(played.over(), [(ours, FilmEnd::Ended)]);
}
