// SPDX-License-Identifier: GPL-3.0-only

//! Draws the line and the notes with Bevy.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::color::Color;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::hierarchy::ChildOf;
use bevy::ecs::system::{Commands, Local, Res};
use bevy::math::Vec2;
use bevy::text::{FontSize, TextColor, TextFont};
use bevy::ui::widget::{Text, TextShadow};
use bevy::ui::{
    AlignItems, BackgroundColor, FlexDirection, GlobalZIndex, JustifyContent, Node, PositionType,
    Val,
};
use nvengine_loop::RunningGame;
use nvengine_ui::{Colour, Theme};
use nvengine_ui_bevy::{Fonts, Menus, ThemeOfMenus};

use super::front::InFront;
use super::notes::Notes;

/// The notes are seen over a menu too, because one can say how a save ended.
const OVER_THE_MENUS: i32 = 1_001;
/// How large the point in the middle is, in the unit of the theme.
const POINT: f32 = 4.0;
/// How far the notes are from the edges of the screen, and the line from its lower end.
const EDGE: f32 = 40.0;
/// How far they are from the upper edge while a menu is open. Below that is its title.
const ABOVE_A_TITLE: f32 = 12.0;
const FROM_BELOW: f32 = 150.0;

/// A box of what stands beside the world.
#[derive(Component, Debug)]
// state: presentation
pub struct Beside;

/// What was drawn last.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Drawn {
    has_point: bool,
    has_menu: bool,
    line: Option<(String, bool)>,
    notes: Vec<String>,
    theme: Option<Theme>,
}

/// Draws all of it anew when something is other than before. It is a handful of boxes.
#[expect(
    clippy::too_many_arguments,
    reason = "what is drawn comes from many places"
)]
pub fn draw(
    mut commands: Commands<'_, '_>,
    game: Option<Res<'_, RunningGame>>,
    menus: Res<'_, Menus>,
    front: Res<'_, InFront>,
    notes: Res<'_, Notes>,
    theme: Res<'_, ThemeOfMenus>,
    fonts: Res<'_, Fonts>,
    mut drawn: Local<'_, Drawn>,
    mut boxes: Local<'_, Vec<Entity>>,
) {
    let front = front.0.as_ref();
    let has_menu = menus.0.is_open();
    let now = Drawn {
        has_point: game.is_some() && !has_menu,
        has_menu,
        line: front.map(|front| (front.line.clone(), front.is_owned)),
        notes: notes.texts().map(str::to_owned).collect(),
        theme: Some(theme.0),
    };
    if *drawn == now {
        return;
    }
    for old in boxes.drain(..) {
        commands.entity(old).despawn();
    }
    let theme = theme.0;
    let letters = |text: &str, colour: Colour| {
        (
            Text(text.to_owned()),
            TextFont {
                font: fonts.of(theme.font).into(),
                font_size: FontSize::Px(theme.plain),
                ..TextFont::default()
            },
            TextColor(bevy_colour(colour)),
            TextShadow {
                offset: Vec2::splat(1.5),
                color: Color::srgba(0.0, 0.0, 0.0, 0.8),
            },
        )
    };
    let main = theme.palette.main;
    if now.has_point {
        let middle = Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..whole()
        };
        let middle = commands.spawn((Beside, middle)).id();
        let point = Node {
            width: Val::Px(POINT),
            height: Val::Px(POINT),
            ..Node::default()
        };
        let colour = BackgroundColor(bevy_colour(main.at(200)));
        commands.spawn((Beside, point, colour, ChildOf(middle)));
        boxes.push(middle);
    }
    if let Some((line, is_owned)) = &now.line {
        let below = Node {
            align_items: AlignItems::End,
            justify_content: JustifyContent::Center,
            bottom: Val::Px(FROM_BELOW),
            ..whole()
        };
        let below = commands.spawn((Beside, below)).id();
        let colour = if *is_owned { theme.warning } else { main };
        commands.spawn((Beside, letters(line, colour), ChildOf(below)));
        boxes.push(below);
    }
    if !now.notes.is_empty() {
        let below_each_other = Node {
            position_type: PositionType::Absolute,
            left: Val::Px(EDGE),
            top: Val::Px(EDGE),
            max_width: Val::Percent(45.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(theme.gap),
            ..Node::default()
        };
        let list = if now.has_menu {
            // In one line there is room for them above everything that a menu has.
            Node {
                top: Val::Px(ABOVE_A_TITLE),
                max_width: Val::Percent(90.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(2.0 * theme.gap),
                ..below_each_other
            }
        } else {
            below_each_other
        };
        let list = (Beside, list, GlobalZIndex(OVER_THE_MENUS));
        let list = commands.spawn(list).id();
        for note in &now.notes {
            commands.spawn((Beside, letters(note, main), ChildOf(list)));
        }
        boxes.push(list);
    }
    *drawn = now;
}

/// A box over the whole screen.
fn whole() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        ..Node::default()
    }
}

const fn bevy_colour(Colour([red, green, blue, solid]): Colour) -> Color {
    Color::srgba_u8(red, green, blue, solid)
}
