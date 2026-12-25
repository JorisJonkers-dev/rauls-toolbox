// SPDX-License-Identifier: GPL-3.0-only

//! A value inside a section that not every program can read.

use std::collections::BTreeSet;

use nvdata_resolve::{FormKey, LocalId};

use crate::upgrade::brought_up;
use crate::{
    Part, SaveError, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey, Upgrade,
};

/// A value with a version of its own, as bytes that stand alone: the names of the plugins of its forms are in it, like in
/// a section. So a program that does not know what it is, or that lacks a plugin of its forms, carries it into the next
/// save as it is.
///
/// [`SectionWriter::packed`] writes it and [`SectionReader::packed`] reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packed {
    version: u32,
    bytes: Vec<u8>,
}

/// What was in a [`Packed`] value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened<T> {
    /// The value.
    pub value: T,
    /// The numbers of the forms made in play that it names.
    pub made_in_play: BTreeSet<LocalId>,
    /// The forms that it names and whose plugin is not there. With one of them the value is not what was written.
    pub missing: BTreeSet<FormKey>,
}

impl Packed {
    /// A value in this version, as `write` writes it.
    ///
    /// # Errors
    ///
    /// The error of `write`.
    pub fn new(
        version: u32,
        write: impl FnOnce(&mut SectionWriter) -> Result<(), SaveError>,
    ) -> Result<Self, SaveError> {
        let mut out = SectionWriter::default();
        write(&mut out)?;
        let bytes = out.into_bytes();
        Ok(Self { version, bytes })
    }

    /// Reads the value, which is in the section `section`. `upgrades` are all steps since its version 1, and `read` gets
    /// the version after the last of them. It has to read every byte.
    ///
    /// # Errors
    ///
    /// [`SaveError::Version`] when the value is newer than that, and [`SaveError::Damaged`] when it cannot be read. Both
    /// name the section.
    pub fn open<T>(
        &self,
        section: SectionId,
        upgrades: &[Upgrade],
        keys: SessionKeys<'_>,
        read: impl FnOnce(&mut SectionReader<'_>) -> Result<T, SaveError>,
    ) -> Result<Opened<T>, SaveError> {
        let part = Part::Section(section);
        let bytes = brought_up(&part, self.version, &self.bytes, upgrades, keys)?;
        let mut input = SectionReader::noting(part, &bytes);
        let value = read(&mut input)?;
        input.finish()?;
        let mut missing = input.of_plugins.unwrap_or_default();
        missing.retain(|form| {
            let form = StableKey::Plugin(form.clone());
            keys.from_stable(&form).is_none()
        });
        Ok(Opened {
            value,
            made_in_play: input.made_in_play,
            missing,
        })
    }
}

impl SectionWriter {
    /// Writes a value that stands alone: its version, and its bytes with their length.
    ///
    /// # Errors
    ///
    /// [`SaveError::TooLarge`] when it cannot be in a save.
    pub fn packed(&mut self, value: &Packed) -> Result<(), SaveError> {
        self.u32(value.version);
        self.bytes(&value.bytes)
    }
}

impl SectionReader<'_> {
    /// Reads what [`SectionWriter::packed`] wrote. What is in it is not looked at before [`Packed::open`].
    ///
    /// # Errors
    ///
    /// [`SaveError::Damaged`] when the bytes end before it.
    pub fn packed(&mut self) -> Result<Packed, SaveError> {
        Ok(Packed {
            version: self.u32()?,
            bytes: self.bytes()?.to_vec(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Damage;
    use nvdata_resolve::{FormId, LoadOrder};

    const HOME: SectionId = SectionId::new("home");

    fn order(plugins: &[&str]) -> LoadOrder {
        LoadOrder::from_names(plugins).unwrap()
    }

    /// A door of the second plugin and something that was made in play, in version 2.
    fn packed() -> Packed {
        let order = order(&["Base.esm", "Doors.esp"]);
        let keys = SessionKeys::new(&order);
        Packed::new(2, |out| {
            for id in [
                FormId::from_parts(1, 0x801).unwrap(),
                FormId::from_parts(255, 9).unwrap(),
            ] {
                out.form(&keys.to_stable(id)?)?;
            }
            Ok(())
        })
        .unwrap()
    }

    fn two_forms(input: &mut SectionReader<'_>) -> Result<[StableKey; 2], SaveError> {
        Ok([input.form()?, input.form()?])
    }

    /// From version 1, which had something before the forms.
    fn drop_one(
        input: &mut SectionReader<'_>,
        _: SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        input.u8()?;
        two_forms(input)?.iter().try_for_each(|form| out.form(form))
    }

    #[test]
    fn a_value_means_the_same_in_every_section_and_says_what_it_names() {
        let mut out = SectionWriter::default();
        // Another plugin has the first number here.
        let lamp = order(&["Lamps.esp"]);
        let lamp = SessionKeys::new(&lamp)
            .to_stable(FormId::from_parts(0, 1).unwrap())
            .unwrap();
        out.form(&lamp).unwrap();
        out.packed(&packed()).unwrap();
        let bytes = out.into_bytes();
        let mut input = SectionReader::new(Part::Section(HOME), &bytes);
        input.form().unwrap();
        let read = input.packed().unwrap();
        input.finish().unwrap();
        assert_eq!(read, packed());

        for (plugins, missing) in [
            (&["Doors.esp"][..], &[][..]),
            (&["Base.esm"], &["Doors.esp:000801"]),
        ] {
            let order = order(plugins);
            let keys = SessionKeys::new(&order);
            let opened = read.open(HOME, &[drop_one], keys, two_forms).unwrap();
            assert_eq!(opened.value[0].to_string(), "Doors.esp:000801");
            assert_eq!(
                opened.made_in_play,
                [LocalId::new(9).unwrap()].into(),
                "{plugins:?}"
            );
            let names: Vec<_> = opened.missing.iter().map(ToString::to_string).collect();
            assert_eq!(names, missing);
        }
    }

    #[test]
    fn a_value_has_a_version_of_its_own() {
        let order = order(&["Doors.esp"]);
        let keys = SessionKeys::new(&order);
        let first = Packed {
            version: 1,
            bytes: [&[7], &packed().bytes[..]].concat(),
        };
        let opened = first.open(HOME, &[drop_one], keys, two_forms);
        assert_eq!(opened, packed().open(HOME, &[drop_one], keys, two_forms));

        let newer = packed().open(HOME, &[], keys, two_forms).unwrap_err();
        assert!(matches!(newer, SaveError::Version { .. }), "{newer}");
        assert!(newer.to_string().contains("`home`"), "{newer}");
        let damaged = |damage| {
            let part = Part::Section(HOME);
            SaveError::Damaged { part, damage }
        };
        let short = packed().open(HOME, &[drop_one], keys, |input| {
            two_forms(input)?;
            input.u8()
        });
        assert_eq!(short.unwrap_err(), damaged(Damage::Short));
        let more = packed().open(HOME, &[drop_one], keys, |input| input.form().map(drop));
        assert_eq!(more.unwrap_err(), damaged(Damage::TooMuch(8)));
    }
}
