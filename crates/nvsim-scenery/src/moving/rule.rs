// SPDX-License-Identifier: GPL-3.0-only

//! The rule: which sign counts, and what looks like one and is none.

use std::collections::{HashSet, VecDeque};

use nvdata_nif::solid::{Joint, JointKind};

use super::facts::{Body, Bounds, Faces, Facts, Leaf, Part};
use super::fastened::{self, Fastened};
use super::marks::{Marks, Won};
use super::words::{self, Word};
use super::{Answer, Moves, Reason, Record};

/// How stiff a cloth is of which nobody says it.
pub const STIFF: f32 = 0.3;

/// How much of the surface has to be leaves.
const LEAVES: f64 = 0.5;
/// How high a plant is at least, as a share of its longer side. What is lower is a branch or a heap that lies.
const LIES: f32 = 1.0 / 3.0;
/// The same for a tree without leaves. A stump, a log and the roots of a fallen tree are lower.
const STANDS: f32 = 1.5;
/// How much longer than wide a rope or a wire is.
const LONG: f32 = 10.0;
/// How near to upright the line of a hinge is on which a door turns: the share of its length that goes up.
const UPRIGHT: f32 = 0.7;

/// What a sign says: that the model moves so, or why it does not.
type Sign = Result<Answer, Reason>;

/// Whether and how a model moves in the wind.
///
/// `model` is the path of its file below `meshes`. A mark for it always counts. Else the signs count in this order: its own movement, the
/// record that names it, cloth in its solid, joints, a tree or leaves, and at last a word in a name. What only looks like a sign
/// gives the reason why the model stays still.
#[must_use]
pub fn what_moves(model: &str, record: Record, facts: &Facts, marks: &Marks) -> Answer {
    if let Some(won) = marks.of(model) {
        return marked(&won, facts);
    }
    if !facts.movers().is_empty() {
        return Answer::none(Moves::OwnMovement, Reason::OwnMovement);
    }
    let of_record = match record {
        Record::Grass => Some((Moves::Grass, Reason::GrassRecord)),
        Record::Tree => Some((Moves::Tree, Reason::TreeRecord)),
        Record::Other => None,
    };
    if let Some((moves, reason)) = of_record {
        return Answer::whole(moves, facts, reason);
    }
    let mut why_not = Reason::NoSign;
    let of_plant = |facts: &Facts| plant(model, facts);
    let signs: [&dyn Fn(&Facts) -> Sign; 3] = [&cloth, &hanging, &of_plant];
    for sign in signs {
        match sign(facts) {
            Ok(answer) => return answer,
            Err(reason) if why_not == Reason::NoSign => why_not = reason,
            Err(_) => {}
        }
    }
    named(model, facts).unwrap_or_else(|| Answer::none(Moves::Nothing, why_not))
}

impl Answer {
    fn new(moves: Moves, facts: &Facts, parts: Vec<usize>, reason: Reason) -> Self {
        Self {
            moves,
            fastened: held(moves, facts, &parts),
            stiff: STIFF,
            parts,
            reason,
        }
    }

    /// All that is shown of the model moves.
    fn whole(moves: Moves, facts: &Facts, reason: Reason) -> Self {
        Self::new(moves, facts, facts.shown(|_| true), reason)
    }

    const fn none(moves: Moves, reason: Reason) -> Self {
        Self {
            moves,
            fastened: None,
            stiff: STIFF,
            parts: Vec::new(),
            reason,
        }
    }
}

/// What a mark says. The model says the rest: which parts move and where they are held.
fn marked(won: &Won<'_>, facts: &Facts) -> Answer {
    let (mark, from, line) = (won.mark, won.from.to_owned(), won.mark.line);
    let moves = mark.moves;
    let reason = Reason::Mark { from, line };
    if moves == Moves::Nothing {
        return Answer::none(moves, reason);
    }
    let on_joints = (moves == Moves::Hanging)
        .then(|| hanging(facts).ok())
        .flatten();
    let mut parts = if !mark.parts.is_empty() {
        let names = mark.parts.iter().map(|name| name.to_ascii_lowercase());
        let names: HashSet<String> = names.collect();
        facts.named(|name| names.contains(&name.to_ascii_lowercase()))
    } else if let Some(answer) = &on_joints {
        answer.parts.clone()
    } else if moves == Moves::Cloth {
        facts.shown(|part| part.is_sheet() && !part.lies())
    } else {
        Vec::new()
    };
    if parts.is_empty() {
        if !mark.parts.is_empty() {
            let from = won.from.to_owned();
            return Answer::none(Moves::Nothing, Reason::LostParts { from, line });
        }
        parts = facts.shown(|_| true);
    }
    let mut answer = Answer::new(moves, facts, parts, reason);
    let by_joints = on_joints.and_then(|answer| answer.fastened);
    answer.fastened = mark.fastened.or(by_joints).or(answer.fastened);
    answer.stiff = mark.stiff.unwrap_or(STIFF);
    answer
}

