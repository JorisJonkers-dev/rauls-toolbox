// SPDX-License-Identifier: GPL-3.0-only

//! The display while playing: health, the compass, what can be used, and whatever else the screen of `nvengine-ui` has.
//!
//! It is no menu that is open, because then the player would not play on. So it has its own boxes here, below those of the
//! menus. They are worked out when something on them is another one than before, and not in every frame. While the player
//! turns, only the compass moves, and nothing is laid out for that.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::camera::visibility::Visibility;
use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::Changed;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::{Commands, Local, Query, Res, ScheduleSystem};
use bevy::ui::{UiTransform, Val2};
use nvengine_settings::Settings;
use nvengine_ui::screens::display::{self, Display};
use nvengine_ui::{Asked, Faces, Limits, Owner, Shown, StandIns, Theme, UiTree};

use crate::draw::{Drawing, ON_TOP, bring};
use crate::free::Fonts;
use crate::menus::{Menus, ThemeOfMenus};
use crate::pieces::{Piece, lighter, pieces, shaded, whole_lines};
use crate::settings::{SHADE, SOLID};

/// What the display shows. Nothing: it is not seen, as while a menu is open.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
// state: presentation
pub struct OnDisplay(pub Option<Display>);

/// In which direction the player looks, as a share of the way around: 0 is north and a quarter is east.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
// state: presentation
pub struct Heading(pub f32);

/// A band that goes past as the player turns. It has everything twice, so there is always enough of it.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
// state: presentation
pub struct Turning {
    /// How long it is once around.
    pub whole: f32,
    /// How far from the left end of its window the direction is in which he looks.
    pub ahead: f32,
}

impl Turning {
    /// How far the band is to the right of its window, which is never more than nothing.
    fn place(self, heading: f32) -> f32 {
        let place = self.ahead - heading.rem_euclid(1.0) * self.whole;
        if place > 0.0 {
            place - self.whole
        } else {
            place
        }
    }
}

/// From what the boxes were worked out.
#[derive(Debug, Clone, PartialEq)]
struct Made {
    display: Display,
    /// The menu files, by where they are in memory: other ones are other menus.
    files: Option<usize>,
    /// How often the player chose something.
    revision: u64,
    /// How solid it is, from 0 to 1.
    solid: f32,
    /// Whether a soft dark shade lies behind everything.
    has_shade: bool,
    theme: Theme,
    screen: [f32; 2],
    dot: f32,
}

/// The boxes that are there, and from what they were made.
#[derive(Debug, Default)]
pub struct Boxes {
    there: Vec<(Entity, Piece)>,
    made: Option<Made>,
    is_hidden: bool,
}

pub fn systems() -> ScheduleConfigs<ScheduleSystem> {
    (work_out, turn).chain()
}

/// Makes the boxes what they have to be, when something is other than before.
#[expect(
    clippy::too_many_arguments,
    reason = "what is drawn comes from many places"
)]
fn work_out(
    mut commands: Commands<'_, '_>,
    on: Res<'_, OnDisplay>,
    menus: Res<'_, Menus>,
    settings: Res<'_, Settings>,
    theme: Res<'_, ThemeOfMenus>,
    drawing: Res<'_, Drawing>,
    fonts: Res<'_, Fonts>,
    mut boxes: Local<'_, Boxes>,
) {
    let boxes = &mut *boxes;
    let revision = settings.revision();
    // The settings are asked for only when the player chose something.
    let (solid, has_shade) = match &boxes.made {
        Some(made) if made.revision == revision => (made.solid, made.has_shade),
        _ => {
            let percent = u8::try_from(settings.get(SOLID)).unwrap_or(100);
            (f32::from(percent) / 100.0, settings.get(SHADE))
        }
    };
    let is_hidden = on.0.is_none() || solid <= 0.0;
    if std::mem::replace(&mut boxes.is_hidden, is_hidden) != is_hidden
        && let Some((first, _)) = boxes.there.first()
    {
        commands.entity(*first).insert(if is_hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    let (Some(display), Some(screen)) = (&on.0, drawing.screen) else {
        return;
    };
    let files = menus.1.as_ref();
    let files = files.map(|files| Arc::as_ptr(files).cast::<()>() as usize);
    let is_as_before = boxes.made.as_ref().is_some_and(|made| {
        (made.files, made.revision) == (files, revision)
            && (made.screen, made.dot) == (screen, drawing.dot)
            && made.theme == theme.0
            && (!on.is_changed() || made.display == *display)
    });
    if is_as_before {
        return;
    }
    let made = Made {
        display: display.clone(),
        files,
        revision,
        solid,
        has_shade,
        theme: theme.0,
        screen,
        dot: drawing.dot,
    };
    let wanted = boxes_of(&made, &menus);
    bring(
        &mut commands,
        &mut boxes.there,
        wanted,
        &fonts,
        BELOW_THE_MENUS,
    );
    boxes.made = Some(made);
}

/// The display lies below every menu.
const BELOW_THE_MENUS: i32 = ON_TOP - 100;

/// The boxes for this.
fn boxes_of(made: &Made, menus: &Menus) -> Vec<Piece> {
    let texts = menus.0.texts();
    let model = display::menu(texts, &made.display);
    let tree = match UiTree::check(&model, &Limits::OF_THE_ENGINE) {
        Ok(tree) => tree,
        Err(why) => {
            tracing::error!(%why, "the display is not shown");
            return Vec::new();
        }
    };
    let (scroll, keys) = (BTreeMap::new(), nvengine_ui::Keys::new());
    let asked = Asked {
        owner: &Owner::Engine,
        menu: &model.id,
        tree: &tree,
        theme: &made.theme,
        screen: made.screen,
        focus: None,
        writing: None,
        scroll: &scroll,
        texts,
        keys: &keys,
    };
    let arrangement = match &menus.1 {
        Some(files) => files.arrange(&asked),
        None => StandIns::default().arrange(&asked),
    };
    let Some(mut arrangement) = arrangement else {
        return Vec::new();
    };
    // Nobody asks where its parts are, because nobody can use them.
    arrangement.placed.retain(|_, placed| !placed.hollow);
    arrangement.about = None;
    let shown = Shown {
        tree: &tree,
        arrangement: Some(&arrangement),
        below: &[],
        of_mod: None,
        focus: None,
        writing: None,
        scroll: &scroll,
        texts,
        keys: &keys,
    };
    let mut wanted = pieces(&shown, &made.theme, made.screen);
    whole_lines(&mut wanted, made.dot);
    lighter(&mut wanted, made.solid);
    if made.has_shade {
        shaded(&mut wanted);
    }
    wanted
}

/// Moves the compass: when the player turns, and also when a band that stays is dressed again with another [`Turning`],
/// which happens when the size of everything changes. A band that is only added begins here too.
fn turn(
    heading: Res<'_, Heading>,
    mut bands: Query<'_, '_, (&Turning, &mut UiTransform)>,
    dressed: Query<'_, '_, (), Changed<Turning>>,
) {
    if !heading.is_changed() && dressed.is_empty() {
        return;
    }
    for (band, mut transform) in &mut bands {
        let place = Val2::px(band.place(heading.0), 0.0);
        if transform.translation != place {
            transform.translation = place;
        }
    }
}
