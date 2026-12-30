// SPDX-License-Identifier: GPL-3.0-only

//! Walks through a written town, or through any folder with plugins and archives, and makes its pictures.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-app --example town_walk -- <folder>`. [`HELP`] has the words that can
//! follow. The town itself is written by `nvdev-town`, of which nothing is linked here: this program gets a folder.

mod album;
mod folder;
mod game;
mod guide;
#[path = "../first_walk/hands.rs"]
#[expect(dead_code, reason = "some of it is for a walk")]
mod hands;
mod index;
mod kinds;
mod letters;
mod lines;
mod menus;
mod numbers;
mod pictures;
mod places;
mod png;
mod rays;
mod shown;
mod stage;
mod systems;
#[cfg(test)]
mod tests;
mod tour;
mod views;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use bevy::app::AppExit;
use bevy::ecs::world::World;
use bevy::window::{Window, WindowResolution};
use nvdata_resolve::FormId;
use nvengine_app::Play;
use nvengine_looks::{LOOK, Look, Quality};
use nvengine_render_wgpu::{Target, adapter};
use nvengine_settings::Settings;

use folder::Town;
use places::At;
use shown::Shown;
use tour::Round;

const HELP: &str = "\
town_walk <folder> [<word>...]            a written town
town_walk --game <folder> [<word>...]     the folder of a game, or its data folder, which is only read
Without words: a window that begins with the first screen.
--view <name>        begins at this view, without the first screen. The name of a view that there is not lists all of them
--picture <file>     writes the picture of --view, or the sheet of --around, as a PNG file, and ends
--sheet <folder>     writes every view, and a sheet with all of them; with --around every side of the piece, and a sheet
--around <piece>     one piece of the town on a grey ground, from eight sides and from near. A piece is the name of its file, such as
                     houses/wall_2_window_worn. Without a state it is every state, and part of a name is all that have it
--menus              writes the menus into the folder of --sheet, from the first screen to the settings
--wrist              after --menus: ends with the pages of the wrist computer
--carry <id>x<count> after --menus: the player gets so many of the thing with this number, so that the lists of the wrist computer
                     have something in them. The word can come again
--numbers            says what a frame of every view costs, or of the one of --view, at 2560x1440 and at 1920x1080
--hour <0 to 24>     the hour of the pictures of a piece, instead of 10
--size <1920x1080>   the size of each picture, or the one at which the numbers are made
--quality <step>     low, medium, high or ultra, instead of ultra for a picture
--style <name>       original or enhanced, instead of enhanced
--display            the display while playing is in the pictures of places too, as whoever plays sees it
--set <name>=<value> changes one setting after that, such as graphics.auto-exposure=false. The word can come again
With --game:
--mods <folder>      puts the folder of a mod over the game. The word can come again, and the last one wins
--tour <number>      so many places that are found by counting what stands there, instead of 10
--at <id> <x> <y> <z>   this place in the worldspace or the room with this number, such as 0000003C, with its eyes there
--look <degrees>     where to look from there, clockwise from the north
--up <degrees>       how far up to look there, such as 60 for the sun at noon
--weather <id>       the weather there, instead of the one that the game chooses
--sheet <folder>     writes the pictures with their numbers, and a page that shows them. --picture <file> writes one
--what <x>,<y>       says which things are in this pixel of the first picture
--kinds              says how much of a picture each way to look makes, and writes it without each of them
--systems            says how long each system takes in a frame. That needs a program built with `--features systems`";

/// What the words on the command line say.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a word that is there or not"
)]
#[derive(Debug, Clone, PartialEq)]
struct Words {
    folder: PathBuf,
    /// The folder has a game, and these are the folders of the mods over it.
    game: Option<Vec<PathBuf>>,
    at: Option<At>,
    tour: Option<usize>,
    /// Pixels of which somebody wants to know what is in them.
    what: Vec<[u32; 2]>,
    kinds: bool,
    menus: bool,
    systems: bool,
    /// Whether only the pages of the wrist computer are wanted of the menus.
    wrist: bool,
    /// What the player gets before they are written, and how many of it.
    carry: Vec<(FormId, u32)>,
    /// Whether the display while playing is in the pictures.
    display: bool,
    view: Option<String>,
    around: Option<String>,
    picture: Option<PathBuf>,
    sheet: Option<PathBuf>,
    numbers: bool,
    hour: Option<f32>,
    size: Option<[u32; 2]>,
    quality: Option<Quality>,
    style: Option<Look>,
    /// Settings with their values.
    set: Vec<(String, String)>,
}

