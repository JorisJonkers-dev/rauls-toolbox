// SPDX-License-Identifier: GPL-3.0-only

//! From a folder with plugins and archives to a game that can be played. The folder becomes a launch plan, as Raul makes one
//! for an original game, and the engine gets nothing else. Only the views come from a file of ours.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use bevy::math::Vec3;
use nvengine_actors::{Does, FilesOfPeople, MoveFiles, PersonFiles, Way};
use nvengine_app::{Enters, Play, Starts};
use nvengine_input::grant_here;
use nvengine_loop::RunningGame;
use nvengine_world::axes::to_plugin;
use nvplay_contract::plan::LaunchPlan;
use nvsim_actors::forms::person::Person as PersonForm;
use nvsim_core::{Forms, Grants};
use nvsim_world::Space;
use nvsim_world::rows::cell::cells;

use crate::game;
use crate::views::{FILE, Person, Views, form};

/// The person that the player is, in a folder that says nothing about it. That the games have it under this number is a
/// `[hypothesis]`, and without it the first person counts.
const PLAYER: u32 = 7;

/// A folder that can be played.
#[derive(Debug, Clone)]
pub struct Town {
    pub play: Play,
    /// Its views. A folder without the file for them has none.
    pub views: Option<Views>,
}

impl Town {
    /// Opens a folder. What the player saves lies in `home`.
    pub fn open(folder: &Path, home: &Path) -> Result<Self, String> {
        let folder = std::path::absolute(folder).map_err(|error| error.to_string())?;
        let views = Views::read(&folder)?;
        let (plugins, archives) = match &views {
            Some(views) => (views.plugins.clone(), views.archives.clone()),
            None => (Vec::new(), Vec::new()),
        };
        let plugins = or_all(plugins, || files_in(&folder, &["esm", "esp"]))?;
        if plugins.is_empty() {
            return Err(format!("there is no plugin in {}", folder.display()));
        }
        let archives = or_all(archives, || files_in(&folder, &["bsa"]))?;
        let archives = archives.iter().map(|name| folder.join(name));
        let launch = plan(vec![folder.clone()], archives.collect(), plugins, home);

        // Where a game begins is known when the plugins are read, which the plan does.
        let nowhere = Enters {
            base: form(PLAYER)?,
            space: Space::World(form(PLAYER)?),
            at: [0.0; 3],
            around: 0,
        };
        let mut play = Play::of_plan(&launch, nowhere).map_err(|error| error.to_string())?;
        play.starts = goes_anywhere(play.starts);
        if let Some(views) = &views {
            let begins = &views.begins;
            play.name.clone_from(&views.name);
            play.enters = Enters {
                base: form(begins.person)?,
                space: begins.space.space()?,
                at: to_plugin(begins.at.into()),
                around: around(Vec3::from(begins.looks_at) - Vec3::from(begins.at)),
            };
            play.people = people(&views.people)?;
        } else {
            let game = RunningGame::new((play.starts)(Grants::new())?);
            play.enters = somewhere(game.world().stores().forms())
                .ok_or("no plugin of the folder has a worldspace and a person")?;
        }
        Ok(Self { play, views })
    }

    /// The game in a folder, with folders of mods over it. It begins nowhere: who plays goes to a place.
    pub fn of_game(folder: &Path, mods: &[PathBuf], home: &Path) -> Result<Self, String> {
        let launch = game::plan_of(folder, mods, home)?;
        let person = form(PLAYER)?;
        let enters = Enters {
            base: person,
            space: Space::Inside(person),
            at: [0.0; 3],
            around: 0,
        };
        let mut play = Play::of_plan(&launch, enters).map_err(|error| error.to_string())?;
        play.starts = goes_anywhere(play.starts);
        Ok(Self { play, views: None })
    }

    /// What there is to be seen, for somebody who has just opened it.
    pub fn says(&self) -> String {
        match &self.views {
            Some(views) => format!("{} has {} views.", views.name, views.all.len()),
            None => {
                format!("This folder has no file of views ({FILE}), so there is only the walk.")
            }
        }
    }
}

/// The launch plan of these folders. The archives come before the loose files, as in a game, and are here in the order in which
/// it loads them. Of two with the same file the one that is loaded first wins, and a plan has the weakest first.
pub fn plan(
    folders: Vec<PathBuf>,
    archives: Vec<PathBuf>,
    plugins: Vec<String>,
    home: &Path,
) -> LaunchPlan {
    let text = |path: PathBuf| path.to_string_lossy().into_owned();
    let plan = LaunchPlan {
        data_folders: folders.into_iter().map(text).collect(),
        archives: archives.into_iter().rev().map(text).collect(),
        plugins,
        saves_folder: text(home.join("saves")),
        overwrite_folder: text(home.join("overwrite")),
        ..LaunchPlan::default()
    };
    plan.sealed()
}

