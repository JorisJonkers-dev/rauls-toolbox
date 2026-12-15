// SPDX-License-Identifier: GPL-3.0-only

//! Picks as a Profile stores them (`nvmod_core::ProfilePick`, plain strings) and as this crate
//! holds them ([`Picks`]). Pure conversions with errors as values.

use std::fmt;

use nvmod_core::ProfilePick;

use crate::id::{EmptyModId, GroupId, ModId, NameRefused};
use crate::picks::{Pick, Picks, PicksError};

/// Why the picks a Profile stores are not usable picks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredError {
    /// A pick names a group that is not a slug.
    Group {
        /// The text stored.
        group: String,
        /// Why it is refused.
        why: NameRefused,
    },
    /// A pick names no mod.
    Mod(EmptyModId),
    /// The picks as a list are refused (a repeat).
    Picks(PicksError),
}

impl fmt::Display for StoredError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Group { group, why } => write!(f, "the stored group `{group}` is refused: {why}"),
            Self::Mod(why) => write!(f, "a stored pick names no mod: {why}"),
            Self::Picks(why) => write!(f, "the stored picks are refused: {why}"),
        }
    }
}

impl std::error::Error for StoredError {}

/// The picks of a Profile record.
///
/// # Errors
///
/// [`StoredError`] for the first pick that is not a group and a mod, or a repeat.
pub fn from_stored(stored: &[ProfilePick]) -> Result<Picks, StoredError> {
    let mut picks = Vec::with_capacity(stored.len());
    for pick in stored {
        picks.push(Pick {
            group: GroupId::new(&pick.group).map_err(|why| StoredError::Group {
                group: pick.group.clone(),
                why,
            })?,
            mod_id: ModId::new(&pick.mod_name).map_err(StoredError::Mod)?,
        });
    }
    Picks::new(picks).map_err(StoredError::Picks)
}

/// The picks as a Profile record stores them, in order.
#[must_use]
pub fn to_stored(picks: &Picks) -> Vec<ProfilePick> {
    picks
        .picks()
        .iter()
        .map(|pick| ProfilePick {
            group: pick.group.as_str().to_owned(),
            mod_name: pick.mod_id.as_str().to_owned(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stored(group: &str, name: &str) -> ProfilePick {
        ProfilePick {
            group: group.to_owned(),
            mod_name: name.to_owned(),
        }
    }

    #[test]
    fn stored_picks_convert_both_ways_and_keep_their_order() {
        let list = vec![
            stored("roads", "B"),
            stored("rocks", "A"),
            stored("roads", "A"),
        ];
        let picks = from_stored(&list).unwrap();
        assert_eq!(picks.picks().len(), 3);
        assert_eq!(to_stored(&picks), list);
    }

    #[test]
    fn nothing_stored_is_no_picks() {
        assert!(from_stored(&[]).unwrap().is_empty());
        assert_eq!(to_stored(&Picks::default()), Vec::new());
    }

    #[test]
    fn a_group_that_is_not_a_slug_is_an_error_value_naming_it() {
        let error = from_stored(&[stored("Road Bed", "A")]).unwrap_err();
        assert!(matches!(&error, StoredError::Group { group, .. } if group == "Road Bed"));
        assert!(error.to_string().contains("Road Bed"));
    }

    #[test]
    fn an_empty_mod_and_a_repeat_are_error_values() {
        assert_eq!(
            from_stored(&[stored("roads", "")]).unwrap_err(),
            StoredError::Mod(EmptyModId)
        );
        let repeat = from_stored(&[stored("roads", "A"), stored("roads", "A")]).unwrap_err();
        assert!(matches!(
            repeat,
            StoredError::Picks(PicksError::Duplicate { .. })
        ));
        assert!(repeat.to_string().contains("twice"));
    }
}