impl Words {
    /// The size of a picture and of the window.
    fn size(&self) -> [u32; 2] {
        self.size.unwrap_or([1920, 1080])
    }

    /// Changes the settings that somebody named.
    fn sets(&self, world: &mut World) -> Result<(), String> {
        let mut all = self.set.iter();
        all.try_for_each(|(name, value)| shown::set(world, name, value))
    }

    /// The game in pictures of this size, with the settings that were asked for, and this quality when none was.
    fn shown(&self, play: Play, size: [u32; 2], quality: Quality) -> Result<Shown, String> {
        let look = self.style.unwrap_or(Look::Beautiful);
        let quality = self.quality.unwrap_or(quality);
        let mut shown = Shown::new(play, size, look, quality)?;
        self.sets(shown.app.world_mut())?;
        if self.display {
            hands::shows_the_menus(&mut shown.app);
        }
        Ok(shown)
    }

    /// Nothing when they are not understood.
    fn of(words: impl IntoIterator<Item = String>) -> Option<Self> {
        let mut words = words.into_iter();
        let first = words.next()?;
        let is_game = first == "--game";
        let folder = if is_game { words.next()? } else { first };
        let folder = Some(folder).filter(|folder| !folder.starts_with('-'))?;
        let mut all = Self {
            folder: folder.into(),
            game: is_game.then(Vec::new),
            at: None,
            tour: None,
            what: Vec::new(),
            kinds: false,
            menus: false,
            systems: false,
            wrist: false,
            carry: Vec::new(),
            display: false,
            view: None,
            around: None,
            picture: None,
            sheet: None,
            numbers: false,
            hour: None,
            size: None,
            quality: None,
            style: None,
            set: Vec::new(),
        };
        while let Some(word) = words.next() {
            let switch = match word.as_str() {
                "--numbers" => Some(&mut all.numbers),
                "--menus" => Some(&mut all.menus),
                "--systems" => Some(&mut all.systems),
                "--wrist" => Some(&mut all.wrist),
                "--display" => Some(&mut all.display),
                "--kinds" => Some(&mut all.kinds),
                _ => None,
            };
            if let Some(switch) = switch {
                *switch = true;
                continue;
            }
            let value = words.next()?;
            match word.as_str() {
                "--mods" => all.game.as_mut()?.push(value.into()),
                "--at" => {
                    let [x, y, z] = [words.next()?, words.next()?, words.next()?];
                    all.at = Some(At::of(&value, [&x, &y, &z])?);
                }
                "--look" => all.at.as_mut()?.look = Some(value.parse().ok()?),
                "--up" => {
                    let up: f32 = value.parse().ok()?;
                    all.at.as_mut()?.up = Some(up).filter(|up| up.abs() < 90.0)?;
                }
                "--weather" => all.at.as_mut()?.weather = Some(places::number(&value)?),
                "--what" => {
                    let (x, y) = value.split_once(',')?;
                    all.what.push([x.parse().ok()?, y.parse().ok()?]);
                }
                "--tour" => all.tour = Some(value.parse().ok().filter(|count| *count > 0)?),
                "--view" => all.view = Some(value),
                "--around" => all.around = Some(value),
                "--picture" => all.picture = Some(value.into()),
                "--sheet" => all.sheet = Some(value.into()),
                "--hour" => {
                    let hour: f32 = value.parse().ok()?;
                    all.hour = Some(hour)
                        .filter(|hour| (0.0..=24.0).contains(hour))
                        .map(|hour| hour % 24.0);
                    all.hour?;
                }
                "--size" => {
                    let (width, height) = value.split_once('x')?;
                    let size = [width.parse().ok()?, height.parse().ok()?];
                    let is_one = |side: &u32| (64..=8192).contains(side);
                    all.size = Some(size).filter(|size| size.iter().all(is_one));
                    all.size?;
                }
                "--carry" => {
                    let (id, count) = value.split_once('x')?;
                    all.carry.push((places::number(id)?, count.parse().ok()?));
                }
                "--set" => {
                    let (name, value) = value.split_once('=')?;
                    all.set.push((name.to_owned(), value.to_owned()));
                }
                "--quality" => {
                    let mut steps = Quality::ALL.into_iter();
                    all.quality = Some(steps.find(|step| step.name() == value)?);
                }
                "--style" => {
                    let mut looks = Look::ALL.into_iter();
                    all.style = Some(looks.find(|look| look.name() == value)?);
                }
                _ => return None,
            }
        }
        all.is_whole().then_some(all)
    }

