// SPDX-License-Identifier: GPL-3.0-only

//! The film on the screen: over everything else, in its own shape, with black around it.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::sync::Arc;

use bevy::app::{App, Plugin, Update};
use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::camera::Camera;
use bevy::color::{Alpha, Color};
use bevy::ecs::entity::Entity;
use bevy::ecs::hierarchy::ChildOf;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::image::{Image, ImageSampler};
use bevy::math::Vec2;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::text::{Font, FontSize, Justify, TextColor, TextFont, TextLayout};
use bevy::ui::widget::{ImageNode, NodeImageMode, Text, TextShadow};
use bevy::ui::{
    AlignItems, BackgroundColor, Display, GlobalZIndex, JustifyContent, Node, PositionType, UiRect,
    percent,
};
use nvengine_loop::Stage;

use crate::films::{FilmId, Films, go_on};
use crate::source::Picture;

/// The letters. The menus have the same ones, and the notice is beside the file.
const INTER: &[u8] = include_bytes!("../../nvengine-ui-bevy/font/InterVariable.ttf");

/// A film lies over the menus, which are drawn at 1000.
const ON_TOP: i32 = 2_000;

/// How high the letters over a picture are, and those of the hint, on a screen that is 900 of these units high.
const WORDS: f32 = 30.0;
const HINT: f32 = 18.0;

/// What a film says to the player. A program for another language puts its own words here.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
// state: presentation
pub struct FilmWords {
    /// After the first press.
    pub press_again: String,
}

impl Default for FilmWords {
    fn default() -> Self {
        Self {
            press_again: "Press again to end the film".to_owned(),
        }
    }
}

/// What is on the screen.
#[derive(Resource, Debug)]
// state: presentation
struct Screen {
    font: Handle<Font>,
    on: Option<Drawn>,
}

/// A film that is drawn.
#[derive(Debug)]
struct Drawn {
    film: FilmId,
    all: Entity,
    picture: Entity,
    words: Entity,
    hint: Entity,
    /// The picture that the graphics card has. While it stays, nothing is sent there.
    shows: Option<Arc<Picture>>,
    image: Handle<Image>,
}

/// Draws the film that is on. It needs the parts of Bevy that put boxes and text on the screen, which `UiPlugins` of
/// `nvengine-ui-bevy` has.
#[derive(Debug, Clone, Copy, Default)]
pub struct DrawFilmsPlugin;

impl Plugin for DrawFilmsPlugin {
    fn build(&self, app: &mut App) {
        let fonts = app.world_mut().get_resource_mut::<Assets<Font>>();
        let font = fonts.map(|mut fonts| fonts.add(Font::from_bytes(INTER.to_vec())));
        app.insert_resource(Screen {
            font: font.unwrap_or_default(),
            on: None,
        })
        .init_resource::<FilmWords>()
        .add_systems(Update, draw.after(go_on).in_set(Stage::Present));
    }
}

/// How wide and how high a film is on a screen of another shape, in percent of the screen: as large as it can be without being
/// cut or stretched.
#[expect(clippy::cast_precision_loss, reason = "no screen has that many pixels")]
fn fits(film: [u32; 2], screen: [u32; 2]) -> [f32; 2] {
    let across = |[wide, high]: [u32; 2]| wide as f32 / high as f32;
    let share = across(film) / across(screen);
    if !share.is_finite() || share <= 0.0 {
        return [100.0; 2];
    }
    [share.min(1.0) * 100.0, (1.0 / share).min(1.0) * 100.0]
}

