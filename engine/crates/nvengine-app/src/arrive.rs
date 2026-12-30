// SPDX-License-Identifier: GPL-3.0-only

//! The loading screen opens when a game starts or is loaded, at a door and after a fast journey, and goes when the place is
//! there.
//!
//! A place is there when no file is read any more for what is seen of it or for the next ticks, and all of it is in the
//! picture. A small place whose files are all known already is there at once, and nobody sees a loading screen for it. When
//! several play together each machine looks at its own files, so each has a screen of its own.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod journey;

use std::time::Duration;

use bevy::app::{App, Plugin, PostUpdate, Update};
use bevy::ecs::message::MessageReader;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut, SystemParam};
use bevy::image::Image;
use bevy::math::Vec3;
use bevy::time::{Real, Time};
use nvengine_assets::{Animation, FaceColours, FaceShapes, Loads, Model, Skeleton, SkinnedModel};
use nvengine_loop::{Deltas, RunningGame, Stage};
use nvengine_mirror::ApplySystems;
use nvengine_render::{CameraState, StillToCome};
use nvengine_ui::UiAnswer;
use nvengine_ui::screens::{load, start};
use nvengine_ui_bevy::{Answered, Coming, DarkSystems, LoadingScreen, Playing};
use nvengine_world::{CameraSpace, Near, Portion};
use nvsim_world::Space;
use nvsim_world::rows::reference::ReferenceRow;

pub use self::journey::Journey;
use crate::session::Session;
use crate::share::ToTheCard;
use crate::{Names, Play};

/// Nobody goes so far between two pictures, in metres: two cells. Whoever does made a fast journey.
const FAR: f32 = 117.0;
/// For so many pictures in a row everything has to be there. What is read can ask for more, such as a model for its textures.
const SETTLED: u8 = 3;
/// When nothing happens for so long, the screen goes. The player then sees what there is, and can do something.
const GIVES_UP: Duration = Duration::from_secs(20);

/// The most that one picture counts for that. What makes a game can take longer than all of it, and then nothing was asked for yet.
const LATEST: Duration = Duration::from_millis(250);

/// Opens the loading screen, and says how much is loaded.
#[derive(Debug, Clone, Copy, Default)]
pub struct ArrivePlugin;

impl Plugin for ArrivePlugin {
    fn build(&self, app: &mut App) {
        // What is seen of a place is asked for at the end of the frame, and before that nobody knows whether it is there.
        app.init_resource::<Arrival>()
            .init_resource::<Journey>()
            .init_resource::<Portion>()
            // The rows of the game are taken in first, and that takes the whole world.
            .add_systems(
                Update,
                journey::make_ready
                    .in_set(Stage::Mirror)
                    .after(ApplySystems),
            )
            .add_systems(PostUpdate, watch.before(DarkSystems));
    }
}

/// The way to a place.
#[derive(Resource, Debug, Default)]
// state: presentation
pub(crate) struct Arrival {
    /// The answer that begins or loads a game. It waits until the player sees the loading screen: what follows from it can take
    /// long, and no picture is made in that time.
    waits: Option<UiAnswer>,
    way: Option<Way>,
    /// Where the player was seen last.
    seen_from: Option<(Space, Vec3)>,
}

/// What is known while a place is loaded.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Way {
    /// A new game begins.
    new_game: bool,
    /// How much was on its way at most, and how much is: files, cells and things.
    most: usize,
    left: usize,
    /// How much is loaded. It never gets less.
    share: f32,
    /// For how many pictures everything is there.
    settled: u8,
    /// For how long nothing is other than before.
    quiet: Duration,
}

impl Way {
    /// How much of the bar is full when the game is there and nothing of the place yet.
    const BEGUN: f32 = 0.12;

