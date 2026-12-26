// SPDX-License-Identifier: GPL-3.0-only

//! The capability `light`: the light of rooms, and the lamps.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;

use crate::CallError;

/// Something that says of itself how it shines. Each kind has numbers and marks of its own, and the domain of the light
/// says which place in its list a number has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lit {
    /// A cell that lies in no worldspace.
    Room(FormId),
    /// A template, from which rooms take values.
    Template(FormId),
    /// A lamp, for every place where it hangs.
    Lamp(FormId),
}

/// Asks and changes the light, for a script.
///
/// It exists so that a script changes a light with the functions of the domain of the light, and with their checks.
///
/// Every function returns [`CallError::Failed`] with the reason when there is no such form, number or mark. Nothing is
/// changed then.
#[allow(clippy::missing_errors_doc)]
pub trait Light {
    /// One number of a light, by its place in the list of its kind.
    fn number(&self, light: Lit, which: u8) -> Result<f64, CallError>;

    /// Sets such a number.
    fn set_number(&mut self, light: Lit, which: u8, to: f64) -> Result<(), CallError>;

    /// Whether a light has this mark.
    fn mark(&self, light: Lit, mark: i64) -> Result<bool, CallError>;

    /// Sets a mark, or takes it away.
    fn set_mark(&mut self, light: Lit, mark: i64, on: bool) -> Result<(), CallError>;

    /// Whom a light follows: a room its template, and a template the cell whose values it copies.
    fn follows(&self, light: Lit) -> Result<Option<FormId>, CallError>;

    /// Lets a light follow this one, or nobody.
    fn follow(&mut self, light: Lit, whom: Option<FormId>) -> Result<(), CallError>;

    /// How far a placed reference shines.
    fn radius(&self, reference: FormId) -> Result<f64, CallError>;

    /// Gives a placed reference a radius of its own.
    fn set_radius(&mut self, reference: FormId, to: f64) -> Result<(), CallError>;
}

/// Everything is dark, and nothing is refused.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NullLight;

impl Light for NullLight {
    fn number(&self, _: Lit, _: u8) -> Result<f64, CallError> {
        Ok(0.0)
    }

    fn set_number(&mut self, _: Lit, _: u8, _: f64) -> Result<(), CallError> {
        Ok(())
    }

    fn mark(&self, _: Lit, _: i64) -> Result<bool, CallError> {
        Ok(false)
    }

    fn set_mark(&mut self, _: Lit, _: i64, _: bool) -> Result<(), CallError> {
        Ok(())
    }

    fn follows(&self, _: Lit) -> Result<Option<FormId>, CallError> {
        Ok(None)
    }

    fn follow(&mut self, _: Lit, _: Option<FormId>) -> Result<(), CallError> {
        Ok(())
    }

    fn radius(&self, _: FormId) -> Result<f64, CallError> {
        Ok(0.0)
    }

    fn set_radius(&mut self, _: FormId, _: f64) -> Result<(), CallError> {
        Ok(())
    }
}

/// Keeps what it was told, gives it back when it is asked, and refuses nothing. What it was not told is 0, not set or
/// nobody.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RecordingLight {
    /// The numbers that were set.
    pub numbers: BTreeMap<(Lit, u8), f64>,
    /// The marks that were set, and those that were taken away.
    pub marks: BTreeMap<(Lit, i64), bool>,
    /// Whom each light was told to follow.
    pub follows: BTreeMap<Lit, Option<FormId>>,
    /// The radius that each reference got.
    pub radii: BTreeMap<FormId, f64>,
}

impl Light for RecordingLight {
    fn number(&self, light: Lit, which: u8) -> Result<f64, CallError> {
        let number = self.numbers.get(&(light, which)).copied();
        Ok(number.unwrap_or_default())
    }

    fn set_number(&mut self, light: Lit, which: u8, to: f64) -> Result<(), CallError> {
        self.numbers.insert((light, which), to);
        Ok(())
    }

    fn mark(&self, light: Lit, mark: i64) -> Result<bool, CallError> {
        Ok(self.marks.get(&(light, mark)) == Some(&true))
    }

    fn set_mark(&mut self, light: Lit, mark: i64, on: bool) -> Result<(), CallError> {
        self.marks.insert((light, mark), on);
        Ok(())
    }

    fn follows(&self, light: Lit) -> Result<Option<FormId>, CallError> {
        Ok(self.follows.get(&light).copied().flatten())
    }

    fn follow(&mut self, light: Lit, whom: Option<FormId>) -> Result<(), CallError> {
        self.follows.insert(light, whom);
        Ok(())
    }

    fn radius(&self, reference: FormId) -> Result<f64, CallError> {
        Ok(self.radii.get(&reference).copied().unwrap_or_default())
    }

    fn set_radius(&mut self, reference: FormId, to: f64) -> Result<(), CallError> {
        self.radii.insert(reference, to);
        Ok(())
    }
}
