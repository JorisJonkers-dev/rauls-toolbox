// SPDX-License-Identifier: GPL-3.0-only

//! From what the player does to the one wish of each tick, and to where the player looks.
//!
//! Everything here is made of whole numbers, or of additions and multiplications that give the same bits on every system.
//! So the same input gives the same wishes everywhere.

use std::collections::BTreeMap;

use nvengine_input::{Act, ActionChange, ActionDef, ActionId, InputContext};
use nvsim_actors::Look;
use nvsim_core::Tick;

use crate::settings::Speeds;
use crate::view::{View, part_of, whole};

/// How fast somebody walks who does not run, as a share of the full speed.
///
/// That the original walks at about this share is a `[hypothesis]`. It waits for the observation of the speeds of a body
/// that `docs/design/first-playable.md` asks for (B2).
const WALKS: u8 = 102;
/// The full speed.
const RUNS: u8 = u8::MAX;
/// How many parts the way of a stick has from the middle to its end. A way of the mouse has 256 for each step.
const FAR: i64 = 4096;
const OF_THE_MOUSE: i64 = 256;

/// What the player wants their body to do in one tick. It is what `Steer` of `nvsim-actors` holds, in the same numbers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Wish {
    /// Where to walk, as seen from the body, in steps of which a turn has 256: 0 is ahead, 64 to the right, 128 back and
    /// 192 to the left.
    pub direction: u8,
    /// Which part of the full speed: 0 stands, 255 is all of it.
    pub share: u8,
    /// How the body is turned and where the player looks.
    pub look: Look,
    /// Whether to jump. It is asked for in one tick.
    pub jump: bool,
}

/// What a player can do with their body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Does {
    WalkAhead,
    WalkSideways,
    Run,
    Jump,
    LookSideways,
    LookUp,
}

impl Does {
    fn id(self) -> ActionId {
        ActionId::new(match self {
            Self::WalkAhead => "body.walk-ahead",
            Self::WalkSideways => "body.walk-sideways",
            Self::Run => "body.run",
            Self::Jump => "body.jump",
            Self::LookSideways => "view.look-sideways",
            Self::LookUp => "view.look-up",
        })
    }
}

/// The actions to walk, run, look and jump. Their keys are a choice of this engine.
pub fn actions() -> [ActionDef; 6] {
    let axis = |does: Does, [label, about, keys]: [&str; 3]| {
        ActionDef::axis(does.id(), InputContext::Play, label, about, keys)
    };
    let button = |does: Does, [label, about, keys]: [&str; 3]| {
        ActionDef::button(does.id(), InputContext::Play, label, about, keys)
    };
    [
        axis(
            Does::WalkAhead,
            [
                "Walk ahead and back",
                "Walks where you look, or back.",
                "key:KeyW+ key:KeyS- pad:LeftStickY",
            ],
        ),
        axis(
            Does::WalkSideways,
            [
                "Walk sideways",
                "Walks to the right or to the left without turning.",
                "key:KeyD+ key:KeyA- pad:LeftStickX",
            ],
        ),
        button(
            Does::Run,
            [
                "Run",
                "Runs for as long as you hold it.",
                "key:ShiftLeft pad:LeftThumb",
            ],
        ),
        button(
            Does::Jump,
            [
                "Jump",
                "Jumps, when you stand on something.",
                "key:Space pad:South",
            ],
        ),
        axis(
            Does::LookSideways,
            [
                "Look sideways",
                "Turns you to the right or to the left.",
                "mouse:X pad:RightStickX",
            ],
        ),
        axis(
            Does::LookUp,
            [
                "Look up and down",
                "Looks up or down.",
                "mouse:Y pad:RightStickY",
            ],
        ),
    ]
    .map(ActionDef::told)
}

/// Where the player looks, and what the next wish has besides what is held at that moment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Steering {
    view: View,
    /// How far the stick turns the view until the next tick, to the right and up.
    turns: [i64; 2],
    /// Whether to jump in the next tick.
    jump: bool,
}

impl Steering {
    /// Looks there and does nothing.
    pub fn at_rest(look: Look) -> Self {
        Self {
            view: View::of(look),
            ..Self::default()
        }
    }

    /// Where the player looked in the last tick, with every way of the mouse since then.
    pub fn view(self) -> View {
        self.view
    }

    /// Where the player looks in a picture that is so far after the last tick.
    ///
    /// The mouse counts at once. A stick says how fast to turn, and it is asked once for each tick; the picture turns on
    /// with that. So the view is exactly here when the next tick makes its wish of it.
    pub fn shown(self, fraction: f32) -> View {
        let mut view = self.view;
        view.turn(part_of(self.turns, fraction));
        view
    }

