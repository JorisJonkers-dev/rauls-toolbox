// SPDX-License-Identifier: GPL-3.0-only
//! The controls over a face (`.ctl`): which mix of modes makes a nose wider or a person older, and which faces are
//! usual.
//!
//! The numbers of a face are one list for each of three kinds of mode: the symmetric and the asymmetric modes of the
//! shape, and the modes of the colour. A control is a direction in such a list. How to turn a control by some amount is
//! in C13 and C14.

use crate::io::{Reader, put_count, put_f32s, put_name, put_u32, read_back};
use crate::{FaceError, MAX_MODES, Result};

const MAGIC: &str = "FRCTL001";
/// How many groups of people the file tells apart: all, African, Asian, East Indian and European, in this order.
pub const PEOPLES: usize = 5;
/// How many ways there are from one of the groups to another.
pub const WAYS: usize = PEOPLES * (PEOPLES - 1);

/// All controls of one file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Controls {
    /// The number of the shapes ([`Shapes::basis`](crate::egm::Shapes::basis)) that these controls are for.
    pub shape_basis: u32,
    /// The number of the colours ([`Colours::basis`](crate::egt::Colours::basis)) that these controls are for.
    pub colour_basis: u32,
    /// How many numbers a face has of each kind.
    pub modes: Modes,
    /// Controls over the shape that keep both sides the same.
    pub shape: Vec<Control>,
    /// Controls over how the two sides differ in shape.
    pub shape_sides: Vec<Control>,
    /// Controls over the colour that keep both sides the same.
    pub colour: Vec<Control>,
    /// Controls over how the two sides differ in colour.
    pub colour_sides: Vec<Control>,
    /// Age, then sex, for each group of people. Age is in years; a man is -1 and a woman is 1.
    pub age_and_sex: Vec<[Reading; 2]>,
    /// From each group of people to each of the others, both in the order of the groups.
    pub ways: Vec<Way>,
    /// Which faces are usual in each group of people.
    pub usual: Vec<Usual>,
    /// Which layout the file was read by. It is a guess, see [`Layout`].
    pub layout: Layout,
    /// How many bytes follow what was read. None in a file as its maker describes it. Any other number may also say that
    /// [`Self::layout`] is the wrong one: a newer file that was cut off, or that has bytes behind its end, reads as an
    /// older one with all of its last part here.
    pub trailing: usize,
}

/// The two layouts that are described. Nothing in a file is said to tell them apart, so the reader goes by the bytes that
/// are left at the end (C17).
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Layout {
    /// The file has nothing behind [`Controls::usual`].
    #[default]
    Older,
    /// Exactly as many bytes are left as this part has: which faces are usual among all men, then among all women.
    Newer([Spread; 2]),
}

/// How many modes a face has of each kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modes {
    /// Symmetric modes of the shape.
    pub shape: usize,
    /// Asymmetric modes of the shape.
    pub shape_sides: usize,
    /// Symmetric modes of the colour.
    pub colour: usize,
    /// Asymmetric modes of the colour.
    pub colour_sides: usize,
}

/// One control with a name, such as the width of a nose.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Control {
    /// How much each mode takes part.
    pub axis: Vec<f32>,
    /// Its name.
    pub name: String,
}

/// Something that is read from a face as two numbers, one from its shape and one from its colour.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reading {
    /// How much each symmetric mode of the shape counts.
    pub shape: Vec<f32>,
    /// What is added to that.
    pub shape_offset: f32,
    /// How much each symmetric mode of the colour counts.
    pub colour: Vec<f32>,
    /// What is added to that.
    pub colour_offset: f32,
}

/// How far a face is on the way from one group of people to another.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Way {
    /// How much each symmetric mode of the shape counts.
    pub shape: Vec<f32>,
    /// How much each symmetric mode of the colour counts.
    pub colour: Vec<f32>,
    /// What is added to both.
    pub offset: f32,
}

/// The faces of one group of people.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Usual {
    /// Shape and colour together.
    pub both: Spread,
    /// How the shapes alone differ: one row for each symmetric mode of the shape, one after the other.
    pub shape: Vec<f32>,
    /// How the colours alone differ, in the same form.
    pub colour: Vec<f32>,
}

/// An average face and how others differ from it. The symmetric modes of the shape come first, then those of the colour.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Spread {
    /// The average.
    pub mean: Vec<f32>,
    /// As many columns as modes, one after the other, each with a number for every mode.
    pub columns: Vec<f32>,
}

