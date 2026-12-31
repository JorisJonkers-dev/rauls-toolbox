// SPDX-License-Identifier: GPL-3.0-only

//! Draws the boxes of a menu with Bevy.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::time::Duration;

use bevy::app::{App, PostUpdate, Update};
use bevy::camera::Camera;
use bevy::camera::visibility::Visibility;
use bevy::ecs::bundle::Bundle;
use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::hierarchy::ChildOf;
use bevy::ecs::query::{Changed, Or};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Commands, EntityCommands, Query, Res, ResMut};
use bevy::image::Image;
use bevy::math::Vec2;
use bevy::text::{FontSize, Justify, LineBreak, LineHeight, TextColor, TextFont, TextLayout};
use bevy::time::{Real, Time};
use bevy::ui::widget::{ImageNode, Text};
use bevy::ui::{
    BackgroundColor, BackgroundGradient, BorderColor, BoxShadow, ColorStop, ComputedNode,
    GlobalZIndex, LinearGradient, ScrollPosition, UiGlobalTransform, UiScale, UiSystems, Val, px,
};
use nvengine_assets::{GameFiles, Loads};
use nvengine_loop::Stage;
use nvengine_ui::screens::settings;
use nvengine_ui::{Owner, Places, Rect, Shown, Side, Theme, UiRenderer};

use crate::OptionPreview;
use crate::art::{self, Fitted};
use crate::beforehand;
use crate::display::{self, Heading, OnDisplay};
use crate::free::{self, Fonts};
use crate::letters::{self, Sheets};
use crate::loading;
use crate::menus::{MenuSystems, Menus, ThemeOfMenus};
use crate::pieces::{Piece, Spot, Words, pieces, whole_lines};
use crate::spinner::{self, Spinning};

/// The menus are drawn over everything else.
pub const ON_TOP: i32 = 1_000;
/// How long the boxes of a closed menu stay. The same one is often opened again.
const STAY: Duration = Duration::from_secs(10);
/// How many of them go in one frame.
const GO: usize = 500;

/// What was drawn, and what has to be drawn.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Drawing {
    /// How wide and how high the screen is, in the unit of the theme.
    pub screen: Option<[f32; 2]>,
    /// How large one of its dots is in that unit.
    pub dot: f32,
    /// The boxes that are there, each with its entity. Those of the menu that was closed last stay for a while.
    there: Vec<(Entity, Piece)>,
    /// How long nobody sees them already.
    hidden_for: Option<Duration>,
    /// The boxes that have to be there, when they are others.
    wanted: Option<Vec<Piece>>,
    /// Where the parts are, until somebody asks.
    places: Option<Places>,
    /// Whether the places are wanted also when nothing moved. Another menu can look the same.
    is_new: bool,
}

impl UiRenderer for Drawing {
    fn screen(&self) -> Option<[f32; 2]> {
        self.screen
    }

