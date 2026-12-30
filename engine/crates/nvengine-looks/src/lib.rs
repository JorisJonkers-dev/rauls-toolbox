// SPDX-License-Identifier: GPL-3.0-only

//! The two looks of the picture, and its four steps of quality.
//!
//! [`Look::Original`] is what the files of the game say, and [`Look::Beautiful`] the same place with a named set of additions.
//! A [`Quality`] says how fine it is drawn. Both are settings of the player, [`LOOK`] and [`QUALITY`]. What they mean is one
//! [`Table`]: for each look and step the value of every setting that they set. A crate brings the [`Line`] of a setting
//! together with its declaration ([`add_line`]), so nobody keeps a list.
//!
//! The values go to the [`Settings`] as given ones. Who draws reads its setting there as always and knows nothing of a look,
//! and what the player chose by hand counts before the table.
//!
//! [`Looks`] says what is shown now, which a key can change without changing a setting. [`Costs`] has what each effect costs on
//! the graphics card.
//!
//! [`LooksPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

mod costs;
mod look;
mod table;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, PreStartup, Startup, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use nvengine_input::{Act, ActionChange, ActionDef, ActionId, Acts, InputContext, declare_actions};
use nvengine_loop::Stage;
use nvengine_settings::{SettingKey, SettingType, Settings, declare};

pub use costs::{Cost, Costs};
pub use look::{LOOK, Look, QUALITY, Quality};
pub use table::{Fault, Line, Table};

/// The setting of `nvengine-world` for how many cells are shown. That crate does not know this one yet, so its line is here.
const CELLS_AROUND: SettingKey<i64> = SettingKey::new("world.cells-around");
/// The setting of `nvengine-ui-bevy` for a soft shade behind the display. That crate does not know this one either.
const DISPLAY_SHADE: SettingKey<bool> = SettingKey::new("ui.display-shade");

/// The look and the step that are shown now, and the table that says what they mean.
#[derive(Resource, Debug, Clone, Default)]
// state: presentation
pub struct Looks {
    table: Table,
    /// What the settings name.
    chosen: (Look, Quality),
    /// Whether the other look is shown for a comparison.
    compares: bool,
    /// What the settings were given last, and which ones they were then.
    given: Option<((Look, Quality), u64)>,
}

/// Adds the line of a setting to the table. Call it in the plugin that declares the setting.
///
/// # Panics
///
/// Panics when the setting has a line already, which is a fault in the code.
pub fn add_line<T: SettingType>(app: &mut App, line: Line<T>) {
    app.init_resource::<Looks>();
    app.world_mut().resource_mut::<Looks>().table.add(line);
}

impl Looks {
    /// What is shown now. It is the look of the settings, or the other one during a comparison.
    #[must_use]
    pub const fn shown(&self) -> (Look, Quality) {
        let (look, quality) = self.chosen;
        let look = if self.compares { look.other() } else { look };
        (look, quality)
    }

    /// Whether the other look is shown in the place of the one that the settings name.
    #[must_use]
    pub const fn compares(&self) -> bool {
        self.compares
    }

    /// Shows the other look, or the one of the settings again. No setting changes, so the next start of the engine shows the
    /// look of the settings.
    pub const fn switch(&mut self) {
        self.compares = !self.compares;
    }

    /// The table.
    #[must_use]
    pub const fn table(&self) -> &Table {
        &self.table
    }

    /// Whether there is something to give: another look or step is wanted, or a setting changed since the last time.
    fn is_behind(&self, settings: &Settings) -> bool {
        self.given != Some((self.shown(), settings.revision()))
    }

    /// Gives every setting of the table its value.
    fn give(&mut self, settings: &mut Settings) {
        let chosen = (Look::chosen(settings), Quality::chosen(settings));
        if chosen.0 != self.chosen.0 {
            // Who chooses a look wants to see that one.
            self.compares = false;
        }
        self.chosen = chosen;
        let (look, quality) = self.shown();
        for (name, value) in self.table.of(look, quality) {
            // A setting that is not there belongs to a crate that this program does not have. A value that does not fit is a
            // fault in the code: `Table::faults` finds it, and `tell_faults` has it in the run log.
            let _ = settings.give(name, value.cloned());
        }
        self.given = Some(((look, quality), settings.revision()));
    }
}

/// Follows the settings and the key.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn follow(mut looks: ResMut<'_, Looks>, mut settings: ResMut<'_, Settings>, acts: Res<'_, Acts>) {
    let pressed = Act::Change(other_look(), ActionChange::Pressed);
    for _ in acts.0.iter().filter(|act| **act == pressed) {
        looks.switch();
    }
    if looks.is_behind(&settings) {
        looks.give(&mut settings);
    }
}

/// Says in the run log what is wrong with the table. What is not declared in this program is no fault.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn tell_faults(looks: Res<'_, Looks>, settings: Res<'_, Settings>) {
    for fault in looks.table.faults(&settings) {
        if !fault.is_unknown() {
            let fault = fault.to_string();
            tracing::error!(fault, "a line in the table of looks does not count");
        }
    }
}

/// The action that shows the other look.
fn other_look() -> ActionId {
    ActionId::new("graphics.toggle-style")
}

/// Declares the two settings and the key, and gives the other settings what the table says: before the first frame, and in each
/// frame after the input.
#[derive(Debug, Clone, Copy, Default)]
pub struct LooksPlugin;

impl Plugin for LooksPlugin {
    fn build(&self, app: &mut App) {
        declare(app, look::defs());
        let about = "Shows the picture in the other look, and the next time in yours again. It changes no setting.";
        let key = ActionDef::button(
            other_look(),
            InputContext::Play,
            "Compare the looks",
            about,
            "key:F8",
        );
        declare_actions(app, [key.told()]);
        // Four is what is shown without any look.
        add_line(app, Line::of(CELLS_AROUND).both([2, 3, 4, 6]));
        // It costs nothing, so every step has it.
        add_line(app, Line::of(DISPLAY_SHADE).beautiful([true; 4]));
        app.init_resource::<Acts>()
            .init_resource::<Costs>()
            .add_systems(PreStartup, follow)
            .add_systems(Startup, tell_faults)
            .add_systems(Update, follow.after(Stage::Input).before(Stage::Step));
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct LooksPlugins;

impl PluginGroup for LooksPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(LooksPlugin)
    }
}
