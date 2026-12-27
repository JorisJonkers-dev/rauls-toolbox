// SPDX-License-Identifier: GPL-3.0-only

//! How much of a frame goes to what comes in: cells, things, files and their bytes on the card.
//!
//! Files are read beside the picture. But each of them has to be put in its place in a frame, like the cells and the things, and
//! its bytes have to go to the card. A new place brings thousands at once, and a frame that takes them all is late by as much
//! as they need. So a frame takes a [`Portion`], and the place is there some frames later.

use std::time::Duration;

use bevy::app::{App, Last, Plugin};
use bevy::asset::{AssetEvent, AssetId, Assets};
use bevy::ecs::message::MessageReader;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Local, Res, ResMut, SystemParam};
use bevy::image::Image;
use bevy::mesh::Mesh;
use bevy::render::render_asset::RenderAssetBytesPerFrame;
use bevy::time::{Real, Time, TimeUpdateStrategy};
use nvengine_ui_bevy::LoadingScreen;
use nvengine_world::Portion;

/// Which part of a frame it is. At 500 frames in a second that is a quarter of a millisecond.
const PART: u32 = 8;
/// More than this it is never, however slow the machine is.
const MOST: Duration = Duration::from_millis(2);
/// By this part of it a usual frame gets longer with each frame that is longer.
const SLOWER: u32 = 32;
/// A frame faster than this gives as much as this one.
const LEAST: Duration = Duration::from_micros(250);
/// Behind a loading screen nobody sees the place, and only the spinner has to turn.
const HIDDEN: Duration = Duration::from_millis(20);

/// How many bytes are on their way to the card, because the last frames had more than their portion. What needs them is not in
/// the picture yet.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
// state: presentation
pub(crate) struct ToTheCard(pub(crate) usize);

/// How long a frame is that nothing makes late. A long one does not count at once, or it would make the next one long too: more
/// would come in with it. It counts when all of them are long.
#[derive(Debug, Clone, Copy, Default)]
struct Usual(Option<Duration>);

impl Usual {
    fn after(&mut self, last: Duration) -> Duration {
        let now = match self.0 {
            Some(usual) => last.min(usual.max(LEAST) * (SLOWER + 1) / SLOWER),
            None => last,
        };
        self.0 = Some(now);
        now
    }
}

/// Textures and meshes that came in this frame, as nobody has taken their bytes yet.
#[derive(SystemParam)]
struct New<'w, 's> {
    images: Option<Res<'w, Assets<Image>>>,
    meshes: Option<Res<'w, Assets<Mesh>>>,
    of_images: Option<MessageReader<'w, 's, AssetEvent<Image>>>,
    of_meshes: Option<MessageReader<'w, 's, AssetEvent<Mesh>>>,
}

/// The id of what has to go to the card because of this event.
fn new<A: bevy::asset::Asset>(event: &AssetEvent<A>) -> Option<AssetId<A>> {
    match event {
        AssetEvent::Added { id } | AssetEvent::Modified { id } => Some(*id),
        _ => None,
    }
}

impl New<'_, '_> {
    fn bytes(&mut self) -> usize {
        let mut bytes = 0;
        if let (Some(images), Some(events)) = (&self.images, &mut self.of_images) {
            let images = events
                .read()
                .filter_map(new)
                .filter_map(|id| images.get(id));
            bytes += images
                .map(|image| image.data.as_ref().map_or(0, Vec::len))
                .sum::<usize>();
        }
        if let (Some(meshes), Some(events)) = (&self.meshes, &mut self.of_meshes) {
            let meshes = events
                .read()
                .filter_map(new)
                .filter_map(|id| meshes.get(id));
            bytes += meshes.map(Mesh::get_vertex_buffer_size).sum::<usize>();
        }
        bytes
    }
}

/// Says before each frame how much it may take in.
#[derive(Debug, Clone, Copy, Default)]
pub struct SharePlugin;

impl Plugin for SharePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Portion>()
            .init_resource::<ToTheCard>()
            .add_systems(Last, share);
    }
}

/// For a frame that usually takes so long.
fn share_of(usual: Duration, is_hidden: bool) -> Duration {
    if is_hidden {
        HIDDEN
    } else {
        (usual / PART).clamp(LEAST, MOST)
    }
}

/// How long the last frame took, and what the player sees.
#[derive(SystemParam)]
struct LastFrame<'w, 's> {
    time: Res<'w, Time<Real>>,
    given: Option<Res<'w, TimeUpdateStrategy>>,
    screen: Option<Res<'w, LoadingScreen>>,
    usual: Local<'s, Usual>,
}

impl LastFrame<'_, '_> {
    /// How long the next frame may take in what is new. Nothing when a test or a picture says how long a frame is: it has to
    /// show the same in every run.
    fn share(&mut self) -> Option<Duration> {
        let given = self.given.as_deref();
        let is_played = given.is_none_or(|given| matches!(given, TimeUpdateStrategy::Automatic));
        let screen = self.screen.as_ref();
        let is_hidden = screen.is_some_and(|screen| screen.coming.is_some());
        let usual = self.usual.after(self.time.delta());
        is_played.then(|| share_of(usual, is_hidden))
    }
}

fn share(
    mut frame: LastFrame<'_, '_>,
    mut portion: ResMut<'_, Portion>,
    mut to_the_card: ResMut<'_, ToTheCard>,
    mut new: New<'_, '_>,
    bytes: Option<ResMut<'_, RenderAssetBytesPerFrame>>,
) {
    portion.renews(frame.share());
    // This limit already counts for the picture that is drawn after this.
    let sent = portion.bytes();
    let new = new.bytes();
    to_the_card.0 = match sent {
        Some(sent) if bytes.is_some() => (to_the_card.0 + new).saturating_sub(sent),
        _ => 0,
    };
    if let Some(mut bytes) = bytes {
        bytes.max_bytes = sent;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_gives_an_eighth_and_never_so_much_that_the_next_one_is_long() {
        let micros = Duration::from_micros;
        for (last, share) in [
            (0, 250),
            (1000, 250),
            (2000, 250),
            (8000, 1000),
            (100_000, 2000),
        ] {
            assert_eq!(share_of(micros(last), false), micros(share), "{last}");
        }
        assert_eq!(share_of(micros(2000), true), HIDDEN);
    }

    #[test]
    fn one_long_frame_gives_no_more_than_usual_and_many_do() {
        let millis = Duration::from_millis;
        // The very first frame has no time.
        let mut usual = Usual(Some(Duration::ZERO));
        (0..100).for_each(|_| _ = usual.after(millis(4)));
        assert_eq!(usual.after(millis(4)), millis(4));
        assert!(usual.after(millis(100)) < millis(5));
        assert_eq!(usual.after(millis(3)), millis(3));
        (0..100).for_each(|_| _ = usual.after(millis(16)));
        assert_eq!(usual.after(millis(16)), millis(16));
    }

    #[test]
    fn only_a_game_that_is_played_has_a_limit() {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .init_resource::<RenderAssetBytesPerFrame>()
            .add_plugins(SharePlugin);
        let limits = |app: &mut App| {
            app.update();
            let bytes = app.world().resource::<RenderAssetBytesPerFrame>().max_bytes;
            (app.world().resource::<Portion>().most(), bytes)
        };
        assert_eq!(limits(&mut app), (Some(LEAST), Some(400_000)));
        let frame = Duration::from_millis(16);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(frame));
        assert_eq!(limits(&mut app), (None, None));
    }
}
