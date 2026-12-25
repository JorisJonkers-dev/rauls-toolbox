// SPDX-License-Identifier: GPL-3.0-only

//! Draws the boxes of a menu with Bevy.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, PostUpdate, Update};
use bevy::asset::{Assets, Handle};
use bevy::camera::Camera;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::hierarchy::ChildOf;
use bevy::ecs::query::{Changed, Or};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, EntityCommands, Query, Res, ResMut};
use bevy::math::Vec2;
use bevy::text::{Font, FontSize, TextColor, TextFont};
use bevy::ui::widget::Text;
use bevy::ui::{
    BackgroundColor, BorderColor, ComputedNode, GlobalZIndex, ScrollPosition, UiGlobalTransform,
    UiScale, UiSystems,
};
use nvengine_loop::Stage;
use nvengine_ui::{Places, Rect, Shown, Theme, UiRenderer};

use crate::menus::{MenuSystems, Menus, ThemeOfMenus};
use crate::pieces::{Piece, Spot, pieces};

/// The letters of every menu. The notice is beside the file.
const INTER: &[u8] = include_bytes!("../font/InterVariable.ttf");
/// The menus are drawn over everything else.
const ON_TOP: i32 = 1_000;

/// What was drawn, and what has to be drawn.
#[derive(Resource, Debug, Default)]
// state: presentation
struct Drawing {
    font: Handle<Font>,
    /// The boxes that are there, each with its entity.
    there: Vec<(Entity, Piece)>,
    /// The boxes that have to be there, when they are others.
    wanted: Option<Vec<Piece>>,
    /// Where the parts are, until somebody asks.
    places: Option<Places>,
    /// Whether the places are wanted also when nothing moved. Another menu can look the same.
    is_new: bool,
}

impl UiRenderer for Drawing {
    fn draw(&mut self, shown: Option<&Shown<'_>>, theme: &Theme) {
        let wanted = shown.map(|shown| pieces(shown, theme));
        self.wanted = Some(wanted.unwrap_or_default());
        self.places = None;
        self.is_new = true;
    }

    fn places(&mut self) -> Option<Places> {
        self.places.take()
    }
}

/// What a box is of the menu.
#[derive(Component, Debug)]
// state: presentation
struct Where(Spot);

/// Adds the systems that draw. They need `UiPlugin` and `TextPlugin` of Bevy.
pub fn add(app: &mut App) {
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    let font = fonts.add(Font::from_bytes(INTER.to_vec()));
    app.insert_resource(Drawing {
        font,
        ..Drawing::default()
    })
    .add_systems(
        Update,
        (scale, show, bring_up_to_date)
            .chain()
            .in_set(Stage::Present)
            .in_set(MenuSystems::Draw),
    )
    .add_systems(PostUpdate, find_places.after(UiSystems::Layout));
}

/// Makes the menus grow with the screen, and with what the player chose.
fn scale(
    cameras: Query<'_, '_, &Camera>,
    theme: Res<'_, ThemeOfMenus>,
    mut scale: ResMut<'_, UiScale>,
) {
    let heights = cameras
        .iter()
        .filter_map(Camera::logical_target_size)
        .map(|size| size.y);
    let height = heights.fold(0.0, f32::max);
    if height > 0.0 {
        let new = height / Theme::SCREEN * f32::from(theme.0.percent) / 100.0;
        if (new - scale.0).abs() > 0.001 {
            scale.0 = new;
        }
    }
}

fn show(
    mut menus: ResMut<'_, Menus>,
    mut drawing: ResMut<'_, Drawing>,
    theme: Res<'_, ThemeOfMenus>,
) {
    menus.0.show(&mut *drawing, &theme.0);
}

/// Makes the entities what they have to be. As long as the boxes are in each other as before, only
/// those that are other than before are touched.
fn bring_up_to_date(mut commands: Commands<'_, '_>, mut drawing: ResMut<'_, Drawing>) {
    let Some(wanted) = drawing.wanted.take() else {
        return;
    };
    let shape = |piece: &Piece| (piece.within, piece.words.is_some());
    let there = drawing.there.iter().map(|(_, piece)| shape(piece));
    if there.eq(wanted.iter().map(shape)) {
        let font = drawing.font.clone();
        for ((entity, old), new) in drawing.there.iter_mut().zip(wanted) {
            if *old != new {
                dress(&mut commands.entity(*entity), &new, &font);
                *old = new;
            }
        }
        return;
    }
    if let Some((first, _)) = drawing.there.first() {
        commands.entity(*first).despawn();
    }
    let mut there: Vec<(Entity, Piece)> = Vec::with_capacity(wanted.len());
    for piece in wanted {
        let mut entity = commands.spawn_empty();
        match piece.within {
            Some(outer) => entity.insert(ChildOf(there[outer].0)),
            None => entity.insert(GlobalZIndex(ON_TOP)),
        };
        dress(&mut entity, &piece, &drawing.font);
        there.push((entity.id(), piece));
    }
    drawing.there = there;
}

fn dress(entity: &mut EntityCommands<'_>, piece: &Piece, font: &Handle<Font>) {
    entity.insert((
        piece.node.clone(),
        BackgroundColor(piece.ground),
        BorderColor::from(piece.border),
        ScrollPosition(Vec2::new(0.0, piece.down)),
    ));
    if let Some(words) = &piece.words {
        entity.insert((
            Text(words.text.clone()),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(words.size),
                weight: words.weight,
                ..TextFont::default()
            },
            TextColor(words.colour),
        ));
    }
    match &piece.spot {
        Some(spot) => entity.insert(Where(spot.clone())),
        None => entity.remove::<Where>(),
    };
}

/// A box that is somewhere else or of another size.
type Moved = Or<(Changed<UiGlobalTransform>, Changed<ComputedNode>)>;

/// Looks where the parts are, after Bevy has put them there and whenever one of them moved or something was drawn.
fn find_places(
    mut drawing: ResMut<'_, Drawing>,
    moved: Query<'_, '_, (), Moved>,
    parts: Query<'_, '_, (&Where, &ComputedNode, &UiGlobalTransform)>,
) {
    if moved.is_empty() && !drawing.is_new {
        return;
    }
    drawing.is_new = false;
    let mut places = Places::new();
    for (Where(spot), node, transform) in &parts {
        let rect = place(node, transform);
        match spot {
            Spot::Line(id) => {
                places.lines.insert(id.clone(), rect);
            }
            Spot::Part(id) => {
                places.parts.insert(id.clone(), rect);
                places.scroll.insert(
                    id.clone(),
                    node.scroll_position.y * node.inverse_scale_factor,
                );
            }
        }
    }
    drawing.places = Some(places);
}

/// Where a box is on the screen, in the unit of the theme.
fn place(node: &ComputedNode, transform: &UiGlobalTransform) -> Rect {
    let unit = node.inverse_scale_factor;
    let size = node.size * unit;
    let start = transform.translation * unit - size / 2.0;
    Rect {
        left: start.x,
        top: start.y,
        width: size.x,
        height: size.y,
    }
}

#[cfg(test)]
mod tests;
