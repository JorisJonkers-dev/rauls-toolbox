// SPDX-License-Identifier: GPL-3.0-only

//! When the graphics card begins and ends each frame, by its own clock, without waiting for it.
//!
//! The card writes two times: one when everything that it was given before is done, and one when the frame is. They come back
//! some frames later. As with a window, the card may have no more than [`LEFT`] frames before it when the next one begins: whoever
//! draws into memory would give it more and more work that it never catches up with.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use bevy::app::SubApp;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::render::renderer::{
    PendingCommandBuffers, RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue,
};
use wgpu::{
    Buffer, BufferDescriptor, BufferUsages, CommandEncoderDescriptor, Features, MapMode, PollType,
    QuerySet, QuerySetDescriptor, QueryType,
};

use super::{Frames, Part};

/// So many frames may still be before the card when the next one begins, as with a window. `draw_beside_the_game` has the same
/// rule, and waits a little later for it, among the views. Here it is timed as a wait for the card.
const LEFT: usize = 1;
/// The bytes of the two times.
const BYTES: u64 = 16;
/// How long to sleep before the card is asked again.
const NAP: Duration = Duration::from_micros(20);

/// The two times of one frame.
struct Slot {
    times: Option<QuerySet>,
    /// Where the card writes them to, and where they are read.
    written: Buffer,
    read: Buffer,
    is_there: Arc<AtomicBool>,
}

/// The times that are on their way.
#[derive(Resource, Default)]
// state: presentation
struct Card {
    now: Option<Slot>,
    /// Each with the number of its frame.
    waits: VecDeque<(u64, Slot)>,
    free: Vec<Slot>,
}

impl Slot {
    fn new(device: &RenderDevice) -> Self {
        let can = Features::TIMESTAMP_QUERY | Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
        let times = device.features().contains(can).then(|| {
            device.wgpu_device().create_query_set(&QuerySetDescriptor {
                label: Some("frame times"),
                ty: QueryType::Timestamp,
                count: 2,
            })
        });
        let buffer = |label, usage| {
            device.wgpu_device().create_buffer(&BufferDescriptor {
                label: Some(label),
                size: BYTES,
                usage,
                mapped_at_creation: false,
            })
        };
        // Without times nothing writes to the first buffer, and it is copied all the same: then the end of a frame is known.
        let written = BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC;
        Self {
            times,
            written: buffer("frame times", written),
            read: buffer(
                "frame times to read",
                BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            ),
            is_there: Arc::default(),
        }
    }

    /// The two times in the steps of the card.
    fn takes(&self) -> Option<[u64; 2]> {
        let times = {
            let bytes = self.read.slice(..).get_mapped_range().ok()?;
            let [first, second] = bytes.as_chunks::<8>().0 else {
                return None;
            };
            [*first, *second].map(u64::from_le_bytes)
        };
        self.read.unmap();
        self.is_there.store(false, Ordering::Relaxed);
        self.times.is_some().then_some(times)
    }
}

/// The first thing that the card gets of a frame.
fn begins(
    mut card: ResMut<'_, Card>,
    device: Res<'_, RenderDevice>,
    mut pending: ResMut<'_, PendingCommandBuffers>,
) {
    let slot = card.free.pop().unwrap_or_else(|| Slot::new(&device));
    if let Some(times) = &slot.times {
        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
        encoder.write_timestamp(times, 0);
        pending.push_encoder(encoder, "a frame begins");
    }
    card.now = Some(slot);
}

/// The last thing that the card gets of a frame.
fn ends(
    card: Res<'_, Card>,
    device: Res<'_, RenderDevice>,
    mut pending: ResMut<'_, PendingCommandBuffers>,
) {
    let Some(slot) = &card.now else { return };
    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
    if let Some(times) = &slot.times {
        encoder.write_timestamp(times, 1);
        encoder.resolve_query_set(times, 0..2, &slot.written, 0);
    }
    encoder.copy_buffer_to_buffer(&slot.written, 0, &slot.read, 0, BYTES);
    pending.push_encoder(encoder, "a frame ends");
}

/// Reads what came back, and waits while the card is too far behind.
fn reads(
    mut card: ResMut<'_, Card>,
    device: Res<'_, RenderDevice>,
    queue: Res<'_, RenderQueue>,
    frames: Res<'_, Frames>,
) {
    let clock = &frames.0;
    let card = &mut *card;
    if let Some(slot) = card.now.take() {
        let is_there = Arc::clone(&slot.is_there);
        slot.read.slice(..).map_async(MapMode::Read, move |read| {
            is_there.store(read.is_ok(), Ordering::Release);
        });
        card.waits.push_back((clock.draws(), slot));
    }
    let is_there = |slot: &Slot| slot.is_there.load(Ordering::Acquire);
    let is_late = |card: &Card| card.waits.len() > LEFT && !is_there(&card.waits[0].1);
    if is_late(card) {
        clock.goes_on(Part::Card);
        // When the card is gone nothing comes back, and Bevy ends the program.
        while is_late(card) && device.poll(PollType::Poll).is_ok() {
            std::thread::sleep(NAP);
        }
        clock.goes_on(Part::Finish);
    }
    let period = f64::from(queue.get_timestamp_period()) / 1e6;
    while card.waits.front().is_some_and(|(_, slot)| is_there(slot)) {
        let Some((number, slot)) = card.waits.pop_front() else {
            break;
        };
        if let Some(times) = slot.takes() {
            #[expect(clippy::cast_precision_loss, reason = "the card counts for some days")]
            let times = times.map(|time| time as f64 * period);
            clock.card(number, times);
        }
        card.free.push(slot);
    }
}

/// Adds the times to the render world.
pub(super) fn add(render: &mut SubApp) {
    render.init_resource::<Card>().add_systems(
        RenderGraph,
        (
            begins.in_set(RenderGraphSystems::Begin),
            ends.after(RenderGraphSystems::Render)
                .before(RenderGraphSystems::Submit),
            reads.in_set(RenderGraphSystems::Finish),
        ),
    );
}
