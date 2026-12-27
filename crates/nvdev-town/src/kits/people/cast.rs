// SPDX-License-Identifier: GPL-3.0-only

//! The models of which people are made: for each race and sex a head, hands and what is in the head, each point bound to
//! those of the model, so that the numbers of a face move all of them together.

use std::collections::BTreeMap;

use super::body::{Cut, Human, Who};
use super::bones::{ARMS, HEAD, HIP, NECK};
use super::folk::Folk;
use super::maths::{Quat, V3, add, cross, dot, long, plus, smooth, sub, unit};
use super::mesh::{Corner, Points, Source, normals};
use super::shapes::{Ways, head_on};
use super::sheet::{Marks, Sheet};
use super::skin::{self, Features, INSIDE, Skin, TINTS};
use super::thin::{thin, without};
use super::{eyes, hair};
use crate::kit::{Face, Material, Part, Skin as Bound, State, Surface};
use crate::kits::clothes::outfits::{Hides, hidden, under_a_hat};

/// The two races, and how old each is.
pub const RACES: [(&str, f32); 2] = [("TownGrown", 0.0), ("TownOld", 1.0)];

/// Which picture lies on a part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Picture {
    /// Skin of a race and a sex.
    Head {
        /// The number in [`RACES`].
        race: usize,
        /// Of a woman.
        female: bool,
    },
    /// The same for both hands.
    Hands {
        /// The number in [`RACES`].
        race: usize,
        /// Of a woman.
        female: bool,
    },
    /// The same for the rest of the body.
    Body {
        /// Of a woman.
        female: bool,
    },
    /// Straight hair.
    Straight,
    /// Curled hair.
    Curled,
    /// One of [`eyes::COLOURS`].
    Eyes(usize),
    /// The lashes.
    Lashes,
    /// Teeth.
    Teeth,
    /// The tongue.
    Tongue,
}

/// Three points of the model with their shares, which are 1 together.
pub type Tie = [(u32, f32); 3];

/// A part with its picture and what its points follow.
#[derive(Debug, Clone)]
pub struct Drawn {
    /// What is drawn.
    pub part: Part,
    /// What lies on it.
    pub picture: Picture,
    /// For each point, what moves it when the face changes.
    pub ties: Vec<Tie>,
}

/// A race and a sex.
pub struct Model {
    /// The number in [`RACES`].
    pub race: usize,
    /// The whole of it, on the bones of its sex.
    pub human: Human,
    /// What the points of its skin know.
    pub marks: Vec<Marks>,
    /// How its skin is painted.
    pub skin: Skin,
    /// What the numbers of a face move.
    pub ways: Ways,
}

const fn tie(point: u32) -> Tie {
    [(point, 1.0), (point, 0.0), (point, 0.0)]
}

/// Ties a place to the three nearest of some points.
pub fn nearest(points: &Points, among: &[u32], at: V3) -> Tie {
    let mut best = [(among.first().copied().unwrap_or(0), f32::MAX); 3];
    for point in among {
        let way = sub(points[*point as usize], at);
        let far = dot(way, way);
        if far < best[2].1 {
            best[2] = (*point, far);
            best.sort_by(|a, b| a.1.total_cmp(&b.1));
        }
    }
    let shares = best.map(|(_, far)| 1.0 / (far + 1e-9));
    let all: f32 = shares.iter().sum();
    std::array::from_fn(|n| (best[n].0, shares[n] / all))
}

/// Where a place of the model's picture is in that of a head: the skin of the face stands upright, and the neck, what is
/// inside of the mouth and what is behind the eyes lie below it.
pub fn head_picture([x, y]: [f32; 2]) -> [f32; 2] {
    let wide = |t: f32| {
        // More room for the face than for the back of the head.
        let t = t * 2.0 - 1.0;
        f32::midpoint(t * (1.3 - 0.3 * t * t), 1.0)
    };
    let into = |[from, to]: [f32; 2], [low, high]: [f32; 2], at: f32| {
        low + (high - low) * (at - from) / (to - from)
    };
    if x > 0.63 && y < 0.857 {
        [
            1.0 - wide((y - 0.180) / 0.676).clamp(0.0, 1.0),
            into([0.640, 0.996], [0.004, 0.700], x),
        ]
    } else if y < 0.22 {
        // The lower half of the neck hangs together with the body.
        [
            into([0.225, 0.536], [0.005, 0.605], x),
            into([0.020, 0.200], [0.712, 0.996], y),
        ]
    } else if x > 0.5 {
        [
            into([0.752, 0.928], [0.620, 0.992], x),
            into([0.858, 0.990], [0.712, 0.860], y),
        ]
    } else {
        [
            into([0.008, 0.154], [0.620, 0.900], x),
            into([0.362, 0.456], [0.872, 0.996], y),
        ]
    }
}

