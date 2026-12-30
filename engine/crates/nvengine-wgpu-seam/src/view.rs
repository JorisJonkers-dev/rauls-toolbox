// SPDX-License-Identifier: GPL-3.0-only

//! What every surface of a place shares.

use std::time::Duration;

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::ecs::world::{FromWorld, World};
use bevy::math::{Rect, Vec2, Vec3};
use bevy::render::storage::ShaderBuffer;
use nvengine_render::SceneFrame;
use nvengine_render::place::{DomeState, FogState, WindState};

use crate::Beams;

/// How a surface adds the light of the sun and of lamps to that around. The numbers are those of `light.wesl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Sunlight {
    /// As the material of Bevy does. So it is in the light of the engine itself, which is that of a world without a weather.
    #[default]
    OfBevy = 0,
    /// Those of a weather and of a room of the game: by the angle alone, and in the numbers that a file and a screen have. That is
    /// claim C36 of `specs/weather/weather-climate-and-day.md` and claim C33 of `specs/light/rooms-and-lamps.md`, each a
    /// `[hypothesis]`.
    ByNumbers = 1,
    /// The same, but a side that a light only grazes is as light as in the real world: the angle takes from the light and not from
    /// its number.
    AsLight = 2,
}

/// How much of the light of each colour an eye sees, as in `place.wesl`.
const TO_AN_EYE: Vec3 = Vec3::new(0.2126, 0.7152, 0.0722);

/// What every surface of a place shares in one frame.
///
/// The backend writes it before [`PartSystems`](crate::PartSystems). Who draws a part without the backend writes it in its
/// place.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each of them is a switch of its own"
)]
// state: presentation
pub struct ViewValues {
    /// By which everything moves that moves by itself.
    pub time: Duration,
    /// The light from all sides, by colour, in candela per square metre, with that of a lightning.
    pub around: Vec3,
    /// What the clouds spread over the sky of the light of the sun: what a level white surface gives back of it under the open sky, by
    /// colour, in the same unit.
    pub above: Vec3,
    /// How a surface adds the light of the sun and of lamps to that.
    pub sunlight: Sunlight,
    /// The place is a room, with a light of its own and nothing above it.
    pub is_a_room: bool,
    /// The fog.
    pub fog: Option<FogState>,
    /// The mean colour of the sky, without its clouds and without the fog. What is wet mirrors nothing brighter.
    pub sky: Option<Vec3>,
    /// The wind.
    pub wind: Option<WindState>,
    /// The square of the cells that are near: east and south, as x and z of a place.
    pub near: Option<Rect>,
    /// How wet the ground is under the open sky, from 0 to 1. The game has nothing like it, so whoever draws the rain says it.
    pub wet: f32,
    /// What shines adds its light to what is behind it, and not its number. The game has nothing like it.
    pub adds_light: bool,
    /// What lamps light says how much of its hue it has from them, for the pass that knows what that is for. Without that pass a picture
    /// would be a little see-through. It needs `adds_light`.
    pub lamps_have_a_mark: bool,
    /// Smoke and mist get thinner where they touch something. The game has nothing like it.
    pub soft: bool,
}

impl ViewValues {
    /// The values of this frame. The plain sky has no light here, because its light is a choice of the backend.
    #[must_use]
    pub fn of(frame: &SceneFrame) -> Self {
        let place = &frame.place;
        let sky = frame.sky.as_ref().map(|sky| sky.light);
        let light = place.light.or(sky);
        let flash = place.clouds.as_ref().map(|clouds| clouds.flash);
        Self {
            time: place.time,
            around: light.map_or(Vec3::ZERO, |light| light.around) + flash.unwrap_or_default(),
            above: Vec3::ZERO,
            sunlight: if place.light.is_some()
                || frame.sky.as_ref().is_some_and(|sky| sky.is_of_weather)
            {
                Sunlight::ByNumbers
            } else {
                Sunlight::OfBevy
            },
            is_a_room: place.light.is_some() && place.dome.is_none(),
            fog: place.fog,
            sky: mean_of_sky(frame),
            wind: place.wind,
            near: place.near,
            wet: 0.0,
            adds_light: false,
            lamps_have_a_mark: false,
            soft: false,
        }
    }

