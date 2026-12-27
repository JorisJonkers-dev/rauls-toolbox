// SPDX-License-Identifier: GPL-3.0-only

//! The loading screen for as long as a place is loaded: which spinner turns, which hint is there and for how long, and how the
//! screen comes and goes.
//!
//! Whoever loads says in [`LoadingScreen`] what is loaded and how much of it is there. Everything else happens here.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod curtain;

use std::time::Duration;

use bevy::app::{App, PostUpdate};
use bevy::camera::visibility::Visibility;
use bevy::color::{Alpha, Color, Srgba};
use bevy::ecs::component::Component;
use bevy::ecs::message::MessageReader;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::time::{Real, Time};
use bevy::ui::{BackgroundColor, GlobalZIndex, Node, PositionType, UiSystems, percent};
use nvengine_settings::Settings;
use nvengine_ui::screens::loading::hints::{Hints, Now};
use nvengine_ui::screens::loading::spinner::{Spinner, WhichSpinner};
use nvengine_ui::screens::loading::{Loading, is_next};
use nvengine_ui::screens::pause::Company;
use nvengine_ui::{Colour, Device, Moon, Source, When};

use crate::draw::ON_TOP;
use crate::engine_menus::{Playing, close_loading, show_loading};
use crate::keys;
use crate::menus::{Answered, Menus, ThemeOfMenus};
use crate::settings::{HINTS, LESS_MOTION, SPINNER};
use curtain::Curtain;

/// How long a hint stays.
const EACH: Duration = Duration::from_secs(8);

/// What is loaded, as whoever loads knows it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Coming {
    /// The name of the place. It can be empty.
    pub place: String,
    /// The day and the clock there.
    pub when: Option<When>,
    /// The moon of that night.
    pub moon: Option<Moon>,
    /// Whether the place is a room, when somebody knows it.
    pub inside: Option<bool>,
    /// A new game begins.
    pub new_game: bool,
    /// How much of it is there already, from 0 to 1.
    pub share: f32,
    /// A screen that comes from elsewhere, such as from the files of the player.
    pub own: Option<OwnScreen>,
}

/// What a loading screen from elsewhere has. What it lacks is as on every other one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OwnScreen {
    /// Its picture: a file of the game, or a role that [`Pictures::put`](crate::Pictures::put) gave to one.
    pub picture: Option<Source>,
    /// Its text. It stands where the hints are, and none of those is shown with it.
    pub text: Option<String>,
    /// The colour of its letters.
    pub letters: Option<Colour>,
}

/// The loading screen of this machine. When several play together each has its own.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct LoadingScreen {
    /// What is loaded now. Nothing: the place is there. The screen then goes by itself, a moment later.
    pub coming: Option<Coming>,
    curtain: Curtain,
    /// What was shown last.
    last: Loading,
    /// For how long the hint is there.
    read_for: Duration,
    /// Begun with the first loading screen, at a moment that is another one each time.
    hints: Option<Hints>,
    /// The spinner of the last loading screen, so that another one comes when the player wants any of them.
    spinner: Option<Spinner>,
}

impl LoadingScreen {
    /// Whether the player sees it, and nothing dark over it any more. Whoever is about to do something that takes long waits for
    /// this.
    #[must_use]
    pub const fn is_seen(&self) -> bool {
        self.curtain.is_open() && self.curtain.dark() <= 0.0
    }

    /// Whether nobody sees the world, because this screen or the dark before and after it is over all of it.
    #[must_use]
    pub const fn covers(&self) -> bool {
        self.curtain.is_open()
    }

    /// Whether it is on the screen, or on its way there or back.
    #[must_use]
    pub fn is_there(&self) -> bool {
        self.coming.is_some() || self.curtain != Curtain::default()
    }
}