    /// Takes in what the player did, and gives the wish when that was the last before a tick.
    pub fn hear(&mut self, act: &Act, speeds: Speeds) -> Option<(Tick, Wish)> {
        match act {
            Act::Change(action, change) => {
                self.change(action, *change, speeds);
                None
            }
            Act::Context(_) => {
                // What a stick did before does not turn the view behind the menu, or after it.
                self.turns = [0; 2];
                self.jump = false;
                None
            }
            Act::Tick(tick, standing) => Some((*tick, self.tick(standing, speeds))),
        }
    }

    fn change(&mut self, action: &ActionId, change: ActionChange, speeds: Speeds) {
        let is = |does: Does| *action == does.id();
        match change {
            ActionChange::Pressed if is(Does::Jump) => self.jump = true,
            ActionChange::Moved(by) => {
                let by = whole(by.clamp(-1e6, 1e6), 256.0) * speeds.mouse / OF_THE_MOUSE;
                if is(Does::LookSideways) {
                    self.view.turn([by, 0]);
                } else if is(Does::LookUp) {
                    // The mouse counts towards the player.
                    self.view.turn([0, -by * speeds.up]);
                }
            }
            _ => {}
        }
    }

    fn tick(&mut self, standing: &BTreeMap<ActionId, f32>, speeds: Speeds) -> Wish {
        let at = |does: Does| standing.get(&does.id()).copied().unwrap_or_default();
        self.view.turn(self.turns);
        let [right, up] = curved([at(Does::LookSideways), at(Does::LookUp)], speeds.stick);
        self.turns = [right, up * speeds.up];
        let most = if at(Does::Run) > 0.0 { RUNS } else { WALKS };
        let (direction, share) = walk(at(Does::WalkAhead), at(Does::WalkSideways), most);
        Wish {
            direction,
            share,
            look: self.view.look(),
            jump: std::mem::take(&mut self.jump),
        }
    }
}

/// Where a stick stands in whole parts, and how far that is from the middle.
fn placed(at: [f32; 2]) -> ([i64; 2], i64) {
    let at = at.map(|at| whole(at.clamp(-1.0, 1.0), 4096.0));
    (at, (at[0] * at[0] + at[1] * at[1]).isqrt())
}

/// How far a stick turns the view in one tick, when it is `most` at its end.
///
/// Half way out is a quarter of the speed, so that a small push aims finely. Where it points stays, and in a corner it is
/// no faster than at a side.
fn curved(at: [f32; 2], most: i64) -> [i64; 2] {
    let (at, far) = placed(at);
    if far == 0 {
        return [0; 2];
    }
    at.map(|at| most * at * far.min(FAR) / (FAR * far.max(FAR)))
}

/// The direction and the share of the full speed of a walk. Two keys at once are no faster than one.
fn walk(ahead: f32, right: f32, most: u8) -> (u8, u8) {
    let ([ahead, right], far) = placed([ahead, right]);
    let share = (i64::from(most) * far.min(FAR) + FAR / 2) / FAR;
    let share = u8::try_from(share).unwrap_or(most);
    if share == 0 {
        return (0, 0);
    }
    (direction(ahead, right), share)
}

