// SPDX-License-Identifier: GPL-3.0-only

//! The menus of the engine in a picture: a menu lies over the world, the part with the focus is seen as
//! that, letters are there, and in the look of a game everything is where its arrangement says.
//!
//! Joins `nvengine-ui`, the engine with every plugin group, and `nvengine-render-wgpu`. The unit tests
//! compare where the parts are; only a picture shows that anything is seen of them.
//!
//! It is one test with steps on one app, because most of its time goes to the shaders. A colour is
//! known by what the theme says, with room for how a driver rounds, and no test asks for one pixel.
//!
//! A machine without a graphics driver has nothing to draw with. This program then has another test,
//! whose name says that everything is left out.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use bevy::app::App;
use bevy::asset::{Assets, RenderAssetUsages};
use bevy::camera::Camera;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::image::Image;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::IsDefaultUiCamera;
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::font::FontMaker;
use nvdata_testkit::lod_bsa::BsaBuilder;
use nvdata_testkit::menu::screens::{self, Hand};
use nvengine_app::EnginePlugins;
use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers};
use nvengine_render_wgpu::{Picture, Target, WgpuPlugins, adapter};
use nvengine_settings::{SettingValue, Settings};
use nvengine_ui::bindings::{Binding, Bindings};
use nvengine_ui::contrast::{self, Ground, READABLE};
use nvengine_ui::looks::REST;
use nvengine_ui::screens::pause::{self, May};
use nvengine_ui::screens::start;
use nvengine_ui::tiles::FontFiles;
use nvengine_ui::{
    Arrangement, Asked, Colour, Cut, Decor, Direction, DisplayColour, Drawn, Faces, Font, Game,
    GameLook, Owner, Paint, Placed, PlayerId, Rect, Source, StandIns, Theme, Tint, UiRequest,
};
use nvengine_ui_bevy::{
    BindingsOfMenus, CLEAR_COLOURS, FontsOfTheGame, LOOK, MENU_FILES, Menus, Pictures, Playing,
    SIZE, UiPlugins, open_pause, open_start,
};

