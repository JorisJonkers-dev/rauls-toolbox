// SPDX-License-Identifier: GPL-3.0-only

//! How people stand, lean, sit, work, walk and run. A stance says where the hips, the feet and the hands are and how the back
//! and the head are turned; the legs and the arms follow, so that a foot stays where it stands and a hand where it rests.

use super::bones::{ARMS, BONES, CHEST, HEAD, HIP, LEGS, NECK, Pose, SPINE, places};
use super::maths::{
    Place, Quat, V3, add, cross, dot, long, mix, noise, plus, smooth, sub, times, unit,
};
use crate::kit::sine_and_cosine;

/// Left is -1 and right is 1, in the order of [`ARMS`] and [`LEGS`].
const SIDES: [f32; 2] = [-1.0, 1.0];

/// Where a hand is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hand {
    /// It hangs, with the arm so many degrees to the front and to the side, and the elbow bent by so many.
    Hangs {
        /// To the front.
        front: f32,
        /// To the side.
        out: f32,
        /// At the elbow.
        bent: f32,
    },
    /// The wrist is there, in the space of the chest at rest, and the elbow points to `elbow`. The hand goes along `along`,
    /// with its back to `back`.
    At {
        /// The wrist.
        wrist: V3,
        /// The way to the elbow from the line between shoulder and wrist.
        elbow: V3,
        /// The way of the fingers.
        along: V3,
        /// Where the back of the hand looks.
        back: V3,
    },
}

/// Where a foot is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Foot {
    /// How far the ankle is from where it is at rest.
    pub moved: V3,
    /// How far the toes point to the outside, in degrees.
    pub out: f32,
    /// How far the heel is up, in degrees. Below 0 the toes are up.
    pub heel: f32,
    /// How far the toes bend against that.
    pub toes: f32,
}

impl Foot {
    const FLAT: Self = Self {
        moved: [0.0; 3],
        out: 9.0,
        heel: 0.0,
        toes: 0.0,
    };

    const fn at(x: f32, y: f32, z: f32, out: f32) -> Self {
        Self {
            moved: [x, y, z],
            out,
            ..Self::FLAT
        }
    }
}

/// How somebody holds the body. All angles are in degrees: to the front, to the left, and leaning to the left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stance {
    /// How far the hips are from where they are at rest.
    pub hip: V3,
    /// How the hips are turned.
    pub hips: V3,
    /// How the back is turned against the hips, from the loins to the chest.
    pub back: V3,
    /// How the head is turned against the chest.
    pub head: V3,
    /// Both shoulders up, in degrees.
    pub shoulders: [f32; 2],
    /// Where the hands are.
    pub hands: [Hand; 2],
    /// How far each hand is closed, from 0, flat, to 1, a fist.
    pub grip: [f32; 2],
    /// Where the feet are.
    pub feet: [Foot; 2],
    /// Where the knees point besides to the front: to the outside.
    pub knees: [f32; 2],
}

impl Default for Stance {
    fn default() -> Self {
        let hangs = Hand::Hangs {
            front: 2.0,
            out: 3.0,
            bent: 10.0,
        };
        Self {
            hip: [0.0; 3],
            hips: [0.0; 3],
            back: [0.0; 3],
            head: [0.0; 3],
            shoulders: [0.0; 2],
            hands: [hangs; 2],
            grip: [0.28; 2],
            feet: [Foot::FLAT; 2],
            knees: [0.12; 2],
        }
    }
}

/// To the front, to the left, leaning to the left.
fn bent([front, left, lean]: V3) -> Quat {
    Quat::xyz(-front, left, lean)
}

/// The turn that brings two directions onto two others, the first of them exactly.
fn onto(from: [V3; 2], to: [V3; 2]) -> Quat {
    let first = Quat::between(from[0], to[0]);
    let axis = unit(to[0]);
    let flat = |v: V3| unit(plus(v, axis, -dot(v, axis)));
    Quat::between(flat(first.turn(from[1])), flat(to[1])).after(first)
}

