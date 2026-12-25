// SPDX-License-Identifier: GPL-3.0-only

//! The bytes of a section: little-endian values, and the length before every list and text.

use std::collections::{BTreeSet, HashMap, HashSet};

use nvdata_resolve::{FormKey, LocalId, PluginKey};

use crate::{Damage, Part, SaveError, StableKey};

/// The most items for which a list has room before the first one is read. The count comes from the file.
const ROOM_AT_FIRST: usize = 1024;

/// Writes the body of a section.
///
/// A form goes in as a [`StableKey`]. There is no function for a [`FormId`](nvdata_resolve::FormId), and its number has
/// no place in a section: after a change of the load order it is another form.
#[derive(Debug, Default)]
pub struct SectionWriter {
    bytes: Vec<u8>,
    /// The plugins of the forms so far, each with its number, which starts at 1. A name is written with the first form
    /// of a plugin and its number with the others. The names are in the section itself and not in the header, so a
    /// section that is carried along still means the same in a save with other plugins.
    plugins: HashMap<PluginKey, u32>,
    /// The forms of plugins that were written so far, when somebody asks for them.
    of_plugins: Option<BTreeSet<FormKey>>,
}

/// Reads the body of a section, in the order in which it was written.
///
/// Every function returns an error that names the section when the bytes end, or when they hold a value that cannot be.
#[derive(Debug)]
pub struct SectionReader<'a> {
    part: Part,
    bytes: &'a [u8],
    at: usize,
    /// The plugins that were named so far, in the order of their numbers, and the same as a set.
    plugins: Vec<PluginKey>,
    named: HashSet<PluginKey>,
    /// The forms made in play that were read so far.
    pub(crate) made_in_play: BTreeSet<LocalId>,
    /// The forms of plugins that were read so far, when somebody asks for them.
    pub(crate) of_plugins: Option<BTreeSet<FormKey>>,
}

/// The functions of both sides for a kind of number.
macro_rules! numbers {
    ($($number:ident),*) => {
        impl SectionWriter {
            $(
                #[doc = concat!("Writes `value` in ", stringify!($number), "'s own size.")]
                pub fn $number(&mut self, value: $number) {
                    self.raw(&value.to_le_bytes());
                }
            )*
        }

        impl SectionReader<'_> {
            $(
                #[doc = concat!("Reads what [`SectionWriter::", stringify!($number), "`] wrote.")]
                ///
                /// # Errors
                ///
                /// [`SaveError::Damaged`] when the bytes end before it.
                pub fn $number(&mut self) -> Result<$number, SaveError> {
                    self.array().map($number::from_le_bytes)
                }
            )*
        }
    };
}

numbers!(u8, u16, u32, u64, i32, i64, f32, f64);

impl SectionWriter {
    /// A writer that notes the forms of plugins.
    pub(crate) fn noting() -> Self {
        Self {
            of_plugins: Some(BTreeSet::new()),
            ..Self::default()
        }
    }

    /// Writes yes or no.
    pub fn bool(&mut self, value: bool) {
        self.u8(u8::from(value));
    }

    /// Writes bytes with their length before them.
    ///
    /// # Errors
    ///
    /// [`SaveError::TooLarge`] when they cannot be in a save.
    pub fn bytes(&mut self, bytes: &[u8]) -> Result<(), SaveError> {
        self.u32(length(bytes.len())?);
        self.raw(bytes);
        Ok(())
    }

    /// Writes a text with its length in bytes before it.
    ///
    /// # Errors
    ///
    /// [`SaveError::TooLarge`] when it cannot be in a save.
    pub fn text(&mut self, text: &str) -> Result<(), SaveError> {
        self.bytes(text.as_bytes())
    }

    /// Writes a list: how many items there are, then what `each` writes for every one. The same state should give the
    /// same bytes, so the items need an order of their own, which a hash map does not have.
    ///
    /// # Errors
    ///
    /// The error of `each`, and [`SaveError::EmptyItem`] when it writes nothing for an item.
    pub fn list<T>(
        &mut self,
        items: impl IntoIterator<Item = T>,
        mut each: impl FnMut(&mut Self, T) -> Result<(), SaveError>,
    ) -> Result<(), SaveError> {
        let start = self.bytes.len();
        self.u32(0);
        let mut count = 0_usize;
        for item in items {
            let before = self.bytes.len();
            each(self, item)?;
            if self.bytes.len() == before {
                return Err(SaveError::EmptyItem);
            }
            count += 1;
        }
        self.bytes[start..start + 4].copy_from_slice(&length(count)?.to_le_bytes());
        Ok(())
    }