/// Where parts are held that move so, by their shape.
fn held(moves: Moves, facts: &Facts, parts: &[usize]) -> Option<Fastened> {
    let own: Vec<&Part> = parts.iter().map(|part| &facts.parts[*part]).collect();
    match moves {
        Moves::Grass | Moves::Bush | Moves::Tree => Some(Fastened::Bottom),
        Moves::Cloth => {
            // The numbers of the parts are in their order.
            let rest = facts.shown(|_| true).into_iter();
            let rest = rest.filter(|part| parts.binary_search(part).is_err());
            let rest: Vec<&Part> = rest.map(|part| &facts.parts[part]).collect();
            Some(fastened::of_cloth(&bounds(&own), &rest))
        }
        Moves::Hanging => Some(fastened::uppermost(&own)),
        Moves::Line => Some(Fastened::Ends),
        Moves::OwnMovement | Moves::Nothing => None,
    }
}

fn bounds(parts: &[&Part]) -> Bounds {
    let each = parts.iter().map(|part| &part.bounds);
    each.fold(Bounds::NOTHING, |all, one| all.with(one))
}

fn area(facts: &Facts, parts: &[usize]) -> f64 {
    Faces::of(parts.iter().map(|part| &facts.parts[*part])).area()
}

/// The parts that are, all together, at least so much of the surface that is shown.
fn share_of(facts: &Facts, share: f64, parts: Vec<usize>) -> Option<Vec<usize>> {
    let all = area(facts, &facts.shown(|_| true));
    (!parts.is_empty() && area(facts, &parts) >= share * all).then_some(parts)
}

/// The parts that are shown on the nodes of these bodies. One node without a name is as good as another, so it has none.
fn parts_of<'a>(facts: &Facts, bodies: impl Iterator<Item = &'a Body>) -> Vec<usize> {
    let names = bodies.map(|body| body.node.as_str());
    let names: HashSet<&str> = names.filter(|name| !name.is_empty()).collect();
    facts.named(|name| names.contains(name))
}

/// The most boxes that are looked at one by one, so that a file with very many of them costs no more time. No thing has so
/// many flags.
const BOXES: usize = 64;

/// The parts that are drawn where these boxes are.
fn parts_in(facts: &Facts, boxes: impl Iterator<Item = Bounds>) -> Vec<usize> {
    let mut boxes: Vec<Bounds> = boxes.collect();
    if boxes.len() > BOXES {
        let all = boxes.iter().fold(Bounds::NOTHING, |all, one| all.with(one));
        boxes = vec![all];
    }
    facts.shown(|part| boxes.iter().any(|one| one.has_middle_of(&part.bounds)))
}

/// A thin solid of cloth, and a sheet of about its size that hangs where it is.
///
/// Whole rooms have solids of cloth: their carpets and papered walls. So a wall beside a carpet is no sheet of it.
fn cloth(facts: &Facts) -> Sign {
    let mut cloth: Vec<&Body> = facts.bodies().iter().collect();
    cloth.retain(|body| !body.cloth.is_empty());
    if cloth.is_empty() {
        return Err(Reason::NoSign);
    }
    cloth.retain(|body| !body.free);
    if cloth.is_empty() {
        return Err(Reason::LooseCloth);
    }
    let sheets = cloth.iter().flat_map(|body| &body.cloth);
    let sheets = sheets.filter(|one| one.is_thin()).take(BOXES);
    let sheets: Vec<&Bounds> = sheets.collect();
    let fits = |part: &Part, sheet: &Bounds| part.is_sheet() && sheet.is_as_large_as(&part.bounds);
    let mut there = facts.shown(|part| {
        let mut sheets = sheets.iter();
        sheets.any(|sheet| fits(part, sheet) && sheet.has_middle_of(&part.bounds))
    });
    if there.is_empty() {
        // The solid can be somewhere else in the file. Then its node says what it belongs to.
        there = parts_of(facts, cloth.iter().copied());
        there.retain(|part| sheets.iter().any(|sheet| fits(&facts.parts[*part], sheet)));
    }
    if there.is_empty() {
        return Err(Reason::ThickCloth);
    }
    there.retain(|part| {
        let part = &facts.parts[*part];
        !part.lies() && (part.both_sides || !part.bounds.is_level())
    });
    if there.is_empty() {
        return Err(Reason::FlatCloth);
    }
    Ok(Answer::new(Moves::Cloth, facts, there, Reason::Cloth))
}