/// The direction of a walk that is not nowhere, to the nearest of 256 steps in a turn or the one beside it.
///
/// The arc tangent of the standard library has other last bits on each system. Here it is a parabola between its values
/// at the ends of an eighth of a turn, which is right to a quarter of a degree.
fn direction(ahead: i64, right: i64) -> u8 {
    let (small, large) = (
        ahead.abs().min(right.abs()),
        ahead.abs().max(right.abs()).max(1),
    );
    let slope = FAR * small / large;
    let steps = 32 * slope + 11 * slope * (FAR - slope) / FAR;
    let eighth = (steps + FAR / 2) / FAR;
    let quarter = if right.abs() > ahead.abs() {
        64 - eighth
    } else {
        eighth
    };
    let around = match (ahead < 0, right < 0) {
        (false, false) => quarter,
        (true, false) => 128 - quarter,
        (true, true) => 128 + quarter,
        (false, true) => 256 - quarter,
    };
    u8::try_from(around.rem_euclid(256)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use nvengine_input::ActionChange::{Moved, Pressed, Released};

    use super::*;
    use crate::view::parts;

    /// A step of a look for each step of the mouse, and a stick that turns by 1000 steps in a tick.
    const SPEEDS: Speeds = Speeds {
        mouse: 1 << 16,
        stick: 1000 << 16,
        up: 1,
    };

    fn did(does: Does, change: ActionChange) -> Act {
        Act::Change(does.id(), change)
    }

    fn tick(number: u64, standing: &[(Does, f32)]) -> Act {
        let standing = standing.iter().map(|(does, at)| (does.id(), *at));
        Act::Tick(Tick(number), standing.collect())
    }

    /// The wish of the next tick after all of these.
    fn wish(steering: &mut Steering, acts: &[Act], standing: &[(Does, f32)]) -> Wish {
        for act in acts {
            assert_eq!(steering.hear(act, SPEEDS), None);
        }
        steering.hear(&tick(7, standing), SPEEDS).unwrap().1
    }

    fn look(around: u16, up: i16) -> Look {
        Look::new(around, up).unwrap()
    }

    #[test]
    fn a_walk_has_the_direction_and_the_speed_of_what_is_held() {
        use Does::{Run, WalkAhead, WalkSideways};
        for (standing, direction, share) in [
            (&[][..], 0, 0),
            (&[(WalkAhead, 1.0)], 0, WALKS),
            (&[(WalkAhead, 1.0), (Run, 1.0)], 0, 255),
            (&[(WalkSideways, 1.0)], 64, WALKS),
            (&[(WalkAhead, -1.0)], 128, WALKS),
            (&[(WalkSideways, -1.0)], 192, WALKS),
            // Two keys go between both, and no faster than one.
            (
                &[(WalkAhead, 1.0), (WalkSideways, 1.0), (Run, 1.0)],
                32,
                255,
            ),
            (&[(WalkAhead, -1.0), (WalkSideways, 1.0)], 96, WALKS),
            (&[(WalkAhead, -1.0), (WalkSideways, -1.0)], 160, WALKS),
            (&[(WalkAhead, 1.0), (WalkSideways, -1.0)], 224, WALKS),
            // A stick that is half way out goes at half the speed.
            (&[(WalkAhead, 0.5)], 0, 51),
            (&[(WalkAhead, 0.5), (Run, 1.0)], 0, 128),
            // To run alone goes nowhere, and neither does a number that is none.
            (&[(Run, 1.0)], 0, 0),
            (&[(WalkAhead, f32::NAN)], 0, 0),
        ] {
            let wish = wish(&mut Steering::default(), &[], standing);
            assert_eq!(
                (wish.direction, wish.share),
                (direction, share),
                "{standing:?}"
            );
            assert!(!wish.jump);
        }
    }

    #[test]
    fn a_direction_is_right_to_a_step() {
        for ahead in -20_i16..=20 {
            for right in -20_i16..=20 {
                if (ahead, right) == (0, 0) {
                    continue;
                }
                let angle = f64::from(right).atan2(f64::from(ahead));
                let wanted = angle * 128.0 / std::f64::consts::PI;
                let is = f64::from(direction(ahead.into(), right.into()));
                let off = (is - wanted).rem_euclid(256.0);
                let off = off.min(256.0 - off);
                assert!(off < 0.75, "{ahead}, {right}: {is} and not {wanted}");
            }
        }
    }

    #[test]
    fn the_mouse_turns_the_view_at_once_and_the_next_wish_is_that_view() {
        let mut steering = Steering::at_rest(look(100, 0));
        let ways = [
            did(Does::LookSideways, Moved(30.0)),
            did(Does::LookUp, Moved(8.0)),
        ];
        for way in &ways {
            steering.hear(way, SPEEDS);
        }
        // No tick was made. The mouse came towards the player, so the view goes down.
        for fraction in [0.0, 0.7] {
            assert_eq!(steering.shown(fraction).look(), look(130, -8));
        }
        let seen = steering.shown(0.7).look();
        let wishes = [1, 2].map(|number| steering.hear(&tick(number, &[]), SPEEDS).unwrap());
        // Two ticks in one frame have the same one.
        assert_eq!(
            wishes.map(|(tick, wish)| (tick, wish.look)),
            [(Tick(1), seen), (Tick(2), seen)]
        );
    }

    #[test]
    fn a_stick_turns_on_in_the_picture_to_exactly_the_view_of_the_next_wish() {
        let mut steering = Steering::default();
        let out = [(Does::LookSideways, 1.0), (Does::LookUp, -0.5)];
        // It is asked with the tick, so this wish has nothing of it yet.
        assert_eq!(wish(&mut steering, &[], &out).look, look(0, 0));
        // More to the side than up, by the direction in which it points.
        let turned: Vec<_> = [0.0, 0.5, 1.0]
            .map(|part| steering.shown(part).look())
            .into();
        assert_eq!(turned[0], look(0, 0));
        assert!(
            turned[1].around() > 400 && turned[1].around().abs_diff(turned[2].around() / 2) < 2
        );
        assert_eq!(
            turned[2].up(),
            -i16::try_from(turned[2].around() / 2).unwrap()
        );
        // The player lets go of it. What was seen last is the wish, and then it is at rest.
        assert_eq!(wish(&mut steering, &[], &[]).look, turned[2]);
        assert_eq!(steering.shown(0.9).look(), turned[2]);
        assert_eq!(wish(&mut steering, &[], &[]).look, turned[2]);
    }

    #[test]
    fn a_stick_half_way_out_turns_at_a_quarter_of_its_speed() {
        for (at, turns) in [
            ([1.0, 0.0], [1000, 0]),
            ([0.5, 0.0], [250, 0]),
            ([0.0, -0.5], [0, -250]),
            ([0.0, 0.0], [0, 0]),
            // In the corner of its frame it is as fast as at a side.
            ([1.0, 1.0], [707, 707]),
        ] {
            assert_eq!(curved(at, 1000), turns, "{at:?}");
        }
    }

    #[test]
    fn up_is_down_when_the_player_wants_that() {
        let speeds = Speeds { up: -1, ..SPEEDS };
        let mut steering = Steering::default();
        steering.hear(&did(Does::LookUp, Moved(-5.0)), speeds);
        assert_eq!(steering.view().look(), look(0, -5));
        steering.hear(&tick(1, &[(Does::LookUp, 1.0)]), speeds);
        assert!(steering.shown(1.0).look().up() < -900);
        steering.hear(&did(Does::LookSideways, Moved(5.0)), speeds);
        assert_eq!(steering.view().look().around(), 5);
    }

    #[test]
    fn a_jump_is_in_one_wish_also_when_the_key_was_let_go_before_the_tick() {
        let mut steering = Steering::default();
        let pressed = did(Does::Jump, Pressed);
        let tapped = [pressed.clone(), did(Does::Jump, Released)];
        assert!(wish(&mut steering, &tapped, &[]).jump);
        assert!(!wish(&mut steering, &[], &[]).jump);
        // It is held, and that is no second jump.
        assert!(wish(&mut steering, &[pressed], &[(Does::Jump, 1.0)]).jump);
        assert!(!wish(&mut steering, &[], &[(Does::Jump, 1.0)]).jump);
        // To let go of another one, or to press it, jumps nowhere.
        assert!(!wish(&mut steering, &[did(Does::Run, Pressed)], &[]).jump);
    }

    #[test]
    fn a_menu_that_opens_ends_the_walk_with_the_next_tick() {
        let mut steering = Steering::default();
        let held = [(Does::WalkAhead, 1.0), (Does::LookSideways, 1.0)];
        assert_eq!(wish(&mut steering, &[], &held).share, WALKS);
        // `nvengine-input` lets go of everything then, and of what is held until it is pressed again.
        let stands = wish(&mut steering, &[], &[]);
        assert_eq!((stands.share, stands.jump), (0, false));
        assert_eq!(wish(&mut steering, &[], &[]), stands);
        // Nobody jumps in a menu or after it because of a key that was pressed before it.
        let opens = Act::Context(InputContext::Menu);
        let jumps = [did(Does::Jump, Pressed), did(Does::Jump, Released), opens];
        assert_eq!(wish(&mut steering, &jumps, &[]), stands);
        // Nor does a stick that was held turn the view behind the menu.
        let turns = wish(&mut steering, &[], &held);
        let opens = Act::Context(InputContext::Menu);
        assert_eq!(wish(&mut steering, &[opens], &[]).look, turns.look);
    }

    /// The same way of the mouse and the stick, cut into frames in several ways: every tick has the same wish.
    #[test]
    fn the_wishes_do_not_depend_on_the_frames() {
        let acts: Vec<Act> = (1..=40_u8)
            .flat_map(|number| {
                let far = f32::from(number);
                let stick = (far * 0.17) % 2.0 - 1.0;
                let held = [(Does::LookSideways, stick), (Does::WalkAhead, -stick)];
                let way = Moved(far * 0.3 - 4.7);
                [
                    did(Does::LookSideways, way),
                    did(Does::LookUp, way),
                    tick(number.into(), if number % 5 == 0 { &[] } else { &held }),
                ]
            })
            .collect();
        let slow = Speeds {
            mouse: parts(37),
            ..SPEEDS
        };
        let played = |frame: usize| {
            let mut steering = Steering::default();
            let mut wishes = Vec::new();
            for acts in acts.chunks(frame) {
                wishes.extend(acts.iter().filter_map(|act| steering.hear(act, slow)));
                // Every frame looks, and that changes nothing.
                let _ = steering.shown(0.3);
            }
            wishes
        };
        let wishes = played(1);
        assert_eq!(wishes.len(), 40);
        for frame in [2, 3, 7, 120] {
            assert_eq!(played(frame), wishes);
        }
        // These numbers were worked out once with another program, and every system has them.
        let last = wishes[39].1;
        assert_eq!((last.look.around(), last.look.up()), (63_527, -391));
    }

    #[test]
    fn every_action_can_be_declared_and_no_two_want_one_key() {
        let mut defs = nvengine_input::ActionDefs::default();
        for def in actions() {
            defs.add(def).unwrap();
        }
        assert_eq!(defs.iter().len(), 6);
    }
}