    /// Writes a form.
    ///
    /// # Errors
    ///
    /// [`SaveError::TooLarge`] when the name of its plugin cannot be in a save.
    pub fn form(&mut self, form: &StableKey) -> Result<(), SaveError> {
        let local = match form {
            StableKey::RunTime(local) => {
                self.u32(0);
                *local
            }
            StableKey::Plugin(key) => {
                if let Some(noted) = &mut self.of_plugins {
                    noted.insert(key.clone());
                }
                let FormKey { plugin, local } = key;
                if let Some(&number) = self.plugins.get(plugin) {
                    self.u32(number);
                } else {
                    let number = length(self.plugins.len() + 1)?;
                    self.plugins.insert(plugin.clone(), number);
                    self.u32(number);
                    self.text(plugin.as_str())?;
                }
                *local
            }
        };
        self.u32(local.get());
        Ok(())
    }

    /// Writes bytes of a length that the reader knows.
    pub(crate) fn raw(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    /// The forms of plugins, when this writer notes them.
    pub(crate) fn noted(&mut self) -> Option<BTreeSet<FormKey>> {
        self.of_plugins.take()
    }

    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

/// A text of the file for a message, in quotes and cut after 64 characters.
pub(crate) fn quoted(text: &str) -> String {
    let start = text
        .char_indices()
        .nth(64)
        .map_or(text, |(end, _)| &text[..end]);
    format!("{start:?}")
}

/// A length as it is stored.
pub(crate) fn length(length: usize) -> Result<u32, SaveError> {
    u32::try_from(length).map_err(|_| SaveError::TooLarge)
}

impl<'a> SectionReader<'a> {
    pub(crate) fn new(part: Part, bytes: &'a [u8]) -> Self {
        Self {
            part,
            bytes,
            at: 0,
            plugins: Vec::new(),
            named: HashSet::new(),
            made_in_play: BTreeSet::new(),
            of_plugins: None,
        }
    }

    /// A reader that notes the forms of plugins.
    pub(crate) fn noting(part: Part, bytes: &'a [u8]) -> Self {
        Self {
            of_plugins: Some(BTreeSet::new()),
            ..Self::new(part, bytes)
        }
    }

    /// Reads yes or no.
    ///
    /// # Errors
    ///
    /// [`SaveError::Damaged`] when the bytes end or hold neither.
    pub fn bool(&mut self) -> Result<bool, SaveError> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(self.wrong(format!("{other} is neither yes nor no"))),
        }
    }