/// Bodies that hang from one that stays, over any number of joints.
fn hanging(facts: &Facts) -> Sign {
    let (bodies, joints) = (facts.bodies(), &facts.joints[..]);
    if joints.is_empty() {
        return Err(Reason::NoSign);
    }
    let mut at_body = vec![Vec::new(); bodies.len()];
    // What a joint does not name is the world, which stays: `[hypothesis]`.
    let mut waiting = VecDeque::new();
    for joint in joints {
        for (end, own) in joint.ends.iter().enumerate() {
            match own {
                Some(own) if bodies[own.body].free => at_body[own.body].push((joint, end)),
                _ => waiting.push_back((joint, 1 - end)),
            }
        }
    }
    let mut why_not = None;
    let (mut hangs, mut anchors) = (vec![false; bodies.len()], Vec::new());
    let from_what_stays = waiting.len();
    let mut seen = 0;
    while let Some((joint, end)) = waiting.pop_front() {
        seen += 1;
        let Some(held) = joint.ends[end] else {
            continue;
        };
        let body = &bodies[held.body];
        if !body.free {
            continue;
        }
        if let Some(reason) = is_no_hanger(joint, held.point, body) {
            why_not.get_or_insert(reason);
            continue;
        }
        if seen <= from_what_stays {
            anchors.push((held.point, joint.axis));
        }
        if !std::mem::replace(&mut hangs[held.body], true) {
            waiting.extend(
                at_body[held.body]
                    .iter()
                    .map(|(joint, end)| (*joint, 1 - end)),
            );
        }
    }
    let hang: Vec<&Body> = bodies
        .iter()
        .zip(&hangs)
        .filter_map(|(body, hangs)| hangs.then_some(body))
        .collect();
    if hang.is_empty() {
        let otherwise = if from_what_stays == 0 {
            Reason::LooseJoint
        } else {
            Reason::NotHanging
        };
        return Err(why_not.unwrap_or(otherwise));
    }
    let reason = if hang.iter().any(|body| body.wind) {
        Reason::Wind
    } else {
        Reason::Joint
    };
    let mut parts = parts_of(facts, hang.iter().copied());
    if parts.is_empty() {
        parts = parts_in(facts, hang.iter().map(|body| body.bounds));
    }
    if parts.is_empty() {
        parts = facts.shown(|_| true);
    }
    Ok(Answer {
        fastened: Some(anchor(&anchors)),
        ..Answer::new(Moves::Hanging, facts, parts, reason)
    })
}

/// Why a body does not hang from a joint that holds it.
fn is_no_hanger(joint: &Joint, point: [f32; 3], body: &Body) -> Option<Reason> {
    if joint.kind == JointKind::Slide {
        return Some(Reason::NotHanging);
    }
    if let Some(axis @ [_, _, up]) = joint.axis {
        let length = axis.iter().map(|n| n * n).sum::<f32>().sqrt();
        if up.abs() > UPRIGHT * length {
            return Some(Reason::Upright);
        }
    }
    let middle = f32::midpoint(body.bounds.min[2], body.bounds.max[2]);
    (middle >= point[2]).then_some(Reason::NotHanging)
}

/// The middle of the joints that hold things to what stays. Things that hang from two points swing about the line between
/// them, and from one hinge about its line.
fn anchor(joints: &[([f32; 3], Option<[f32; 3]>)]) -> Fastened {
    let mut points = joints.iter().map(|(point, _)| *point);
    let first = points.next().unwrap_or_default();
    let way =
        |point: [f32; 3]| -> [f32; 3] { std::array::from_fn(|axis| point[axis] - first[axis]) };
    let far = |point: &[f32; 3]| way(*point).iter().map(|n| n * n).sum::<f32>();
    let farthest = points.max_by(|a, b| far(a).total_cmp(&far(b)));
    let farthest = farthest.filter(|point| far(point) > 1.0);
    let all = joints.iter().fold(Bounds::NOTHING, |all, (point, _)| {
        all.with(&Bounds {
            min: *point,
            max: *point,
        })
    });
    Fastened::Point {
        at: std::array::from_fn(|axis| f32::midpoint(all.min[axis], all.max[axis])),
        about: farthest.map(way).or_else(|| joints.first()?.1),
    }
}