/// Shows the loading screen as long as something is loaded, and a little longer.
pub fn follow(
    mut screen: ResMut<'_, LoadingScreen>,
    mut menus: ResMut<'_, Menus>,
    mut answers: MessageReader<'_, '_, Answered>,
    settings: Res<'_, Settings>,
    playing: Res<'_, Playing>,
    time: Res<'_, Time<Real>>,
) {
    let skips = answers.read().filter(|answer| is_next(&answer.0)).count() > 0;
    if !screen.is_there() {
        return;
    }
    let screen = &mut *screen;
    let [seen, now] = [time.delta(), time.elapsed()];
    let was_open = screen.curtain.is_open();
    let loads = screen.coming.is_some();
    screen.curtain.step(seen, loads, settings.get(LESS_MOTION));
    if !screen.curtain.is_open() {
        if was_open {
            close_loading(&mut menus);
        }
        return;
    }
    // Nobody begins at the same moment twice.
    let chance = u64::from(now.subsec_nanos()) + now.as_secs();
    let mut loading = screen.last.clone();
    if let Some(coming) = &screen.coming {
        let own = coming.own.clone().unwrap_or_default();
        loading.place.clone_from(&coming.place);
        loading.when = coming.when;
        loading.moon = coming.moon;
        loading.share = coming.share;
        loading.picture = own.picture;
        loading.letters = own.letters;
        if let Some(text) = own.text {
            loading.tip = text;
            loading.has_next = false;
            screen.read_for = Duration::ZERO;
        } else if !was_open || skips || screen.read_for >= EACH {
            let now = Now {
                game: playing.game,
                inside: coming.inside,
                new_game: coming.new_game,
                together: playing.company != Company::Alone,
                pad: menus.0.device() == Device::Pad,
            };
            let key = |action: &'static str| keys::named(&settings, menus.0.device(), action);
            let hints = screen.hints.get_or_insert_with(|| Hints::new(chance));
            let hint = settings.get(HINTS).then(|| hints.next(now, key));
            loading.tip = hint.flatten().unwrap_or_default();
            loading.has_next = !loading.tip.is_empty();
            screen.read_for = Duration::ZERO;
        } else {
            screen.read_for += seen;
        }
    } else {
        loading.share = 1.0;
    }
    if !was_open {
        let which = WhichSpinner::read(&settings.get(SPINNER));
        loading.spinner = which.choose(playing.game, chance, screen.spinner);
        screen.spinner = loading.spinner.or(screen.spinner);
    }
    if !was_open || loading != screen.last {
        show_loading(&mut menus, &loading);
        screen.last = loading;
    }
}

/// The dark over everything while the loading screen comes and goes.
#[derive(Component, Debug)]
// state: presentation
struct Dark;

/// The dark over everything while the loading screen comes and goes. Whoever says at the end of a frame that something is loaded
/// does it before this, in `PostUpdate`. Then nobody sees a place that is still empty.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DarkSystems;

/// Adds what draws the dark.
pub fn draw(app: &mut App) {
    let darken = darken.in_set(DarkSystems).before(UiSystems::Prepare);
    app.add_systems(PostUpdate, darken);
}

fn darken(
    mut commands: Commands<'_, '_>,
    screen: Res<'_, LoadingScreen>,
    theme: Res<'_, ThemeOfMenus>,
    mut dark_box: Query<'_, '_, (&mut BackgroundColor, &mut Visibility), With<Dark>>,
) {
    // The menu comes in the next frame, and until then it is dark.
    let is_on_its_way = screen.coming.is_some() && !screen.curtain.is_open();
    let dark = if is_on_its_way {
        1.0
    } else {
        screen.curtain.dark()
    };
    // What draws mixes light itself, where half of it looks like three quarters.
    let solid = 1.0 - (1.0 - dark).powf(2.2);
    let Colour([red, green, blue, _]) = theme.0.ink;
    let ground = Color::from(Srgba::rgb_u8(red, green, blue)).with_alpha(solid);
    let seen = if dark > 0.0 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    if let Ok((mut colour, mut visible)) = dark_box.single_mut() {
        if dark > 0.0 && colour.0 != ground {
            colour.0 = ground;
        }
        if *visible != seen {
            *visible = seen;
        }
    } else if dark > 0.0 {
        let node = Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..Node::default()
        };
        commands.spawn((
            Dark,
            node,
            BackgroundColor(ground),
            GlobalZIndex(ON_TOP + 1),
            seen,
        ));
    }
}

#[cfg(test)]
mod tests;