    /// Whether these words belong together.
    fn is_whole(&self) -> bool {
        let writes = self.picture.is_some() || self.sheet.is_some();
        // A piece is only seen in pictures, a picture is of a piece or of a view, and only views have numbers.
        match (&self.around, &self.view, &self.picture) {
            _ if self.menus => {
                let is_of_something_else = self.around.is_some() || self.view.is_some();
                let asks = self.numbers
                    || self.kinds
                    || self.systems
                    || self.tour.is_some()
                    || !self.what.is_empty();
                self.sheet.is_some() && !is_of_something_else && !asks
            }
            _ if self.wrist || !self.carry.is_empty() => false,
            _ if self.game.is_some() => {
                let is_of_a_town = self.around.is_some() || self.view.is_some() || self.numbers;
                let asks = self.kinds || self.systems || !self.what.is_empty();
                !is_of_a_town && (writes || !asks) && (self.at.is_none() || self.tour.is_none())
            }
            _ if self.at.is_some() || self.tour.is_some() => false,
            _ if self.kinds || self.systems || !self.what.is_empty() => false,
            _ if self.numbers => self.around.is_none() && !writes,
            (Some(_), view, _) => view.is_none() && writes,
            (None, None, Some(_)) => false,
            _ => true,
        }
    }
}