/// The same for the hands.
pub fn hands_picture([x, y]: [f32; 2]) -> [f32; 2] {
    [(x - 0.362) / 0.406, (y - 0.796) / 0.196]
}

/// The same for the rest.
pub fn body_picture([x, y]: [f32; 2]) -> [f32; 2] {
    [x / 0.768, y]
}

impl Model {
    /// Makes a race and a sex on the bones of `onto`, which is a grown person of this sex.
    pub fn new(source: &Source, race: usize, onto: &Human) -> Self {
        let (_, old) = RACES[race];
        let mut human = if old > 0.0 {
            Human::new(source, Who { old, ..onto.who })
        } else {
            onto.clone()
        };
        if old > 0.0 {
            head_on(&mut human, onto);
            // Hands and all below the neck are those of the grown.
            for (cut, faces) in &human.cuts {
                if *cut != Cut::Head {
                    for [point, _] in faces.iter().flatten() {
                        human.at[*point as usize] = onto.at[*point as usize];
                    }
                }
            }
            human.weights.clone_from(&onto.weights);
            let looks = normals(&human.at, source.group("body"));
            human.normals = looks.into_iter().map(unit).collect();
            human.cuts.clone_from(&onto.cuts);
        }
        let marks = skin::marks(source, &human);
        let skin = Skin {
            face: Features::of(source, &human, &marks),
            old,
            female: human.who.female,
            tints: [0.0; TINTS],
        };
        let ways = Ways::new(source, &human);
        Self {
            race,
            human,
            marks,
            skin,
            ways,
        }
    }

    fn female(&self) -> bool {
        self.human.who.female
    }

    /// The skin of a part of the body, with as many triangles as such a part may have.
    pub fn of_skin(&self, source: &Source, cut: Cut) -> Drawn {
        self.skin_of(source, &self.human, cut)
    }

    /// The same for a body of another weight on the same bones.
    pub fn skin_of(&self, source: &Source, human: &Human, cut: Cut) -> Drawn {
        let mut drawn = self.all_skin(source, human, cut);
        let eye = self.skin.face.eye;
        let (part, left) = thin(&drawn.part, most(cut), |point| {
            let at = drawn.part.at[point];
            // Everybody looks at the eyes and the mouth first.
            if cut == Cut::Head && at[2] < self.skin.face.ear[0] && at[1] > eye[1] - 0.09 {
                3.0
            } else {
                1.0
            }
        });
        drawn.ties = left
            .iter()
            .map(|point| drawn.ties[*point as usize])
            .collect();
        drawn.part = part;
        drawn
    }

    /// The skin of the body without what clothes hide.
    fn bare(&self, source: &Source, human: &Human, hides: &Hides) -> Drawn {
        let mut drawn = self.all_skin(source, human, Cut::Body);
        let gone: Vec<bool> = drawn
            .ties
            .iter()
            .map(|tie| below(human, tie[0].0, hides))
            .collect();
        let (part, left) = without(&drawn.part, |face| {
            face.iter().all(|point| gone[*point as usize])
        });
        let share = part.triangles.len() * most(Cut::Body) / drawn.part.triangles.len().max(1);
        let (part, last) = thin(&part, share, |_| 1.0);
        drawn.ties = last
            .iter()
            .map(|point| drawn.ties[left[*point as usize] as usize])
            .collect();
        drawn.part = part;
        drawn
    }

    /// The skin with every triangle of the model.
    fn all_skin(&self, source: &Source, human: &Human, cut: Cut) -> Drawn {
        let faces = human.cuts.get(&cut).map_or(&[][..], Vec::as_slice);
        let (race, female) = (self.race, self.female());
        let picture = match cut {
            Cut::Head => Picture::Head { race, female },
            Cut::LeftHand | Cut::RightHand => Picture::Hands { race, female },
            Cut::Body => Picture::Body { female },
        };
        let (part, from) = human.faces(source, faces, picture_of(cut));
        Drawn {
            part,
            picture,
            ties: from.into_iter().map(tie).collect(),
        }
    }

