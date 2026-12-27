// SPDX-License-Identifier: GPL-3.0-only

//! Shows the menus: the first screen, the pause and the settings of the engine in the looks of both games, and a menu of a
//! made-up mod, over a made-up world. No game and no file of one is needed, and whoever has a game can see its own menus.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-ui-bevy --example menus`. With words after `--` it writes
//! pictures; [`HELP`] has them.

mod bells;
mod made_up;
mod pictures;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use bevy::a11y::AccessibilityPlugin;
use bevy::app::{App, AppExit, Startup, Update};
use bevy::ecs::message::MessageReader;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::{Quat, Vec2, Vec3};
use bevy::window::Window;
use bevy::winit::WinitPlugin;
use nvdata_testkit::TempDir;
use nvengine_app::EnginePlugins;
use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers};
use nvengine_loop::RunningGame;
use nvengine_render_wgpu::{Target, WgpuPlugins, adapter};
use nvengine_settings::{SettingValue, Settings, SettingsFile, use_file};
use nvengine_sky::{Civil, SkyTime};
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::{Hills, Place, Size, Street, hills};
use nvengine_ui::screens::pause::{self, Here, May, Quest, Saved};
use nvengine_ui::screens::start::{self, LastSave, SavedAt};
use nvengine_ui::{Game, Moon, Owner, PlayerId, UiRequest, When};
use nvengine_ui_bevy::{
    Answered, LOOK, MenuSystems, Menus, Pictures, Playing, UiPlugins, open_start,
};
use nvengine_world::CameraSpace;

const HELP: &str = "\
Without words: a window that begins with the first screen.
--look new-vegas|fallout-3|original|plain   the look of the menus for this run, which keeps nothing that you choose in it. Without it the look
                                   is the one that you chose in the settings, and first that of New Vegas; for pictures those of both games
--files                            a made-up game with menu files of its own, and a mod that adds a button to its menus
--data <folder>                    the menus out of the data folder of a game that you have, for the look of that game. Nothing in it is changed.
                                   Pictures of it show the work of others, so they are for you alone
--pictures <folder>                a picture of every menu for screens of 16:9, 21:9 and 4:3 instead of a window";

/// The looks by the words of the setting, and which game they are of.
const LOOKS: [(&str, Game); 4] = [
    ("new-vegas", Game::NewVegas),
    ("fallout-3", Game::Fallout3),
    ("original", Game::NewVegas),
    ("plain", Game::NewVegas),
];

/// The moon of these days, a little before the first quarter.
const MOON: Moon = Moon {
    lit: 38,
    grows: true,
};

/// A look of the menus.
type Look = (&'static str, Game);

fn main() -> ExitCode {
    let words = Words::read(std::env::args_os().skip(1));
    let Some(Words { look, from, folder }) = words else {
        eprintln!("{HELP}");
        return ExitCode::FAILURE;
    };
    let Some(adapter) = adapter() else {
        eprintln!(
            "There is nothing to draw with: no graphics driver for Vulkan, DirectX 12 or Metal was found."
        );
        return ExitCode::FAILURE;
    };
    println!("Drawing with {adapter}.");
    match folder {
        None => window(look, &from),
        Some(folder) => {
            let looks = look.map_or_else(|| LOOKS[..2].to_vec(), |look| vec![look]);
            pictures::write(&folder, &looks, &from)
        }
    }
}

/// Where the menu files come from.
#[derive(Debug, Default, PartialEq)]
enum From {
    /// There are none.
    #[default]
    Nowhere,
    /// They are made up.
    MadeUp,
    /// Out of this data folder.
    Game(PathBuf),
}

/// What the words on the command line say.
#[derive(Debug, Default, PartialEq)]
struct Words {
    look: Option<Look>,
    /// Whether the game has menu files.
    from: From,
    /// Where the pictures go, when there are to be any.
    folder: Option<PathBuf>,
}

impl Words {
    /// Nothing when they are not understood.
    fn read(mut words: impl Iterator<Item = std::ffi::OsString>) -> Option<Self> {
        let mut all = Self::default();
        while let Some(word) = words.next() {
            if word == "--files" {
                all.from = From::MadeUp;
            } else if word == "--data" {
                all.from = From::Game(words.next()?.into());
            } else if word == "--look" {
                let next = words.next()?;
                all.look = Some(*LOOKS.iter().find(|(name, _)| next == *name)?);
            } else if word == "--pictures" {
                all.folder = Some(words.next()?.into());
            } else {
                return None;
            }
        }
        Some(all)
    }
}

/// Whoever begins or loads a game is in the village. There is only that one here.
fn goes_into_the_village(
    mut answers: MessageReader<'_, '_, Answered>,
    mut menus: ResMut<'_, Menus>,
) {
    for Answered(answer) in answers.read() {
        let wish = start::Wish::of(answer);
        let goes = matches!(
            wish,
            Some(start::Wish::GoOn | start::Wish::NewGame | start::Wish::Load)
        );
        if goes
            && let Err(why) = menus
                .0
                .handle(&Owner::Engine, UiRequest::Close(start::id()))
        {
            eprintln!("The first screen: {why}");
        }
    }
}

/// When it is in the village.
fn morning() -> Civil {
    Civil::new(2281, 10, 19, 9.5 * 3600.0).expect("it is a date")
}

/// A day and a clock as the menus say them.
fn when(at: Civil) -> When {
    let minute = at.seconds() / 60.0;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a day has fewer than 1440 minutes"
    )]
    let minute = minute as u16;
    let small = |number: u16| u8::try_from(number).unwrap_or_default();
    When {
        year: u32::try_from(at.year()).unwrap_or_default(),
        month: at.month(),
        day: at.day(),
        weekday: None,
        hour: small(minute / 60),
        minute: small(minute % 60),
    }
}

