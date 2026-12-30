// SPDX-License-Identifier: GPL-3.0-only

//! The places of a suite, and what the player does there.

use crate::places::At;
use crate::words::amount;

/// The places of the made-up town that `nvdev-town` writes, for each suite. All of `quick` takes about half a minute, and
/// loading comes to that.
pub const QUICK: &str = "\
stand street  --view junction
turn  corner  --view junction
menu  pause   --view junction
hours day     --view junction
walk  north   --view alder-north
come  door    --view house-inside
stand room    --view house-inside
come  outside --view junction
load  game    --view junction --seconds 3
begin anew    --view junction --seconds 3
";
pub const SOAK: &str = "\
come  ruins    --view ruins-dust
come  sinkhole --view sinkhole-dawn
come  door     --view house-inside
come  diner    --view diner-dusk
come  station  --view station-night
come  tower    --view tower
come  rain     --view rain-night
come  street   --view junction
turn  corner   --view junction --seconds 8
walk  north    --view alder-north --seconds 30
come  back     --view back-yard
begin anew-begin       --view junction
load  anew-load        --view junction --seconds 3
continue anew-continue --view junction
";

/// What the player does at a place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Does {
    /// Stands and looks.
    Stands,
    /// Turns round, and round again.
    Turns,
    /// Goes on straight ahead, so many metres in a second, over the borders of the cells.
    Walks(f32),
    /// Is at the place of the line before, and comes to this one at once, as through a door or from far away.
    Comes,
    /// Saves the game and loads it again, as from the pause.
    Loads,
    /// Leaves the game for the first screen, and begins a new one there a moment later.
    Begins,
    /// Saves the game, leaves it for the first screen, and continues it there a moment later.
    Continues,
    /// Opens and closes a menu.
    Opens,
    /// Stands while so many hours go by in a second.
    Sees(f32),
}

impl Does {
    /// How long that takes when nobody says it: as short as the numbers allow, because a whole suite has a minute.
    pub const fn seconds(self) -> f32 {
        match self {
            Self::Stands | Self::Comes => 2.0,
            // A game takes as long as it needs.
            Self::Opens | Self::Begins | Self::Continues => 3.0,
            // In a large game most of it is behind the loading screen.
            Self::Loads => 9.0,
            // Twice round.
            Self::Turns => 3.2,
            Self::Sees(_) => 4.0,
            // It has to pass the border of a cell.
            Self::Walks(_) => 7.0,
        }
    }

    /// Whether a game begins or is loaded there, which takes the place of the one before it.
    pub const fn is_anew(self) -> bool {
        matches!(self, Self::Begins | Self::Loads | Self::Continues)
    }

    /// Whether the player leaves the game for the first screen and chooses one there.
    pub const fn is_from_the_first_screen(self) -> bool {
        matches!(self, Self::Begins | Self::Continues)
    }
}

/// Where a place is.
#[derive(Debug, Clone, PartialEq)]
pub enum Where {
    /// A view of the town.
    View(String),
    At(At, f32),
}

/// One place.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub name: String,
    pub does: Does,
    pub place: Where,
    pub seconds: f32,
}

impl Line {
    /// Nothing when it is not understood.
    fn of(line: &str) -> Option<Self> {
        let mut words = line.split_whitespace();
        let mut does = match words.next()? {
            "stand" => Does::Stands,
            "turn" => Does::Turns,
            "walk" => Does::Walks(12.0),
            "come" => Does::Comes,
            "load" => Does::Loads,
            "begin" => Does::Begins,
            "continue" => Does::Continues,
            "menu" => Does::Opens,
            "hours" => Does::Sees(6.0),
            _ => return None,
        };
        let name = words.next()?.to_owned();
        let (mut view, mut at, mut hour) = (None, None::<At>, 12.0);
        let mut all = Self {
            name,
            does,
            place: Where::View(String::new()),
            seconds: does.seconds(),
        };
        while let Some(word) = words.next() {
            let value = words.next()?;
            match word {
                "--view" => view = Some(value.to_owned()),
                "--at" => at = At::of(value, [words.next()?, words.next()?, words.next()?]),
                "--look" => at.as_mut()?.look = Some(value.parse().ok()?),
                "--hour" => hour = value.parse().ok()?,
                "--seconds" => all.seconds = amount(value)?,
                "--speed" => match &mut does {
                    Does::Walks(speed) | Does::Sees(speed) => *speed = amount(value)?,
                    _ => return None,
                },
                _ => return None,
            }
        }
        all.does = does;
        all.place = match (view, at) {
            (Some(view), None) => Where::View(view),
            (None, Some(at)) => Where::At(at, hour),
            _ => return None,
        };
        Some(all)
    }
}

/// The places in a text.
pub fn read(text: &str) -> Result<Vec<Line>, String> {
    let lines = (1..).zip(text.lines()).filter_map(|(number, line)| {
        let line = line.split('#').next().unwrap_or_default().trim();
        let read = || Line::of(line).ok_or_else(|| format!("the line {number} is not understood"));
        (!line.is_empty()).then(read)
    });
    lines.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_suite_is_read_line_by_line_and_a_wrong_line_is_named() {
        let all = read(
            "# hills\n\nstand hills --view well\nwalk road --at 0000003C 1 2 3 --look 90 --hour 7 --speed 5 --seconds 2 # east\n",
        );
        let all = all.unwrap();
        assert_eq!((all[0].does, all[0].seconds), (Does::Stands, 2.0));
        assert_eq!(all[0].place, Where::View("well".to_owned()));
        assert_eq!((all[1].does, all[1].seconds), (Does::Walks(5.0), 2.0));
        let Where::At(at, hour) = &all[1].place else {
            panic!("{:?}", all[1]);
        };
        assert_eq!(
            (at.place, at.look, *hour),
            ([1.0, 2.0, 3.0], Some(90.0), 7.0)
        );
        let quick = read(QUICK).unwrap();
        let long: f32 = quick.iter().map(|line| line.seconds).sum();
        assert!(quick.len() == 10 && long < 32.0, "{long}");
        let soak = read(SOAK).unwrap();
        assert!(soak.iter().any(|line| line.does == Does::Comes));
        // Every way to a game is there, so that one that keeps the game before it is seen.
        let anew = soak.iter().filter(|line| line.name.starts_with("anew-"));
        let anew: Vec<_> = anew.map(|line| line.does).collect();
        assert_eq!(anew, [Does::Begins, Does::Loads, Does::Continues]);
        assert!(anew.iter().all(|does| does.is_anew()));
        for wrong in [
            "sit there --view well",
            "stand",
            "stand there",
            "stand there --view well --at 3C 1 2 3",
            "stand there --view well --speed 4",
            "stand there --at 3C 1 2",
        ] {
            let why = read(&format!("\n{wrong}")).unwrap_err();
            assert_eq!(why, "the line 2 is not understood", "{wrong}");
        }
    }
}
