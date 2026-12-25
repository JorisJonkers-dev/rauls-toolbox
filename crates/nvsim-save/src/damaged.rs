// SPDX-License-Identifier: GPL-3.0-only

//! The damaged sections that a load went on without. Nobody throws their bytes away: they are in every later save, for a
//! repair, until somebody cleans up.

use nvbase_digest::Sha256;
use nvdata_resolve::LoadOrder;

use crate::bytes::quoted;
use crate::{
    Damage, SaveError, SaveFile, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys,
};

/// A section that a load could not read and went on without, with its bytes as they were found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOut {
    owner: SectionId,
    version: u32,
    /// The digest of the bytes that were written once.
    written: Sha256,
    body: Vec<u8>,
}

impl LeftOut {
    pub(crate) fn new(owner: SectionId, version: u32, written: Sha256, body: &[u8]) -> Self {
        let body = body.to_vec();
        Self {
            owner,
            version,
            written,
            body,
        }
    }

    /// Whose section it was.
    #[must_use]
    pub const fn owner(&self) -> &SectionId {
        &self.owner
    }

    /// The version of its layout.
    #[must_use]
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// The bytes that were found. They can be fewer than were written.
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// What is wrong with it. When the bytes are those that were written, only the load that left it out knew more.
    #[must_use]
    pub fn damage(&self) -> Damage {
        if Sha256::of(&self.body) == self.written {
            Damage::LeftOut
        } else {
            Damage::Digest
        }
    }
}

/// The section [`SectionId::DAMAGED`]. Version 1 is a list, the oldest first: the name of the section as a text, its
/// version as a `u32`, the digest that was written for it (32 bytes), and the bytes that were found. A name can be
/// there more than once.
struct Damaged;

impl SaveSection for Damaged {
    type State = Vec<LeftOut>;
    const ID: SectionId = SectionId::DAMAGED;
    const VERSION: u32 = 1;
    const CAN_START_EMPTY: bool = true;

    fn write(
        sections: &Vec<LeftOut>,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(sections, |out, section| {
            out.text(section.owner.as_str())?;
            out.u32(section.version);
            out.raw(section.written.as_bytes());
            out.bytes(&section.body)
        })
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        _keys: &SessionKeys<'_>,
    ) -> Result<Vec<LeftOut>, SaveError> {
        input.list(|input| {
            let name = input.text()?;
            let owner = SectionId::from_file(name).ok_or_else(|| {
                input.wrong(format!("{} is not the name of a section", quoted(name)))
            })?;
            let (version, written) = (input.u32()?, input.array()?.into());
            Ok(LeftOut::new(owner, version, written, input.bytes()?))
        })
    }
}

impl SaveFile {
    /// The damaged sections that this load or one before it went on without, the oldest first. A section of the same
    /// name can be among [`SaveFile::sections`]: what was played since.
    ///
    /// To clean up, take the section [`SectionId::DAMAGED`] out.
    ///
    /// # Errors
    ///
    /// [`SaveError::Damaged`] when the list itself cannot be read. A save that was read from bytes has none of that.
    pub fn left_out(&self) -> Result<Vec<LeftOut>, SaveError> {
        let none = LoadOrder::default();
        let list = self.get::<Damaged>(&SessionKeys::new(&none))?;
        Ok(list.unwrap_or_default())
    }

    /// Leaves out the section with this name, because its part cannot read it. Its bytes go to [`SaveFile::left_out`].
    /// Without such a section nothing happens.
    ///
    /// # Errors
    ///
    /// Like [`SaveFile::left_out`]. Nothing is changed then.
    pub fn leave_out(&mut self, id: &SectionId) -> Result<(), SaveError> {
        let Some(section) = self.take(id) else {
            return Ok(());
        };
        let (version, body) = (section.version(), section.body());
        let left_out = LeftOut::new(id.clone(), version, Sha256::of(body), body);
        let done = self.add_left_out(vec![left_out]);
        if done.is_err() {
            self.insert(section);
        }
        done
    }

    /// Refuses a list of damaged sections that is none, or leaves that out too when it may be.
    pub(crate) fn check_left_out(&mut self, without: &[SectionId]) -> Result<(), SaveError> {
        match self.left_out() {
            Err(SaveError::Damaged { .. }) if without.contains(&SectionId::DAMAGED) => {
                self.leave_out(&SectionId::DAMAGED)
            }
            list => list.map(drop),
        }
    }