/// What this program says about its game. There is none to save, so nobody follows those entries of the pause.
///
/// All of it is made up here, as the village is: what the simulation of the engine does not have yet, such as a level, is not
/// in the menus of the engine itself.
fn playing(played: Game) -> Playing {
    let here = Here {
        place: Some("Saltwell".to_owned()),
        when: Some(when(morning())),
        moon: Some(MOON),
        weather: Some("clear".to_owned()),
        quest: Some(Quest {
            name: "The Well at Noon".to_owned(),
            goals: vec![
                ("Ask Ada why the bell is silent".to_owned(), true),
                ("Look at the rope in the tower".to_owned(), true),
                ("Find someone who can splice a rope".to_owned(), false),
            ],
        }),
        health: Some([164, 200]),
        action_points: Some([88, 110]),
        level: Some((14, [3_400, 5_100])),
    };
    let last_save = LastSave {
        picture: None,
        place: "Saltwell, the bell tower".to_owned(),
        when: here.when,
        moon: here.moon,
        level: Some(14),
        played: Some(Duration::from_mins(18 * 60 + 42)),
        saved: Some(SavedAt {
            days_ago: 1,
            clock: [23, 14],
        }),
    };
    Playing {
        game: played,
        name: "The bells of Saltwell".to_owned(),
        line: "A story of three towns and one well".to_owned(),
        mods: Some(2),
        saves: Some(12),
        last_save: Some(last_save),
        saved: Saved::Until(Duration::from_mins(12)),
        here,
        at_the_start: start::Can {
            go_on: May::Yes,
            new_game: May::Yes,
            load: May::Yes,
            ..start::Can::default()
        },
        in_the_pause: pause::Can {
            save: May::Yes,
            load: May::Yes,
            ..pause::Can::default()
        },
        ..Playing::default()
    }
}

/// An app with the engine and its menus, and the folders with the files of the game and of a mod, which go when it is dropped.
struct Shown {
    app: App,
    _folders: [TempDir; 2],
}

/// The archives of a game, in the order of their names.
fn archives(data: &Path) -> Vec<PathBuf> {
    let all = std::fs::read_dir(data).into_iter().flatten().flatten();
    let is_one = |path: &PathBuf| {
        path.extension()
            .is_some_and(|kind| kind.eq_ignore_ascii_case("bsa"))
    };
    let mut all: Vec<_> = all.map(|file| file.path()).filter(is_one).collect();
    all.sort();
    all
}

/// The engine in a made-up village with its menus and the mod, and with menu files from where `from` says. It keeps the settings
/// in this folder.
fn show(target: Target, settings: &Path, look: Option<Look>, from: &From) -> Shown {
    let mut app = App::new();
    if matches!(target, Target::Window(_)) {
        app.add_plugins((AccessibilityPlugin, WinitPlugin::default()));
        #[cfg(feature = "controller")]
        app.add_plugins(bevy::gilrs::GilrsPlugin);
    }
    let world = MadeUpWorld::of(&[&Hills, &Street]).size(Size {
        cells_around: 4,
        pixels: 512,
    });
    let folder = TempDir::new("menus-world");
    let archive = folder.path().join("Made Up.bsa");
    std::fs::write(&archive, world.archive()).expect("the folder can be written");
    let of_a_mod = TempDir::new("menus-mod");
    let named = |name: &str, folder: &TempDir| (name.to_owned(), folder.path().to_owned());
    let mut layers = Layers {
        folders: vec![named("Game", &folder), named("Bells", &of_a_mod)],
        archives: vec![archive],
        ..Layers::default()
    };
    if let From::Game(data) = from {
        layers.folders[0].1.clone_from(data);
        layers.archives = archives(data).into_iter().chain(layers.archives).collect();
    }
    let game = look.map_or(Game::NewVegas, |(_, played)| played);
    if *from == From::MadeUp {
        app.insert_resource(made_up::write(game, folder.path(), of_a_mod.path()));
    }
    app.add_plugins((EnginePlugins, AssetPlugins, WgpuPlugins(target)))
        .insert_resource(RunningGame::new(world.start()))
        .insert_resource(GameFiles(Arc::new(AssetSource::mount(&layers))))
        .insert_resource(CameraSpace(Some(Street.space())))
        .insert_resource(looks_at_the_village())
        .add_plugins(UiPlugins {
            player: PlayerId(0),
        })
        .insert_resource(playing(game));
    app.insert_resource(SkyTime(Some(morning())));
    use_settings(&mut app, settings, look);
    let pictures = Path::new(env!("CARGO_MANIFEST_DIR"));
    let pictures = pictures.join("assets").join("pictures");
    app.world_mut().resource_mut::<Pictures>().read(&pictures);
    bells::add(&mut app);
    app.add_systems(Update, goes_into_the_village.in_set(MenuSystems::Follow));
    Shown {
        app,
        _folders: [folder, of_a_mod],
    }
}

