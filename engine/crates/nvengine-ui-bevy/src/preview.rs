// SPDX-License-Identifier: GPL-3.0-only

//! What the settings and whoever draws the real picture beside an option tell each other.

use std::time::Duration;

use bevy::asset::Handle;
use bevy::ecs::resource::Resource;
use bevy::image::Image;
use nvengine_settings::SettingValue;

/// The preview beside the options of the picture.
///
/// The settings write which option it is about and how it is shown. Whoever draws reads that, puts its two pictures into
/// [`Pictures`](crate::Pictures) under the roles of [`nvengine_ui::screens::settings`], and writes the rest. As long as nobody
/// draws, a photograph stands there, and a new value of an option counts at once.
#[derive(Resource, Debug, Clone, PartialEq, Default)]
#[allow(clippy::struct_excessive_bools)] // each is true or not without the others
// state: presentation
pub struct OptionPreview {
    /// Somebody draws it. So a new value of an option is only tried until the player applies it.
    pub is_drawn: bool,
    /// The settings are open.
    pub is_open: bool,
    /// The option with the focus, when it changes what one sees.
    pub option: Option<String>,
    /// The picture fills the screen.
    pub is_whole: bool,
    /// How wide and how high its place in the settings is, in the unit of a theme. The look of the page that was drawn last says
    /// it, and there is none on a page without room for it.
    pub place: Option<[f32; 2]>,
    /// Where the line between the two pictures is, in percent from the left.
    pub split: i64,
    /// How many times as large as on the screen of the game each pixel of the two pictures is shown. 0 and 1: as it is.
    pub enlarged: u32,
    /// Another option that keeps this one from doing anything now, and the value that it has to have.
    pub needs: Option<(String, SettingValue)>,
    /// How long the graphics card took for the picture before and for the one after.
    pub costs: [Option<Duration>; 2],
    /// How many bytes of its memory the program had with the picture before and with the one after.
    pub memory: [Option<u64>; 2],
    /// The picture before and the one after. Both are there, and measured as far as the driver does that, once `is_shown` is true.
    pub images: [Handle<Image>; 2],
    /// Everything of both pictures is there.
    pub is_shown: bool,
}

impl OptionPreview {
    /// How it begins: with the line in the middle.
    pub(crate) fn new() -> Self {
        Self {
            split: 50,
            ..Self::default()
        }
    }
}
