// SPDX-License-Identifier: GPL-3.0-only

//! Goes to a place in a game that runs: the camera is there at once, the player comes after it, and the clock and the weather
//! are those of the place.
//!
//! The camera of a place is free, so it is exactly where the file says, also on a tower or over a roof. The body of the player
//! stands there too. As soon as the player moves or looks around, the picture is seen through his eyes again.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, Plugin, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::{Quat, Vec3};
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_actors::{
    FIELD_OF_VIEW, FreeCamera, HEIGHT_OF_EYES, OwnBody, Wish, WishSystems, Wishes,
};
use nvengine_app::{Journey, Notes};
use nvengine_input::send;
use nvengine_loop::{Frame, RunningGame, Stage};
use nvengine_render::CameraState;
use nvengine_settings::Settings;
use nvengine_world::CameraSystems;
use nvengine_world::axes::to_plugin;
use nvsim_actors::commands::{join, leave, steer};
use nvsim_actors::{ActorCommand, CharacterId, FIRST, Look, Walk};
use nvsim_core::Answer;
use nvsim_time::TimeCommand;
use nvsim_time::commands::set_hour;
use nvsim_weather::WeatherCommand;
use nvsim_weather::commands::order::{self, Order};
use nvsim_weather::stores::shown::SHOWN;
use nvsim_world::Space;

use crate::folder::around;

/// A place to go to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stop {
    pub eye: Vec3,
    pub looks_at: Vec3,
    /// The angle between the lower and the upper edge of the picture, in radians. Without one it is that of the player.
    pub lens: Option<f32>,
    pub space: Space,
    pub hour: f32,
    pub weather: Option<FormId>,
}

impl Stop {
    /// Where it is, by its number.
    pub fn space_name(&self) -> String {
        match self.space {
            Space::World(id) => format!("worldspace {id}"),
            Space::Inside(id) => format!("room {id}"),
        }
    }

    /// How the camera is turned.
    pub fn rotation(&self) -> Quat {
        let eye = Transform::from_translation(self.eye);
        eye.looking_at(self.looks_at, Vec3::Y).rotation
    }

    #[expect(clippy::cast_precision_loss, reason = "an angle is small")]
    /// What a camera at this place sees.
    pub fn camera(&self, settings: &Settings) -> CameraState {
        let of_the_player = || (settings.get(FIELD_OF_VIEW) as f32).to_radians();
        CameraState {
            place: self.eye,
            rotation: self.rotation(),
            field_of_view: self.lens.unwrap_or_else(of_the_player),
        }
    }
}

/// Where the player goes, and how far he is.
#[derive(Resource, Debug)]
// state: presentation
pub struct Guide {
    /// The object that the body of the player is.
    base: FormId,
    /// Each place gets a body of its own, because a new body looks where it is told to.
    next: CharacterId,
    way: Option<(Stop, Step)>,
    /// Where he looks while he only stands at the place. It is over when he moves.
    stands: Option<Look>,
    /// The numbers of the commands that nobody has answered yet, and why one was refused.
    asked: Vec<u64>,
    refused: Option<String>,
    /// He is shown around, so he can look elsewhere and does not leave with it.
    pub is_shown_around: bool,
}

/// What comes next on the way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// The body of the last place leaves the world.
    Leave,
    /// A new one comes.
    Come,
    /// The weather changes. That is asked in the name of a body.
    Weather,
    /// The body that came after this one is there.
    Stand(FormId),
}

impl Guide {
    /// Somebody who plays this object goes from place to place.
    pub const fn new(base: FormId) -> Self {
        Self {
            base,
            // The first characters are those of the game itself.
            next: CharacterId(1 << 32),
            way: None,
            stands: None,
            asked: Vec::new(),
            refused: None,
            is_shown_around: false,
        }
    }

    /// Goes there. Without a game he goes when there is one.
    pub fn goes_to(&mut self, stop: Stop) {
        self.way = Some((stop, Step::Leave));
        self.stands = None;
        self.is_shown_around = false;
        self.refused = None;
    }

    /// Why he does not come there, such as a weather or a worldspace that no plugin has.
    pub fn refused(&self) -> Option<&str> {
        self.refused.as_deref()
    }

    /// Whether he went on from there by himself, so that nobody guides him.
    pub const fn has_left(&self) -> bool {
        self.way.is_none() && self.stands.is_none()
    }

    /// Whether he is there.
    pub const fn is_there(&self) -> bool {
        self.way.is_none()
    }

    /// He is there, and this is the body with which he stands.
    fn stand(&mut self, own: &OwnBody) {
        self.way = None;
        self.stands = Some(own.look());
    }

    /// A body that stands so that its eyes are at the place.
    fn body(&mut self, stop: &Stop, height_of_eyes: f32) -> join::Command {
        let character = self.next;
        self.next.0 += 1;
        let feet = stop.eye - Vec3::Y * height_of_eyes;
        join::Command {
            player: FIRST,
            character,
            base: self.base,
            space: stop.space,
            at: to_plugin(feet),
            around: look(stop.rotation()).around(),
        }
    }
}

