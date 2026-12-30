// SPDX-License-Identifier: GPL-3.0-only

//! Tells the display what there is to show, and draws the newest note over a menu.
//!
//! What the display looks like is in `nvengine-ui` and in the menu files of the player, and it is drawn by
//! `nvengine-ui-bevy`. While a menu is open there is no display.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::f32::consts::TAU;

use bevy::color::Color;
use bevy::ecs::change_detection::{DetectChanges, DetectChangesMut};
use bevy::ecs::entity::Entity;
use bevy::ecs::system::{Commands, Local, Res, ResMut};
use bevy::math::{Quat, Vec2, Vec3};
use bevy::text::{FontSize, TextColor, TextFont};
use bevy::ui::widget::{Text, TextShadow};
use bevy::ui::{GlobalZIndex, Node, PositionType, Val};
use nvengine_loop::RunningGame;
use nvengine_render::CameraState;
use nvengine_settings::Settings;
use nvengine_ui::screens::display::{Display, Line};
use nvengine_ui::{Colour, Device, Theme};
use nvengine_ui_bevy::{
    CROSSHAIR, Fonts, Heading, Menus, OnDisplay, Playing, ThemeOfMenus, key_name,
};

use super::front::{InFront, USE};
use super::notes::Notes;

/// A note is seen over a menu too, because it can say how a save ended.
const OVER_THE_MENUS: i32 = 1_001;
/// How far it is from the left and from the upper edge there, in the unit of the theme. Below it is the title of the menu.
const EDGE: [f32; 2] = [40.0, 12.0];

/// What else changes the display, beside what is in a resource that says so itself.
type Around = (bool, bool, u64, Device);

/// Says what is on the display now. It has only what the simulation knows.
#[expect(
    clippy::too_many_arguments,
    reason = "what is shown comes from many places"
)]
pub fn tell(
    game: Option<Res<'_, RunningGame>>,
    menus: Res<'_, Menus>,
    front: Res<'_, InFront>,
    notes: Res<'_, Notes>,
    playing: Res<'_, Playing>,
    settings: Res<'_, Settings>,
    mut on: ResMut<'_, OnDisplay>,
    mut last: Local<'_, Option<Around>>,
) {
    let (is_played, has_menu) = (game.is_some(), menus.0.is_open());
    let around = (is_played, has_menu, settings.revision(), menus.0.device());
    let is_as_before = last.replace(around) == Some(around);
    if is_as_before && !front.is_changed() && !notes.is_changed() && !playing.is_changed() {
        return;
    }
    let display = (is_played && !has_menu).then(|| Display {
        health: playing.here.health,
        action_points: playing.here.action_points,
        has_compass: true,
        has_crosshair: settings.get(CROSSHAIR),
        line: front.0.as_ref().map(|front| Line {
            key: key_name(&settings, menus.0.device(), USE).unwrap_or_default(),
            does: front.does.to_owned(),
            name: front.name.clone(),
            is_owned: front.is_owned,
        }),
        messages: notes.texts().map(str::to_owned).collect(),
    });
    on.set_if_neq(OnDisplay(display));
}

/// Tells the compass where the player looks.
pub fn look(camera: Res<'_, CameraState>, mut heading: ResMut<'_, Heading>) {
    if camera.is_changed()
        && let Some(share) = heading_of(camera.rotation)
    {
        heading.set_if_neq(Heading(share));
    }
}

/// The direction of a look as a share of the way around, from north over east. Whoever looks straight up or down looks nowhere.
fn heading_of(rotation: Quat) -> Option<f32> {
    let ahead = rotation * Vec3::NEG_Z;
    let along = Vec2::new(ahead.x, -ahead.z);
    (along.length_squared() > 1e-6).then(|| (along.x.atan2(along.y) / TAU).rem_euclid(1.0))
}

/// Draws the newest note above a menu, where there is room above everything that a menu has. The place is one line high, so the
/// notes come one after the other there.
pub fn draw(
    mut commands: Commands<'_, '_>,
    menus: Res<'_, Menus>,
    notes: Res<'_, Notes>,
    theme: Res<'_, ThemeOfMenus>,
    fonts: Res<'_, Fonts>,
    mut drawn: Local<'_, Option<(String, Theme)>>,
    mut words: Local<'_, Option<Entity>>,
) {
    let theme = theme.0;
    let newest = notes.texts().last().filter(|_| menus.0.is_open());
    let is_as_before = match (&*drawn, newest) {
        (Some((old, of)), Some(new)) => old == new && *of == theme,
        (old, new) => old.is_none() && new.is_none(),
    };
    if is_as_before {
        return;
    }
    if let Some(old) = words.take() {
        commands.entity(old).despawn();
    }
    *drawn = newest.map(|note| (note.to_owned(), theme));
    let Some(note) = newest else {
        return;
    };
    let place = Node {
        position_type: PositionType::Absolute,
        left: Val::Px(EDGE[0]),
        top: Val::Px(EDGE[1]),
        ..Node::default()
    };
    let letters = (
        Text(note.to_owned()),
        TextFont {
            font: fonts.of(theme.font).into(),
            font_size: FontSize::Px(theme.plain),
            ..TextFont::default()
        },
        TextColor(bevy_colour(theme.palette.main)),
        TextShadow {
            offset: Vec2::splat(1.5),
            color: Color::srgba(0.0, 0.0, 0.0, 0.8),
        },
    );
    let height = GlobalZIndex(OVER_THE_MENUS);
    *words = Some(commands.spawn((place, letters, height)).id());
}

const fn bevy_colour(Colour([red, green, blue, solid]): Colour) -> Color {
    Color::srgba_u8(red, green, blue, solid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_compass_goes_from_north_over_east() {
        let to = |yaw: f32, pitch: f32| {
            let look = Quat::from_rotation_y(-yaw * TAU) * Quat::from_rotation_x(pitch);
            heading_of(look).unwrap()
        };
        for (yaw, share) in [
            (0.0, 0.0),
            (0.25, 0.25),
            (0.5, 0.5),
            (0.75, 0.75),
            (1.1, 0.1),
        ] {
            for pitch in [-1.2, 0.0, 1.2] {
                let far = (to(yaw, pitch) - share + 0.5).rem_euclid(1.0) - 0.5;
                assert!(far.abs() < 1e-4, "{yaw} {pitch}: {far}");
            }
        }
        assert_eq!(heading_of(Quat::from_rotation_x(TAU / 4.0)), None);
    }
}