    /// What moves things by itself: the time, and where the wind blows to.
    fn moves(&self) -> [f32; 4] {
        let wind = self.wind;
        let wind = wind.map_or(Vec2::ZERO, |wind| wind.direction * wind.strength);
        [self.time.as_secs_f32(), wind.x, wind.y, 0.0]
    }

    /// The numbers of `ViewValues` in `place.wesl`, in the same order. `before` is what [moved](Self::moves) things in the picture
    /// before.
    fn numbers(&self, beams: Beams, before: [f32; 4]) -> [[f32; 4]; 9] {
        let [time, east, south, _] = self.moves();
        let Self {
            around,
            above,
            sunlight,
            fog,
            sky,
            near,
            wet,
            adds_light,
            lamps_have_a_mark,
            soft,
            ..
        } = *self;
        let [was, blew_east, blew_south, _] = before;
        let (colour, power, range) = fog.map_or((Vec3::ZERO, 1.0, [0.0; 4]), |fog| {
            // A place that goes on has nothing past which it ends.
            let end = fog.end.unwrap_or(f32::MAX);
            (fog.colour, fog.power, [fog.near, fog.far, end, 1.0])
        });
        let near = near.unwrap_or_default();
        let mirrored = sky.map_or(1.0, |sky| {
            (sky.dot(TO_AN_EYE) / colour.dot(TO_AN_EYE).max(1.0e-6)).min(1.0)
        });
        let [appears, whole] = beams.begin();
        [
            around.extend(time).into(),
            colour.extend(power).into(),
            range,
            [
                east,
                south,
                f32::from(sunlight as u8),
                f32::from(u8::from(adds_light) + u8::from(adds_light && lamps_have_a_mark)),
            ],
            [near.min.x, near.min.y, near.max.x, near.max.y],
            [was, blew_east, blew_south, f32::from(u8::from(soft))],
            above.extend(0.0).into(),
            [wet, mirrored, 0.0, 0.0],
            [appears, whole, 0.0, 0.0],
        ]
    }
}

/// The mean colour of the upper half of the sky. As the formula of the air has it, the colour of the horizon goes with 4.5 as the
/// power of what is missing to straight up, so 2 parts of 11 are of that colour.
fn mean_of_sky(frame: &SceneFrame) -> Option<Vec3> {
    let air = frame.sky.as_ref().map(|sky| &sky.air);
    let air = air.map(|air| [air.overhead, air.horizon]);
    let [above, horizon] = air.or_else(|| frame.place.dome.as_ref().map(DomeState::plain))?;
    Some(above.lerp(horizon, 2.0 / 11.0))
}

/// [`ViewValues`] on the graphics card.
///
/// Every material of a place has this one buffer among its bindings, so nothing of a material changes from one frame to the
/// next.
#[derive(Resource, Debug, Clone)]
// state: presentation
pub struct ViewBuffer(pub Handle<ShaderBuffer>);

impl FromWorld for ViewBuffer {
    fn from_world(world: &mut World) -> Self {
        let values = ViewValues::default();
        let values = buffer(values.numbers(Beams::default(), values.moves()));
        Self(world.resource_mut::<Assets<ShaderBuffer>>().add(values))
    }
}

fn buffer(numbers: [[f32; 4]; 9]) -> ShaderBuffer {
    ShaderBuffer::new(numbers.to_vec(), RenderAssetUsages::default())
}

/// What went to the graphics card for the last picture.
#[derive(Default)]
pub struct Sent {
    numbers: [[f32; 4]; 9],
    /// What moved things in it.
    moves: Option<[f32; 4]>,
}

