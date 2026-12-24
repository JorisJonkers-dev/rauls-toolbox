// SPDX-License-Identifier: GPL-3.0-only

//! The names of forms that outlast a load order.

use std::fmt;

use nvdata_resolve::{FormId, FormKey, LoadOrder, LocalId};

use crate::SaveError;

/// The name of a form in a save.
///
/// A [`FormId`] holds the place of a plugin and is worth nothing once the places change. So a [`SectionWriter`] takes
/// this key only, a [`FormId`] does not turn into one by itself, and no code outside this crate can make a
/// [`StableKey::RunTime`] by hand: [`SessionKeys::to_stable`] is the way.
///
/// [`SectionWriter`]: crate::SectionWriter
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StableKey {
    /// A form of a plugin.
    Plugin(FormKey),
    /// A form that was made while the game ran, by its number. The number means this form within one save only:
    /// a load brings these forms back with their numbers before anything refers to them.
    #[non_exhaustive]
    RunTime(LocalId),
}

impl fmt::Display for StableKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plugin(key) => key.fmt(f),
            Self::RunTime(local) => write!(f, "made in play:{local}"),
        }
    }
}

/// Turns the ids of one session into keys and back, by its load order.
#[derive(Debug, Clone, Copy)]
pub struct SessionKeys<'a> {
    order: &'a LoadOrder,
}

impl<'a> SessionKeys<'a> {
    /// The keys of the session that has this load order.
    #[must_use]
    pub const fn new(order: &'a LoadOrder) -> Self {
        Self { order }
    }

    /// The load order.
    #[must_use]
    pub const fn order(&self) -> &'a LoadOrder {
        self.order
    }

    /// The key of a form.
    ///
    /// # Errors
    ///
    /// [`SaveError::UnknownForm`] when no plugin has the place that the id names. Then the id is not of this session.
    pub fn to_stable(&self, id: FormId) -> Result<StableKey, SaveError> {
        if id.is_run_time() {
            return Ok(StableKey::RunTime(id.local()));
        }
        self.order
            .to_key(id)
            .map(StableKey::Plugin)
            .map_err(|_| SaveError::UnknownForm { id })
    }

    /// The id that the form has in this session, or `None` when its plugin is not in the load order.
    #[must_use]
    pub fn from_stable(&self, key: &StableKey) -> Option<FormId> {
        match key {
            StableKey::Plugin(key) => self.order.from_key(key).ok(),
            StableKey::RunTime(local) => Some(FormId::run_time(*local)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(plugins: &[&str]) -> LoadOrder {
        LoadOrder::from_names(plugins).unwrap()
    }

    #[test]
    fn a_key_names_the_same_form_after_the_load_order_changed() {
        let before = order(&["Base.esm", "Doors.esp", "Lamps.esp"]);
        let after = order(&["Base.esm", "New.esp", "lamps.ESP", "Doors.esp"]);
        let id = FormId::from_parts(2, 0x801).unwrap();
        let key = SessionKeys::new(&before).to_stable(id).unwrap();
        assert_eq!(key.to_string(), "Lamps.esp:000801");
        let keys = SessionKeys::new(&after);
        let lamp = FormId::from_parts(2, 0x801).unwrap();
        let door = SessionKeys::new(&before)
            .to_stable(FormId::from_parts(1, 0x801).unwrap())
            .unwrap();
        assert_eq!(keys.from_stable(&key), Some(lamp));
        assert_eq!(
            keys.from_stable(&door),
            Some(FormId::from_parts(3, 0x801).unwrap())
        );
    }

    #[test]
    fn a_form_made_in_play_keeps_its_number_in_every_load_order() {
        let made = FormId::run_time(LocalId::new(0x12).unwrap());
        let key = SessionKeys::new(&order(&["Base.esm"]))
            .to_stable(made)
            .unwrap();
        assert_eq!(key.to_string(), "made in play:000012");
        let other = order(&["Other.esm", "Base.esm"]);
        assert_eq!(SessionKeys::new(&other).from_stable(&key), Some(made));
    }

    #[test]
    fn a_form_of_a_plugin_that_is_gone_has_no_id() {
        let before = order(&["Base.esm", "Doors.esp"]);
        let key = SessionKeys::new(&before)
            .to_stable(FormId::from_parts(1, 1).unwrap())
            .unwrap();
        let after = order(&["Base.esm"]);
        assert_eq!(SessionKeys::new(&after).from_stable(&key), None);
    }

    #[test]
    fn an_id_beyond_the_load_order_has_no_key() {
        let order = order(&["Base.esm"]);
        let id = FormId::from_parts(7, 1).unwrap();
        assert_eq!(
            SessionKeys::new(&order).to_stable(id),
            Err(SaveError::UnknownForm { id })
        );
    }

    #[test]
    fn a_session_id_does_not_become_a_key_by_itself() {
        // Compiles only while `FormId` has no conversion into a `StableKey`: with one, the compiler could not choose
        // between the two implementations.
        trait Refused<Which> {
            fn holds(&self) {}
        }
        impl<T> Refused<()> for T {}
        impl<T: Into<StableKey>> Refused<u8> for T {}
        FormId::MAX.holds();
    }
}