    fn draw(&mut self, shown: Option<&Shown<'_>>, theme: &Theme) {
        let screen = self.screen.unwrap_or([Theme::SCREEN; 2]);
        let mut wanted = shown.map_or_else(Vec::new, |shown| pieces(shown, theme, screen));
        whole_lines(&mut wanted, self.dot);
        self.wanted = Some(wanted);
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
    free::add(app);
    loading::draw(app);
    app.init_resource::<Drawing>()
        .init_resource::<Spinning>()
        .init_resource::<Sheets>()
        .init_resource::<OnDisplay>()
        .init_resource::<Heading>()
        .init_resource::<beforehand::Kept>()
        .add_systems(
            Update,
            (
                scale,
                beforehand::load
                    .run_if(resource_exists::<GameFiles>)
                    .run_if(resource_exists::<Loads<Image>>),
                show,
                bring_up_to_date,
                let_go,
                display::systems(),
                letters::systems(),
                art::systems(),
                spinner::systems(),
            )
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
    mut drawing: ResMut<'_, Drawing>,
) {
    let sizes = cameras.iter().filter_map(|camera| {
        Some((
            camera.logical_target_size()?,
            camera.target_scaling_factor()?,
        ))
    });
    let largest = sizes.max_by(|(one, _), (other, _)| one.y.total_cmp(&other.y));
    let Some((size, dots)) = largest else {
        return;
    };
    if size.x <= 0.0 || size.y <= 0.0 {
        return;
    }
    let new = size.y / Theme::SCREEN * f32::from(theme.0.percent) / 100.0;
    if (new - scale.0).abs() > 0.001 {
        scale.0 = new;
    }
    let screen = Some((size / scale.0).to_array());
    let dot = 1.0 / (scale.0 * dots);
    if (drawing.screen, drawing.dot) != (screen, dot) {
        drawing.screen = screen;
        drawing.dot = dot;
    }
}

fn show(
    mut menus: ResMut<'_, Menus>,
    mut drawing: ResMut<'_, Drawing>,
    theme: Res<'_, ThemeOfMenus>,
    mut preview: ResMut<'_, OptionPreview>,
) {
    menus.0.show(&mut *drawing, &theme.0);
    // Another menu above the settings, or the keyboard on the screen, says nothing about their place for the preview.
    let is_page = menus.0.top() == Some((&Owner::Engine, &settings::id()));
    let shown = menus
        .0
        .shown()
        .filter(|_| is_page && !menus.0.takes_letters());
    let (Some(shown), Some(screen)) = (shown, drawing.screen) else {
        return;
    };
    let place = shown.arrangement.map(|all| all.size_of_the_preview(screen));
    if let Some(place) = place.filter(|place| *place != preview.place) {
        preview.place = place;
    }
}

/// Makes the entities what they have to be. As long as the boxes are in each other as before, only
/// those that are other than before are touched. So a menu that opens again needs no letters measured and nothing laid out.
fn bring_up_to_date(
    mut commands: Commands<'_, '_>,
    mut drawing: ResMut<'_, Drawing>,
    fonts: Res<'_, Fonts>,
    mut spinning: ResMut<'_, Spinning>,
) {
    let Some(wanted) = drawing.wanted.take() else {
        return;
    };
    let hides = wanted.is_empty();
    spinning.hide(hides);
    if hides != drawing.hidden_for.is_some()
        && let Some((first, _)) = drawing.there.first()
    {
        let seen = if hides {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        commands.entity(*first).insert(seen);
    }
    if hides {
        drawing.hidden_for.get_or_insert_default();
        return;
    }
    drawing.hidden_for = None;
    bring(&mut commands, &mut drawing.there, wanted, &fonts, ON_TOP);
}

/// Makes these entities the boxes that are wanted. The first box holds all others, and stands at this height above the world.
pub fn bring(
    commands: &mut Commands<'_, '_>,
    there: &mut Vec<(Entity, Piece)>,
    wanted: Vec<Piece>,
    fonts: &Fonts,
    height: i32,
) {
    let shape = |piece: &Piece| {
        let has = [
            piece.words.is_some(),
            piece.written.is_some(),
            piece.shows.is_some(),
            piece.spins.is_some(),
            piece.turns.is_some(),
        ];
        (piece.within, has)
    };
    let before = there.iter().map(|(_, piece)| shape(piece));
    if before.eq(wanted.iter().map(shape)) {
        for ((entity, old), new) in there.iter_mut().zip(wanted) {
            if *old != new {
                dress(&mut commands.entity(*entity), &new, Some(&*old), fonts);
                *old = new;
            }
        }
        return;
    }
    if let Some((first, _)) = there.first() {
        commands.entity(*first).despawn();
    }
    there.clear();
    there.reserve(wanted.len());
    for piece in wanted {
        let mut entity = commands.spawn_empty();
        match piece.within {
            Some(outer) => entity.insert(ChildOf(there[outer].0)),
            None => entity.insert(GlobalZIndex(height)),
        };
        dress(&mut entity, &piece, None, fonts);
        there.push((entity.id(), piece));
    }
}

/// Lets the boxes of a menu go that is closed for a while. They cost time in every frame, and then the player plays. When the game
/// has other files they go at once, because their pictures are out of the ones before.
fn let_go(
    mut commands: Commands<'_, '_>,
    mut drawing: ResMut<'_, Drawing>,
    time: Option<Res<'_, Time<Real>>>,
    files: Option<Res<'_, GameFiles>>,
) {
    let drawing = &mut *drawing;
    let Some(hidden_for) = &mut drawing.hidden_for else {
        return;
    };
    *hidden_for += time.map_or(STAY, |time| time.delta());
    let has_other_files = files.is_some_and(|files| files.is_changed());
    if has_other_files || *hidden_for >= STAY {
        let most = if has_other_files { usize::MAX } else { GO };
        // Those that are in another one come after it, so they go before it.
        let left = drawing.there.len().saturating_sub(most);
        for (entity, _) in drawing.there.drain(left..).rev() {
            commands.entity(entity).despawn();
        }
    }
}

/// Makes an entity this box, whatever it was before.
fn dress(entity: &mut EntityCommands<'_>, piece: &Piece, before: Option<&Piece>, fonts: &Fonts) {
    entity.insert((
        piece.node.clone(),
        BackgroundColor(piece.ground),
        BorderColor::from(piece.border),
        ScrollPosition(Vec2::new(0.0, piece.down)),
    ));
    if let Some(words) = &piece.words {
        entity.insert(text(words, fonts));
    }
    if let Some(written) = &piece.written {
        entity.insert(written.clone());
    }
    if let Some((fade, across)) = &piece.fade {
        let stop = |(at, colour): &(f32, _)| ColorStop::percent(*colour, 100.0 * at);
        let stops = fade.iter().map(stop).collect();
        let fade = if *across {
            LinearGradient::to_right(stops)
        } else {
            LinearGradient::to_bottom(stops)
        };
        entity.insert(BackgroundGradient::from(fade));
    } else if before.is_some_and(|before| before.fade.is_some()) {
        entity.remove::<BackgroundGradient>();
    }
    if let Some((colour, soft)) = piece.soft {
        entity.insert(BoxShadow::new(
            colour,
            Val::ZERO,
            Val::ZERO,
            Val::ZERO,
            px(soft),
        ));
    } else if before.is_some_and(|before| before.soft.is_some()) {
        entity.remove::<BoxShadow>();
    }
    // Its box has the size that it has without the picture, so that is put into it again.
    if let Some(shows) = &piece.shows {
        entity.insert(shows.clone()).remove::<(Fitted, ImageNode)>();
    }
    if let Some(spins) = piece.spins {
        entity.insert(spins);
    }
    if let Some(turns) = piece.turns {
        entity.insert(turns);
    }
    match &piece.spot {
        Some(spot) => entity.insert(Where(spot.clone())),
        None => entity.remove::<Where>(),
    };
}

/// A text in letters of a file.
pub fn text(words: &Words, fonts: &Fonts) -> impl Bundle + use<> {
    (
        Text(words.text.clone()),
        TextFont {
            font: fonts.source(words.font),
            font_size: FontSize::Px(words.size),
            weight: words.weight,
            ..TextFont::default()
        },
        LineHeight::RelativeToFont(words.line),
        TextColor(words.colour),
        TextLayout {
            justify: match words.set {
                Side::Start => Justify::Left,
                Side::Middle => Justify::Center,
                Side::End => Justify::Right,
            },
            linebreak: if words.breaks {
                LineBreak::WordBoundary
            } else {
                LineBreak::NoWrap
            },
        },
    )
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
            Spot::Before(id) => {
                places.before.insert(id.clone(), rect);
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