impl Stance {
    /// How every bone is turned beside the one that it hangs on, and how far the hips are moved.
    pub fn pose(&self, joints: &[V3; BONES]) -> (Pose, V3) {
        let mut pose = [Quat::NONE; BONES];
        pose[HIP] = bent(self.hips);
        pose[SPINE] = bent(times(self.back, 0.45));
        pose[CHEST] = bent(times(self.back, 0.55));
        pose[NECK] = bent(times(self.head, 0.4));
        pose[HEAD] = bent(times(self.head, 0.6));
        for (side, (arm, lift)) in ARMS.into_iter().zip(self.shoulders).enumerate() {
            pose[arm] = Quat::about([0.0, 0.0, 1.0], lift * SIDES[side]);
        }
        for side in 0..2 {
            self.leg(joints, &mut pose, side);
        }
        for side in 0..2 {
            self.arm(joints, &mut pose, side);
            fingers(joints, &mut pose, side, self.grip[side]);
        }
        (pose, self.hip)
    }

    fn leg(&self, joints: &[V3; BONES], pose: &mut Pose, side: usize) {
        let leg = LEGS[side];
        let foot = self.feet[side];
        let out = SIDES[side] * foot.out;
        let turned = Quat::about([0.0, 1.0, 0.0], -out);
        // The heel goes up about the ball of the foot, so the ankle goes up and to the front.
        let roll = turned.after(Quat::about([1.0, 0.0, 0.0], -foot.heel));
        let ball = sub(joints[leg + 3], joints[leg + 2]);
        let ball_at = add(add(joints[leg + 2], foot.moved), turned.turn(ball));
        let ankle = if foot.heel > 0.0 {
            sub(ball_at, roll.turn(ball))
        } else {
            add(joints[leg + 2], foot.moved)
        };
        let front = turned.turn([SIDES[side] * self.knees[side], 0.0, -1.0]);
        let above = places(joints, pose, self.hip)[HIP];
        reach(joints, pose, leg, above, ankle, front);
        let world = places(joints, pose, self.hip)[leg + 1].turn;
        pose[leg + 2] = world.back().after(roll);
        pose[leg + 3] = Quat::about([1.0, 0.0, 0.0], foot.toes);
    }

    fn arm(&self, joints: &[V3; BONES], pose: &mut Pose, side: usize) {
        let arm = ARMS[side];
        match self.hands[side] {
            Hand::Hangs { front, out, bent } => {
                // The chest leans, and an arm still hangs down.
                let above = places(joints, pose, self.hip)[arm].turn;
                let down = above.back().turn([0.0, -1.0, 0.0]);
                let level = Quat::NONE.mix(Quat::between([0.0, -1.0, 0.0], down), 0.8);
                let swing = Quat::xyz(front, 0.0, out * SIDES[side]);
                pose[arm + 1] = level.after(swing);
                let across = elbow_axis(joints, arm);
                pose[arm + 2] = Quat::about(across, bent);
                pose[arm + 3] = Quat::xyz(-4.0, 0.0, -4.0 * SIDES[side]);
            }
            Hand::At {
                wrist,
                elbow,
                along,
                back,
            } => {
                let all = places(joints, pose, self.hip);
                let chest = all[CHEST];
                let to = |way: V3| chest.turn.turn(way);
                reach(
                    joints,
                    pose,
                    arm + 1,
                    all[arm],
                    chest.point(wrist),
                    to(elbow),
                );
                let fore = places(joints, pose, self.hip)[arm + 2].turn;
                let rest = [
                    sub(joints[arm + 10], joints[arm + 3]),
                    back_of_the_hand(joints, side),
                ];
                let world = onto(rest, [to(along), to(back)]);
                // Half of the turn about its own length is in the forearm.
                let hand = fore.back().after(world);
                let axis = unit(sub(joints[arm + 3], joints[arm + 2]));
                let [x, y, z, w] = hand.0;
                let much = dot([x, y, z], axis);
                let twist = Quat([axis[0] * much, axis[1] * much, axis[2] * much, w]);
                let half = Quat::NONE.mix(twist.after(Quat::NONE), 0.5);
                pose[arm + 2] = pose[arm + 2].after(half);
                pose[arm + 3] = half.back().after(hand);
            }
        }
    }
}

