// SPDX-License-Identifier: GPL-3.0-only

//! Sets a global.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::stores::globals::set_global;

/// The global shall hold this number from now on.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Which one.
    pub global: FormId,
    /// The number, which is rounded like one that a script stores.
    pub number: f64,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Returns [`Refusal::Impossible`] with the reason when the form is no global or cannot hold the number. Nothing is
    /// changed then.
    pub fn apply<E>(&self, change: &mut Change<'_, E>) -> Result<Option<FormId>, Refusal> {
        let done = set_global(change, self.global, self.number);
        done.map(|()| None).map_err(|why| Refusal::Impossible {
            reason: why.to_string(),
        })
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The global, then the number as `f64`.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.global, keys, out)?;
        out.f64(self.number);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let global = read_named(input, keys)?;
        let number = input.f64()?;
        Ok(Self { global, number })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ScriptCommand;
    use crate::rows::globals::GlobalRow;
    use crate::stores::globals::GLOBALS;
    use crate::testing::{Game, change};
    use nvsim_core::Projection as _;
    use nvsim_testkit::id;
    use nvsim_testkit::script::a_global;

    #[test]
    fn a_command_sets_a_global_like_a_script_does() {
        let records = [a_global(0x30, b'f', 0.5), a_global(0x31, b's', 3.0)];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let mut stores = game.stores();
        let mut set = |local, number| {
            let global = id(0, local);
            let command = ScriptCommand::from(Command { global, number });
            assert_eq!(command.permission().to_string(), "script.write");
            let (done, said) = change(&mut stores, |change| command.apply(change));
            assert_eq!(said, []);
            done
        };
        assert_eq!(set(0x30, 1.25), Ok(None));
        assert_eq!(set(0x31, 7.9), Ok(None));
        let refused = |reason: &str| {
            let reason = reason.to_owned();
            Err(Refusal::Impossible { reason })
        };
        assert_eq!(set(0x32, 1.0), refused("00000032 is no global"));
        assert!(set(0x30, f64::NAN).is_err());
        let rows: Vec<_> = stores.get(GLOBALS).iter().collect();
        let row = |(id, number)| GlobalRow::row(id, number, stores.forms());
        assert_eq!(
            rows.into_iter().map(row).collect::<Vec<_>>(),
            [1.25, 7.0].map(GlobalRow)
        );
        // A number that is there already is no change for a reader.
        let ((), _) = change(&mut stores, |change| {
            set_global(change, id(0, 0x30), 1.25).unwrap();
        });
        assert_eq!(
            stores
                .get(GLOBALS)
                .changed_since(nvsim_core::Tick(0))
                .changed
                .len(),
            2
        );
    }
}
