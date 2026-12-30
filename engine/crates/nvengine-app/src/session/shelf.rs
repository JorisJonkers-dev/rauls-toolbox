// SPDX-License-Identifier: GPL-3.0-only

//! The saves as the menus show them: by character, with the day and the time of the player's own clock.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use nvengine_loop::Saves;
use nvengine_ui::When;
use nvengine_ui::screens::load::{Character, Made, Save};
use nvengine_ui::screens::start::{LastSave, SavedAt};
use nvsim_actors::CharacterId;
use nvsim_save::{SaveEntry, SaveName, characters};

/// What the menus show, made anew when the saves, the character that is played, or the day are other ones.
#[derive(Debug)]
pub struct Shelf {
    /// How many saves there are.
    pub saves: u32,
    /// The characters, the one that is played first and then the one that was played last.
    pub characters: Arc<[Character]>,
    /// The save with which the player goes on.
    pub newest: Option<LastSave>,
    list: Option<Arc<Vec<SaveEntry>>>,
    of: Option<(Option<CharacterId>, i64)>,
    zone: TimeZone,
}

impl Default for Shelf {
    fn default() -> Self {
        Self {
            saves: 0,
            characters: Arc::default(),
            newest: None,
            list: None,
            of: None,
            zone: TimeZone::system(),
        }
    }
}

impl Shelf {
    /// Looks at the saves, and says whether they are other ones than before.
    pub fn follow(&mut self, saves: &Saves, played: Option<CharacterId>, now: u64) -> bool {
        let list = saves.list();
        let is_new = match (&self.list, list) {
            (Some(before), Some(list)) => !Arc::ptr_eq(before, list),
            (before, list) => before.is_some() != list.is_some(),
        };
        let of = (played, day(now, &self.zone));
        if !is_new && self.of == Some(of) {
            return false;
        }
        self.of = Some(of);
        self.list = list.cloned();
        let list = self.list.as_ref().map_or(&[][..], |list| &list[..]);
        let about = |save: &SaveEntry| about(save, now, &self.zone);
        self.saves = u32::try_from(list.len()).unwrap_or(u32::MAX);
        self.newest = list.iter().find(|save| save.head.is_ok()).map(about);
        self.characters = shown(list, played, about);
        is_new
    }

    /// The pictures beside the saves: the role of each and its file. `folder` is that of the saves.
    pub fn pictures(&self, folder: &Path) -> impl Iterator<Item = (String, PathBuf)> {
        let all = self.list.iter().flat_map(|list| list.iter());
        all.filter_map(move |save| {
            let file = save.name.picture();
            // Part by part, so that it is a path of this system.
            let path = file
                .split('/')
                .fold(folder.to_owned(), |path, part| path.join(part));
            Some((role(save)?, path))
        })
    }
}

/// The name of a picture in the menus. The next save with this name has another one, so its picture is not mistaken for this one.
fn role(save: &SaveEntry) -> Option<String> {
    let role = || format!("save {} {}", save.name, save.saved());
    save.has_picture.then(role)
}

/// The characters in their order for the page.
fn shown(
    list: &[SaveEntry],
    played: Option<CharacterId>,
    about: impl Fn(&SaveEntry) -> LastSave,
) -> Arc<[Character]> {
    let mut all = characters(list);
    // The order of the others stays.
    all.sort_by_key(|one| played.is_none() || one.id != played.map(|played| played.0));
    let shown = all.into_iter().map(|character| {
        let saves = character.saves.iter().map(|save| Save {
            key: save.name.to_string(),
            title: save
                .card()
                .map_or_else(String::new, |card| card.title.clone()),
            made: made(&save.name),
            is_damaged: save.head.is_err(),
            others: save.card().map_or_else(Vec::new, |card| {
                let others = card.characters.iter().skip(1);
                others.map(|other| other.name.clone()).collect()
            }),
            about: about(save),
        });
        Character {
            key: key(character.id),
            name: character.name.to_owned(),
            is_played: character.id.is_some() && character.id == played.map(|played| played.0),
            saves: saves.collect(),
        }
    });
    shown.collect()
}

/// What names a character in the pages. The saves without one have an empty key.
fn key(id: Option<u64>) -> String {
    id.map_or_else(String::new, |id| format!("{id:016x}"))
}

/// How a save came to be, and the number that it has.
fn made(name: &SaveName) -> Made {
    let made = || {
        name.folder()?;
        let (word, number) = name.base().split_once('-')?;
        let made = match word {
            "save" => Made::ByHand,
            "quick" => Made::Quick,
            "auto" => Made::Auto,
            _ => return None,
        };
        Some(made(number.parse().ok()?))
    };
    made().unwrap_or_default()
}

fn about(save: &SaveEntry, now: u64, zone: &TimeZone) -> LastSave {
    let saved = (save.saved() > 0).then(|| saved_at(save.saved(), now, zone));
    let picture = role(save);
    let Some(card) = save.card() else {
        return LastSave {
            picture,
            saved,
            ..LastSave::default()
        };
    };
    let owner = card.owner();
    LastSave {
        name: owner.map_or_else(String::new, |owner| owner.name.clone()),
        picture,
        place: card.place.clone(),
        when: card.clock.map(|clock| When {
            year: clock.year,
            month: clock.month,
            day: clock.day,
            weekday: None,
            hour: clock.hour,
            minute: clock.minute,
        }),
        moon: None,
        level: owner.and_then(|owner| owner.level).map(u32::from),
        played: Some(Duration::from_secs(card.played)),
        saved,
    }
}

/// The day with this second at the place of the player, counted from the first one of 1970.
fn day(second: u64, zone: &TimeZone) -> i64 {
    at(second, zone).0
}

/// The day and the clock of the player at this second.
fn at(second: u64, zone: &TimeZone) -> (i64, [u8; 2]) {
    let second = i64::try_from(second).ok();
    let time = second.and_then(|second| Timestamp::from_second(second).ok());
    let time = time.unwrap_or(Timestamp::MAX);
    let local = time.as_second() + i64::from(zone.to_offset(time).seconds());
    let minutes = local.rem_euclid(86_400) / 60;
    let clock = [minutes / 60, minutes % 60].map(|part| u8::try_from(part).unwrap_or_default());
    (local.div_euclid(86_400), clock)
}

/// When something was saved. A second that is still to come, as after a clock was put back, is of today.
fn saved_at(saved: u64, now: u64, zone: &TimeZone) -> SavedAt {
    let (day_of_it, clock) = at(saved, zone);
    let ago = day(now, zone) - day_of_it;
    SavedAt {
        days_ago: u32::try_from(ago).unwrap_or_default(),
        clock,
    }
}

/// The newest save that somebody can go on with: of this character, or of all.
pub fn newest(saves: &Saves, of: Option<CharacterId>) -> Option<SaveName> {
    let mut whole = saves.list()?.iter().filter(|save| save.head.is_ok());
    let save = whole.find(|save| of.is_none_or(|of| save.character() == Some(of.0)))?;
    Some(save.name.clone())
}

/// The names of all saves of a character.
pub fn all_of(saves: &Saves, of: &str) -> Vec<SaveName> {
    let all = saves.list().into_iter().flat_map(|list| list.iter());
    let his = all.filter(|save| key(save.character()) == of);
    his.map(|save| save.name.clone()).collect()
}

/// How many characters have saves.
pub fn how_many(saves: &Saves) -> usize {
    let list = saves.list().map_or(&[][..], |list| &list[..]);
    let all = characters(list);
    all.iter()
        .filter(|character| character.id.is_some())
        .count()
}

#[cfg(test)]
#[path = "shelf/tests.rs"]
mod tests;
