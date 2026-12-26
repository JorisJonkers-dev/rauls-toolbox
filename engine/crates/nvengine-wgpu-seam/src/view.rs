// SPDX-License-Identifier: GPL-3.0-only

//! What every surface of a place shares.

use std::time::Duration;

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use bevy::ecs::world::{FromWorld, World};
use bevy::math::{Rect, Vec2, Vec3};
use bevy::render::storage::ShaderBuffer;
use nvengine_render::SceneFrame;
use nvengine_render::place::{FogState, WindState};

/// What every surface of a place shares in one frame.
///
/// The backend writes it before [`PartSystems`](crate::PartSystems). Who draws a part without the backend writes it in its
/// place.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
// state: presentation
pub struct ViewValues {
    /// By which everything moves that moves by itself.
    pub time: Duration,
    /// The light from all sides, by colour, in candela per square metre, with that of a lightning.
    pub around: Vec3,
    /// The fog.
    pub fog: Option<FogState>,
    /// The wind.
    pub wind: Option<WindState>,
    /// The square of the cells that are near: east and south, as x and z of a place.
    pub near: Option<Rect>,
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
            fog: place.fog,
            wind: place.wind,
            near: place.near,
        }
    }

    /// The numbers of `ViewValues` in `place.wesl`, in the same order.
    fn numbers(&self) -> [[f32; 4]; 5] {
        let Self {
            time,
            around,
            fog,
            wind,
            near,
        } = *self;
        let (colour, power, range) = fog.map_or((Vec3::ZERO, 1.0, [0.0; 4]), |fog| {
            // A place that goes on has nothing past which it ends.
            let end = fog.end.unwrap_or(f32::MAX);
            (fog.colour, fog.power, [fog.near, fog.far, end, 1.0])
        });
        let wind = wind.map_or(Vec2::ZERO, |wind| wind.direction * wind.strength);
        let near = near.unwrap_or_default();
        [
            around.extend(time.as_secs_f32()).into(),
            colour.extend(power).into(),
            range,
            [wind.x, wind.y, 0.0, 0.0],
            [near.min.x, near.min.y, near.max.x, near.max.y],
        ]
    }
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
        let values = buffer(&ViewValues::default());
        Self(world.resource_mut::<Assets<ShaderBuffer>>().add(values))
    }
}

fn buffer(values: &ViewValues) -> ShaderBuffer {
    ShaderBuffer::new(values.numbers().to_vec(), RenderAssetUsages::default())
}

/// Sends the values to the graphics card. The buffer stays the same one, because it has the same size.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn send(
    values: Res<'_, ViewValues>,
    to: Res<'_, ViewBuffer>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
) {
    buffers
        .insert(&to.0, buffer(&values))
        .expect("the buffer is there for as long as the seam");
}

#[cfg(test)]
mod tests {
    use nvengine_render::LightState;
    use nvengine_render::place::{CloudsState, PlaceFrame};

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
                    layers: Vec::new(),
                    flash: Vec3::X,
                }),
                near: Some(Rect::new(-1.0, -2.0, 3.0, 4.0)),
                ..PlaceFrame::default()
            },
            ..SceneFrame::default()
        }
    }

    #[test]
    fn every_value_of_a_frame_has_its_number() {
        let values = ViewValues::of(&frame());
        assert_eq!(values.around, Vec3::new(21.0, 20.0, 20.0));
        let numbers = [
            [21.0, 20.0, 20.0, 1.5],
            [0.25, 0.5, 0.75, 3.0],
            [2.0, 40.0, 50.0, 1.0],
            [0.0, 0.5, 0.0, 0.0],
            [-1.0, -2.0, 3.0, 4.0],
        ];
        assert_eq!(values.numbers(), numbers);
    }

    #[test]
    fn what_is_not_there_changes_nothing() {
        assert_eq!(
            ViewValues::of(&SceneFrame::default()),
            ViewValues::default()
        );
        let mut open = frame();
        open.place.fog = Some(FogState { end: None, ..FOG });
        assert_eq!(ViewValues::of(&open).numbers()[2][2], f32::MAX);
        open.place.fog = None;
        assert_eq!(ViewValues::of(&open).numbers()[2], [0.0; 4]);
    }
}