type Test = (&'static str, fn());

const DRAWN: Test = ("the_menus_are_in_the_picture", all_steps);
const LEFT_OUT: Test = ("all_left_out_because_there_is_no_graphics_driver", say_why);

/// How long each part of a drawing test takes, printed as `PART <test> <part> <seconds> <count>` (thrown away with the
/// measurement patch).
pub mod parts {
    #![allow(missing_docs, reason = "the measurement patch is thrown away again")]
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Instant;

    pub const START: usize = 0;
    pub const FRAMES: usize = 1;
    pub const FIXED_MARK: usize = 2;
    pub const WAIT: usize = 3;
    pub const READBACK: usize = 4;
    pub const COMPARE: usize = 5;
    const ALL: [&str; 6] = ["start", "frames", "fixed", "wait", "readback", "compare"];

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

fn say_why() {
    println!("no graphics driver was found, so nothing was drawn and nothing was checked");
}

/// The part of the interface of Rust's test programs that a test runner uses.
fn main() -> ExitCode {
    let (name, test) = adapter().map_or(LEFT_OUT, |_| DRAWN);
    let words: Vec<String> = std::env::args().skip(1).collect();
    let has = |word: &str| words.iter().any(|one| one == word);
    if has("--list") {
        // It is not one that has to be asked for.
        if !has("--ignored") {
            println!("{name}: test");
        }
        return ExitCode::SUCCESS;
    }
    let mut names = words
        .iter()
        .filter(|word| !word.starts_with('-'))
        .peekable();
    if names.peek().is_none() || names.any(|one| name.contains(one.as_str())) {
        test();
        parts::said(name);
    }
    ExitCode::SUCCESS
}

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

fn all_steps() {
    println!("drawing with {}", adapter().unwrap());
    let since = parts::begin();
    let mut app = App::new();
    let (width, height) = (WIDTH, HEIGHT);
    app.add_plugins((EnginePlugins, AssetPlugins))
        .add_plugins(WgpuPlugins(Target::Memory { width, height }))
        .add_plugins(UiPlugins {
            player: PlayerId(0),
        });
    app.finish();
    app.cleanup();
    app.update();
    let mut cameras = app.world_mut().query_filtered::<Entity, With<Camera>>();
    let camera = cameras.single(app.world()).unwrap();
    app.world_mut().entity_mut(camera).insert(IsDefaultUiCamera);
    parts::end(parts::START, since);

    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut pictures = app.world_mut().resource_mut::<Pictures>();
    pictures.read(&folder.join("pictures"));

    println!("without a menu there is only the world");
    let world = seen(&mut app);
    let middle = [WIDTH / 2, HEIGHT / 2];
    assert_eq!(colour_of(&world, [middle[0], 5]), colour_of(&world, middle));
    the_plain_look(&mut app, &world);
    for played in [Game::NewVegas, Game::Fallout3] {
        the_look_of(&mut app, played, &world);
        like_the_original(&mut app, played, &world);
        out_of_a_file(&mut app, played);
    }
    under_mods(&mut app);
    pictures_and_fills(&mut app);
    a_ground_over_white(&mut app);
}

fn set(app: &mut App, name: &str, value: SettingValue) {
    let mut settings = app.world_mut().resource_mut::<Settings>();
    settings.set(name, value).unwrap();
}

/// Does something with the menus, which know the game that is played.
fn with_menus(app: &mut App, does: impl FnOnce(&mut Menus, &Playing)) {
    let playing = app.world().resource::<Playing>().clone();
    does(&mut app.world_mut().resource_mut::<Menus>(), &playing);
}

fn close_all(app: &mut App) {
    with_menus(app, |menus, _| {
        while let Some((owner, menu)) = menus.0.top() {
            let (owner, menu) = (owner.clone(), menu.clone());
            menus.0.handle(&owner, UiRequest::Close(menu)).unwrap();
        }
    });
}

fn the_plain_look(app: &mut App, world: &Picture) {
    let theme = Theme::CALM;
    assert_eq!(count(world, theme.accent), 0);
    set(app, LOOK.name(), SettingValue::Text("plain".to_owned()));

    println!("the pause menu lies over it, with the focus on the first button");
    with_menus(app, open_pause);
    let first = seen(app);
    // The veil makes the world darker.
    assert!(light(&first, [5, 5]) < light(world, [5, 5]));
    let line = around(&first, theme.accent).expect("the focus has a line around it");
    let [left, top, right, bottom] = line;
    assert!(right - left > 150 && bottom - top > 20, "{line:?}");
    assert!(count(&first, theme.focus) > 2_000);
    let letters = count(&first, theme.letters);
    assert!(letters > 200, "{letters}");

    println!("the focus goes down");
    let mut menus = app.world_mut().resource_mut::<Menus>();
    menus.0.navigate(Direction::Down);
    let below = around(&seen(app), theme.accent).unwrap();
    assert!(below[1] > bottom, "{below:?} under {line:?}");
    assert_eq!([below[0], below[2]], [left, right]);

    println!("the player makes the menus larger");
    set(app, SIZE.name(), SettingValue::Integer(150));
    let large = seen(app);
    let more = count(&large, theme.letters);
    assert!(more > letters * 3 / 2, "{more} letters after {letters}");
    set(app, SIZE.name(), SettingValue::Integer(100));

    println!("the player wants clear colours");
    set(app, CLEAR_COLOURS.name(), SettingValue::Bool(true));
    let clear = seen(app);
    assert_eq!(count(&clear, theme.accent), 0);
    assert!(count(&clear, Theme::CLEAR.accent) > 100);
    set(app, CLEAR_COLOURS.name(), SettingValue::Bool(false));

    println!("the menu closes");
    close_all(app);
    assert_eq!(seen(app), *world);
}

fn light(picture: &Picture, at: [u32; 2]) -> u32 {
    let [red, green, blue, _] = colour_of(picture, at);
    u32::from(red) + u32::from(green) + u32::from(blue)
}

fn use_look(app: &mut App, look: &str, played: Game) {
    set(app, LOOK.name(), SettingValue::Text(look.to_owned()));
    app.insert_resource(Playing {
        game: played,
        at_the_start: start::Can {
            go_on: May::Yes,
            new_game: May::Yes,
            ..start::Can::default()
        },
        ..Playing::default()
    });
}

fn the_look_of(app: &mut App, played: Game, world: &Picture) {
    println!("the first screen of {played:?}");
    use_look(app, "auto", played);
    let theme = GameLook::from(played).theme(DisplayColour::OfTheLook, false);
    with_menus(app, open_start);
    let start = seen(app);
    let entries = place_of(app, "entries").0;
    // The entry with the focus is full of the one colour that the menu has, and it is all of it.
    let first = around(&start, theme.accent).expect("one entry has the focus");
    let [left, top, right, bottom] = first;
    assert!(right - left > 250 && bottom - top > 30, "{first:?}");
    let full = usize::try_from((right - left) * (bottom - top)).unwrap();
    let accent = count(&start, theme.accent);
    assert!(accent > full * 3 / 4, "{accent} of {full} in {first:?}");
    let on_it = count_in(&start, theme.on_accent, first);
    assert!(on_it > 60, "{on_it} of the letters on it");
    let others = count_in(&start, theme.letters, entries);
    assert!(others > 300, "{others} of the other entries");
    let name = count_in(&start, theme.letters, place_of(app, "title").0);
    assert!(name > 1_000, "{name} of the name");
    // Behind them is a picture and not one colour, and it is the darkest where the entries are. It is read beside the frames,
    // and until it is there its place is dark.
    let row = |picture: &Picture, ends: [u32; 2]| {
        let row = (ends[0]..ends[1]).step_by(16);
        row.map(|x| light(picture, [x, 8])).collect::<Vec<_>>()
    };
    let right_of_them = [800, WIDTH];
    let far = wait_for(app, |picture| {
        let far = row(picture, right_of_them);
        far.iter().any(|one| *one != far[0])
    });
    let mean = |row: &[u32]| row.iter().sum::<u32>() / u32::try_from(row.len()).unwrap();
    let [near, far] = [[0, 400], right_of_them].map(|ends| mean(&row(&far, ends)));
    assert!(near < far, "{near} beside {far}");

    println!("its focus goes down");
    with_menus(app, |menus, _| menus.0.navigate(Direction::Down));
    let second = around(&seen(app), theme.accent).unwrap();
    assert!(
        second[1] > bottom && second[0] == left,
        "{second:?} after {first:?}"
    );
    close_all(app);

    println!("the pause of {played:?} is over the world, which is darker");
    with_menus(app, open_pause);
    let pause = seen(app);
    let entry = around(&pause, theme.accent).expect("one entry has the focus");
    assert_eq!([entry[0], entry[2]], [left, right], "{entry:?}");
    let [dark, bright] = [&pause, world].map(|picture| light(picture, [40, HEIGHT / 2]));
    assert!(dark < bright * 2 / 3, "{dark} of {bright}");
    close_all(app);
}

fn like_the_original(app: &mut App, played: Game, world: &Picture) {
    println!("the first screen of {played:?}, like that of the original");
    use_look(app, "original", played);
    with_menus(app, open_start);
    let start = seen(app);
    let (entries, lines) = place_of(app, "entries");
    let bright = count_in(&start, lines.bright, entries);
    assert!(bright > 30, "{bright} of the line with the focus");
    assert_eq!(
        count(&start, lines.bright),
        bright,
        "only that line is so bright"
    );
    let others = count_in(&start, lines.letters, entries);
    assert!(others > 300, "{others} of the other lines");
    let (title, name) = place_of(app, "title");
    let name = count_in(&start, name.letters, title);
    assert!(name > 1_000, "{name} of the name");
    // Nothing of the world is seen, and what is behind the entries has the colour of the look.
    let [red, green, blue, _] = colour_of(&start, [40, HEIGHT * 2 / 3]);
    let is_amber = red > green && green > blue;
    let is_green = green > red && green > blue;
    assert!(if played == Game::NewVegas {
        is_amber
    } else {
        is_green
    });

    println!("its focus goes down");
    let middle_of_bright = |picture: &Picture| around(picture, lines.bright).unwrap()[1];
    let before = middle_of_bright(&start);
    with_menus(app, |menus, _| menus.0.navigate(Direction::Down));
    assert!(middle_of_bright(&seen(app)) > before + 10);
    close_all(app);

    println!("the pause of {played:?} is over the world, which is darker");
    with_menus(app, open_pause);
    let pause = seen(app);
    let (entries, lines) = place_of(app, "entries");
    assert!(count_in(&pause, lines.bright, entries) > 30);
    let [dark, bright] = [&pause, world].map(|picture| light(picture, [40, HEIGHT / 2]));
    assert!(dark < bright * 2 / 3, "{dark} of {bright}");

    println!("a question is a box with a frame, and the pause is seen around it");
    with_menus(app, |menus, _| {
        let long = nvengine_ui::screens::MOMENT;
        let leaving = pause::Leaving::End;
        let company = pause::Company::Alone;
        let menu = pause::question(menus.0.texts(), leaving, company, pause::Saved::All, long);
        let open = UiRequest::Open(menus.0.player(), menu);
        menus.0.handle(&Owner::Engine, open).unwrap();
    });
    let question = seen(app);
    let (place, frame) = place_of(app, "all");
    let [left, top, right, bottom] = around(&question, frame.accent).expect("it has a frame");
    assert!(
        left.abs_diff(place[0]) < 4 && right.abs_diff(place[2]) < 4,
        "{left} {right} {place:?}"
    );
    // It is only as high as what is in it, and in the middle.
    assert!(bottom - top < HEIGHT / 2, "{top} {bottom}");
    assert!((top + bottom).abs_diff(HEIGHT) < 6, "{top} {bottom}");
    // The entries are seen beside it, darker.
    let letters = places(&pause, lines.letters).filter(|at| is_in(*at, entries));
    let letters: Vec<_> = letters.filter(|at| !is_in(*at, place)).collect();
    assert!(letters.len() > 200, "{} of the entries", letters.len());
    for at in letters {
        let [now, before] = [light(&question, at), light(&pause, at)];
        assert!((before / 3..before).contains(&now), "{now} of {before}");
    }
    close_all(app);
}

/// Puts a file of the game into a folder of files.
fn put(folder: &TempDir, path: &str, bytes: &[u8]) {
    let parts = path.split('/');
    let file = parts.fold(folder.path().to_owned(), |file, part| file.join(part));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, bytes).unwrap();
}

/// Puts the menu files of a made-up game into a folder and tells the engine of them.
fn use_menu_files(app: &mut App, folder: &TempDir, hand: Hand) {
    let mut files = screens::pictures();
    let mut bindings = Bindings::default();
    for menu in screens::screens(hand) {
        files.push((menu.file, menu.part.bytes()));
        bindings = bindings.with(menu.menu.into(), Binding::read(&menu.binding).unwrap());
    }
    for (path, bytes) in files {
        put(folder, path, &bytes);
    }
    let layers = Layers {
        folders: vec![("Game".to_owned(), folder.path().to_owned())],
        ..Layers::default()
    };
    app.insert_resource(GameFiles(Arc::new(AssetSource::mount(&layers))))
        .insert_resource(BindingsOfMenus(Some(bindings)));
}

fn out_of_a_file(app: &mut App, played: Game) {
    println!("the first screen of a made-up {played:?} out of its menu file");
    let folder = TempDir::new("menus-drawn");
    let hand = match played {
        Game::NewVegas => Hand::Right,
        Game::Fallout3 => Hand::Left,
    };
    use_menu_files(app, &folder, hand);
    use_look(app, "auto", played);
    set(
        app,
        MENU_FILES.name(),
        SettingValue::Text("game".to_owned()),
    );
    app.update();
    with_menus(app, open_start);
    // How bright a place is on average. Its lines have a picture behind them, which is more solid where the focus is.
    let light = |picture: &Picture, within: [u32; 4]| {
        let there = picture.pixels().filter(|(at, _)| is_in(*at, within));
        let light = there
            .map(|(_, [red, green, blue, _])| u64::from(red) + u64::from(green) + u64::from(blue));
        let (sum, number) = light.fold((0, 0), |(sum, number), light| (sum + light, number + 1));
        sum / u64::max(number, 1)
    };
    seen(app);
    let [first, second] = ["go-on", "new-game"].map(|part| place_of(app, part).0);
    let is_lit = |picture: &Picture, one, other| {
        let [one, other] = [one, other].map(|place| light(picture, place));
        one > other + other / 4
    };
    let picture = wait_for(app, |picture| is_lit(picture, first, second));
    let [one, other] = [first, second].map(|place| light(&picture, place));
    assert!(is_lit(&picture, first, second), "{one} and {other}");
    // Its column stands where the file says, and that is at the other side in the other game.
    assert_eq!(first[0] > WIDTH / 2, hand == Hand::Right, "{first:?}");
    // The words are there in the colour that the game has for its display.
    let theme = GameLook::from(played).theme(DisplayColour::OfTheLook, false);
    let main = theme.of_files.colour(Tint::Main);
    let letters = count_in(&picture, main, place_of(app, "settings").0);
    assert!(letters > 100, "{letters} of the letters");

    println!("its focus goes down");
    with_menus(app, |menus, _| menus.0.navigate(Direction::Down));
    assert!(is_lit(&seen(app), second, first));
    close_all(app);
    set(
        app,
        MENU_FILES.name(),
        SettingValue::Text("mods".to_owned()),
    );
    app.insert_resource(GameFiles::default())
        .insert_resource(BindingsOfMenus(None));
    app.update();
}

/// The picture behind the first screen of the made-up game, as its binding names it.
const BEHIND: &str = "interface/made up/behind.dds";
/// The one font of that game.
const FONT: [&str; 2] = ["textures/fonts/made_up.fnt", "textures/fonts/made_up.tex"];
/// The colours of the picture in the game and in the conversion.
const OF_THE_GAME: u32 = 0xC0_00_00;
const OF_THE_CONVERSION: u32 = 0x00_00_C0;

/// Makes the files of a game, of a large conversion that brings another picture, and of a mod of loose files that brings
/// another menu and larger letters. The first two have an archive each, and the one of the conversion wins through the override
/// file beside it.
fn game_and_mods(folders: &[TempDir; 3]) -> [PathBuf; 2] {
    let behind = format!("textures/{BEHIND}");
    let plain =
        |colour: u32| masked_file(8, 8, 1, &Layout::ARGB8888, |_, _, _| 0xFF << 24 | colour);
    let font = |height: f32| {
        let maker = FontMaker {
            height,
            ..FontMaker::new("made_up")
        };
        FONT.into_iter().zip([maker.table(), maker.sheet()])
    };
    let archive = |folder: &TempDir, name: &str, files: Vec<(&str, Vec<u8>)>| {
        let files = files.iter();
        let archive = files.fold(BsaBuilder::new(), |archive, (path, bytes)| {
            archive.file(path, bytes)
        });
        let path = folder.path().join(format!("{name}.bsa"));
        std::fs::write(&path, archive.build()).unwrap();
        path
    };
    let [game, conversion, of_a_mod] = folders;
    let menu = screens::start(Hand::Right);
    let mut of_the_game = screens::pictures();
    of_the_game.push((menu.file, menu.part.bytes()));
    of_the_game.push((&behind, plain(OF_THE_GAME)));
    of_the_game.extend(font(24.0));
    let menu = screens::start(Hand::Left);
    put(of_a_mod, menu.file, &menu.part.bytes());
    for (path, bytes) in font(40.0) {
        put(of_a_mod, path, &bytes);
    }
    put(conversion, "both worlds.override", &[]);
    let of_the_conversion = vec![(behind.as_str(), plain(OF_THE_CONVERSION))];
    [
        archive(game, "made up", of_the_game),
        archive(conversion, "both worlds", of_the_conversion),
    ]
}

/// The menu, the picture behind it and the letters each come from whoever has the file last.
fn under_mods(app: &mut App) {
    println!("the first screen of a made-up game under two mods");
    let folders = ["game", "conversion", "menu-mod"].map(TempDir::new);
    let archives = game_and_mods(&folders);
    let layers = |mods: usize| {
        let folders = ["Game", "Conversion", "Menu mod"].into_iter().zip(&folders);
        let folders = folders.map(|(name, folder)| (name.to_owned(), folder.path().to_owned()));
        Layers {
            folders: folders.take(1 + mods).collect(),
            archives: archives[..=mods.min(1)].to_vec(),
            ..Layers::default()
        }
    };
    let menu = screens::start(Hand::Right);
    // The sky of the made-up menu would cover the picture.
    let binding = format!(
        "behind = [\"{BEHIND}\"]\n{}\n[[given]]\ntile = \"sky\"\nsets = {{ alpha = 0 }}\n",
        menu.binding
    );
    let bindings = Bindings::default().with(menu.menu.into(), Binding::read(&binding).unwrap());
    // The menu of the game writes with the first font and that of the mod with the fourth, and both are this file.
    let said = format!("[Fonts]\nsFontFile_1={0}\nsFontFile_4={0}\n", FONT[0]);
    app.insert_resource(BindingsOfMenus(Some(bindings)))
        .insert_resource(FontsOfTheGame(FontFiles::of(&[&said])));
    use_look(app, "auto", Game::NewVegas);
    set(
        app,
        MENU_FILES.name(),
        SettingValue::Text("game".to_owned()),
    );

    for (mods, picture, height, hand) in [
        (0, OF_THE_GAME, 24.0, Hand::Right),
        (1, OF_THE_CONVERSION, 24.0, Hand::Right),
        (2, OF_THE_CONVERSION, 40.0, Hand::Left),
    ] {
        // The menu of the step before is closed when the files become others.
        seen(app);
        app.insert_resource(GameFiles(Arc::new(AssetSource::mount(&layers(mods)))));
        app.update();
        with_menus(app, open_start);
        let colour = Colour::solid(picture);
        let seen = wait_for(app, |seen| count(seen, colour) > 100_000);
        let there = count(&seen, colour);
        assert!(there > 100_000, "{there} of it with {mods} mods");
        let other = Colour::solid(OF_THE_GAME ^ OF_THE_CONVERSION ^ picture);
        assert_eq!(count(&seen, other), 0, "with {mods} mods");
        let first = place_of(app, "go-on").0;
        assert_eq!(first[0] > WIDTH / 2, hand == Hand::Right, "{first:?}");
        let menus = &app.world().resource::<Menus>().0;
        let mut decor = menus.shown().unwrap().arrangement.unwrap().decor.iter();
        let size = decor.find_map(|decor| match &decor.what {
            Drawn::Words(_, letters) if matches!(letters.font, Font::Game(1 | 4)) => {
                Some(letters.size)
            }
            _ => None,
        });
        assert_eq!(size, Some(height), "with {mods} mods");
        close_all(app);
    }
    app.insert_resource(GameFiles::default())
        .insert_resource(FontsOfTheGame::default())
        .insert_resource(BindingsOfMenus(None));
    set(
        app,
        MENU_FILES.name(),
        SettingValue::Text("mods".to_owned()),
    );
    app.update();
}

/// Puts one part and one of each decoration at places of its own.
#[derive(Debug)]
struct Made;

const LEFT: Rect = made_rect(100.0);
const RIGHT: Rect = made_rect(500.0);
const FRAME: Rect = made_rect(900.0);

const fn made_rect(left: f32) -> Rect {
    Rect {
        left,
        top: 100.0,
        width: 200.0,
        height: 100.0,
    }
}

impl Faces for Made {
    fn arrange(&self, menu: &Asked<'_>) -> Option<Arrangement> {
        let picture = |from: Source, cut: Cut| {
            Drawn::Picture(nvengine_ui::Picture {
                from,
                cut,
                tint: None,
                solid: 255,
                toned: false,
                round: [0.0; 2],
            })
        };
        let mut all = Arrangement {
            units: [1280.0, 720.0],
            ..Arrangement::default()
        };
        let below = Rect { top: 500.0, ..LEFT };
        let first = menu.tree.parts()[0].id.clone();
        all.placed.insert(first, Placed::at(below));
        let green = Paint::new(Tint::Own(Colour::solid(0x00_C0_00)), 100);
        all.decor = vec![
            Decor::below(LEFT, Drawn::Fill(green)),
            // Its left half is red and its right half blue, and it is twice as wide as its place, so half of each is seen.
            Decor::below(
                RIGHT,
                picture(Source::Free("halves".to_owned()), Cut::Cover([0.5; 2])),
            ),
            Decor::below(
                FRAME,
                picture(Source::Game("textures/none.dds".to_owned()), Cut::Whole),
            ),
        ];
        Some(all)
    }
}

fn pictures_and_fills(app: &mut App) {
    println!("a fill, a picture that is there and one that the game does not have");
    let [red, blue] = [Colour::solid(0xC0_00_00), Colour::solid(0x00_00_C0)];
    let pixels = (0..64 * 16).flat_map(|at| if at % 64 < 32 { red.0 } else { blue.0 });
    let halves = Image::new(
        Extent3d {
            width: 64,
            height: 16,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels.collect(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let halves = app.world_mut().resource_mut::<Assets<Image>>().add(halves);
    app.world_mut()
        .resource_mut::<Pictures>()
        .put("halves", halves, [0.5; 2]);
    with_menus(app, |menus, _| menus.0.use_faces(Arc::new(Made)));
    with_menus(app, open_pause);
    // The files of the game are read beside the frames.
    let picture = wait_for(app, |picture| count(picture, Colour::solid(0xFF_FF_FF)) > 0);
    let green = Colour::solid(0x00_C0_00);
    let near = |found: usize, wanted: usize| found.abs_diff(wanted) < wanted / 20;
    let of = |colour, rect: Rect| count_in(&picture, colour, on_the_picture(rect, 1.0));
    assert!(near(of(green, LEFT), 20_000), "{}", of(green, LEFT));
    assert_eq!(count(&picture, green), of(green, LEFT));
    for colour in [red, blue] {
        assert!(near(of(colour, RIGHT), 10_000), "{}", of(colour, RIGHT));
    }
    // A missing one is an empty frame, and not what stands in for one on a model.
    let line = of(Colour::solid(0xFF_FF_FF), FRAME);
    assert!((400..1_400).contains(&line), "{line} of the frame");
    let middle = colour_of(&picture, [1000, 150]);
    assert_eq!(middle, colour_of(&picture, [1000, 300]));
    with_menus(app, |menus, _| {
        menus.0.use_faces(Arc::new(StandIns::default()));
    });
    close_all(app);
}

/// A dark ground on a white screen.
#[derive(Debug)]
struct OnWhite(Ground);

const ON_IT: Rect = Rect {
    left: 400.0,
    top: 300.0,
    width: 300.0,
    height: 60.0,
};
const SOFT: f32 = 60.0;

impl Faces for OnWhite {
    fn arrange(&self, menu: &Asked<'_>) -> Option<Arrangement> {
        let mut all = Arrangement {
            units: [1280.0, 720.0],
            ..Arrangement::default()
        };
        let first = menu.tree.parts()[0].id.clone();
        all.placed.insert(first, Placed::at(Rect::default()));
        let screen = Rect {
            width: 1280.0,
            height: 720.0,
            ..Rect::default()
        };
        let white = Paint::new(Tint::Own(Colour::solid(0xFF_FF_FF)), 100);
        all.decor = vec![
            Decor::below(screen, Drawn::Fill(white)),
            Decor::among(ON_IT, Drawn::Soft(Paint::dark(self.0.solid), SOFT)),
        ];
        Some(all)
    }
}

fn a_ground_over_white(app: &mut App) {
    println!("a dark ground with soft edges, on which the letters of both games are read");
    for game in [Game::NewVegas, Game::Fallout3] {
        let colours = GameLook::from(game).of_files(DisplayColour::OfTheLook, false, None);
        let colour = colours.first_screen;
        let ground = Ground::of(colour);
        with_menus(app, |menus, _| {
            menus.0.use_faces(Arc::new(OnWhite(ground)));
        });
        with_menus(app, open_pause);
        let picture = seen(app);
        let light = |at: [u32; 2]| contrast::light(Colour(colour_of(&picture, at)));
        let there = on_the_picture(ON_IT, 1.0);
        let brightest = picture.pixels().filter(|(at, _)| is_in(*at, there));
        let brightest = brightest.map(|(_, colour)| contrast::light(Colour(colour)));
        let brightest = brightest.fold(0.0, f32::max);
        let text = contrast::light(colour.dimmed(REST));
        let contrast = contrast::between(text, brightest);
        assert!(contrast >= READABLE, "{game:?}: {contrast} on {ground:?}");
        // It goes over into the white, and beside it the picture is as it was.
        let way: Vec<_> = (0..=70).map(|step| light([700 + step, 330])).collect();
        assert!(way.is_sorted(), "{way:?}");
        assert!(way[0] < 0.2 && way[70] > 0.99, "{way:?}");
        assert!(way.windows(2).all(|two| two[1] - two[0] < 0.1), "{way:?}");
        close_all(app);
    }
    with_menus(app, |menus, _| {
        menus.0.use_faces(Arc::new(StandIns::default()));
    });
}

/// Where a part of the menu on top stands in the picture, as its arrangement says: the left, upper, right and lower end. And
/// the colours of its letters in the look like the original.
fn place_of(app: &App, part: &str) -> ([u32; 4], Theme) {
    let menus = &app.world().resource::<Menus>().0;
    let arrangement = menus.shown().unwrap().arrangement;
    let arrangement = arrangement.expect("the look has places");
    let unit = f32::from(u16::try_from(HEIGHT).unwrap()) / arrangement.units[1];
    let placed = &arrangement.placed[&part.into()];
    let game = app.world().resource::<Playing>().game;
    let theme = GameLook::Original(game).theme(DisplayColour::OfTheLook, false);
    let theme = placed
        .letters
        .map_or(theme, |letters| theme.written(&letters));
    (on_the_picture(placed.rect, unit), theme)
}

fn on_the_picture(rect: Rect, unit: f32) -> [u32; 4] {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is a place in the picture"
    )]
    let ends =
        [rect.left, rect.top, rect.right(), rect.bottom()].map(|end| (end * unit).round() as u32);
    ends
}

fn is_in([x, y]: [u32; 2], [left, top, right, bottom]: [u32; 4]) -> bool {
    (left..=right).contains(&x) && (top..=bottom).contains(&y)
}

fn count_in(picture: &Picture, colour: Colour, within: [u32; 4]) -> usize {
    places(picture, colour)
        .filter(|at| is_in(*at, within))
        .count()
}

/// What the app shows when every part has come to its place.
fn seen(app: &mut App) -> Picture {
    let fixed = parts::begin();
    for _ in 0..4 {
        app.update();
    }
    parts::end(parts::FIXED_MARK, fixed);
    let read = parts::begin();
    let picture = Picture::of(app);
    parts::end(parts::READBACK, read);
    picture
}

/// What the app shows as soon as it has what is read beside the frames, or in the end without it.
fn wait_for(app: &mut App, is_there: impl Fn(&Picture) -> bool) -> Picture {
    let mut picture = seen(app);
    for _ in 0..600 {
        if is_there(&picture) {
            break;
        }
        let sleep = parts::begin();
        std::thread::sleep(std::time::Duration::from_millis(5));
        parts::end(parts::WAIT, sleep);
        picture = seen(app);
    }
    picture
}

fn colour_of(picture: &Picture, at: [u32; 2]) -> [u8; 4] {
    let mut pixels = picture.pixels();
    pixels.find(|(place, _)| *place == at).unwrap().1
}

/// The places with this colour.
fn places(picture: &Picture, colour: Colour) -> impl Iterator<Item = [u32; 2]> {
    let near = move |pixel: [u8; 4]| {
        let pairs = pixel.into_iter().zip(colour.0).take(3);
        pairs
            .into_iter()
            .all(|(one, other)| one.abs_diff(other) <= 3)
    };
    let pixels = picture.pixels().filter(move |(_, pixel)| near(*pixel));
    pixels.map(|(place, _)| place)
}

fn count(picture: &Picture, colour: Colour) -> usize {
    let since = parts::begin();
    let count = count_all(picture, colour);
    parts::end(parts::COMPARE, since);
    count
}

fn count_all(picture: &Picture, colour: Colour) -> usize {
    places(picture, colour).count()
}

/// The left, the upper, the right and the lower end of everything with this colour.
fn around(picture: &Picture, colour: Colour) -> Option<[u32; 4]> {
    let since = parts::begin();
    let around = around_in(picture, colour);
    parts::end(parts::COMPARE, since);
    around
}

fn around_in(picture: &Picture, colour: Colour) -> Option<[u32; 4]> {
    places(picture, colour).fold(None, |around, [x, y]| {
        let [left, top, right, bottom] = around.unwrap_or([x, y, x, y]);
        Some([left.min(x), top.min(y), right.max(x), bottom.max(y)])
    })
}