fn main() -> ExitCode {
    let Some(words) = Words::of(std::env::args().skip(1)) else {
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
    // What the engine writes to its log goes to standard error: warnings, or what `NVMOD_LOG` says.
    let _log = nvengine_app::run_log::start(None);
    if words.systems
        && let Err(why) = systems::listen()
    {
        eprintln!("{why}");
        return ExitCode::FAILURE;
    }
    match run(&words) {
        Ok(code) => code,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn run(words: &Words) -> Result<ExitCode, String> {
    let home = std::env::temp_dir().join("nvengine-town-walk");
    std::fs::create_dir_all(&home).map_err(|error| format!("{}: {error}", home.display()))?;
    if let Some(mods) = &words.game {
        let town = Town::of_game(&words.folder, mods, &home)?;
        if words.menus {
            menus::write(&town, words)?;
            return Ok(ExitCode::SUCCESS);
        }
        if words.picture.is_some() || words.sheet.is_some() {
            album::of_game(&town, words)?;
            return Ok(ExitCode::SUCCESS);
        }
        return window(town, words, &home);
    }
    let town = Town::open(&words.folder, &home)?;
    if words.menus {
        menus::write(&town, words)?;
    } else if let Some(piece) = &words.around {
        pictures::around(&town, piece, words)?;
    } else if words.numbers {
        pictures::numbers(&town, words)?;
    } else if words.picture.is_some() || words.sheet.is_some() {
        pictures::of_views(&town, words)?;
    } else {
        return window(town, words, &home);
    }
    Ok(ExitCode::SUCCESS)
}

/// Opens the window in which somebody plays.
fn window(mut town: Town, words: &Words, home: &Path) -> Result<ExitCode, String> {
    if words.game.is_none() {
        println!("{}", town.says());
    }
    println!(
        "Walk with W, A, S and D, look with the mouse, run with Shift, and use what is in front of you with E. Page Down and Page Up go from view to view, and T flies along all of them. Escape opens the pause. The save and what you choose in the settings are in {}.",
        home.display()
    );
    town.play.settings = Some(home.to_owned());
    let [width, height] = words.size();
    let window = Window {
        title: town.play.name.clone(),
        resolution: WindowResolution::new(width, height),
        ..Window::default()
    };
    let mut app = shown::program(town.play.clone(), Target::Window(Box::new(window)));
    let is_chosen = app.world().resource::<Settings>().is_chosen(LOOK.name());
    if !is_chosen || words.style.is_some() || words.quality.is_some() {
        let look = words.style.unwrap_or(Look::Beautiful);
        let quality = words.quality.unwrap_or(Quality::High);
        shown::choose(app.world_mut(), look, quality)?;
    }
    words.sets(app.world_mut())?;
    if words.game.is_some() {
        let words = words.clone();
        shown::begins_with(&mut app, move |world| album::sights(world, &words));
        app.insert_resource(Round::default());
        return Ok(run_of(&app.run()));
    }
    let mut round = Round::new(pictures::sights(&town)?);
    if let (Some(name), Some(views)) = (&words.view, &town.views) {
        round.is_at(views.find(name)?);
        shown::begins_at(&mut app, pictures::stop(&town, name)?);
    } else if words.view.is_some() {
        return Err(town.says());
    }
    app.insert_resource(round);
    Ok(run_of(&app.run()))
}

fn run_of(exit: &AppExit) -> ExitCode {
    match exit {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

#[cfg(test)]
mod words {
    use super::*;

    #[test]
    fn the_words_are_understood_or_the_help_is_shown() {
        let words = |line: &str| Words::of(line.split_whitespace().map(str::to_owned));
        let plain = words("town").unwrap();
        assert_eq!((plain.size(), plain.hour), ([1920, 1080], None));
        let piece = words("town --around houses/wall_2 --sheet out --hour 24 --size 1280x720");
        let piece = piece.unwrap();
        assert_eq!((piece.size, piece.hour), (Some([1280, 720]), Some(0.0)));
        assert_eq!(piece.around.as_deref(), Some("houses/wall_2"));
        assert!(words("town --view junction").is_some());
        assert!(words("town --numbers --view junction").unwrap().numbers);
        let set = words("town --set one.two=3 --set four=").unwrap().set;
        let pair = |(name, value): (&str, &str)| (name.to_owned(), value.to_owned());
        assert_eq!(set, [("one.two", "3"), ("four", "")].map(pair));
        let game =
            words("--game folder --mods one --mods two --at 0100003C 1 -2 3.5 --look 90 --up -20 --weather 0000000A")
                .unwrap();
        assert_eq!(game.folder, Path::new("folder"));
        assert_eq!(game.game, Some(vec!["one".into(), "two".into()]));
        let at = game.at.unwrap();
        let space = nvdata_resolve::FormId::from_parts(1, 0x3c).unwrap();
        assert_eq!(
            (at.space, at.place, at.look, at.up),
            (space, [1.0, -2.0, 3.5], Some(90.0), -20.0)
        );
        assert_eq!(at.weather, places::number("A"));
        let asks = words("--game folder --tour 3 --sheet out --what 960,540 --kinds --systems");
        let asks = asks.unwrap();
        assert!(asks.kinds && asks.systems);
        assert_eq!((asks.tour, asks.what), (Some(3), vec![[960, 540]]));
        let menus = words("--game folder --mods one --menus --sheet out").unwrap();
        assert!(menus.menus && words("town --sheet out --menus").is_some());
        let full = words("--game folder --menus --wrist --sheet out --carry 0100003Cx12").unwrap();
        assert!(full.wrist);
        assert_eq!(full.carry, [(space, 12)]);
        for wrong in [
            "",
            "--view junction",
            "town --menus",
            "town --sheet out --wrist",
            "town --sheet out --menus --carry 0100003C",
            "town --menus --sheet out --view junction",
            "town --view",
            "town --picture file.png",
            "town --around houses/wall_2",
            "town --around houses/wall_2 --view junction --picture file.png",
            "town --numbers --sheet out",
            "town --sheet out --hour noon",
            "town --sheet out --size 12x9",
            "town --sheet out --quality best",
            "town --fast yes",
            "town --mods mod",
            "town --tour 3 --sheet out",
            "town --sheet out --kinds",
            "town --sheet out --systems",
            "town --set graphics.bloom",
            "--game",
            "--game folder --view junction",
            "--game folder --tour 0",
            "--game folder --look 90",
            "--game folder --up 20",
            "--game folder --at 3C 1 2 3 --up 90",
            "--game folder --weather 0000000A",
            "--game folder --at 3C 1 2",
            "--game folder --at 3C 1 2 NaN",
            "--game folder --at 3C 1 2 3 --tour 2",
            "--game folder --what 960,540",
        ] {
            assert_eq!(words(wrong), None, "{wrong}");
        }
    }
}
