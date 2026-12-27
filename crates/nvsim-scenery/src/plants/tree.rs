// SPDX-License-Identifier: GPL-3.0-only

//! The record of a tree.
//!
//! Its fields are `[documented]`: fopdoc, TREE, read 2026-12-26, and the layout of `nvdata-records`. The file that it names
//! holds settings and no mesh, and how a tree grows from them is not public (`specs/trees/tree-files.md`).

use std::sync::Arc;

use nvdata_records::Value;
use nvsim_core::{Form, FormError, FormKind, FormRecord};

const FILE: [u8; 4] = *b"MODL";
const LEAVES: [u8; 4] = *b"ICON";
const SEEDS: [u8; 4] = *b"SNAM";
const NUMBERS: [u8; 4] = *b"CNAM";
const FLAT: [u8; 4] = *b"BNAM";

/// The ending of a file of the tree program.
const GROWN: &str = ".spt";
/// The folder with a picture of each whole tree.
const PICTURES: &str = "textures\\trees\\billboards";
/// The folder with the pictures of leaves.
const PICTURES_OF_LEAVES: &str = "textures\\trees\\leaves";

/// What a plugin says about a tree.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TreeForm {
    /// The file, as the record names it: one of the tree program, or a plain model.
    pub file: Option<Arc<str>>,
    /// The picture of its leaves, as the record names it. It is not one of the whole tree.
    pub leaves: Option<Arc<str>>,
    /// The seeds from which the tree program grows it.
    pub seeds: Box<[u32]>,
    /// How wide and how high the flat picture of it is, in units of a plugin.
    pub flat_size: Option<[f32; 2]>,
    /// How fast it rocks. What it counts in is not known.
    pub rock_speed: f32,
    /// How fast its leaves rustle. What it counts in is not known.
    pub rustle_speed: f32,
}

impl TreeForm {
    /// Whether it has to be grown from a file of the tree program. Every other tree is a model like that of any thing.
    #[must_use]
    pub fn is_grown(&self) -> bool {
        let file = self.file.as_ref();
        file.is_some_and(|file| file.to_ascii_lowercase().ends_with(GROWN))
    }

    /// Where the picture of the whole tree is, by its path in the game. A tree of a mod can lack it.
    ///
    /// No record names it. `[observed]`: every tree of both games has a picture in this folder that is called like its own file,
    /// 3 of 3 in New Vegas and 9 of 9 in Fallout 3. That was counted over the records and the names in the archives on 2026-12-27.
    #[must_use]
    pub fn picture(&self) -> Option<String> {
        let file = self.file.as_deref().filter(|_| self.is_grown())?;
        let name = file.rsplit(['\\', '/']).next()?;
        let name = name.get(..name.len() - GROWN.len())?;
        (!name.is_empty()).then(|| format!("{PICTURES}\\{name}.dds"))
    }

    /// Where the picture of its leaves is, by its path in the game.
    ///
    /// `[observed]`: the name in every tree record of both games is that of a file in this folder, counted as for [`Self::picture`].
    #[must_use]
    pub fn picture_of_leaves(&self) -> Option<String> {
        let leaves = self.leaves.as_deref().filter(|_| self.is_grown())?;
        Some(format!("{PICTURES_OF_LEAVES}\\{leaves}"))
    }
}

fn wrong(subrecord: [u8; 4], reason: &str) -> FormError {
    FormError::Value {
        subrecord,
        reason: reason.to_owned(),
    }
}

/// A number of a struct that is one.
fn number(subrecord: [u8; 4], value: &Value, name: &str) -> Result<f32, FormError> {
    match value.field(name) {
        Some(Value::Float32(number)) if number.is_finite() => Ok(*number),
        _ => Err(wrong(subrecord, &format!("has a {name} that is no number"))),
    }
}

