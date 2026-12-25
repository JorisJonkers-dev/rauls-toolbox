// SPDX-License-Identifier: GPL-3.0-only

//! A section: the bytes that one part of the simulation keeps in a save.

use std::borrow::Cow;
use std::fmt;

use crate::{SaveError, SectionReader, SectionWriter, SessionKeys, Upgrade};

/// The name of a section, which says who owns it: up to 64 lower case letters, digits and `-`, a letter first.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SectionId(Cow<'static, str>);

impl SectionId {
    /// The section of `nvsim-core`: what the loop of the simulation needs to go on, such as the tick, its rate and the
    /// commands that wait. That crate says what is in it.
    pub const CORE: Self = Self::new("core");

    /// The section of this crate: the damaged sections that a load went on without ([`SaveFile::left_out`]). It is there
    /// only when there are some.
    ///
    /// [`SaveFile::left_out`]: crate::SaveFile::left_out
    pub const DAMAGED: Self = Self::new("damaged");

    /// The name of a section, for the constant [`SaveSection::ID`].
    ///
    /// # Panics
    ///
    /// When the text is no name of a section. In a constant this stops the build.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        assert!(
            is_name(name.as_bytes()),
            "a section has a name of up to 64 lower case letters, digits and `-`"
        );
        Self(Cow::Borrowed(name))
    }

    /// The name that was read from a file, if it is one.
    pub(crate) fn from_file(name: &str) -> Option<Self> {
        is_name(name.as_bytes()).then(|| Self(Cow::Owned(name.to_owned())))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

const fn is_name(name: &[u8]) -> bool {
    if name.is_empty() || name.len() > 64 || !name[0].is_ascii_lowercase() {
        return false;
    }
    let mut at = 0;
    while at < name.len() {
        if !matches!(name[at], b'a'..=b'z' | b'0'..=b'9' | b'-') {
            return false;
        }
        at += 1;
    }
    true
}

impl fmt::Display for SectionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A section as it is in a file. What its bytes mean is known to the part that owns it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    owner: SectionId,
    version: u32,
    body: Vec<u8>,
}

impl Section {
    /// A section from its parts.
    #[must_use]
    pub const fn new(owner: SectionId, version: u32, body: Vec<u8>) -> Self {
        Self {
            owner,
            version,
            body,
        }
    }

    /// Who owns it.
    #[must_use]
    pub const fn owner(&self) -> &SectionId {
        &self.owner
    }

    /// The version of its layout, counted by its owner.
    #[must_use]
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// Its bytes.
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }
}

/// What one part of the simulation keeps in a save. The crate of that part implements it on a type of its own.
///
/// `write` and `read` do the same steps in the same order. A section holds only what play has changed, and a form goes
/// in as a key:
///
/// ```
/// use nvdata_resolve::FormId;
/// use nvsim_save::{SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys};
///
/// /// The doors that stand open.
/// struct OpenDoors;
///
/// impl SaveSection for OpenDoors {
///     type State = Vec<FormId>;
///     const ID: SectionId = SectionId::new("open-doors");
///     const VERSION: u32 = 1;
///     // Then every door is as its plugin has it.
///     const CAN_START_EMPTY: bool = true;
///
///     fn write(
///         doors: &Vec<FormId>,
///         keys: &SessionKeys<'_>,
///         out: &mut SectionWriter,
///     ) -> Result<(), SaveError> {
///         out.list(doors, |out, door| out.form(&keys.to_stable(*door)?))
///     }
///
///     fn read(
///         input: &mut SectionReader<'_>,
///         keys: &SessionKeys<'_>,
///     ) -> Result<Vec<FormId>, SaveError> {
///         input.list(|input| {
///             let door = input.form()?;
///             // A door that is left out here would be gone from the next save as well.
///             keys.from_stable(&door)
///                 .ok_or_else(|| input.wrong(format!("the plugin of {door} is not there")))
///         })
///     }
/// }
/// ```
pub trait SaveSection {
    /// What is kept. `read` returns a new one and gets no way to the present state, so a load that fails in a later
    /// section has changed nothing.
    type State;

    /// The name of the section. It never changes.
    const ID: SectionId;

    /// The version that `write` writes, 1 at first. A change of the layout is a new version, with one step more in
    /// [`SaveSection::UPGRADES`]. The code does not build when the two do not fit.
    const VERSION: u32;

    /// The steps from version 1 to [`SaveSection::VERSION`]: the first makes version 2 from version 1. An older section
    /// goes through those that it needs, one after another, before `read` gets it.
    const UPGRADES: &'static [Upgrade] = &[];

    /// Whether a game can go on when this section is damaged and nothing is known of it but what the plugins say. The
    /// player is asked, and the damaged bytes are kept. Say no when a game without this state is broken, and not only
    /// poorer: then the whole save is refused.
    const CAN_START_EMPTY: bool;

    /// Writes the state.
    ///
    /// # Errors
    ///
    /// Returns the first error of `keys` or `out`.
    fn write(
        state: &Self::State,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError>;

    /// Reads the state from a section of [`SaveSection::VERSION`]. It has to read every byte.
    ///
    /// # Errors
    ///
    /// Returns the first error of `input`, and [`SectionReader::wrong`] for a value that cannot be.
    fn read(
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self::State, SaveError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_has_lower_case_letters_digits_and_dashes() {
        for good in ["core", "a", "mod-data-2", &"x".repeat(64)] {
            assert_eq!(SectionId::from_file(good).unwrap().as_str(), good);
        }
        for bad in ["", "Core", "2d", "-a", "a b", "a_b", "é", &"x".repeat(65)] {
            assert_eq!(SectionId::from_file(bad), None, "{bad}");
        }
        assert_eq!(SectionId::CORE.to_string(), "core");
    }

    #[test]
    #[should_panic(expected = "a section has a name")]
    fn a_name_in_the_code_that_is_none_stops_the_build() {
        let _ = SectionId::new("Bad Name");
    }
}
