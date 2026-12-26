// SPDX-License-Identifier: GPL-3.0-only

//! The one answer to whether a game may start, with its words. Raul and the engine both give it to the player.

use std::fmt;

use nvbase_time::civil::{civil_from_days, day_of};
use nvplay_contract::game::{Game, Played};

use crate::{Invalid, NOTICE_SECONDS, Ownership};

/// A yes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Allowed {
    /// Until when, in seconds since the Unix epoch.
    pub until: u64,
    /// Whether that is so soon that the player has to hear of it.
    pub ends_soon: bool,
}

/// Why it is no yes. It is written as the player reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// There is a document and nobody can read it.
    NotRead,
    /// Nobody can say which copy of the game it is. The text says why.
    NoCopy(String),
    /// No account that was checked owns these games.
    NotOwned(Vec<Game>),
    /// A record does not allow it.
    Invalid(Invalid),
}

/// What the player can do about a [`Refused`]. Everything happens in Raul, because the engine asks no store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Help {
    /// What to do, without a full stop.
    pub what: &'static str,
    /// The commands of Raul that do it. One of them is enough.
    pub commands: &'static [&'static str],
}

/// For whoever has to sign in, at one store or the other.
const LOGIN: &[&str] = &["raul account login --steam", "raul account login --gog"];
/// For whoever has signed in before. It says itself when that has to be done again.
const RENEW: &[&str] = &["raul account renew"];

/// `games` in a sentence.
#[must_use]
pub fn titles(games: &[Game]) -> String {
    let titles = games.iter().map(|&game| Played::with(game, &[]).name);
    titles.collect::<Vec<_>>().join(" and ")
}

/// Decides whether `games` may start at the time `now`, by what came of reading the document.
///
/// `copy` gives the identity of the copy of the game, from [`data_folder_id`](crate::data_folder_id). It is asked only when
/// the document does not say no by itself, so nobody opens a file of the game for a player who has never signed in.
///
/// # Errors
///
/// Returns [`Refused`] with the reason.
pub fn answer<E>(
    document: Result<&Ownership, E>,
    now: u64,
    games: &[Game],
    copy: impl FnOnce() -> Result<String, String>,
) -> Result<Allowed, Refused> {
    let ownership = document.map_err(|_| Refused::NotRead)?;
    #[cfg(all(feature = "test-record", debug_assertions))]
    if ownership.counts_for_all {
        return Ok(Allowed {
            until: u64::MAX,
            ends_soon: false,
        });
    }
    ownership.may_allow(now).map_err(Refused::Invalid)?;
    let missing = ownership.missing(games);
    if !missing.is_empty() {
        return Err(Refused::NotOwned(missing));
    }
    // When the checks are too old for every copy, nobody has to look which one this is.
    let any = ownership.until(now, None, games);
    any.map_err(Refused::Invalid)?;
    let copy = copy().map_err(Refused::NoCopy)?;
    let until = ownership.allows(now, &copy, games);
    let until = until.map_err(Refused::Invalid)?;
    Ok(Allowed {
        until,
        ends_soon: until.saturating_sub(now) <= NOTICE_SECONDS,
    })
}

impl Allowed {
    /// What the player reads in the last days.
    #[must_use]
    pub fn notice(&self) -> Option<String> {
        self.ends_soon.then(|| {
            let days = day_of(i64::try_from(self.until).unwrap_or(i64::MAX));
            let (year, month, day) = civil_from_days(days);
            format!(
                "Raul could not check for a while that you own the game. The engine starts it until \
                 {year:04}-{month:02}-{day:02}. Go online and run `raul account renew` before that day"
            )
        })
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRead => f.write_str("the last check that you own the game cannot be read"),
            Self::NoCopy(why) => f.write_str(why),
            Self::NotOwned(games) => write!(f, "{} ({})", Invalid::GameNotOwned, titles(games)),
            Self::Invalid(why) => why.fmt(f),
        }
    }
}

impl std::error::Error for Refused {}

impl Refused {
    /// What the player can do now.
    #[must_use]
    pub const fn help(&self) -> Help {
        /// No command brings a file back.
        const NONE: &[&str] = &[];
        let (what, commands) = match self {
            Self::NotRead => ("Sign in with Raul again", LOGIN),
            Self::NoCopy(_) => ("Look whether the game is whole and where it was", NONE),
            Self::NotOwned(_) | Self::Invalid(Invalid::GameNotOwned) => {
                ("Sign in with Raul, with the account that bought it", LOGIN)
            }
            Self::Invalid(Invalid::NoRecord) => {
                ("Sign in with Raul to the store where you bought it", LOGIN)
            }
            Self::Invalid(Invalid::Expired) => ("Go online and let Raul check again", RENEW),
            Self::Invalid(Invalid::OtherDataFolder) => {
                ("Let Raul check again, for this copy too", RENEW)
            }
            Self::Invalid(Invalid::FromTheFuture | Invalid::ClockSetBack) => (
                "Set the clock right, or go online and let Raul check again",
                RENEW,
            ),
        };
        Help { what, commands }
    }

