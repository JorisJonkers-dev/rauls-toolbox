// SPDX-License-Identifier: GPL-3.0-only

//! The weather of the game.
//!
//! What the plugins say is in [`forms`]: a weather, a climate, a region, and what a cell and a worldspace say of the last
//! two. The system [`Weathers`] finds in every tick which weather is on where each player is, and [`stores::shown`] holds
//! it. What a climate or a region gives is drawn by a pure function of the seed, the place and the hour, so nothing is
//! kept of a place in which nobody is. What a script holds is in [`stores::held`], for a whole worldspace.
//!
//! When it is day, and which moon there is, follow from the clock and the [`Climate`](forms::climate::Climate) alone.

#![forbid(unsafe_code)]

mod bridge;
mod chance;
mod day;
mod draw;
mod fields;
#[cfg(test)]
mod form_tests;
#[cfg(test)]
mod function_tests;
mod record;
mod section;
#[cfg(test)]
mod testing;
mod walk;
mod weathers;

use nvsim_core::{Level, Permission};

pub use bridge::{ScriptWeather, shown_for};
pub use chance::Chance;
pub use commands::WeatherCommand;
pub use day::PartOfDay;
pub use draw::Source;
pub use events::WeatherEvent;
pub use section::WeatherSection;
pub use weathers::{Around, Weathers};

/// The permission to change the weather, `weather.write`.
pub const WRITE: Permission = Permission::new("weather", Level::Write);

/// What the records of the plugins become: one module per file of `src/forms/`.
pub mod forms {
    include!(concat!(env!("OUT_DIR"), "/forms.rs"));
}

/// The state of this domain, with the functions that change it: one module per file of `src/stores/`.
pub mod stores {
    include!(concat!(env!("OUT_DIR"), "/stores.rs"));
}

/// What can be asked of this domain from outside: one module per file of `src/commands/`.
pub mod commands {
    use nvdata_resolve::FormId;
    use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
    use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

    include!(concat!(env!("OUT_DIR"), "/commands.rs"));

    impl WeatherCommand {
        /// Applies the command. None of this domain makes a form.
        ///
        /// # Errors
        ///
        /// The [`Refusal`] for the sender. Nothing was changed then.
        pub fn apply<E>(&self, change: &mut Change<'_, E>) -> Result<Option<FormId>, Refusal> {
            weather_command!(self, command => command.apply(change)).map(|()| None)
        }
    }

    impl Guarded for WeatherCommand {
        fn permission(&self) -> Permission {
            weather_command!(self, command => command.permission())
        }
    }

    /// The name of the file, then the command.
    impl SaveCommand for WeatherCommand {
        fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
            out.text(self.name())?;
            weather_command!(self, command => command.write(keys, out))
        }

        fn read(
            version: u32,
            input: &mut SectionReader<'_>,
            keys: &SessionKeys<'_>,
        ) -> Result<Self, SaveError> {
            weather_command!(
                input.text()?,
                type Part => Part::read(version, input, keys).map(Self::from),
                _ => Err(input.wrong("there is no command with this name"))
            )
        }
    }
}

/// The script functions of this domain: one module per file of `src/functions/`.
pub mod functions {
    include!(concat!(env!("OUT_DIR"), "/functions.rs"));
}

/// What this domain says has happened: one module per file of `src/events/`.
pub mod events {
    include!(concat!(env!("OUT_DIR"), "/events.rs"));
}

/// What readers outside the simulation can subscribe to: one module per file of `src/rows/`.
pub mod rows {
    include!(concat!(env!("OUT_DIR"), "/rows.rs"));
}
