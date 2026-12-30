// SPDX-License-Identifier: GPL-3.0-only

//! Where the light of lamps ends, on the graphics card: `walls.wesl`.
//!
//! Each lamp whose light ends on walls has a map of its own, in one buffer for all of them. A map is sent when its lamp gets another
//! one, and nothing is sent while nothing changes. The buffer grows with the number of lamps and never gets smaller, because every
//! material has to be told of another one.

use std::collections::HashMap;

use bevy::app::App;
use bevy::asset::{Assets, Handle, RenderAssetUsages, uuid_handle};
use bevy::ecs::change_detection::{DetectChanges, DetectChangesMut};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_asset::{RenderAssets, prepare_assets};
use bevy::render::render_resource::BufferId;
use bevy::render::renderer::RenderQueue;
use bevy::render::storage::{GpuShaderBuffer, ShaderBuffer};
use bevy::render::{Render, RenderApp, RenderSystems};
use nvengine_render::place::{Shared, SourceId, WallsState};

/// The bytes of a map: four for each number.
const MAP: u64 = WallsState::SIDE as u64 * WallsState::SIDE as u64 * 4;
/// The bytes before the first map.
const HEAD: u64 = 4;
/// So many maps have room at least, when there is one at all.
const LEAST: usize = 64;

/// The numbers of a lamp, or nothing where no lamp has a map.
type Map = Option<Shared<[u32]>>;

/// The buffer with all maps: `Walls` of `walls.wesl`. It has a name, so a material needs nothing to name it.
pub const WALLS: Handle<ShaderBuffer> = uuid_handle!("2f6f3a53-6a3f-4d0e-8a55-6d1b70f3a783");

/// The maps of the lamps that the backend wants to be drawn with. Without any, light goes through everything.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct WallValues {
    /// The number of a lamp stays the same as long as it has a map.
    lamps: HashMap<SourceId, usize>,
    maps: Vec<Map>,
    /// So many lamps there are, with maps or without.
    expected: usize,
}

impl WallValues {
    /// Gives a lamp this map, or takes the one it has away. It says what `light.wesl` finds with the lamp, in the place of
    /// `shadow_depth_bias`: from 1 on it is the number of a map, and how much of the shadows is there. Below 1 there is none.
    #[must_use]
    pub fn put(
        this: &mut impl DetectChangesMut<Inner = Self>,
        lamp: SourceId,
        walls: Option<&WallsState>,
    ) -> Option<f32> {
        // Many a lamp comes in every frame with the map that it has.
        let values = this.bypass_change_detection();
        let known = values.lamps.get(&lamp).copied();
        let Some(walls) = walls else {
            if let Some(number) = known {
                values.lamps.remove(&lamp);
                values.maps[number] = None;
                this.set_changed();
            }
            return None;
        };
        let number = known.unwrap_or_else(|| values.free());
        if values.maps[number].as_ref() != Some(&walls.far) {
            values.lamps.insert(lamp, number);
            values.maps[number] = Some(walls.far.clone());
            this.set_changed();
        }
        #[expect(clippy::cast_precision_loss, reason = "there are fewer lamps")]
        let number = (number + 1) as f32;
        Some(number + walls.share.clamp(0.0, 1.0) / 2.0)
    }

    /// The first number that no lamp has.
    fn free(&mut self) -> usize {
        let free = self.maps.iter().position(Option::is_none);
        free.unwrap_or_else(|| {
            self.maps.push(None);
            self.maps.len() - 1
        })
    }

    /// Says how many lamps the place has, so that the buffer has room for all of them at once when the first one gets a map.
    pub fn expect(this: &mut impl DetectChangesMut<Inner = Self>, lamps: usize) {
        this.bypass_change_detection().expected = lamps;
    }

    /// So many maps have to have room.
    fn room(&self) -> usize {
        if self.maps.is_empty() {
            return 0;
        }
        let most = self.maps.len().max(self.expected).max(LEAST);
        most.next_power_of_two()
    }
}

/// Makes the buffer larger when more lamps have maps. What is in it comes with [`write`].
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn make_room(
    values: Res<'_, WallValues>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
    mut has: Local<'_, Option<usize>>,
) {
    let room = values.room();
    if has.is_some_and(|has| has >= room) {
        return;
    }
    // Without a map there is still one number of a map, because a list cannot be empty.
    let size = (HEAD + room as u64 * MAP).max(HEAD + 4);
    let buffer = ShaderBuffer::with_size(size, RenderAssetUsages::RENDER_WORLD);
    let sent = buffers.insert(&WALLS, buffer);
    sent.expect("a buffer with a name can always be put in");
    *has = Some(room);
}