/// The axis about which an elbow bends, so that the forearm comes to the front and a little inwards.
fn elbow_axis(joints: &[V3; BONES], arm: usize) -> V3 {
    let upper = unit(sub(joints[arm + 2], joints[arm + 1]));
    let inwards = if arm == ARMS[0] { 1.0 } else { -1.0 };
    unit(cross(upper, [0.25 * inwards, 0.0, -1.0]))
}

/// Where the back of a hand looks at rest.
pub fn back_of_the_hand(joints: &[V3; BONES], side: usize) -> V3 {
    let arm = ARMS[side];
    let along = sub(joints[arm + 10], joints[arm + 3]);
    let across = sub(joints[arm + 7], joints[arm + 16]);
    times(unit(cross(along, across)), -SIDES[side])
}

/// Turns an upper bone and the one below it so that the end of the second one comes to a place, with the joint between them
/// on the side of `towards`.
fn reach(joints: &[V3; BONES], pose: &mut Pose, upper: usize, above: Place, to: V3, towards: V3) {
    let from = above.point(joints[upper]);
    let [one, two] = [upper, upper + 1].map(|bone| sub(joints[bone + 1], joints[bone]));
    let (a, b) = (long(one), long(two));
    let way = sub(to, from);
    // Never quite straight: a joint that is, looks like that of a doll.
    let far = long(way).clamp((a - b).abs() + 0.02, (a + b) * 0.9985);
    let way = unit(way);
    let along = (a * a - b * b + far * far) / (2.0 * far);
    let high = (a * a - along * along).max(0.0).sqrt();
    let side = unit(plus(towards, way, -dot(towards, way)));
    let middle = plus(plus(from, way, along), side, high);
    let end = plus(from, way, far);
    // Where the joint points at rest is where it points now, so that the knee does not turn in its skin.
    let bends = if upper == LEGS[0] || upper == LEGS[1] {
        [0.0, 0.0, -1.0]
    } else {
        // An elbow points to the back.
        [0.0, 0.0, 1.0]
    };
    let first = onto([one, bends], [sub(middle, from), side]);
    pose[upper] = above.turn.back().after(first);
    let second = onto([two, bends], [sub(end, middle), side]);
    pose[upper + 1] = first.back().after(second);
}

/// Bends the fingers of a hand, the little one more than the first.
fn fingers(joints: &[V3; BONES], pose: &mut Pose, side: usize, grip: f32) {
    let arm = ARMS[side];
    let back = back_of_the_hand(joints, side);
    for finger in 0_u8..5 {
        let first = arm + 4 + usize::from(finger) * 3;
        let way = unit(sub(joints[first + 1], joints[first]));
        // To the palm, away from the back of the hand.
        let axis = unit(cross(way, times(back, -1.0)));
        let more = 0.80 + 0.12 * f32::from(finger);
        let bend = if finger == 0 {
            [8.0 + 22.0 * grip, 6.0 + 26.0 * grip, 4.0 + 34.0 * grip]
        } else {
            [
                2.0 + 74.0 * grip * more,
                4.0 + 96.0 * grip * more,
                2.0 + 62.0 * grip * more,
            ]
        };
        for (bone, degrees) in bend.into_iter().enumerate() {
            pose[first + bone] = Quat::about(axis, degrees);
        }
    }
}