/// These names, or all when there are none.
fn or_all(
    names: Vec<String>,
    all: impl FnOnce() -> Result<Vec<String>, String>,
) -> Result<Vec<String>, String> {
    if names.is_empty() { all() } else { Ok(names) }
}

/// The names of the files in a folder that end like this: first all with the first ending, and those in their order.
pub fn files_in(folder: &Path, endings: &[&str]) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    let entries =
        std::fs::read_dir(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    for entry in entries {
        let name = entry.map_err(|error| error.to_string())?.file_name();
        let name = name.to_string_lossy().into_owned();
        let ending = Path::new(&name).extension();
        let ending = ending.map(|ending| ending.to_string_lossy().to_lowercase());
        let place = endings
            .iter()
            .position(|one| Some(*one) == ending.as_deref());
        if let Some(place) = place {
            found.push((place, name));
        }
    }
    found.sort();
    Ok(found.into_iter().map(|(_, name)| name).collect())
}

/// Lets the player of this machine play and stop the world with a menu, and go to another place, turn the clock and choose the
/// weather too, which the views need. In a game nobody may do that.
pub fn goes_anywhere(starts: Starts) -> Starts {
    Arc::new(move |grants| {
        starts(grant_here(grants, |grants, player| {
            let more = [
                nvsim_actors::RUN,
                nvsim_time::RUN,
                nvsim_time::WRITE,
                nvsim_weather::WRITE,
                nvsim_world::WRITE,
            ];
            let grants = nvsim_game::plays(grants, player);
            let give = |grants: Grants, permission| grants.with(player.clone(), permission);
            more.into_iter().fold(grants, give)
        }))
    })
}

/// How a body is turned that looks there, like [`Look::around`](nvsim_actors::Look::around): clockwise from the north, where a
/// whole turn is 65,536.
pub fn around(way: Vec3) -> u16 {
    let turn = way.x.atan2(-way.z) / std::f32::consts::TAU;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a turn is from 0 to less than 1, and 65,536 is 0 again"
    )]
    let steps = (turn.rem_euclid(1.0) * 65_536.0).round() as u32;
    u16::try_from(steps % 65_536).unwrap_or(0)
}

/// Where somebody can stand in a folder that does not say it: the middle of the first worldspace with a land, or of the first
/// room, as the player or as the first person that there is.
fn somewhere(forms: Forms<'_>) -> Option<Enters> {
    let mut people = forms.ids_of::<PersonForm>();
    let player = form(PLAYER).ok()?;
    let base = if forms.get::<PersonForm>(player).is_some() {
        player
    } else {
        people.next()?
    };
    let mut rows = cells(forms);
    // The land under the middle of a worldspace comes before every other cell, and a room comes last.
    rows.sort_by_key(|(id, row)| {
        let is_in_the_middle = row.grid == Some([0, 0]) && row.land.is_some();
        (
            !is_in_the_middle,
            matches!(row.space, Space::Inside(_)),
            *id,
        )
    });
    let (_, row) = rows.first()?;
    let height = row
        .land
        .as_ref()
        .map_or(0.0, |land| land.ground.height(0, 0));
    Some(Enters {
        base,
        space: row.space,
        at: [0.0, 0.0, height],
        around: 0,
    })
}

/// The files of the people, by the reference of each.
fn people(all: &[Person]) -> Result<FilesOfPeople, String> {
    let own = all.iter().map(|person| {
        let animations = person.animations.iter().map(|(name, file)| {
            let does = match name.as_str() {
                "stands" => Does::Stands,
                "walks" => Does::Walks(Way::Ahead),
                "runs" => Does::Runs(Way::Ahead),
                _ => return Err(format!("nobody has a movement called {name}")),
            };
            Ok((does, file.clone()))
        });
        let moves = MoveFiles {
            skeleton: person.skeleton.clone(),
            animations: animations.collect::<Result<_, _>>()?,
            head: person.head.clone(),
        };
        let models = person.models.iter().map(|model| model.as_str().into());
        let files = PersonFiles {
            moves: Arc::new(moves),
            models: models.collect(),
            ..PersonFiles::default()
        };
        Ok((form(person.who)?, Arc::new(files)))
    });
    Ok(FilesOfPeople {
        own: own.collect::<Result<_, String>>()?,
        ..FilesOfPeople::default()
    })
}
