// SPDX-License-Identifier: GPL-3.0-only

//! Whether the program that plays has the two looks and what they put on the picture where a picture is drawn, and
//! none of it without one.

#[path = "../examples/first_walk/saltwell.rs"]
mod saltwell;

use nvdata_testkit::TempDir;
use nvengine_app::play;
use nvengine_looks::{Costs, LOOK, Looks, LooksPlugin};
use nvengine_settings::Settings;
use nvengine_testkit::places::{Size, Village};
use nvengine_wgpu_screen::ScreenPlugin;

use crate::saltwell::saltwell;

/// A small village, which is never drawn here.
const SMALL: Size = Size {
    cells_around: 1,
    pixels: 64,
};

/// A run without a window has none of the parts of the looks: no plugin of them, no setting of a look, nothing
/// measured and nothing that the page of settings could show beside a switch. Where a picture is drawn they are
/// there, which the tests that draw look at.
#[test]
fn a_run_without_a_window_starts_none_of_the_parts_of_the_looks() {
    let home = TempDir::new("the-looks-of-the-program");
    let village = saltwell(SMALL, Village::MORNING, home.path());
    let blind = play(village.play, None);
    assert!(!blind.is_plugin_added::<LooksPlugin>());
    assert!(!blind.is_plugin_added::<ScreenPlugin>());
    let settings = blind.world().resource::<Settings>();
    assert!(settings.value(LOOK.name()).is_none(), "no look is declared");
    assert!(blind.world().get_resource::<Looks>().is_none());
    assert!(blind.world().get_resource::<Costs>().is_none());
}