/// How somebody stands, or sits, or leans: twelve ways, and no two people have the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// The arms are crossed, the weight is on the left leg.
    ArmsCrossed,
    /// A hand is on the hip, the weight is on the right leg.
    HandOnHip,
    /// The thumbs are behind the belt.
    AtTheBelt,
    /// A hand is at the chin, the other one holds the elbow.
    Thinks,
    /// The hands are behind the back.
    BehindTheBack,
    /// Bent by age, with one hand on the thigh.
    Bent,
    /// With the back to a wall and one foot on it.
    AtAWall,
    /// Sits upright, the hands on the thighs.
    Sits,
    /// Sits with the elbows on the knees.
    SitsBent,
    /// Works on something small that lies in one hand.
    InTheHands,
    /// Rubs the nape with one hand, the other one is on the hip.
    RubsTheNeck,
    /// Shades the eyes with a hand and looks far away.
    LooksOut,
}

/// The height of a seat.
pub const SEAT: f32 = 0.45;

impl Way {
    /// How that looks for a body with these joints.
    #[allow(
        clippy::too_many_lines,
        reason = "a table: each way to stand with its turns"
    )]
    pub fn stance(self, joints: &[V3; BONES]) -> Stance {
        let plain = Stance::default();
        let hip = joints[HIP];
        // Places in the space of the chest at rest, as parts of this body.
        let wrist = |x: f32, y: f32, z: f32| [x, hip[1] + y, hip[2] + z];
        let chest = joints[CHEST][1] - hip[1];
        match self {
            Self::ArmsCrossed => Stance {
                hip: [-0.038, -0.012, 0.012],
                hips: [-3.0, 4.0, -4.5],
                back: [3.0, -3.0, 7.0],
                head: [2.0, 14.0, -5.0],
                shoulders: [2.0, -1.0],
                hands: [
                    // Below the other arm.
                    Hand::At {
                        wrist: wrist(0.115, chest - 0.105, -0.165),
                        elbow: [-1.0, -0.9, -0.15],
                        along: [0.92, 0.12, 0.30],
                        back: [0.30, 0.10, -1.0],
                    },
                    // On the other arm.
                    Hand::At {
                        wrist: wrist(-0.110, chest - 0.060, -0.215),
                        elbow: [1.0, -0.9, -0.20],
                        along: [-0.86, 0.22, 0.42],
                        back: [-0.40, 0.25, -1.0],
                    },
                ],
                grip: [0.20, 0.34],
                feet: [
                    Foot::at(-0.012, 0.0, 0.0, 10.0),
                    Foot::at(0.085, 0.0, -0.085, 24.0),
                ],
                knees: [0.1, 0.25],
            },
            Self::HandOnHip => Stance {
                hip: [0.045, -0.014, 0.0],
                hips: [-2.0, -5.0, 6.0],
                back: [1.0, 7.0, -9.0],
                head: [4.0, 9.0, 5.0],
                hands: [
                    Hand::Hangs {
                        front: 5.0,
                        out: 6.0,
                        bent: 17.0,
                    },
                    Hand::At {
                        wrist: wrist(0.198, 0.045, 0.025),
                        elbow: [1.0, 0.1, 0.65],
                        along: [-0.55, -0.42, -0.75],
                        back: [0.85, 0.45, -0.35],
                    },
                ],
                grip: [0.32, 0.18],
                feet: [
                    Foot::at(-0.095, 0.0, -0.060, 26.0),
                    Foot::at(0.010, 0.0, 0.0, 9.0),
                ],
                knees: [0.3, 0.1],
                ..plain
            },
            Self::AtTheBelt => Stance {
                hip: [0.030, -0.010, -0.018],
                hips: [-6.0, 3.0, 3.5],
                back: [-2.0, -4.0, -5.0],
                head: [7.0, -12.0, 2.0],
                hands: [
                    Hand::At {
                        wrist: wrist(-0.190, 0.155, -0.070),
                        elbow: [-1.0, 0.0, 0.8],
                        along: [0.48, -0.80, -0.32],
                        back: [-0.80, -0.10, -0.60],
                    },
                    Hand::At {
                        wrist: wrist(0.194, 0.150, -0.066),
                        elbow: [1.0, 0.0, 0.8],
                        along: [-0.46, -0.82, -0.30],
                        back: [0.80, -0.10, -0.60],
                    },
                ],
                grip: [0.45, 0.42],
                feet: [
                    Foot::at(-0.075, 0.0, -0.030, 20.0),
                    Foot::at(0.045, 0.0, 0.015, 14.0),
                ],
                ..plain
            },
            Self::Thinks => Stance {
                hip: [-0.030, -0.010, 0.010],
                hips: [-1.0, -3.0, -3.5],
                back: [7.0, 2.0, 5.0],
                head: [12.0, -8.0, -4.0],
                hands: [
                    Hand::At {
                        wrist: wrist(0.080, chest - 0.130, -0.185),
                        elbow: [-1.0, -0.9, 0.0],
                        along: [0.95, 0.10, 0.18],
                        back: [0.15, -0.25, -1.0],
                    },
                    Hand::At {
                        wrist: [0.060, joints[HEAD][1] - 0.205, joints[HEAD][2] - 0.155],
                        elbow: [0.55, -1.0, -0.15],
                        along: [-0.42, 0.88, 0.12],
                        back: [0.55, 0.15, -0.85],
                    },
                ],
                grip: [0.3, 0.72],
                feet: [
                    Foot::at(0.0, 0.0, 0.0, 8.0),
                    Foot::at(0.060, 0.0, -0.070, 22.0),
                ],
                ..plain
            },
            Self::BehindTheBack => Stance {
                hip: [0.018, -0.006, -0.012],
                hips: [-4.0, 2.0, 2.0],
                back: [-3.0, 0.0, -3.0],
                head: [5.0, 16.0, 1.0],
                hands: [
                    Hand::At {
                        wrist: wrist(-0.030, 0.010, 0.175),
                        elbow: [-1.0, 0.0, 0.35],
                        along: [0.85, -0.45, 0.10],
                        back: [0.1, 0.3, -1.0],
                    },
                    Hand::At {
                        wrist: wrist(0.045, 0.035, 0.195),
                        elbow: [1.0, 0.0, 0.35],
                        along: [-0.85, -0.45, 0.05],
                        back: [0.0, 0.3, -1.0],
                    },
                ],
                grip: [0.55, 0.45],
                feet: [
                    Foot::at(-0.050, 0.0, -0.030, 17.0),
                    Foot::at(0.050, 0.0, 0.020, 15.0),
                ],
                ..plain
            },
            Self::Bent => Stance {
                hip: [-0.012, -0.045, 0.045],
                hips: [9.0, 2.0, -2.0],
                back: [22.0, -4.0, 3.0],
                head: [-15.0, 10.0, -3.0],
                shoulders: [5.0, 5.0],
                hands: [
                    Hand::Hangs {
                        front: 14.0,
                        out: 5.0,
                        bent: 34.0,
                    },
                    Hand::Hangs {
                        front: 8.0,
                        out: 4.0,
                        bent: 24.0,
                    },
                ],
                grip: [0.42, 0.36],
                feet: [
                    Foot::at(-0.040, 0.0, -0.050, 20.0),
                    Foot::at(0.045, 0.0, 0.030, 22.0),
                ],
                knees: [0.3, 0.3],
            },
            Self::AtAWall => Stance {
                hip: [-0.020, -0.050, 0.110],
                hips: [-9.0, 0.0, -2.5],
                back: [6.0, 3.0, 4.0],
                head: [9.0, -18.0, 2.0],
                hands: [
                    Hand::At {
                        wrist: wrist(-0.192, 0.135, -0.070),
                        elbow: [-1.0, 0.0, 0.6],
                        along: [0.46, -0.82, -0.30],
                        back: [-0.80, -0.10, -0.60],
                    },
                    Hand::Hangs {
                        front: 4.0,
                        out: 5.0,
                        bent: 20.0,
                    },
                ],
                grip: [0.45, 0.35],
                feet: [
                    Foot::at(-0.030, 0.0, -0.170, 12.0),
                    Foot {
                        moved: [0.030, 0.300, 0.215],
                        out: 8.0,
                        heel: 62.0,
                        toes: 28.0,
                    },
                ],
                knees: [0.1, 0.15],
                ..plain
            },
            Self::Sits => {
                let down = SEAT + 0.085 - hip[1];
                Stance {
                    hip: [0.0, down, 0.0],
                    hips: [-8.0, 0.0, 0.0],
                    back: [9.0, 6.0, 1.0],
                    head: [2.0, 18.0, -3.0],
                    hands: [
                        Hand::At {
                            wrist: wrist(-0.185, 0.115, -0.240),
                            elbow: [-1.0, -0.1, 0.8],
                            along: [0.02, -0.22, -1.0],
                            back: [-0.15, 1.0, -0.2],
                        },
                        Hand::At {
                            wrist: wrist(0.165, 0.112, -0.285),
                            elbow: [1.0, -0.1, 0.8],
                            along: [-0.12, -0.20, -1.0],
                            back: [0.1, 1.0, -0.2],
                        },
                    ],
                    grip: [0.22, 0.30],
                    feet: [
                        Foot::at(-0.060, 0.0, -0.440, 16.0),
                        Foot::at(0.055, 0.0, -0.345, 12.0),
                    ],
                    knees: [0.35, 0.2],
                    ..plain
                }
            }
            Self::SitsBent => {
                let down = SEAT + 0.085 - hip[1];
                Stance {
                    hip: [0.0, down, 0.0],
                    hips: [14.0, 0.0, 0.0],
                    back: [27.0, -5.0, -2.0],
                    head: [-20.0, -14.0, 4.0],
                    shoulders: [4.0, 4.0],
                    hands: [
                        Hand::At {
                            wrist: wrist(-0.040, 0.215, -0.440),
                            elbow: [-1.0, -0.55, 0.0],
                            along: [0.60, -0.45, -0.65],
                            back: [-0.6, 0.55, -0.6],
                        },
                        Hand::At {
                            wrist: wrist(0.045, 0.205, -0.455),
                            elbow: [1.0, -0.55, 0.0],
                            along: [-0.62, -0.42, -0.60],
                            back: [0.6, 0.60, -0.6],
                        },
                    ],
                    grip: [0.55, 0.48],
                    feet: [
                        Foot::at(-0.075, 0.0, -0.400, 15.0),
                        Foot::at(0.080, 0.0, -0.360, 20.0),
                    ],
                    knees: [0.35, 0.40],
                }
            }
            Self::InTheHands => Stance {
                hip: [-0.022, -0.012, 0.010],
                hips: [-2.0, 4.0, -2.5],
                back: [8.0, 2.0, 4.0],
                head: [27.0, 5.0, -2.0],
                hands: [
                    Hand::At {
                        wrist: wrist(-0.075, 0.205, -0.275),
                        elbow: [-1.0, -0.9, 0.3],
                        along: [0.75, 0.25, -0.60],
                        back: [-0.35, -0.90, -0.40],
                    },
                    Hand::At {
                        wrist: wrist(0.095, 0.235, -0.265),
                        elbow: [1.0, -0.9, 0.3],
                        along: [-0.78, 0.05, -0.55],
                        back: [0.40, 0.75, -0.50],
                    },
                ],
                grip: [0.42, 0.62],
                feet: [
                    Foot::at(-0.020, 0.0, 0.0, 11.0),
                    Foot::at(0.055, 0.0, 0.075, 17.0),
                ],
                ..plain
            },
            Self::RubsTheNeck => Stance {
                hip: [0.030, -0.012, -0.008],
                hips: [-5.0, -4.0, 4.0],
                back: [2.0, 5.0, -4.0],
                head: [15.0, 8.0, -8.0],
                shoulders: [0.0, 9.0],
                hands: [
                    Hand::At {
                        wrist: wrist(-0.205, 0.060, 0.015),
                        elbow: [-1.0, 0.1, 0.65],
                        along: [0.50, -0.45, -0.75],
                        back: [-0.85, 0.40, -0.35],
                    },
                    Hand::At {
                        wrist: [0.112, joints[HEAD][1] - 0.062, joints[HEAD][2] + 0.062],
                        elbow: [0.85, 0.10, -0.60],
                        along: [-0.88, -0.18, 0.40],
                        back: [0.35, 0.20, 0.95],
                    },
                ],
                grip: [0.20, 0.22],
                feet: [
                    Foot::at(-0.085, 0.0, -0.040, 22.0),
                    Foot::at(0.010, 0.0, 0.0, 11.0),
                ],
                knees: [0.25, 0.1],
            },
            Self::LooksOut => Stance {
                hip: [0.034, -0.012, 0.0],
                hips: [-3.0, 4.0, 4.5],
                back: [-3.0, -5.0, -6.0],
                head: [-2.0, -9.0, 2.0],
                hands: [
                    Hand::Hangs {
                        front: 1.0,
                        out: 5.0,
                        bent: 13.0,
                    },
                    Hand::At {
                        wrist: [0.120, joints[HEAD][1] + 0.055, joints[HEAD][2] - 0.105],
                        elbow: [1.0, -0.55, -0.35],
                        along: [-0.90, 0.22, -0.28],
                        back: [0.15, 0.90, -0.45],
                    },
                ],
                grip: [0.30, 0.10],
                feet: [
                    Foot::at(-0.080, 0.0, -0.050, 21.0),
                    Foot::at(0.010, 0.0, 0.0, 10.0),
                ],
                knees: [0.25, 0.1],
                ..plain
            },
        }
    }

    /// Whether somebody who does this moves the hands all the time.
    const fn busy(self) -> bool {
        matches!(self, Self::InTheHands)
    }

    /// The stance at a part of a run that repeats, from 0 to 1: a breath, a shift of the weight, a look around. Another seed
    /// gives another person.
    pub fn at(self, joints: &[V3; BONES], share: f32, seed: f32) -> Stance {
        let mut stance = self.stance(joints);
        let wave = |times: f32, late: f32| {
            sine_and_cosine((share * times + late).fract() * std::f32::consts::TAU)[0]
        };
        let breath = wave(3.0, seed * 0.37);
        stance.back[0] -= 0.9 * breath;
        stance.head[0] += 0.7 * breath;
        for lift in &mut stance.shoulders {
            *lift += 0.7 * breath;
        }
        let shift = wave(1.0, seed * 0.61);
        if stance.hip[1] > -0.2 {
            stance.hip[0] += 0.006 * shift;
            stance.hips[2] -= 0.6 * shift;
            stance.back[2] += 0.9 * shift;
        }
        // A look to one side that stays there for a while, and back.
        let look = smooth(-0.35, 0.35, wave(1.0, seed * 0.23)) * 2.0 - 1.0;
        let side = if noise([seed * 7.3, 0.5, 0.5], 601) < 0.0 {
            -1.0
        } else {
            1.0
        };
        let far = if self.busy() { 3.0 } else { 11.0 };
        stance.head[1] += side * far * look;
        stance.head[0] += 2.2 * wave(2.0, seed * 0.83);
        if self.busy() {
            let round = [wave(4.0, 0.0), wave(4.0, 0.25)];
            if let Hand::At { wrist, .. } = &mut stance.hands[1] {
                wrist[0] += 0.010 * round[0];
                wrist[2] += 0.006 * round[1];
            }
            if let Hand::At { wrist, .. } = &mut stance.hands[0] {
                wrist[1] += 0.004 * wave(2.0, 0.4);
            }
        }
        stance
    }
}

