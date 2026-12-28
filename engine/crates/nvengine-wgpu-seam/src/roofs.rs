// SPDX-License-Identifier: GPL-3.0-only

//! The roofs of a place on the graphics card, for whoever draws rain or what gets wet in it.

use bevy::asset::{Assets, Handle, RenderAssetUsages, uuid_handle};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::render::storage::ShaderBuffer;
use nvengine_render::place::{RoofsState, Shared};

/// How many heights there are. `roofs.wesl` has the same number.
const COUNT: usize = RoofsState::SIDE as usize * RoofsState::SIDE as usize;

/// The roofs that the backend wants to be drawn with. Without any, all of the place is under the open sky.
#[derive(Resource, Debug, Clone, PartialEq, Default)]
// state: presentation
pub struct RoofValues(pub Option<Shared<RoofsState>>);

/// The buffer with [`RoofValues`] on the graphics card: `Roofs` of `roofs.wesl`. It has a name, so a material needs nothing to
/// name it. It is always as large, because a material would have to be made anew for another one.
pub const ROOFS: Handle<ShaderBuffer> = uuid_handle!("7a0d9c3e-54c1-4c0f-9d0b-3f6f2f1d6090");

fn buffer(roofs: Option<&RoofsState>) -> ShaderBuffer {
    // The corner, how far two points are from each other, and how many there are in a row. Without a row there are no roofs.
    let square = roofs.map_or([0.0; 4], |roofs| {
        let [west, north] = roofs.corner.to_array();
        [west, north, RoofsState::STEP, RoofsState::SIDE.into()]
    });
    let heights = roofs.map_or(&[][..], |roofs| &roofs.heights[..]);
    let mut numbers = Vec::with_capacity(4 + COUNT);
    numbers.extend(square.iter().chain(heights).take(4 + COUNT));
    numbers.resize(4 + COUNT, 0.0_f32);
    ShaderBuffer::new(numbers, RenderAssetUsages::RENDER_WORLD)
}

/// Sends the roofs to the graphics card when they are others.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn send(
    values: Res<'_, RoofValues>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
    mut sent: Local<'_, Option<RoofValues>>,
) {
    // The same ones are one allocation, so nobody compares the heights.
    if sent.as_ref() == Some(&*values) {
        return;
    }
    let sent_now = buffers.insert(&ROOFS, buffer(values.0.as_deref()));
    sent_now.expect("a buffer with a name can always be put in");
    *sent = Some(values.clone());
}

#[cfg(test)]
mod tests {
    use bevy::app::{App, Update};
    use bevy::math::Vec2;
    use bevy::render::storage::ShaderBufferData;

    use super::*;

    #[test]
    fn the_buffer_has_the_same_size_with_roofs_and_without() {
        let mut app = App::new();
        app.init_resource::<Assets<ShaderBuffer>>()
            .init_resource::<RoofValues>()
            .add_systems(Update, send);
        let mut frame = |roofs: Option<RoofsState>| {
            app.insert_resource(RoofValues(roofs.map(|roofs| Shared(roofs.into()))));
            app.update();
            let buffers = app.world().resource::<Assets<ShaderBuffer>>();
            let ShaderBufferData::Initialized { data: bytes, .. } =
                &buffers.get(&ROOFS).unwrap().data
            else {
                panic!("the numbers are there");
            };
            assert_eq!(bytes.len(), 16 + COUNT * 4);
            [0, 1, 2, 3, 4, 5, COUNT + 3]
                .map(|at| f32::from_le_bytes(bytes[4 * at..][..4].try_into().unwrap()))
        };
        assert_eq!(frame(None), [0.0; 7]);
        let mut heights = vec![RoofsState::OPEN; COUNT];
        (heights[0], heights[COUNT - 1]) = (2.5, 7.0);
        let roofs = RoofsState {
            corner: Vec2::new(-3.0, 8.0),
            heights,
        };
        let expected = [-3.0, 8.0, 0.5, 256.0, 2.5, RoofsState::OPEN, 7.0];
        assert_eq!(frame(Some(roofs)), expected);
        assert_eq!(frame(None), [0.0; 7]);
    }
}
