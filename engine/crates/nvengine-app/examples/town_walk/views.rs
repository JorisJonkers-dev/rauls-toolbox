// SPDX-License-Identifier: GPL-3.0-only

//! The file of the views, which lies beside the plugin of a town. No game has one: it is ours.
//!
//! Everything in it counts in metres, with the axes of `nvengine_world::axes`: X to the east, Y up and Z to the south. A height
//! is one of the world and does not count from the ground. An id is the number of a record in the first plugin.

use std::collections::BTreeMap;
use std::path::Path;

use bevy::math::Vec3;
use nvdata_resolve::FormId;
use nvsim_time::FirstDay;
use nvsim_world::Space;
use serde::Deserialize;

use crate::guide::Stop;

/// The name of the file.
pub const FILE: &str = "views.json";

/// The form of the file that this program reads.
const VERSION: u32 = 1;

/// What the file says.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Views {
    version: u32,
    /// What the place is called, for the title of the window.
    pub name: String,
    /// The plugins in their order. Without any it is those that lie in the folder.
    #[serde(default)]
    pub plugins: Vec<String>,
    /// The archives in their order. Without any it is those that lie in the folder.
    #[serde(default)]
    pub archives: Vec<String>,
    /// Where a new game begins, and as whom.
    pub begins: Begins,
    /// The record of each weather that a view can name.
    #[serde(default)]
    pub weathers: BTreeMap<String, u32>,
    /// The views, in the order in which one goes through them.
    #[serde(default, rename = "views")]
    pub all: Vec<View>,
    /// The files of people whose records do not say how they look.
    #[serde(default)]
    pub people: Vec<Person>,
}

/// When and where a new game begins.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Begins {
    /// The record of the person that the player is.
    pub person: u32,
    pub space: Where,
    /// Where the feet are.
    pub at: [f32; 3],
    pub looks_at: [f32; 3],
    /// The day on which the game begins: year, month (from 1) and day of the month. Without it, the day of the game
    /// that the folder is played as.
    #[serde(default)]
    pub day: Option<[u16; 3]>,
}

/// A worldspace or a room, by its record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Where {
    World(u32),
    Room(u32),
}

/// A place from which the town is seen, with its time and its weather.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub name: String,
    /// What there is to be seen.
    #[serde(default)]
    pub shows: String,
    pub space: Where,
    pub eye: [f32; 3],
    pub looks_at: [f32; 3],
    /// From 0 to less than 24.
    pub hour: f32,
    #[serde(default)]
    pub weather: String,
}

/// Which files somebody has.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    /// The reference that places them.
    pub who: u32,
    pub skeleton: String,
    /// The bone that turns to where they look.
    #[serde(default)]
    pub head: String,
    /// The animation of each movement, by its name: `stands`, `walks` or `runs`.
    #[serde(default)]
    pub animations: BTreeMap<String, String>,
    pub models: Vec<String>,
}

/// The form with this number in the first plugin.
pub fn form(number: u32) -> Result<FormId, String> {
    FormId::from_parts(0, number)
        .map_err(|_| format!("{number:#x} is no number of a record in one plugin"))
}

impl View {
    /// The place from which it is seen.
    pub fn stop(&self, views: &Views) -> Result<Stop, String> {
        let weather = views.weathers.get(&self.weather);
        Ok(Stop {
            eye: self.eye.into(),
            looks_at: self.looks_at.into(),
            lens: None,
            space: self.space.space()?,
            hour: self.hour,
            weather: weather.map(|weather| form(*weather)).transpose()?,
        })
    }
}

impl Where {
    pub fn space(self) -> Result<Space, String> {
        Ok(match self {
            Self::World(world) => Space::World(form(world)?),
            Self::Room(cell) => Space::Inside(form(cell)?),
        })
    }
}

impl Begins {
    /// The day on which the game begins, when the file names one. Without it the game keeps the day of its table.
    pub fn first_day(&self) -> Result<Option<FirstDay>, String> {
        let Some([year, month, day]) = self.day else {
            return Ok(None);
        };
        let month = u8::try_from(month).map_err(|_| format!("the month {month} is above 255"))?;
        let day = u8::try_from(day).map_err(|_| format!("the day {day} is above 255"))?;
        let first = FirstDay::new(year, month, day)
            .ok_or_else(|| format!("there is no {year}-{month}-{day}"))?;
        Ok(Some(first))
    }
}