fn draw(
    mut commands: Commands<'_, '_>,
    films: Res<'_, Films>,
    words: Res<'_, FilmWords>,
    mut screen: ResMut<'_, Screen>,
    images: Option<ResMut<'_, Assets<Image>>>,
    cameras: Query<'_, '_, &Camera>,
    mut boxes: Query<'_, '_, (&mut Node, Option<&mut Text>)>,
) {
    let seen = films.seen();
    let is_same = |drawn: &Drawn| seen.as_ref().is_some_and(|seen| seen.id == drawn.film);
    if let Some(drawn) = screen.on.take_if(|drawn| !is_same(drawn)) {
        commands.entity(drawn.all).despawn();
    }
    let (Some(seen), Some(mut images)) = (seen, images) else {
        return;
    };
    let Screen { font, on } = &mut *screen;
    let Some(drawn) = on else {
        // What is seen of it follows in the next frame, when its boxes are there.
        *on = Some(build(&mut commands, seen.id, font, images.reserve_handle()));
        return;
    };

    if let Some(frame) = seen.frame {
        let is_shown = |shows: &Arc<Picture>| Arc::ptr_eq(shows, &frame.picture);
        if !drawn.shows.as_ref().is_some_and(is_shown) {
            // The handle is one of these images, so there is a place for it.
            let _ = images.insert(&drawn.image, image(&frame.picture));
            drawn.shows = Some(Arc::clone(&frame.picture));
        }
        let sizes = cameras.iter().filter_map(Camera::physical_target_size);
        let target = sizes.max_by_key(|size| size.y).unwrap_or_default();
        let [wide, high] = fits(frame.picture.size(), target.to_array());
        if let Ok((mut node, _)) = boxes.get_mut(drawn.picture) {
            let (wide, high) = (percent(wide), percent(high));
            if (node.width, node.height, node.display) != (wide, high, Display::Flex) {
                (node.width, node.height, node.display) = (wide, high, Display::Flex);
            }
        }
    }
    let said = seen.frame.and_then(|frame| frame.words.as_deref());
    let lines = [
        (drawn.words, said),
        (drawn.hint, seen.asks.then_some(&*words.press_again)),
    ];
    for (entity, line) in lines {
        let line = line.unwrap_or_default();
        if let Ok((_, Some(mut text))) = boxes.get_mut(entity)
            && text.0 != line
        {
            line.clone_into(&mut text.0);
        }
    }
}

/// The picture for the graphics card. The film has it already, so it is not kept here as well.
fn image(picture: &Picture) -> Image {
    let [width, height] = picture.size();
    let size = Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        picture.pixels().to_vec(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

/// The boxes of a film: black over the whole screen, the picture in its middle, and the words in its lower part.
fn build(
    commands: &mut Commands<'_, '_>,
    film: FilmId,
    font: &Handle<Font>,
    image: Handle<Image>,
) -> Drawn {
    let whole = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..Node::default()
    };
    let black = (whole, BackgroundColor(Color::BLACK), GlobalZIndex(ON_TOP));
    let all = commands.spawn(black).id();
    let picture = (
        // Nothing of it is seen before the first picture is there.
        Node {
            display: Display::None,
            ..Node::default()
        },
        ImageNode {
            image: image.clone(),
            image_mode: NodeImageMode::Stretch,
            ..ImageNode::default()
        },
        ChildOf(all),
    );
    let picture = commands.spawn(picture).id();
    let mut line = |size: f32, up: f32, colour: Color| {
        let node = Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            bottom: percent(up),
            justify_content: JustifyContent::Center,
            padding: UiRect::horizontal(percent(12)),
            ..Node::default()
        };
        let row = commands.spawn((node, ChildOf(all))).id();
        let words = (
            Text::default(),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(size),
                ..TextFont::default()
            },
            TextColor(colour),
            TextLayout::justify(Justify::Center),
            TextShadow {
                offset: Vec2::splat(2.0),
                color: Color::BLACK.with_alpha(0.85),
            },
            ChildOf(row),
        );
        commands.spawn(words).id()
    };
    Drawn {
        film,
        all,
        picture,
        words: line(WORDS, 11.0, Color::WHITE),
        hint: line(HINT, 3.5, Color::WHITE.with_alpha(0.8)),
        shows: None,
        image,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_of_another_shape_keeps_it_and_touches_two_sides() {
        let near = |fits: [f32; 2], [wide, high]: [f32; 2]| {
            assert!(
                (fits[0] - wide).abs() < 0.01 && (fits[1] - high).abs() < 0.01,
                "{fits:?}"
            );
        };
        near(fits([640, 360], [1920, 1080]), [100.0, 100.0]);
        // An old shape on a wide screen has black on its sides, and a wide one on an old screen above and below.
        near(fits([640, 480], [1920, 1080]), [75.0, 100.0]);
        near(fits([1280, 720], [1024, 768]), [100.0, 75.0]);
        near(fits([1280, 720], [2520, 1080]), [76.19, 100.0]);
        // A window that is not there yet.
        near(fits([1280, 720], [0, 0]), [100.0, 100.0]);
    }
}