/// The maps as whoever draws gets them.
#[derive(Resource)]
// state: presentation
struct Wanted(Vec<Map>);

impl ExtractResource<RenderApp> for Wanted {
    type Source = WallValues;

    fn extract_resource(values: &WallValues) -> Self {
        Self(values.maps.clone())
    }
}

/// What is in the buffer.
#[derive(Default)]
struct Written {
    buffer: Option<BufferId>,
    maps: Vec<Map>,
}

/// Sends the maps that are others. A new buffer has nothing in it, so all of them are.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn write(
    wanted: Option<Res<'_, Wanted>>,
    buffers: Res<'_, RenderAssets<GpuShaderBuffer>>,
    queue: Res<'_, RenderQueue>,
    mut written: Local<'_, Written>,
) {
    let (Some(wanted), Some(buffer)) = (wanted, buffers.get(&WALLS)) else {
        return;
    };
    let buffer = &buffer.buffer;
    let room = (buffer.size() - HEAD) / MAP;
    if written.buffer != Some(buffer.id()) {
        let room = u32::try_from(room).unwrap_or(u32::MAX);
        queue.write_buffer(buffer, 0, &room.to_le_bytes());
        *written = Written {
            buffer: Some(buffer.id()),
            maps: Vec::new(),
        };
    } else if !wanted.is_changed() {
        return;
    }
    written.maps.resize(wanted.0.len(), None);
    let places = (0..room).map(|number| HEAD + number * MAP);
    let maps = written.maps.iter_mut().zip(&wanted.0).zip(places);
    for ((before, now), place) in maps {
        let Some(map) = now.as_ref().filter(|now| before.as_ref() != Some(*now)) else {
            continue;
        };
        let bytes: Vec<u8> = map.iter().flat_map(|far| far.to_le_bytes()).collect();
        let is_whole = bytes.len() as u64 == MAP;
        if is_whole {
            queue.write_buffer(buffer, place, &bytes);
        }
        before.clone_from(now);
    }
}

/// Adds the way to the graphics card.
pub fn add(app: &mut App) {
    app.init_resource::<WallValues>()
        .add_plugins(ExtractResourcePlugin::<Wanted>::default());
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        let after = prepare_assets::<GpuShaderBuffer>;
        let write = write.in_set(RenderSystems::PrepareResources).after(after);
        render.add_systems(Render, write);
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::world::World;
    use nvdata_resolve::FormId;

    use super::*;

    fn lamp(number: u16) -> SourceId {
        SourceId {
            form: FormId::MAX,
            number,
        }
    }

    fn walls(far: u32) -> WallsState {
        WallsState {
            far: vec![far; 4].into(),
            share: 1.0,
        }
    }

    #[test]
    fn a_lamp_keeps_its_number_and_the_number_of_one_that_is_gone_is_free() {
        let mut world = World::new();
        world.init_resource::<WallValues>();
        let mut put = |number: u16, walls: Option<&WallsState>| {
            world.clear_trackers();
            let mut values = world.resource_mut::<WallValues>();
            let mark = WallValues::put(&mut values, lamp(number), walls);
            (mark, world.is_resource_changed::<WallValues>())
        };
        let [one, two] = [1, 2].map(walls);
        assert_eq!(put(1, Some(&one)), (Some(1.5), true));
        assert_eq!(put(2, Some(&one)), (Some(2.5), true));
        // Nothing is sent for one that comes in again with the same map, whatever is there of its shadows.
        assert_eq!(put(1, Some(&one)), (Some(1.5), false));
        let little = WallsState {
            share: 0.25,
            ..one.clone()
        };
        assert_eq!(put(1, Some(&little)), (Some(1.125), false));
        assert_eq!(put(1, Some(&two)), (Some(1.5), true));
        assert_eq!(put(1, None), (None, true));
        assert_eq!(put(1, None), (None, false));
        assert_eq!(put(3, Some(&one)), (Some(1.5), true));
        assert_eq!(put(1, Some(&two)), (Some(3.5), true));
    }

    #[test]
    fn the_buffer_has_room_for_all_lamps_at_once_and_is_tiny_without_a_map() {
        let mut world = World::new();
        world.init_resource::<WallValues>();
        let mut values = world.resource_mut::<WallValues>();
        WallValues::expect(&mut values, 300);
        assert_eq!(values.room(), 0);
        let _ = WallValues::put(&mut values, lamp(1), Some(&walls(1)));
        assert_eq!(values.room(), 512);
        WallValues::expect(&mut values, 3);
        assert_eq!(values.room(), LEAST);
    }
}