/// How one goes on foot: a whole double step, from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gait {
    /// How far one comes with a double step, in metres.
    pub metres: f32,
    /// How long that takes, in seconds.
    pub seconds: f32,
    /// How long a foot is on the ground, as a part of it.
    pub stands: f32,
    /// How far the body leans to the front, in degrees.
    pub leans: f32,
    /// How far the arms swing, in degrees, and how far the elbows are bent.
    pub arms: [f32; 2],
    /// How high the ankle comes behind.
    pub lifts: f32,
    /// How far the hips go down.
    pub low: f32,
}

/// Somebody who walks.
pub const WALK: Gait = Gait {
    metres: 1.40,
    seconds: 1.08,
    stands: 0.62,
    leans: 2.0,
    arms: [17.0, 20.0],
    lifts: 0.085,
    low: 0.030,
};

/// Somebody who runs.
pub const RUN: Gait = Gait {
    metres: 2.60,
    seconds: 0.72,
    stands: 0.36,
    leans: 11.0,
    arms: [36.0, 82.0],
    lifts: 0.300,
    low: 0.075,
};

impl Gait {
    /// The stance at a part of a double step.
    pub fn at(&self, share: f32, bent: f32) -> Stance {
        let wave = |times: f32, late: f32| {
            sine_and_cosine((share * times + late).rem_euclid(1.0) * std::f32::consts::TAU)[0]
        };
        let mut stance = Stance::default();
        // The left foot comes down at 0 and the right one at a half.
        for (side, late) in [(0, 0.0), (1, 0.5)] {
            let part = (share + late).fract();
            stance.feet[side] = self.foot(part);
            stance.feet[side].moved[0] = -SIDES[side] * 0.035;
        }
        let swing = wave(1.0, 0.25 - self.stands * 0.08);
        // Twice in a double step the body goes up, when a leg passes below it.
        let up = wave(2.0, -0.25 + self.stands * 0.5 - 0.31);
        let runs = self.stands < 0.5;
        stance.hip = [
            0.014 * wave(1.0, 0.02),
            -self.low + if runs { 0.035 } else { 0.016 } * up,
            0.0,
        ];
        stance.hips = [
            self.leans * 0.5 + bent * 0.3,
            -5.0 * swing,
            2.5 * wave(1.0, 0.0),
        ];
        stance.back = [self.leans * 0.5 + bent, 9.0 * swing, -2.5 * wave(1.0, 0.0)];
        stance.head = [-self.leans * 0.6 - bent * 0.8, -4.0 * swing, 0.0];
        for (side, way) in [(0, 1.0), (1, -1.0)] {
            // An arm goes to the front with the leg of the other side.
            let front = -swing * way;
            stance.hands[side] = Hand::Hangs {
                front: 3.0 + self.arms[0] * front,
                out: 5.0,
                bent: self.arms[1] * (1.0 + 0.45 * front),
            };
            stance.grip[side] = if runs { 0.6 } else { 0.34 };
        }
        stance
    }