impl Controls {
    /// Reads a whole file.
    ///
    /// # Errors
    /// When the bytes are no such file, end too early, or have a number that is none. The error says where.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        let reader = &mut Reader::of(bytes, MAGIC)?;
        let shape_basis = reader.u32()?;
        let colour_basis = reader.u32()?;
        let mut count = |what| reader.limited(what, MAX_MODES);
        let modes = Modes {
            shape: count("symmetric modes of the shape")?,
            shape_sides: count("asymmetric modes of the shape")?,
            colour: count("symmetric modes of the colour")?,
            colour_sides: count("asymmetric modes of the colour")?,
        };
        let shape = Control::read_all(reader, modes.shape)?;
        let shape_sides = Control::read_all(reader, modes.shape_sides)?;
        let colour = Control::read_all(reader, modes.colour)?;
        let colour_sides = Control::read_all(reader, modes.colour_sides)?;
        let both = modes.shape + modes.colour;
        let one = 4 * (both + 2);
        let age_and_sex = reader.many("groups of people", PEOPLES, 2 * one, |reader| {
            Ok([Reading::read(reader, modes)?, Reading::read(reader, modes)?])
        })?;
        let ways = reader.many("ways between groups", WAYS, 4 * (both + 1), |reader| {
            Ok(Way {
                shape: list(reader, modes.shape)?,
                colour: list(reader, modes.colour)?,
                offset: reader.f32("an offset")?,
            })
        })?;
        let spread = 4 * (both + both * both);
        let usual = reader.many("groups of people", PEOPLES, spread, |reader| {
            Ok(Usual {
                both: Spread::read(reader, both)?,
                shape: list(reader, modes.shape * modes.shape)?,
                colour: list(reader, modes.colour * modes.colour)?,
            })
        })?;
        let layout = if spread > 0 && reader.left() == 2 * spread {
            Layout::Newer([Spread::read(reader, both)?, Spread::read(reader, both)?])
        } else {
            Layout::Older
        };
        Ok(Self {
            shape_basis,
            colour_basis,
            modes,
            shape,
            shape_sides,
            colour,
            colour_sides,
            age_and_sex,
            ways,
            usual,
            layout,
            trailing: reader.left(),
        })
    }

    /// Writes a file, for tests and made-up worlds.
    ///
    /// # Errors
    /// When a list has another length than [`Self::modes`] says, a group of people is missing, or there are bytes behind
    /// the end. What [`Self::read`] refuses is refused with the same error.
    pub fn write(&self) -> Result<Vec<u8>> {
        let groups = (self.age_and_sex.len(), self.ways.len(), self.usual.len());
        if groups != (PEOPLES, WAYS, PEOPLES) || self.trailing != 0 {
            return Err(FaceError::CannotWrite(
                "a group of people is missing, or something follows the end",
            ));
        }
        let mut out = MAGIC.as_bytes().to_vec();
        put_u32(&mut out, self.shape_basis);
        put_u32(&mut out, self.colour_basis);
        let modes = self.modes;
        for count in [
            modes.shape,
            modes.shape_sides,
            modes.colour,
            modes.colour_sides,
        ] {
            put_count(&mut out, count)?;
        }
        Control::write_all(&mut out, &self.shape, modes.shape)?;
        Control::write_all(&mut out, &self.shape_sides, modes.shape_sides)?;
        Control::write_all(&mut out, &self.colour, modes.colour)?;
        Control::write_all(&mut out, &self.colour_sides, modes.colour_sides)?;
        for one in self.age_and_sex.as_flattened() {
            put_list(&mut out, &one.shape, modes.shape)?;
            put_f32s(&mut out, &[one.shape_offset]);
            put_list(&mut out, &one.colour, modes.colour)?;
            put_f32s(&mut out, &[one.colour_offset]);
        }
        for way in &self.ways {
            put_list(&mut out, &way.shape, modes.shape)?;
            put_list(&mut out, &way.colour, modes.colour)?;
            put_f32s(&mut out, &[way.offset]);
        }
        let both = modes.shape + modes.colour;
        for usual in &self.usual {
            usual.both.write(&mut out, both)?;
            put_list(&mut out, &usual.shape, modes.shape * modes.shape)?;
            put_list(&mut out, &usual.colour, modes.colour * modes.colour)?;
        }
        if let Layout::Newer(spreads) = &self.layout {
            for spread in spreads {
                spread.write(&mut out, both)?;
            }
        }
        read_back(self, out, Self::read)
    }
}

impl Control {
    fn read_all(reader: &mut Reader<'_>, modes: usize) -> Result<Vec<Self>> {
        let count = reader.u32()?;
        reader.named("controls", count, 4 * modes + 4, |reader| {
            let axis = list(reader, modes)?;
            let name = reader.name(false)?;
            Ok(Self { axis, name })
        })
    }

    fn write_all(out: &mut Vec<u8>, controls: &[Self], modes: usize) -> Result<()> {
        put_count(out, controls.len())?;
        for control in controls {
            put_list(out, &control.axis, modes)?;
            put_name(out, &control.name, false)?;
        }
        Ok(())
    }
}

impl Reading {
    fn read(reader: &mut Reader<'_>, modes: Modes) -> Result<Self> {
        Ok(Self {
            shape: list(reader, modes.shape)?,
            shape_offset: reader.f32("an offset")?,
            colour: list(reader, modes.colour)?,
            colour_offset: reader.f32("an offset")?,
        })
    }
}

impl Spread {
    fn read(reader: &mut Reader<'_>, modes: usize) -> Result<Self> {
        Ok(Self {
            mean: list(reader, modes)?,
            columns: list(reader, modes * modes)?,
        })
    }

    fn write(&self, out: &mut Vec<u8>, modes: usize) -> Result<()> {
        put_list(out, &self.mean, modes)?;
        put_list(out, &self.columns, modes * modes)
    }
}

fn list(reader: &mut Reader<'_>, count: usize) -> Result<Vec<f32>> {
    const WHAT: &str = "a number of a control";
    reader.many("numbers of a control", count, 4, |reader| reader.f32(WHAT))
}

fn put_list(out: &mut Vec<u8>, numbers: &[f32], count: usize) -> Result<()> {
    if numbers.len() != count {
        return Err(FaceError::CannotWrite(
            "a list has another length than the modes of a face",
        ));
    }
    put_f32s(out, numbers);
    Ok(())
}