/// Reads what the player chose from this folder, and keeps there what he chooses from now on. A look that the words name counts
/// also when another one was chosen, and for this run only, so then nothing is kept.
fn use_settings(app: &mut App, folder: &Path, look: Option<Look>) {
    let file = SettingsFile::new(folder);
    let Some((word, _)) = look else {
        return use_file(app, file);
    };
    let mut settings = app.world_mut().resource_mut::<Settings>();
    if let Err(why) = file.read(&mut settings) {
        eprintln!("The settings: {why}");
    }
    let value = match word {
        "plain" | "original" => word,
        _ => "auto",
    };
    let set = settings.set(LOOK.name(), SettingValue::Text(value.to_owned()));
    set.expect("it is one of the looks");
}

/// From the hill south of the village, in the morning.
fn looks_at_the_village() -> impl Resource {
    let mut camera = Street.stands()[0].camera();
    let from = Vec2::new(-4.0, -92.0);
    camera.place = Vec3::new(from.x, hills::height(from) + 5.0, -from.y);
    camera.rotation = Quat::from_rotation_y(0.12) * Quat::from_rotation_x(0.03);
    camera.field_of_view = 50.0_f32.to_radians();
    camera
}

fn window(look: Option<Look>, from: &From) -> ExitCode {
    let folder: PathBuf = std::env::temp_dir().join("nvengine-menus-example");
    if let Err(error) = std::fs::create_dir_all(&folder) {
        eprintln!("The folder {} cannot be made: {error}", folder.display());
        return ExitCode::FAILURE;
    }
    println!(
        "Use the arrows, Enter and Escape, the mouse{}. {}.",
        if cfg!(feature = "controller") {
            ", or a controller"
        } else {
            ". For a controller, start it with `--features controller`"
        },
        if look.is_some() {
            "This run has the look of its words, and nothing that you choose is kept".to_owned()
        } else {
            format!("What you choose is kept in {}", folder.display())
        }
    );
    let window = Window {
        title: "The menus of the engine".to_owned(),
        ..Window::default()
    };
    let mut shown = show(Target::Window(Box::new(window)), &folder, look, from);
    shown.app.add_systems(
        Startup,
        |mut menus: ResMut<'_, Menus>, playing: Res<'_, Playing>| {
            open_start(&mut menus, &playing);
        },
    );
    match shown.app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

#[cfg(test)]
mod tests {
    use nvengine_input::InputPlugins;
    use nvengine_loop::LoopPlugins;
    use nvengine_settings::SettingsPlugins;
    use nvengine_ui_bevy::MenusPlugin;

    use super::*;

    /// A run of the program with this look on its command line. The player chooses another one in it, when there is one.
    /// It gives the look with which the run began.
    fn run(folder: &TempDir, look: Option<Look>, chooses: Option<&str>) -> String {
        let mut app = App::new();
        app.add_plugins((SettingsPlugins, LoopPlugins, InputPlugins))
            .add_plugins(MenusPlugin {
                player: PlayerId(0),
            });
        use_settings(&mut app, folder.path(), look);
        app.update();
        let mut settings = app.world_mut().resource_mut::<Settings>();
        let began = settings.get(LOOK);
        if let Some(word) = chooses {
            let word = SettingValue::Text(word.to_owned());
            settings.set(LOOK.name(), word).unwrap();
        }
        app.update();
        began
    }

    #[test]
    fn the_words_are_understood_in_any_order_or_not_at_all() {
        let read = |words: &str| Words::read(words.split_whitespace().map(Into::into));
        let all = Words {
            look: Some(LOOKS[1]),
            from: From::MadeUp,
            folder: Some("there".into()),
        };
        assert_eq!(read("--files --pictures there --look fallout-3"), Some(all));
        assert_eq!(read(""), Some(Words::default()));
        let from = From::Game("there".into());
        let of_a_game = Words {
            from,
            ..Words::default()
        };
        assert_eq!(read("--data there"), Some(of_a_game));
        for wrong in ["--look", "--look none", "--pictures", "--data", "files"] {
            assert_eq!(read(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_look_on_the_command_line_counts_for_that_run_only() {
        let folder = TempDir::new("menus-look");
        assert_eq!(run(&folder, None, Some("plain")), "auto");
        assert_eq!(run(&folder, Some(LOOKS[1]), None), "auto");
        assert_eq!(run(&folder, None, None), "plain");
        // Also when the player chooses something in such a run.
        assert_eq!(run(&folder, Some(LOOKS[3]), Some("fallout-3")), "plain");
        assert_eq!(run(&folder, None, None), "plain");
    }
}