/// Where somebody looks whose camera is turned like this.
fn look(rotation: Quat) -> Look {
    let ahead = rotation * Vec3::NEG_Z;
    let up = ahead.y.clamp(-1.0, 1.0).asin() / std::f32::consts::TAU * 65_536.0;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a quarter of a turn is 16,384"
    )]
    let up = up.round() as i16;
    let around = around(ahead);
    Look::new(around, up).unwrap_or(Look::level(around))
}

/// Adds [`Guide`]. The resource itself comes from whoever knows the game.
#[derive(Debug, Clone, Copy)]
pub struct GuidePlugin;

impl Plugin for GuidePlugin {
    fn build(&self, app: &mut App) {
        // What the player wanted of the last body comes before he leaves it.
        let go = go.after(WishSystems).before(Stage::Step);
        let hear = hear.after(Stage::Step).before(moves);
        let moves = moves.after(Stage::Step).before(CameraSystems);
        app.add_systems(Update, (go, hear, moves));
    }
}

/// Takes the next step of the way.
pub fn go(
    mut guide: ResMut<'_, Guide>,
    mut free: ResMut<'_, FreeCamera>,
    own: Res<'_, OwnBody>,
    settings: Res<'_, Settings>,
    game: Option<ResMut<'_, RunningGame>>,
    mut journey: Option<ResMut<'_, Journey>>,
) {
    let (Some(mut game), Some((stop, next))) = (game, guide.way) else {
        return;
    };
    // The picture stays where it is until the place is ready.
    if next == Step::Leave
        && let Some(journey) = &mut journey
        && !journey.is_ready_for(stop.space, stop.eye)
    {
        return;
    }
    let tick = game.next_tick();
    let shown = game.world().stores().get(SHOWN);
    let is_known = own.id().is_some_and(|player| shown.get(player).is_some());
    let mut asked = Vec::new();
    let mut tell = |command| {
        let number = send(&mut game, tick, command);
        asked.extend(number);
        number.is_some()
    };
    free.0 = Some((stop.camera(&settings), stop.space));
    let look = look(stop.rotation());
    let steer = steer::Command {
        walk: Walk::STAND,
        around: look.around(),
        up: look.up(),
        jump: false,
    };
    #[expect(clippy::cast_precision_loss, reason = "it is at most a few metres")]
    let height = settings.get(HEIGHT_OF_EYES) as f32 / 100.0;
    let leave = || ActorCommand::from(leave::Command { player: FIRST });
    // Each step waits until the picture has what the one before it did.
    let after = match (next, own.id()) {
        (Step::Leave, Some(_)) => tell(leave().into()).then_some(Step::Come),
        (Step::Leave | Step::Come, None) => {
            let body = guide.body(&stop, height);
            let hour = set_hour::Command { hour: stop.hour };
            let has_come = tell(ActorCommand::from(body).into())
                && tell(ActorCommand::from(steer).into())
                && tell(TimeCommand::from(hour).into());
            has_come.then_some(Step::Weather)
        }
        (Step::Weather, Some(player)) => {
            let Some(weather) = stop.weather else {
                guide.stand(&own);
                return;
            };
            if !is_known {
                // The weather does not know this body yet, and would refuse the order.
                return;
            }
            let order = Order::Weather(weather);
            tell(WeatherCommand::from(order::Command { player, order }).into());
            // Whoever comes into a weather finds it as it is, and whoever stands there sees it change for a while.
            tell(leave().into());
            let body = guide.body(&stop, height);
            tell(ActorCommand::from(body).into());
            tell(ActorCommand::from(steer).into());
            Some(Step::Stand(player))
        }
        (Step::Stand(last), Some(player)) if player != last => {
            guide.stand(&own);
            return;
        }
        // The answer is on its way.
        (Step::Come | Step::Stand(_), Some(_)) | (Step::Weather | Step::Stand(_), None) => None,
    };
    guide.asked.extend(asked);
    if let Some(after) = after {
        guide.way = Some((stop, after));
    }
}

/// Takes in what became of the commands.
fn hear(frame: Res<'_, Frame>, mut guide: ResMut<'_, Guide>, mut notes: ResMut<'_, Notes>) {
    for answered in &frame.answers {
        if !guide.asked.contains(&answered.seq) {
            continue;
        }
        guide.asked.retain(|number| *number != answered.seq);
        if let Answer::Refused(why) = &answered.answer {
            notes.tell(format!("The game does not go there: {why}."));
            guide.refused = Some(why.to_string());
        }
    }
}

/// Gives the picture back to the eyes of the player when he moves or looks around.
pub fn moves(
    mut guide: ResMut<'_, Guide>,
    mut free: ResMut<'_, FreeCamera>,
    wishes: Res<'_, Wishes>,
) {
    let Some(look) = guide.stands else {
        return;
    };
    let looks = |wish: &Wish| wish.look != look && !guide.is_shown_around;
    let moves = |wish: &Wish| wish.share > 0 || wish.jump || looks(wish);
    if wishes.0.iter().any(|(_, wish)| moves(wish)) {
        guide.stands = None;
        free.0 = None;
    }
}