    /// Where a foot is at a part of its step, which begins when the heel comes down.
    fn foot(&self, part: f32) -> Foot {
        let half = self.metres * self.stands * 0.5;
        if part < self.stands {
            // On the ground it stays where it is, and the body goes on over it.
            let on = part / self.stands;
            let heel = if self.stands < 0.5 {
                mix(-6.0, 0.0, smooth(0.0, 0.2, on)) + 48.0 * smooth(0.45, 1.0, on)
            } else {
                mix(-20.0, 0.0, smooth(0.0, 0.16, on)) + 40.0 * smooth(0.60, 1.0, on)
            };
            Foot {
                moved: [0.0, 0.0, mix(-half, half, on)],
                out: 7.0,
                heel,
                toes: 0.7 * heel.max(0.0),
            }
        } else {
            let on = (part - self.stands) / (1.0 - self.stands);
            let ahead = smooth(0.0, 1.0, on);
            let [arch, _] = sine_and_cosine(on * std::f32::consts::PI);
            let early = arch * mix(1.25, 0.55, on);
            let last = if self.stands < 0.5 {
                [48.0, -6.0]
            } else {
                [40.0, -20.0]
            };
            Foot {
                moved: [
                    0.0,
                    self.lifts * early + 0.02 * arch,
                    mix(half, -half, ahead),
                ],
                out: 7.0,
                heel: mix(last[0], last[1], smooth(0.05, 0.85, on)),
                toes: 0.7 * last[0] * smooth(0.35, 0.0, on),
            }
        }
    }
}