    /// Why, and what to do, in one line.
    #[must_use]
    pub fn line(&self) -> String {
        let Help { what, commands } = self.help();
        let commands: Vec<_> = commands.iter().map(|line| format!("`{line}`")).collect();
        let colon = if commands.is_empty() { "" } else { ": " };
        format!("{self}. {what}{colon}{}", commands.join(" or "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DEFAULT_OFFLINE_SECONDS, NotRead, OwnershipRecord, Store};

    const DAY: u64 = 24 * 60 * 60;
    const DAY_ONE: u64 = 1_700_000_000;
    const ONE: Game = Game::ALL[0];
    const TWO: Game = Game::ALL[1];

    fn checked(at: u64) -> Ownership {
        let mut ownership = Ownership::default();
        let record = OwnershipRecord {
            store: Store::Steam,
            account_hash: "made-up-hash".to_owned(),
            checked_at: at,
            data_folder_id: "a".to_owned(),
            games: vec![ONE],
        };
        ownership.checked(Store::Steam, at, vec![record]);
        ownership
    }

    fn ask(ownership: &Ownership, now: u64, copy: &str) -> Result<Allowed, Refused> {
        answer(Ok::<_, NotRead>(ownership), now, &[ONE], || {
            Ok(copy.to_owned())
        })
    }

    #[test]
    fn it_starts_and_the_player_hears_of_the_end_a_week_before_it() {
        let mine = checked(DAY_ONE);
        let until = DAY_ONE + DEFAULT_OFFLINE_SECONDS;
        let at = |now| ask(&mine, now, "a").unwrap();
        let ends_soon = |ends_soon| Allowed { until, ends_soon };
        assert_eq!(at(until - NOTICE_SECONDS - 1), ends_soon(false));
        assert_eq!(at(DAY_ONE).notice(), None);
        assert_eq!(at(until - NOTICE_SECONDS), ends_soon(true));
        let notice = at(until).notice().unwrap();
        // 1,700,000,000 is the 14th of November 2023.
        assert!(notice.contains("until 2023-12-14."), "{notice}");
        assert!(notice.contains("`raul account renew`"), "{notice}");
    }

    #[test]
    fn no_file_of_the_game_is_asked_for_when_the_document_says_no_by_itself() {
        let never = || panic!("that opens a file of the game");
        let mine = checked(DAY_ONE);
        let no = |document: Result<&Ownership, NotRead>, now, games: &[Game]| {
            answer(document, now, games, never).unwrap_err()
        };
        assert_eq!(no(Err(NotRead), DAY_ONE, &[ONE]), Refused::NotRead);
        let nobody = Ownership::default();
        let no_record = Refused::Invalid(Invalid::NoRecord);
        assert_eq!(no(Ok(&nobody), DAY_ONE, &[ONE]), no_record);
        let back = Refused::Invalid(Invalid::ClockSetBack);
        assert_eq!(no(Ok(&mine), DAY_ONE - 2 * DAY, &[ONE]), back);
        let late = DAY_ONE + DEFAULT_OFFLINE_SECONDS + 1;
        let old = Refused::Invalid(Invalid::Expired);
        assert_eq!(no(Ok(&mine), late, &[ONE]), old);
        let mut ahead = checked(DAY_ONE);
        ahead.latest_time_seen = 0;
        let future = Refused::Invalid(Invalid::FromTheFuture);
        assert_eq!(no(Ok(&ahead), DAY_ONE - 2 * DAY, &[ONE]), future);
        let both = no(Ok(&mine), DAY_ONE, &[ONE, TWO]);
        assert_eq!(both, Refused::NotOwned(vec![TWO]));
        assert!(both.to_string().ends_with("(Fallout 3)"), "{both}");
    }

    #[test]
    fn a_copy_that_nobody_knows_and_another_one_are_no_yes() {
        let mine = checked(DAY_ONE);
        let other = ask(&mine, DAY_ONE, "b").unwrap_err();
        assert_eq!(other, Refused::Invalid(Invalid::OtherDataFolder));
        let nobody_knows = answer(Ok::<_, NotRead>(&mine), DAY_ONE, &[ONE], || {
            Err("made up".to_owned())
        });
        assert_eq!(nobody_knows, Err(Refused::NoCopy("made up".to_owned())));
    }

    /// The whole crate is tested with the feature and without it, and the answer must differ.
    #[test]
    fn the_record_for_tests_counts_only_where_it_is_built_in() {
        let text = r#"{ "schema_version": 1, "latest_time_seen": 0, "records": [], "counts_for_all": true }"#;
        let read = Ownership::from_json(text).unwrap();
        let answer = answer(Ok::<_, NotRead>(&read), DAY_ONE, &[ONE, TWO], || {
            panic!("that opens a file of the game")
        });
        if cfg!(all(feature = "test-record", debug_assertions)) {
            assert_eq!(answer.unwrap().notice(), None);
        } else {
            assert_eq!(answer, Err(Refused::Invalid(Invalid::NoRecord)));
        }
    }

    #[test]
    fn every_reason_says_what_to_do_in_raul() {
        let invalid = [
            Invalid::NoRecord,
            Invalid::Expired,
            Invalid::FromTheFuture,
            Invalid::ClockSetBack,
            Invalid::OtherDataFolder,
            Invalid::GameNotOwned,
        ];
        let invalid = invalid.map(Refused::Invalid);
        let others = [Refused::NotRead, Refused::NotOwned(vec![ONE])];
        for refused in invalid.into_iter().chain(others) {
            let line = refused.line();
            assert!(line.starts_with(&format!("{refused}. ")), "{line}");
            assert!(line.contains(": `raul account "), "{line}");
        }
        assert_eq!(
            Refused::Invalid(Invalid::Expired).line(),
            "the last check that you own the game is more than 30 days old. Go online and let Raul check again: \
             `raul account renew`"
        );
        let line = Refused::NoCopy("there is no game".to_owned()).line();
        assert!(line.starts_with("there is no game. Look ") && !line.ends_with(' '));
    }
}