    /// Adds damaged sections to the list.
    pub(crate) fn add_left_out(&mut self, sections: Vec<LeftOut>) -> Result<(), SaveError> {
        if sections.is_empty() {
            return Ok(());
        }
        let mut list = self.left_out()?;
        list.extend(sections);
        let none = LoadOrder::default();
        self.put::<Damaged>(&list, &SessionKeys::new(&none))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{Journey, order, sample};
    use crate::{Part, Section};

    const WEATHER: SectionId = SectionId::new("weather-of-a-mod");

    /// The file of [`sample`] with one bit of the last byte of its last section changed.
    fn spoiled() -> Vec<u8> {
        let mut bytes = sample().to_bytes().unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        bytes
    }

    fn names(save: &SaveFile) -> Vec<String> {
        let left_out = save.left_out().unwrap();
        let names = left_out.iter().map(|section| section.owner().to_string());
        names.collect()
    }

    fn refused(id: SectionId, damage: Damage) -> SaveError {
        let part = Part::Section(id);
        SaveError::Damaged { part, damage }
    }

    #[test]
    fn a_damaged_section_is_left_out_by_name_and_its_bytes_are_in_every_later_save() {
        let bytes = spoiled();
        let error = refused(WEATHER, Damage::Digest);
        for without in [&[][..], &[Journey::ID]] {
            assert_eq!(
                SaveFile::read_without(&bytes, without).unwrap_err(),
                error,
                "{without:?}"
            );
        }
        // The journey is whole, so it is there, whatever could be left out.
        let without = [WEATHER, Journey::ID];
        let mut save = SaveFile::read_without(&bytes, &without).unwrap();
        assert_eq!(save.section(&WEATHER), None);
        assert_eq!(save.section(&Journey::ID), sample().section(&Journey::ID));
        for _ in 0..2 {
            let [kept] = &save.left_out().unwrap()[..] else {
                panic!("{save:?}")
            };
            assert_eq!((kept.owner(), kept.version()), (&WEATHER, 9));
            assert_eq!(kept.damage(), Damage::Digest);
            let body = sample().section(&WEATHER).unwrap().body().to_vec();
            assert_eq!(kept.body()[..body.len() - 1], body[..body.len() - 1]);
            assert_ne!(kept.body(), body);
            // Written and read again, now without leave.
            save = SaveFile::read(&save.to_bytes().unwrap()).unwrap();
        }
        save.take(&SectionId::DAMAGED).unwrap();
        assert_eq!(save.left_out().unwrap(), []);
    }

    #[test]
    fn a_file_that_was_cut_off_is_read_without_what_is_not_whole() {
        let bytes = sample().to_bytes().unwrap();
        let bodies: usize = sample()
            .sections()
            .map(|section| section.body().len())
            .sum();
        let without = [Journey::ID, WEATHER];
        for kept in 0..bodies {
            let cut = &bytes[..bytes.len() - bodies + kept];
            let save = SaveFile::read_without(cut, &without).unwrap();
            let bodies = save.left_out().unwrap();
            let found: usize = bodies.iter().map(|section| section.body().len()).sum();
            let whole = save.section(&Journey::ID);
            let whole = whole.map_or(0, |section| section.body().len());
            assert_eq!(found + whole, kept);
            assert_eq!(bodies.len(), if whole > 0 { 1 } else { 2 });
        }
    }

    #[test]
    fn a_section_that_its_part_cannot_read_is_left_out_with_the_ones_before_it() {
        let mut save = SaveFile::read_without(&spoiled(), &[WEATHER]).unwrap();
        for body in [&b"one"[..], b"two"] {
            save.insert(Section::new(Journey::ID, 3, body.to_vec()));
            save.leave_out(&Journey::ID).unwrap();
            assert_eq!(save.section(&Journey::ID), None);
            // There is none any more, and nothing happens.
            save.leave_out(&Journey::ID).unwrap();
        }
        assert_eq!(names(&save), ["weather-of-a-mod", "journey", "journey"]);
        let left_out = save.left_out().unwrap();
        assert_eq!(
            (left_out[2].body(), left_out[2].version()),
            (&b"two"[..], 3)
        );
        // Its bytes are those that were written, so only the load that left it out knew what is wrong.
        assert_eq!(left_out[1].damage(), Damage::LeftOut);
    }

    #[test]
    fn a_list_of_damaged_sections_can_be_damaged_too() {
        let list = |body: &[u8]| Section::new(SectionId::DAMAGED, 1, body.to_vec());
        let mut save = sample();
        // One section, and its name is none.
        save.insert(list(&[1, 0, 0, 0, 1, 0, 0, 0, b'?']));
        let bytes = save.to_bytes().unwrap();
        let error = SaveFile::read(&bytes).unwrap_err().to_string();
        assert!(error.starts_with("the section `damaged`"), "{error}");
        assert!(error.contains("\"?\" is not the name"), "{error}");
        // While it is there, no other can be left out, and nothing is lost by trying.
        save.leave_out(&WEATHER).unwrap_err();
        assert!(save.section(&WEATHER).is_some());

        let read = SaveFile::read_without(&bytes, &[SectionId::DAMAGED]).unwrap();
        assert_eq!(names(&read), ["damaged"]);
        // The same when its digest is wrong, together with another one.
        let mut save = SaveFile::read_without(&spoiled(), &[WEATHER]).unwrap();
        save.take(&Journey::ID);
        let mut bytes = save.to_bytes().unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        let error = SaveFile::read_without(&bytes, &[WEATHER]).unwrap_err();
        assert_eq!(error, refused(SectionId::DAMAGED, Damage::Digest));
        let read = SaveFile::read_without(&bytes, &[SectionId::DAMAGED]).unwrap();
        assert_eq!(names(&read), ["damaged"]);
        // A newer program is no damage.
        save.insert(Section::new(SectionId::DAMAGED, 2, Vec::new()));
        let error = SaveFile::read_without(&save.to_bytes().unwrap(), &[SectionId::DAMAGED]);
        assert!(matches!(error, Err(SaveError::Version { .. })), "{error:?}");
    }

    #[test]
    fn a_save_with_a_damaged_section_is_an_ordinary_save() {
        let order = order();
        let keys = SessionKeys::new(&order);
        let mut save = SaveFile::read_without(&spoiled(), &[WEATHER]).unwrap();
        // What was played since has the name of the damaged one.
        save.insert(Section::new(WEATHER, 9, b"sun".to_vec()));
        let bytes = save.to_bytes().unwrap();
        let read = SaveFile::read(&bytes).unwrap();
        assert_eq!(read, save);
        assert!(read.get::<Journey>(&keys).unwrap().is_some());
        assert_eq!(names(&read), ["weather-of-a-mod"]);
    }
}