impl Form for TreeForm {
    const KIND: FormKind = FormKind::new(*b"TREE");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let path = |name| match record.value(name)? {
            Some(Value::Text(path)) if !path.is_empty() => Ok(Some(path.into())),
            _ => Ok(None),
        };
        let seeds = match record.value(SEEDS)? {
            Some(Value::Array(seeds)) => {
                let seed = |seed: &Value| match seed {
                    Value::Unsigned(seed) => u32::try_from(*seed).ok(),
                    _ => None,
                };
                seeds.iter().filter_map(seed).collect()
            }
            _ => Box::default(),
        };
        let flat_size = match record.value(FLAT)? {
            Some(size) => {
                let size = [
                    number(FLAT, &size, "width")?,
                    number(FLAT, &size, "height")?,
                ];
                // A record can say that there is none.
                size.iter().all(|side| *side > 0.0).then_some(size)
            }
            None => None,
        };
        let numbers = record.value(NUMBERS)?;
        let speed = |name| {
            let speed = numbers.as_ref().map(|all| number(NUMBERS, all, name));
            Ok(speed.transpose()?.unwrap_or(0.0))
        };
        Ok(Self {
            file: path(FILE)?,
            leaves: path(LEAVES)?,
            seeds,
            flat_size,
            rock_speed: speed("rock_speed")?,
            rustle_speed: speed("rustle_speed")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::id;

    use super::*;
    use crate::testing::Game;

    fn floats(all: &[f32]) -> Vec<u8> {
        all.iter().flat_map(|one| one.to_le_bytes()).collect()
    }

    #[test]
    fn a_tree_names_its_file_and_the_size_of_its_flat_picture() {
        let tree = |form_id, file: &[u8]| RecordSpec::new(b"TREE", form_id).sub(b"MODL", file);
        let mut numbers = floats(&[1.0, 2.0, 3.0, 4.0, 5.0]);
        numbers.extend(6_i32.to_le_bytes());
        numbers.extend(floats(&[0.7, 0.9]));
        let seeds: Vec<u8> = [3_u32, 5]
            .iter()
            .flat_map(|one| one.to_le_bytes())
            .collect();
        let game = Game::new(&[
            tree(1, b"trees\\Made.SPT\0")
                .sub(b"ICON", b"leaves.dds\0")
                .sub(b"SNAM", &seeds)
                .sub(b"CNAM", &numbers)
                .sub(b"BNAM", &floats(&[300.0, 700.0])),
            tree(2, b"trees\\made.nif\0").sub(b"BNAM", &floats(&[0.0, 700.0])),
            RecordSpec::new(b"TREE", 3),
        ]);
        assert_eq!(game.problems, []);
        let form = |local| game.table.get::<TreeForm>(id(0, local)).cloned().unwrap();
        let first = TreeForm {
            file: Some("trees\\Made.SPT".into()),
            leaves: Some("leaves.dds".into()),
            seeds: [3, 5].into(),
            flat_size: Some([300.0, 700.0]),
            rock_speed: 0.7,
            rustle_speed: 0.9,
        };
        assert_eq!(form(1), first);
        assert!(first.is_grown());
        let picture = first.picture();
        assert_eq!(
            picture.as_deref(),
            Some("textures\\trees\\billboards\\Made.dds")
        );
        let leaves = first.picture_of_leaves();
        assert_eq!(
            leaves.as_deref(),
            Some("textures\\trees\\leaves\\leaves.dds")
        );
        // A tree can be a plain model, and a picture without a width is none.
        assert!(!form(2).is_grown());
        assert_eq!((form(2).picture(), form(3).picture()), (None, None));
        assert_eq!(form(2).flat_size, None);
        assert_eq!(form(3), TreeForm::default());
    }

    #[test]
    fn a_damaged_tree_is_named() {
        let tree = |form_id| RecordSpec::new(b"TREE", form_id);
        let game = Game::new(&[
            tree(1).sub(b"BNAM", &floats(&[300.0])),
            tree(2).sub(b"BNAM", &floats(&[300.0, f32::INFINITY])),
            tree(3).sub(b"CNAM", &[0; 8]),
        ]);
        assert_eq!(game.table.ids_of::<TreeForm>().count(), 0);
        assert_eq!(game.problems.len(), 3);
    }
}