impl Views {
    /// The views of a folder, or nothing when it has no such file.
    pub fn read(folder: &Path) -> Result<Option<Self>, String> {
        let file = folder.join(FILE);
        match std::fs::read_to_string(&file) {
            Ok(text) => Self::of(&text).map(Some),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.to_string()),
        }
        .map_err(|why| format!("{}: {why}", file.display()))
    }

    fn of(text: &str) -> Result<Self, String> {
        let views: Self = serde_json::from_str(text).map_err(|error| error.to_string())?;
        if views.version != VERSION {
            let found = views.version;
            return Err(format!(
                "it has version {found}, and this program reads version {VERSION}"
            ));
        }
        for (number, view) in views.all.iter().enumerate() {
            views
                .check(view, &views.all[..number])
                .map_err(|why| format!("the view {}: {why}", view.name))?;
        }
        Ok(views)
    }

    fn check(&self, view: &View, before: &[View]) -> Result<(), String> {
        let is_one = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
        if view.name.is_empty() || !view.name.chars().all(is_one) {
            return Err(
                "a name has letters, digits and hyphens, because a file gets it".to_owned(),
            );
        }
        if before.iter().any(|other| other.name == view.name) {
            return Err("there are two of that name".to_owned());
        }
        if !(0.0..24.0).contains(&view.hour) {
            return Err(format!("there is no hour {}", view.hour));
        }
        if Vec3::from(view.eye).distance(view.looks_at.into()) < 0.01 {
            return Err("it looks nowhere".to_owned());
        }
        if !self.weathers.is_empty() && !self.weathers.contains_key(&view.weather) {
            return Err(format!("there is no weather {:?}", view.weather));
        }
        Ok(())
    }

    /// The number of the view with this name.
    pub fn find(&self, name: &str) -> Result<usize, String> {
        let found = self.all.iter().position(|view| view.name == name);
        found.ok_or_else(|| {
            let names: Vec<_> = self.all.iter().map(|view| view.name.as_str()).collect();
            format!("there is no view {name}. There are: {}", names.join(", "))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(views: &str) -> Result<Views, String> {
        Views::of(&format!(
            r#"{{"version": 1, "name": "Dry Creek", "weathers": {{"clear": 9}}, "views": [{views}],
            "begins": {{"person": 7, "space": {{"world": 96}}, "at": [0, 0, 0], "looks_at": [0, 0, -1]}}}}"#
        ))
    }

    fn view(name: &str, hour: f32, weather: &str) -> String {
        format!(
            r#"{{"name": "{name}", "space": {{"room": 97}}, "eye": [1, 2, 3], "looks_at": [1, 2, 0], "hour": {hour}, "weather": "{weather}"}}"#
        )
    }

    #[test]
    fn a_file_is_read_and_a_wrong_one_says_what_is_wrong() {
        let views = with(&view("well", 6.5, "clear")).unwrap();
        assert_eq!(views.find("well"), Ok(0));
        assert_eq!(views.all[0].space, Where::Room(97));
        assert_eq!(
            views.find("creek").unwrap_err(),
            "there is no view creek. There are: well"
        );
        for (view, why) in [
            (view("the well", 6.5, "clear"), "a name has letters"),
            (view("well", 24.0, "clear"), "there is no hour 24"),
            (view("well", 6.5, "hail"), "there is no weather \"hail\""),
            (
                [view("well", 6.5, "clear"), view("well", 7.0, "clear")].join(","),
                "there are two of that name",
            ),
        ] {
            let error = with(&view).unwrap_err();
            assert!(error.contains(why), "{error}");
        }
        let newer = Views::of(
            r#"{"version": 2, "name": "", "begins": {"person": 7, "space": {"world": 96}, "at": [0, 0, 0], "looks_at": [0, 0, -1]}}"#,
        );
        assert!(newer.unwrap_err().contains("version 2"));
    }
}