    /// So much is on its way now, after a picture that was seen for so long. `is_somewhere` says that the player is in
    /// the world and the game is ready for that, or that there is none.
    fn step(&mut self, left: usize, is_somewhere: bool, seen: Duration) {
        self.quiet = if left == self.left {
            self.quiet + seen.min(LATEST)
        } else {
            Duration::ZERO
        };
        self.left = left;
        self.most = self.most.max(left);
        self.settled = if left == 0 && is_somewhere {
            self.settled + 1
        } else {
            0
        };
        #[expect(
            clippy::cast_precision_loss,
            reason = "a place has some thousand files"
        )]
        let read = if self.most > 0 {
            1.0 - left as f32 / self.most as f32
        } else {
            0.0
        };
        // The rest is there when the screen goes.
        let share = Self::BEGUN + (0.97 - Self::BEGUN) * read;
        self.share = self.share.max(share);
    }

    const fn is_over(&self) -> bool {
        self.settled >= SETTLED
    }
}

/// The answers of the player, for whoever begins and loads games.
#[derive(SystemParam)]
pub(crate) struct Answers<'w, 's> {
    new: MessageReader<'w, 's, Answered>,
    arrival: ResMut<'w, Arrival>,
    screen: Res<'w, LoadingScreen>,
}

impl Answers<'_, '_> {
    /// Those of this frame. One that begins or loads a game comes some frames later, when the player sees the loading screen.
    pub(crate) fn read(&mut self) -> Vec<Answered> {
        let mut now = Vec::new();
        for answer in self.new.read() {
            match begins(&answer.0) {
                Some(new_game) => {
                    self.arrival.waits = Some(answer.0.clone());
                    self.arrival.way = Some(Way {
                        new_game,
                        ..Way::default()
                    });
                }
                None => now.push(answer.clone()),
            }
        }
        if self.screen.is_seen() {
            now.extend(self.arrival.waits.take().map(Answered));
        }
        now
    }
}

/// Whether a game begins with this answer: a new one, or one that was saved.
fn begins(answer: &UiAnswer) -> Option<bool> {
    match load::Wish::of(answer) {
        Some(load::Wish::Begin(_)) => Some(true),
        Some(load::Wish::Load(_)) => Some(false),
        _ => (start::Wish::of(answer) == Some(start::Wish::GoOn)).then_some(false),
    }
}

/// So many references of a game that begins count as much as one file.
const AS_ONE: usize = 1000;
/// So few things that wait for their place in the picture are there after a few frames, so no screen opens for them.
const FEW: usize = 200;

/// How many files are on their way for what is seen of a place, and what else of it is not in the picture yet.
#[derive(SystemParam)]
struct Files<'w> {
    references: Option<Res<'w, Deltas<ReferenceRow>>>,
    near: Option<Res<'w, Near>>,
    things: Option<Res<'w, StillToCome>>,
    to_the_card: Option<Res<'w, ToTheCard>>,
    models: Option<Res<'w, Loads<Model>>>,
    pictures: Option<Res<'w, Loads<Image>>>,
    skeletons: Option<Res<'w, Loads<Skeleton>>>,
    people: Option<Res<'w, Loads<SkinnedModel>>>,
    clips: Option<Res<'w, Loads<Animation>>>,
    faces: Option<Res<'w, Loads<FaceShapes>>>,
    colours: Option<Res<'w, Loads<FaceColours>>>,
}

impl Files<'_> {
    fn left(&self) -> usize {
        let models = self.models.as_ref().map_or(0, |all| all.pending());
        let pictures = self.pictures.as_ref().map_or(0, |all| all.pending());
        let skeletons = self.skeletons.as_ref().map_or(0, |all| all.pending());
        let people = self.people.as_ref().map_or(0, |all| all.pending());
        let clips = self.clips.as_ref().map_or(0, |all| all.pending());
        let faces = self.faces.as_ref().map_or(0, |all| all.pending());
        let colours = self.colours.as_ref().map_or(0, |all| all.pending());
        models + pictures + skeletons + people + clips + faces + colours
    }

    /// How many cells, things and shaders are not there for the picture yet, and 1 more while bytes are on their way to the card.
    fn unseen(&self) -> usize {
        let cells = self.near.as_ref().map_or(0, |near| near.coming());
        let things = self.things.as_ref().map_or(0, |left| left.all());
        let bytes = self.to_the_card.as_ref().map_or(0, |bytes| bytes.0);
        self.unknown() + cells + things + usize::from(bytes > 0)
    }

    /// How much of the game the picture does not know at all yet.
    fn unknown(&self) -> usize {
        let references = self.references.as_ref().map_or(0, |rows| rows.left());
        references.div_ceil(AS_ONE)
    }

    /// Whether so much is missing that nobody should see it come.
    fn are_many(&self) -> bool {
        let cells = self.near.as_ref().is_some_and(|near| near.coming() > 0);
        self.left() > 0 || self.unknown() > 0 || cells || self.unseen() > FEW
    }
}

