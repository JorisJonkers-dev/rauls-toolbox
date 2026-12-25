// SPDX-License-Identifier: GPL-3.0-only

//! A mod takes a value away.

use nvdata_resolve::FormId;
use nvsim_core::{CommandSource, Forms, Guarded, Permission, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::data::Place;
use crate::mods::{ModData, Step, code_mod};
use crate::problem::DataProblem;

/// The mod that sends this keeps nothing under the name any more. Without a value there the command is done already.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// The form that the value is about, or nothing for a value of the game.
    pub form: Option<FormId>,
    /// The name that the mod declared.
    pub name: String,
}

impl Command {
    pub(crate) fn step(
        &self,
        by: &CommandSource,
        mods: &ModData,
        _forms: Forms<'_>,
    ) -> Result<Step, DataProblem> {
        let id = code_mod(by)?;
        let before = mods.needed(id)?.get(self.form, &self.name)?;
        let place = self.form.map_or(Place::Game, Place::Form);
        Ok(before.map_or(Step::Nothing, |_| {
            Step::Take(id.clone(), place, self.name.clone())
        }))
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// Whether it is about a form, the form and the name.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.bool(self.form.is_some());
        if let Some(form) = self.form {
            write_named(form, keys, out)?;
        }
        out.text(&self.name)
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let about_a_form = input.bool()?;
        let form = about_a_form.then(|| read_named(input, keys)).transpose()?;
        let name = input.text()?.to_owned();
        Ok(Self { form, name })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DataValue::Int;
    use crate::data::Used;
    use crate::testing::opened;

    #[test]
    fn a_value_that_is_gone_takes_no_room() {
        let mut play = opened("a-mod");
        let take = |name: &str| Command {
            form: None,
            name: name.to_owned(),
        };
        play.set("a-mod", None, "visits", Int(3)).unwrap();
        play.said();
        play.by("a-mod", take("visits")).unwrap();
        assert_eq!(play.said().len(), 1);
        let data = play.data("a-mod").unwrap();
        assert_eq!((data.used(), data.values().len()), (Used::default(), 0));

        play.by("a-mod", take("visits")).unwrap();
        assert_eq!(play.said(), []);
        let refused = play.by("a-mod", take("other")).unwrap_err();
        assert_eq!(refused, "the mod declared no data with the name `other`");
        assert!(play.by("another", take("visits")).is_err());
    }
}