    /// Reads what [`SectionWriter::bytes`] wrote. The length is compared with the bytes that are there before anything
    /// is done with it.
    ///
    /// # Errors
    ///
    /// [`SaveError::Damaged`] when the bytes end before it.
    pub fn bytes(&mut self) -> Result<&'a [u8], SaveError> {
        let length = self.length()?;
        self.raw(length)
    }

    /// Reads a text.
    ///
    /// # Errors
    ///
    /// [`SaveError::Damaged`] when the bytes end before it or are no text.
    pub fn text(&mut self) -> Result<&'a str, SaveError> {
        let bytes = self.bytes()?;
        std::str::from_utf8(bytes).map_err(|_| self.wrong("a text is not UTF-8"))
    }

    /// Reads a list, whose items `each` reads one at a time.
    ///
    /// # Errors
    ///
    /// The error of `each`, and [`SaveError::Damaged`] when the bytes are fewer than the items.
    pub fn list<T>(
        &mut self,
        mut each: impl FnMut(&mut Self) -> Result<T, SaveError>,
    ) -> Result<Vec<T>, SaveError> {
        // An item has at least one byte, so a count beyond the bytes that are left is refused here.
        let count = self.length()?;
        let mut items = Vec::with_capacity(count.min(ROOM_AT_FIRST));
        for _ in 0..count {
            items.push(each(self)?);
        }
        Ok(items)
    }

    /// Reads a list and writes one with as many items, for an [`Upgrade`](crate::Upgrade): `each` reads an old item and
    /// writes a new one.
    ///
    /// # Errors
    ///
    /// Like [`SectionReader::list`] and [`SectionWriter::list`].
    pub fn list_into(
        &mut self,
        out: &mut SectionWriter,
        mut each: impl FnMut(&mut Self, &mut SectionWriter) -> Result<(), SaveError>,
    ) -> Result<(), SaveError> {
        let count = self.length()?;
        out.list(0..count, |out, _| each(self, out))
    }

    /// Reads a form. [`SessionKeys::from_stable`](crate::SessionKeys::from_stable) gives its id in this session.
    ///
    /// # Errors
    ///
    /// [`SaveError::Damaged`] when the bytes end before it or name no form.
    pub fn form(&mut self) -> Result<StableKey, SaveError> {
        let number = self.u32()? as usize;
        let plugin = match number.checked_sub(1) {
            None => None,
            Some(place) if place < self.plugins.len() => Some(self.plugins[place].clone()),
            Some(place) if place == self.plugins.len() => {
                let plugin = self.plugin()?;
                if !self.named.insert(plugin.clone()) {
                    return Err(self.wrong(format!("the plugin `{plugin}` is named twice")));
                }
                self.plugins.push(plugin.clone());
                Some(plugin)
            }
            Some(_) => {
                return Err(self.wrong(format!("a form names plugin {number}, which has no name")));
            }
        };
        let local = self.u32()?;
        let local = LocalId::new(local)
            .map_err(|error| self.wrong(format!("a form has no id: {error}")))?;
        let Some(plugin) = plugin else {
            self.made_in_play.insert(local);
            return Ok(StableKey::RunTime(local));
        };
        let key = FormKey::new(plugin, local);
        if let Some(noted) = &mut self.of_plugins {
            noted.insert(key.clone());
        }
        Ok(StableKey::Plugin(key))
    }

    /// Reads the name of a plugin, which is the name alone, without a folder.
    pub(crate) fn plugin(&mut self) -> Result<PluginKey, SaveError> {
        let name = self.text()?;
        PluginKey::new(name)
            .ok()
            .filter(|key| key.as_str() == name)
            .ok_or_else(|| self.wrong(format!("{} is not the name of a plugin", quoted(name))))
    }

    /// The error for a value that was read and that cannot be, such as a kind of weather that does not exist. It names
    /// the section and the position.
    #[must_use]
    pub fn wrong(&self, problem: impl Into<String>) -> SaveError {
        self.damaged(Damage::Value {
            at: self.at,
            problem: problem.into(),
        })
    }

    fn damaged(&self, damage: Damage) -> SaveError {
        SaveError::Damaged {
            part: self.part.clone(),
            damage,
        }
    }

    /// The bytes that were not read yet.
    pub(crate) fn rest(&self) -> &'a [u8] {
        &self.bytes[self.at..]
    }

    /// Reads a length and refuses one that is larger than the bytes that are left.
    fn length(&mut self) -> Result<usize, SaveError> {
        let length = self.u32()? as usize;
        if length > self.rest().len() {
            return Err(self.damaged(Damage::Short));
        }
        Ok(length)
    }

    /// Reads bytes of a known length.
    pub(crate) fn raw(&mut self, length: usize) -> Result<&'a [u8], SaveError> {
        let bytes = self
            .rest()
            .get(..length)
            .ok_or_else(|| self.damaged(Damage::Short))?;
        self.at += length;
        Ok(bytes)
    }

    pub(crate) fn array<const N: usize>(&mut self) -> Result<[u8; N], SaveError> {
        let bytes = self
            .rest()
            .first_chunk()
            .ok_or_else(|| self.damaged(Damage::Short))?;
        self.at += N;
        Ok(*bytes)
    }

    /// Refuses bytes that nobody read.
    pub(crate) fn finish(&self) -> Result<(), SaveError> {
        match self.rest().len() {
            0 => Ok(()),
            more => Err(self.damaged(Damage::TooMuch(more))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SessionKeys;
    use nvdata_resolve::{FormId, LoadOrder};

    fn reader(bytes: &[u8]) -> SectionReader<'_> {
        SectionReader::new(Part::Head, bytes)
    }

    fn damaged(damage: Damage) -> SaveError {
        let part = Part::Head;
        SaveError::Damaged { part, damage }
    }

    fn value(at: usize, problem: &str) -> SaveError {
        let problem = problem.to_owned();
        damaged(Damage::Value { at, problem })
    }

    #[test]
    fn numbers_are_little_endian_and_a_length_is_before_a_text_and_a_list() {
        let mut out = SectionWriter::default();
        out.u16(0x0102);
        out.i32(-2);
        out.bool(true);
        out.text("né").unwrap();
        out.list([7_u8, 8], |out, item| {
            out.u8(item);
            Ok(())
        })
        .unwrap();
        assert_eq!(
            out.into_bytes(),
            [
                2, 1, 0xFE, 0xFF, 0xFF, 0xFF, 1, 3, 0, 0, 0, b'n', 0xC3, 0xA9, 2, 0, 0, 0, 7, 8
            ]
        );
    }

    #[test]
    fn a_float_keeps_every_bit() {
        for bits in [0x7FC0_1234, 0xFF80_0001, 0x8000_0000, 1] {
            let mut out = SectionWriter::default();
            out.f32(f32::from_bits(bits));
            let bytes = out.into_bytes();
            assert_eq!(reader(&bytes).f32().unwrap().to_bits(), bits);
        }
    }

    #[test]
    fn a_plugin_is_named_once_in_a_section() {
        let order = LoadOrder::from_names(["Base.esm", "Doors.esp"]).unwrap();
        let keys = SessionKeys::new(&order);
        let ids = [(1, 5), (0, 6), (1, 7), (255, 8)].map(|(slot, local)| {
            keys.to_stable(FormId::from_parts(slot, local).unwrap())
                .unwrap()
        });
        let mut out = SectionWriter::default();
        for id in &ids {
            out.form(id).unwrap();
        }
        let bytes = out.into_bytes();
        let mut expected = Vec::new();
        for (number, name, local) in [
            (1_u32, "Doors.esp", 5_u32),
            (2, "Base.esm", 6),
            (1, "", 7),
            (0, "", 8),
        ] {
            expected.extend(number.to_le_bytes());
            if !name.is_empty() {
                expected.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
                expected.extend(name.bytes());
            }
            expected.extend(local.to_le_bytes());
        }
        assert_eq!(bytes, expected);
        let mut input = reader(&bytes);
        for id in &ids {
            assert_eq!(&input.form().unwrap(), id);
        }
        input.finish().unwrap();
    }

    #[test]
    fn a_length_beyond_the_bytes_is_refused_before_anything_is_made() {
        let bytes = [0xFF, 0xFF, 0xFF, 0xFF, 1, 2, 3];
        assert_eq!(reader(&bytes).bytes(), Err(damaged(Damage::Short)));
        assert_eq!(reader(&bytes).text(), Err(damaged(Damage::Short)));
        let list = reader(&bytes).list(|_| -> Result<(), SaveError> { panic!("an item was read") });
        assert_eq!(list, Err(damaged(Damage::Short)));
    }

    #[test]
    fn a_long_list_is_read_whole() {
        let numbers: Vec<u16> = (0..5_000).collect();
        let mut out = SectionWriter::default();
        out.list(&numbers, |out, number| {
            out.u16(*number);
            Ok(())
        })
        .unwrap();
        let bytes = out.into_bytes();
        assert_eq!(reader(&bytes).list(SectionReader::u16), Ok(numbers));
    }

    #[test]
    fn a_value_that_cannot_be_is_refused_with_its_place() {
        assert_eq!(
            reader(&[2]).bool(),
            Err(value(1, "2 is neither yes nor no"))
        );
        assert_eq!(
            reader(&[1, 0, 0, 0, 0xFF]).text(),
            Err(value(5, "a text is not UTF-8"))
        );
        assert_eq!(
            reader(&[2, 0, 0, 0]).form(),
            Err(value(4, "a form names plugin 2, which has no name"))
        );
        assert_eq!(
            reader(&[1, 0, 0, 0, 3, 0, 0, 0, b'a', b'/', b'b']).form(),
            Err(value(11, "\"a/b\" is not the name of a plugin"))
        );
        assert_eq!(
            reader(&[1, 0, 0, 0, 0, 0, 0, 0]).form(),
            Err(value(8, "\"\" is not the name of a plugin"))
        );
        let large = reader(&[0, 0, 0, 0, 0, 0, 0, 1]).form().unwrap_err();
        assert!(large.to_string().contains("a form has no id"), "{large}");
    }

    #[test]
    fn a_message_holds_only_the_start_of_a_long_text() {
        assert_eq!(quoted("Größe\n"), "\"Größe\\n\"");
        assert_eq!(
            quoted(&"é".repeat(9_999)),
            format!("\"{}\"", "é".repeat(64))
        );
    }

    #[test]
    fn a_plugin_that_is_named_a_second_time_is_refused() {
        let one = [1_u32, 1].map(u32::to_le_bytes).concat();
        let two = [2_u32, 1].map(u32::to_le_bytes).concat();
        let bytes = [&one[..], b"a", &[0; 4], &two, b"A", &[0; 4]].concat();
        let mut input = reader(&bytes);
        input.form().unwrap();
        assert_eq!(
            input.form(),
            Err(value(22, "the plugin `A` is named twice"))
        );
    }

    #[test]
    fn an_item_that_writes_nothing_is_refused() {
        let mut out = SectionWriter::default();
        assert_eq!(out.list([1, 2], |_, _| Ok(())), Err(SaveError::EmptyItem));
    }

    #[test]
    fn a_length_that_does_not_fit_is_refused() {
        assert_eq!(length(7), Ok(7));
        #[cfg(target_pointer_width = "64")]
        assert_eq!(length(1 << 32), Err(SaveError::TooLarge));
    }
}