    /// What is painted on some parts of the skin.
    pub fn sheet(&self, source: &Source, cuts: &[Cut], size: usize) -> Sheet {
        let parts: Vec<(Part, Vec<Marks>)> = cuts
            .iter()
            .map(|cut| {
                let drawn = self.all_skin(source, &self.human, *cut);
                let marks = drawn.ties.iter().map(|tie| self.marks[tie[0].0 as usize]);
                let marks = marks.collect();
                (drawn.part, marks)
            })
            .collect();
        let parts: Vec<(&Part, &[Marks])> = parts
            .iter()
            .map(|(part, marks)| (part, marks.as_slice()))
            .collect();
        Sheet::new(size, &parts)
    }

    fn on_the_head(&self, mut part: Part, picture: Picture, among: &[u32]) -> Drawn {
        let head = u8::try_from(HEAD).unwrap_or(0);
        let ties: Vec<Tie> = part
            .at
            .iter()
            .map(|at| nearest(&self.human.at, among, *at))
            .collect();
        part.skin = Some(Bound {
            bones: super::bones::names(),
            weights: vec![[(head, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; part.at.len()],
        });
        Drawn {
            part,
            picture,
            ties,
        }
    }

    /// Both eyes in a colour, the left one first.
    pub fn eyes(&self, source: &Source, colour: usize) -> [Drawn; 2] {
        ["helper-l-eye", "helper-r-eye"].map(|name| {
            let ball = eyes::ball(source, &self.human, name);
            self.on_the_head(ball, Picture::Eyes(colour), &source.points_of(name))
        })
    }

    /// The lashes of both eyes.
    pub fn lashes(&self, source: &Source) -> Drawn {
        let mut part = eyes::lashes(source, &self.human, "l");
        part.append(&eyes::lashes(source, &self.human, "r"));
        let mut among = Vec::new();
        for name in [
            "l-eyelashes-1",
            "l-eyelashes-2",
            "r-eyelashes-1",
            "r-eyelashes-2",
        ] {
            among.extend(source.points_of(&format!("helper-{name}")));
        }
        self.on_the_head(part, Picture::Lashes, &among)
    }

    /// The lower teeth, the upper teeth and the tongue.
    pub fn mouth(&self, source: &Source) -> [Drawn; 3] {
        let one = |name: &str, picture: Picture| {
            let faces: Vec<[Corner; 4]> = source.group(name).to_vec();
            let looks = normals(&self.human.at, &faces);
            let mut human = self.human.clone();
            for point in source.points_of(name) {
                human.normals[point as usize] = unit(looks[point as usize]);
            }
            let (mut part, from) = human.faces(source, &faces, |uv| uv);
            part.surface = Surface::new(Material::WallTiles, State::Kept);
            // Nobody sees much of a tongue.
            let (part, left) = thin(&part, 96, |_| 1.0);
            Drawn {
                part,
                picture,
                ties: left
                    .into_iter()
                    .map(|point| tie(from[point as usize]))
                    .collect(),
            }
        };
        [
            one("helper-lower-teeth", Picture::Teeth),
            one("helper-upper-teeth", Picture::Teeth),
            one("helper-tongue", Picture::Tongue),
        ]
    }

    /// Hair, a beard or brows of a style.
    pub fn hair(&self, source: &Source, style: hair::Style, under_a_hat: bool) -> Drawn {
        let barber = hair::Barber::new(source, &self.human, &self.marks, self.skin);
        let part = barber.cut(style, under_a_hat);
        let runs = if style.curled() {
            Picture::Curled
        } else {
            Picture::Straight
        };
        let mut among: Vec<u32> = self
            .human
            .cuts
            .get(&Cut::Head)
            .into_iter()
            .flatten()
            .flatten()
            .map(|[point, _]| *point)
            .collect();
        among.sort_unstable();
        among.dedup();
        among.retain(|point| self.marks[*point as usize][INSIDE] < 0.5);
        self.on_the_head(part, runs, &among)
    }
}

impl Drawn {
    /// How far each point goes with a way of the points of the model.
    pub fn follow(&self, way: &Points) -> Vec<V3> {
        self.ties.iter().map(|tie| Self::along(tie, way)).collect()
    }

    /// The same for one tie.
    pub fn along(tie: &Tie, way: &Points) -> V3 {
        tie.iter().fold([0.0; 3], |sum, (point, share)| {
            plus(sum, way[*point as usize], *share)
        })
    }

    /// The part with the numbers of a face.
    pub fn with_face(&self, ways: &Ways, face: &Face) -> Part {
        let mut part = self.part.clone();
        let all = ways.even.iter().zip(&face.shape);
        let all = all.chain(ways.uneven.iter().zip(&face.shape_uneven));
        let mut moved = vec![[0.0; 3]; ways.even.first().map_or(0, Vec::len)];
        for (way, much) in all.filter(|(_, much)| **much != 0.0) {
            for (sum, by) in moved.iter_mut().zip(way) {
                *sum = plus(*sum, *by, *much);
            }
        }
        let before = surfaces(&part);
        for (at, by) in part.at.iter_mut().zip(self.follow(&moved)) {
            *at = plus(*at, by, 1.0);
        }
        // Each direction turns as much as the surface around it did, as the engine does it with the files of a face.
        let after = surfaces(&part);
        for ((normal, old), new) in part.normals.iter_mut().zip(before).zip(after) {
            *normal = unit(plus(plus(*normal, new, 1.0), old, -1.0));
        }
        part
    }
}

/// Where the surface looks around each point of a part, as if no picture had a seam there.
fn surfaces(part: &Part) -> Vec<V3> {
    let mut first: BTreeMap<[u32; 3], usize> = BTreeMap::new();
    let one: Vec<usize> = part
        .at
        .iter()
        .enumerate()
        .map(|(point, at)| *first.entry(at.map(f32::to_bits)).or_insert(point))
        .collect();
    let mut sums = vec![[0.0; 3]; part.at.len()];
    for corners in &part.triangles {
        let [a, b, c] = corners.map(|n| part.at[n as usize]);
        let faces = cross(sub(b, a), sub(c, a));
        for corner in corners {
            let sum = &mut sums[one[*corner as usize]];
            *sum = plus(*sum, faces, 1.0);
        }
    }
    one.iter().map(|point| unit(sums[*point])).collect()
}

/// Everybody that is needed to make the twelve people: a man and a woman, and the heads of both races on their necks.
pub struct Cast {
    /// The model, or what stands in for it.
    pub source: Source,
    /// The man and the woman of the middle weight.
    pub bodies: [Human; 2],
    /// By the race, and then the man before the woman.
    pub models: [[Model; 2]; 2],
}

impl Cast {
    /// Makes all of them.
    pub fn new(source: Source) -> Self {
        let body = |female| Human::new(&source, super::plain(female));
        let bodies = [body(false), body(true)];
        let models =
            [0, 1].map(|race| [0, 1].map(|sex: usize| Model::new(&source, race, &bodies[sex])));
        Self {
            source,
            bodies,
            models,
        }
    }

    /// The race and the sex of somebody.
    pub fn model(&self, who: &Folk) -> &Model {
        &self.models[who.race][usize::from(who.female)]
    }

    /// All that is drawn of somebody besides clothes, at rest, with the numbers of the face in the shape. What clothes hide is
    /// not there, and what has the same picture is one part. The mouth is closed, so nothing in it is drawn.
    pub fn whole(&self, who: &Folk) -> Vec<Drawn> {
        let (source, model, face) = (&self.source, self.model(who), who.face());
        let mut all = vec![model.of_skin(source, Cut::Head)];
        let eyes = eyes::COLOURS
            .iter()
            .position(|(name, ..)| *name == who.eyes);
        let mut both = model.eyes(source, eyes.unwrap_or(0));
        for eye in &mut both {
            look(&mut eye.part, who.gaze);
        }
        all.extend(both);
        all.push(model.lashes(source));
        let hat = under_a_hat(who.wears);
        for piece in who.beside.iter().chain([&who.hair]) {
            let style = hair::PIECES.iter().find(|(name, _)| name == piece);
            all.extend(
                style.map(|(_, style)| model.hair(source, *style, hat && style.on_the_head())),
            );
        }
        for drawn in &mut all {
            drawn.part = drawn.with_face(&model.ways, &face);
        }
        let hides = hidden(who.wears);
        let body = self.bodies[usize::from(who.female)].with_weight(source, who.weight);
        all.push(model.bare(source, &body, &hides));
        if !hides.hands {
            all.extend(
                [Cut::LeftHand, Cut::RightHand].map(|cut| model.skin_of(source, &body, cut)),
            );
        }
        let mut merged: Vec<Drawn> = Vec::new();
        for drawn in all {
            match merged.iter_mut().find(|one| one.picture == drawn.picture) {
                Some(one) => {
                    one.part.append(&drawn.part);
                    if let (Some(all), Some(more)) = (&mut one.part.skin, drawn.part.skin) {
                        // Every part of a person has the bones in the same order.
                        all.weights.extend(more.weights);
                    }
                    one.ties.extend(drawn.ties);
                }
                None if drawn.part.triangles.is_empty() => {}
                None => merged.push(drawn),
            }
        }
        merged
    }
}

/// Whether clothes hide a point of the model.
fn below(human: &Human, point: u32, hides: &Hides) -> bool {
    let at = human.at[point as usize];
    let joints = &human.joints;
    let bone = human.weights[point as usize]
        .iter()
        .fold(
            (0, 0.0),
            |most, one| if one.1 > most.1 { *one } else { most },
        )
        .0;
    let bone = usize::from(bone);
    if at[1] < hides.feet {
        return true;
    }
    let arm = ARMS
        .iter()
        .copied()
        .find(|arm| (*arm..*arm + 19).contains(&bone));
    let waist = joints[HIP][1];
    if let Some(first) = arm.filter(|arm| bone > *arm) {
        // The first bone of an arm is the shoulder, and belongs to the trunk.
        let [upper, elbow, hand] = [1, 2, 3].map(|n| joints[first + n]);
        let [above, below] = [sub(elbow, upper), sub(hand, elbow)];
        let whole = long(above) + long(below);
        let along = if bone == first + 1 {
            dot(sub(at, upper), unit(above))
        } else {
            long(above) + dot(sub(at, elbow), unit(below))
        };
        return along / whole < hides.arms;
    }
    if at[1] < waist {
        return hides.legs.is_some_and(|end| at[1] > end);
    }
    // A neck is open in the middle, and lower at the front than at the nape.
    if at[0].abs() > 0.105 {
        return hides.trunk.is_some();
    }
    let front = smooth(joints[NECK][2] + 0.03, joints[NECK][2] - 0.07, at[2]);
    hides
        .trunk
        .is_some_and(|open| at[1] < joints[NECK][1] + 0.01 - (open + 0.035) * front)
}

/// Turns an eye about its middle: so many degrees to the right of the person, and so many up.
fn look(eye: &mut Part, [right, up]: [f32; 2]) {
    let [mut low, mut high] = [[f32::MAX; 3], [f32::MIN; 3]];
    for at in &eye.at {
        low = [0, 1, 2].map(|n| low[n].min(at[n]));
        high = [0, 1, 2].map(|n| high[n].max(at[n]));
    }
    let middle = [0, 1, 2].map(|n| f32::midpoint(low[n], high[n]));
    // A person looks along -Z, so to the right is a turn against the clock about -Y.
    let turn = Quat::about([0.0, 1.0, 0.0], -right).after(Quat::about([1.0, 0.0, 0.0], up));
    for (at, normal) in eye.at.iter_mut().zip(&mut eye.normals) {
        *at = add(middle, turn.turn(sub(*at, middle)));
        *normal = turn.turn(*normal);
    }
}

/// How many triangles the skin of a part has at most. A head with its hands and all that is in it has less than 11,000.
const fn most(cut: Cut) -> usize {
    match cut {
        Cut::Head => 6_600,
        Cut::LeftHand | Cut::RightHand => 1_500,
        Cut::Body => 6_000,
    }
}

/// Where the skin of a part lies in its picture.
fn picture_of(cut: Cut) -> fn([f32; 2]) -> [f32; 2] {
    match cut {
        Cut::Head => head_picture,
        Cut::LeftHand | Cut::RightHand => hands_picture,
        Cut::Body => body_picture,
    }
}