/// Sends the values to the graphics card when they are others than for the last picture. When the time stands still, that is so
/// once more after its last step, because nothing moves then. The buffer stays the same one, because it has the same size.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn send(
    values: Res<'_, ViewValues>,
    beams: Res<'_, Beams>,
    to: Res<'_, ViewBuffer>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
    mut sent: Local<'_, Sent>,
) {
    let moves = values.moves();
    // Before the first picture nothing moved.
    let numbers = values.numbers(*beams, sent.moves.replace(moves).unwrap_or(moves));
    if numbers == sent.numbers {
        return;
    }
    sent.numbers = numbers;
    buffers
        .insert(&to.0, buffer(numbers))
        .expect("the buffer is there for as long as the seam");
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use bevy::app::{App, Update};
    use bevy::render::storage::ShaderBufferData;
    use nvengine_render::place::{CloudsState, PlaceFrame};
    use nvengine_render::{LightState, SkyState};
    use nvengine_testkit::made_up_sky;

    use super::*;

    const FOG: FogState = FogState {
        colour: Vec3::new(0.25, 0.5, 0.75),
        near: 2.0,
        far: 40.0,
        power: 3.0,
        end: Some(50.0),
    };

    fn frame() -> SceneFrame {
        SceneFrame {
            place: PlaceFrame {
                time: Duration::from_millis(1500),
                light: Some(LightState {
                    from: Vec3::Y,
                    direct: Vec3::ONE,
                    around: Vec3::splat(20.0),
                }),
                fog: Some(FOG),
                wind: Some(WindState {
                    direction: Vec2::Y,
                    strength: 0.5,
                }),
                clouds: Some(CloudsState {
                    flash: Vec3::X,
                    ..CloudsState::default()
                }),
                near: Some(Rect::new(-1.0, -2.0, 3.0, 4.0)),
                ..PlaceFrame::default()
            },
            ..SceneFrame::default()
        }
    }

    #[test]
    fn every_value_of_a_frame_has_its_number() {
        let mut values = ViewValues::of(&frame());
        assert_eq!(
            (values.around, values.wet),
            (Vec3::new(21.0, 20.0, 20.0), 0.0)
        );
        values.wet = 0.75;
        let numbers = [
            [21.0, 20.0, 20.0, 1.5],
            [0.25, 0.5, 0.75, 3.0],
            [2.0, 40.0, 50.0, 1.0],
            [0.0, 0.5, 1.0, 0.0],
            [-1.0, -2.0, 3.0, 4.0],
            [1.25, 0.25, 0.0, 0.0],
            [7.0, 8.0, 9.0, 0.0],
            [0.75, 1.0, 0.0, 0.0],
            [0.0; 4],
        ];
        assert_eq!(values.above, Vec3::ZERO, "who draws says what comes of it");
        values.above = Vec3::new(7.0, 8.0, 9.0);
        let before = [1.25, 0.25, 0.0, 0.0];
        assert_eq!(values.numbers(Beams::OfTheFiles, before), numbers);
        let weaker = values.numbers(Beams::Weaker(0.4), before);
        assert_eq!(weaker[8], [0.3, 2.0, 0.0, 0.0]);
        assert_eq!(weaker[..8], numbers[..8]);
    }

    /// The surfaces take from the alpha of the picture only for a pass that asked for it, and only one that lets a fire add light does.
    #[test]
    fn lamps_have_a_mark_only_beside_a_fire_that_adds_light() {
        let mut values = ViewValues::default();
        let mut rule = |adds_light: bool, lamps_have_a_mark: bool| {
            (values.adds_light, values.lamps_have_a_mark) = (adds_light, lamps_have_a_mark);
            values.numbers(Beams::default(), [0.0; 4])[3][3]
        };
        assert_eq!([rule(false, false), rule(false, true)], [0.0; 2]);
        assert_eq!([rule(true, false), rule(true, true)], [1.0, 2.0]);
    }

    #[test]
    fn what_is_wet_mirrors_no_fog_that_is_brighter_than_the_sky() {
        let mut frame = frame();
        let mut mirrored = |fog: f32, horizon: f32, overhead: f32| {
            let mut sky = made_up_sky();
            sky.air.horizon = Vec3::splat(horizon);
            sky.air.overhead = Vec3::splat(overhead);
            frame.sky = Some(Arc::new(sky));
            frame.place.fog = Some(FogState {
                colour: Vec3::splat(fog),
                ..FOG
            });
            ViewValues::of(&frame).numbers(Beams::default(), [0.0; 4])[7][1]
        };
        assert!((mirrored(0.8, 0.2, 0.2) - 0.25).abs() < 1.0e-4);
        // Most of the sky is high up.
        assert!((mirrored(0.8, 0.8, 0.0) - 2.0 / 11.0).abs() < 1.0e-4);
        assert_eq!([mirrored(0.1, 0.2, 0.2), mirrored(0.0, 0.2, 0.2)], [1.0; 2]);
    }

    #[test]
    fn what_is_not_there_changes_nothing() {
        assert_eq!(
            ViewValues::of(&SceneFrame::default()),
            ViewValues::default()
        );
        let mut open = frame();
        open.place.fog = Some(FogState { end: None, ..FOG });
        assert_eq!(
            ViewValues::of(&open).numbers(Beams::default(), [0.0; 4])[2][2],
            f32::MAX
        );
        open.place.fog = None;
        assert_eq!(
            ViewValues::of(&open).numbers(Beams::default(), [0.0; 4])[2],
            [0.0; 4]
        );
    }

    /// The time and the wind of the picture before, as the graphics card has them after each frame.
    #[test]
    fn the_graphics_card_knows_what_moved_things_in_the_picture_before() {
        let mut app = App::new();
        app.init_resource::<Assets<ShaderBuffer>>()
            .init_resource::<Beams>()
            .init_resource::<ViewValues>()
            .init_resource::<ViewBuffer>()
            .add_systems(Update, send);
        let mut frame = |seconds: u64, strength: f32| {
            let mut values = app.world_mut().resource_mut::<ViewValues>();
            values.time = Duration::from_secs(seconds);
            values.wind = Some(WindState {
                direction: Vec2::X,
                strength,
            });
            app.update();
            let world = app.world();
            let buffer = &world.resource::<ViewBuffer>().0;
            let buffer = world.resource::<Assets<ShaderBuffer>>().get(buffer);
            let ShaderBufferData::Initialized { data: bytes, .. } = &buffer.unwrap().data else {
                panic!("the numbers are there");
            };
            // The time is the fourth number, and the four from the twentieth on are from before.
            let number = |at: usize| f32::from_le_bytes(bytes[4 * at..][..4].try_into().unwrap());
            [number(3), number(12), number(20), number(21)]
        };
        assert_eq!(frame(7, 0.5), [7.0, 0.5, 7.0, 0.5], "nothing was before");
        assert_eq!(frame(8, 0.75), [8.0, 0.75, 7.0, 0.5]);
        assert_eq!(frame(8, 0.75), [8.0, 0.75, 8.0, 0.75], "it stands still");
        assert_eq!(frame(8, 0.75), [8.0, 0.75, 8.0, 0.75]);
        assert_eq!(frame(9, 0.75), [9.0, 0.75, 8.0, 0.75]);
    }

    #[test]
    fn the_lights_of_a_weather_and_of_a_room_are_added_by_numbers() {
        let sky = SkyState {
            is_of_weather: true,
            ..made_up_sky()
        };
        let mut frame = frame();
        frame.sky = Some(Arc::new(sky));
        assert_eq!(
            ViewValues::of(&frame).numbers(Beams::default(), [0.0; 4])[3],
            [0.0, 0.5, 1.0, 0.0]
        );
        frame.place.light = None;
        assert_eq!(
            ViewValues::of(&frame).numbers(Beams::default(), [0.0; 4])[3],
            [0.0, 0.5, 1.0, 0.0]
        );
        frame.sky = Some(Arc::new(made_up_sky()));
        assert_eq!(
            ViewValues::of(&frame).numbers(Beams::default(), [0.0; 4])[3][2],
            0.0
        );
    }
}