/// Where the player is, and what the menus say about it.
#[derive(SystemParam)]
struct Here<'w> {
    game: Option<Res<'w, RunningGame>>,
    space: Option<Res<'w, CameraSpace>>,
    camera: Option<Res<'w, CameraState>>,
    playing: Res<'w, Playing>,
    play: Option<Res<'w, Play>>,
    names: Option<Res<'w, Names>>,
}

impl Here<'_> {
    fn place(&self) -> Option<(Space, Vec3)> {
        self.game.as_ref()?;
        let space = self.space.as_ref()?.0?;
        Some((space, self.camera.as_ref()?.place))
    }

    /// What is known of the place to which the player is on the way. `is_there` says that he is in the world already.
    fn coming(&self, way: &Way, is_there: bool) -> Coming {
        let here = &self.playing.here;
        let begins = self.play.as_ref().filter(|_| way.new_game);
        let space = if is_there {
            self.space.as_ref().and_then(|space| space.0)
        } else {
            begins.map(|play| play.enters.space)
        };
        let name = space.and_then(|space| {
            let (Space::World(form) | Space::Inside(form)) = space;
            Some(self.names.as_ref()?.of(form).to_owned())
        });
        Coming {
            place: name.unwrap_or_default(),
            when: here.when.filter(|_| is_there),
            moon: here.moon.filter(|_| is_there),
            inside: space.map(is_a_room),
            new_game: way.new_game,
            share: way.share,
            own: None,
        }
    }
}

const fn is_a_room(space: Space) -> bool {
    matches!(space, Space::Inside(_))
}

/// Whether the player came to another place since the last picture: through a door, on a fast journey, or into the world.
fn is_elsewhere(before: Option<(Space, Vec3)>, now: Option<(Space, Vec3)>) -> bool {
    match (before, now) {
        (Some((was, from)), Some((is, to))) => was != is || from.distance(to) > FAR,
        (before, now) => before.is_none() && now.is_some(),
    }
}

/// Looks whether the player came to another place, and how much of it is there.
fn watch(
    mut arrival: ResMut<'_, Arrival>,
    mut journey: ResMut<'_, Journey>,
    mut screen: ResMut<'_, LoadingScreen>,
    here: Here<'_>,
    files: Files<'_>,
    session: Option<Res<'_, Session>>,
    time: Option<Res<'_, Time<Real>>>,
) {
    let place = here.place();
    let left = files.left() + files.unseen();
    let is_new = is_elsewhere(arrival.seen_from, place);
    arrival.seen_from = place;
    if journey.from != place {
        journey.from = place;
    }
    if is_new && journey.is_under_way() {
        journey.ends();
    }
    let is_far = journey.is_under_way() || is_new && files.are_many();
    if is_far && arrival.way.is_none() {
        arrival.way = Some(Way::default());
    }
    let is_waiting = arrival.waits.is_some() || session.is_some_and(|session| session.is_making());
    let Some(way) = &mut arrival.way else {
        return;
    };
    if !is_waiting {
        let is_somewhere = match place {
            Some(_) => !journey.is_under_way() && journey.has_what_ticks_need(),
            None => !journey.is_under_way() && here.game.is_none(),
        };
        way.step(left, is_somewhere, time.map_or_default(|time| time.delta()));
    }
    let coming = here.coming(way, place.is_some() && !is_waiting);
    if way.quiet >= GIVES_UP {
        tracing::warn!(left, "a place is shown before all of it is there");
    } else if !way.is_over() {
        if screen.coming.as_ref() != Some(&coming) {
            screen.coming = Some(coming);
        }
        return;
    }
    arrival.way = None;
    screen.coming = None;
    if journey.is_under_way() {
        journey.ends();
    }
}

#[cfg(test)]
mod tests;