/// The parts with leaves, when they are most of the model.
fn leaves(facts: &Facts) -> Option<Vec<usize>> {
    share_of(facts, LEAVES, facts.shown(|part| part.leaf != Leaf::No))
}

/// How high all that is shown is, as a share of its longer side.
fn height(facts: &Facts) -> f32 {
    let all: Vec<&Part> = facts.parts.iter().filter(|part| part.shown).collect();
    let [x, y, z] = bounds(&all).size();
    z / x.max(y).max(f32::MIN_POSITIVE)
}

/// A tree, or leaves without a trunk.
///
/// Holes in a texture alone say little: most models with them are gratings, wires, signs and torn walls. So they count only
/// when a name says that it is a plant.
fn plant(model: &str, facts: &Facts) -> Sign {
    let leaves = leaves(facts);
    let bodies = facts.bodies();
    let height = height(facts);
    let least = if leaves.is_some() { LIES } else { STANDS };
    if bodies.iter().any(|body| body.tree) && height >= least {
        return Ok(Answer::whole(Moves::Tree, facts, Reason::TreeLayer));
    }
    let made_for = facts.shown(|part| part.leaf == Leaf::Made);
    if share_of(facts, LEAVES, made_for).is_some() {
        return Ok(Answer::whole(Moves::Bush, facts, Reason::Leaves));
    }
    let leaves = leaves.ok_or(Reason::NoSign)?;
    if facts.bodies.is_none() {
        return Err(Reason::NoSign);
    }
    if bodies.iter().any(|body| !body.of_plant) {
        return Err(Reason::HardCards);
    }
    if bodies.iter().any(|body| body.free) {
        return Err(Reason::LooseCards);
    }
    if Faces::of(leaves.iter().map(|part| &facts.parts[*part])).are_one() {
        return Err(Reason::OneCard);
    }
    if height < LIES {
        return Err(Reason::LyingCards);
    }
    let names = std::iter::once(model).chain(facts.names());
    let word = words::plant(names).ok_or(Reason::OnlyCards)?;
    let (moves, reason) = if bodies.iter().any(|body| body.wood) {
        (Moves::Tree, Reason::Trunk(word))
    } else {
        (Moves::Bush, Reason::Cards(word))
    };
    Ok(Answer::whole(moves, facts, reason))
}

/// A word in the name of a part or of a node, or else in that of the file, when the shape fits. `[hypothesis]`: see
/// [`words`].
fn named(model: &str, facts: &Facts) -> Option<Answer> {
    let bodies = facts.bodies();
    if !bodies.is_empty() && bodies.iter().all(|body| body.free) {
        return None;
    }
    let file = model.rsplit(['/', '\\']).next().unwrap_or(model);
    let file = file.rsplit_once('.').map_or(file, |(name, _)| name);
    let found: Vec<&Word> = facts.names().filter_map(words::find).collect();
    let in_parts = words::WORDS.iter().filter(|word| found.contains(word));
    let mut in_parts = in_parts.filter_map(|word| {
        let parts = facts.named(|name| words::find(name) == Some(word));
        fits(word, facts, parts)
    });
    in_parts
        .next()
        .or_else(|| fits(words::find(file)?, facts, facts.shown(|_| true)))
}

/// The answer for a word, when some of these parts have the shape for it.
fn fits(word: &Word, facts: &Facts, mut parts: Vec<usize>) -> Option<Answer> {
    if word.moves == Moves::Cloth {
        parts.retain(|part| facts.parts[*part].is_sheet() && !facts.parts[*part].lies());
    }
    let own: Vec<&Part> = parts.iter().map(|part| &facts.parts[*part]).collect();
    let is_line = || {
        let [x, y, z] = bounds(&own).size();
        let long = x.max(y);
        x.min(y) * LONG <= long && z <= long / 2.0 && !facts.bodies().iter().any(|body| body.hard)
    };
    if parts.is_empty() || word.moves == Moves::Line && !is_line() {
        return None;
    }
    let reason = Reason::Word(word.text);
    Some(Answer::new(word.moves, facts, parts, reason))
}
