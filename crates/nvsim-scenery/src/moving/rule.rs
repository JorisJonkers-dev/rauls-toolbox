// SPDX-License-Identifier: GPL-3.0-only

//! The rule: which sign counts, and what looks like one and is none.

use std::collections::VecDeque;

use nvdata_nif::solid::{Joint, JointKind};

use super::facts::{Body, Bounds, Faces, Facts, Leaf, Part};
use super::words::{self, Word};
use super::{Answer, Moves, Reason, Record};

/// How stiff a cloth is of which nobody says it.
pub const STIFF: f32 = 0.3;

/// How much of the surface has to be cloth, and how much leaves.
const CLOTH: f64 = 0.25;
const LEAVES: f64 = 0.5;
/// How wide a trunk may be, as a share of the crown.
const TRUNK: f32 = 0.5;
/// How much longer than wide a rope or a wire is.
const LONG: f32 = 10.0;
/// How near to upright the line of a hinge is on which a door turns: the share of its length that goes up.
const UPRIGHT: f32 = 0.7;

/// What a sign says: that the model moves so, or why it does not.
type Sign = Result<Answer, Reason>;

/// Whether and how a model moves in the wind.
///
/// `model` is the path of its file, of which only the name counts. The signs count in this order: its own movement, the
/// record that names it, cloth in its solid, joints, a tree, leaves, and at last a word in a name. What only looks like a sign
/// gives the reason why the model stays still.
#[must_use]
pub fn what_moves(model: &str, record: Record, facts: &Facts) -> Answer {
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
    let signs: [fn(&Facts) -> Sign; 4] = [cloth, hanging, tree, bush];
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
    const fn new(moves: Moves, parts: Vec<usize>, reason: Reason) -> Self {
        Self {
            moves,
            stiff: STIFF,
            parts,
            reason,
        }
    }

    /// All that is shown of the model moves.
    fn whole(moves: Moves, facts: &Facts, reason: Reason) -> Self {
        Self::new(moves, facts.shown(|_| true), reason)
    }

    const fn none(moves: Moves, reason: Reason) -> Self {
        Self {
            moves,
            stiff: STIFF,
            parts: Vec::new(),
            reason,
        }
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

/// A solid of cloth, and a sheet that hangs.
fn cloth(facts: &Facts) -> Sign {
    let cloth: Vec<&Body> = facts.bodies().iter().filter(|body| body.cloth).collect();
    if cloth.is_empty() {
        return Err(Reason::NoSign);
    }
    if cloth.iter().all(|body| body.free) {
        return Err(Reason::LooseCloth);
    }
    let is_cloth = |name: &str| cloth.iter().any(|body| !body.free && body.node == name);
    let mut sheets = facts.named(is_cloth);
    sheets.retain(|part| facts.parts[*part].is_sheet());
    if sheets.is_empty() {
        sheets = facts.shown(Part::is_sheet);
    }
    let mut sheets = share_of(facts, CLOTH, sheets).ok_or(Reason::ThickCloth)?;
    sheets.retain(|part| !facts.parts[*part].lies());
    if sheets.is_empty() {
        return Err(Reason::FlatCloth);
    }
    Ok(Answer::new(Moves::Cloth, sheets, Reason::Cloth))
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
    let mut hangs = vec![false; bodies.len()];
    let is_held = !waiting.is_empty();
    while let Some((joint, end)) = waiting.pop_front() {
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
        let otherwise = if is_held {
            Reason::NotHanging
        } else {
            Reason::LooseJoint
        };
        return Err(why_not.unwrap_or(otherwise));
    }
    let reason = if hang.iter().any(|body| body.wind) {
        Reason::Wind
    } else {
        Reason::Joint
    };
    let mut parts =
        facts.named(|name| !name.is_empty() && hang.iter().any(|body| body.node == name));
    if parts.is_empty() {
        parts = facts.shown(|_| true);
    }
    Ok(Answer::new(Moves::Hanging, parts, reason))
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

/// The parts with leaves, when they are most of the model.
fn leaves(facts: &Facts) -> Option<Vec<usize>> {
    share_of(facts, LEAVES, facts.shown(|part| part.leaf != Leaf::No))
}

/// Leaves around a trunk.
fn tree(facts: &Facts) -> Sign {
    let bodies = facts.bodies();
    let leaves = leaves(facts).ok_or(Reason::NoSign)?;
    if bodies.iter().any(|body| body.tree) {
        return Ok(Answer::whole(Moves::Tree, facts, Reason::TreeLayer));
    }
    let crown: Vec<&Part> = leaves.iter().map(|part| &facts.parts[*part]).collect();
    let [crown_x, crown_y, _] = bounds(&crown).size();
    let trunk = bodies
        .iter()
        .fold(Bounds::NOTHING, |all, body| all.with(&body.bounds));
    let [x, y, _] = trunk.size();
    let is_trunk = !bodies.is_empty()
        && bodies.iter().all(|body| body.wooden && !body.free)
        && x.max(y) <= TRUNK * crown_x.min(crown_y);
    if is_trunk {
        Ok(Answer::whole(Moves::Tree, facts, Reason::Trunk))
    } else {
        Err(Reason::NoSign)
    }
}

/// Leaves without anything hard.
fn bush(facts: &Facts) -> Sign {
    let made_for = facts.shown(|part| part.leaf == Leaf::Made);
    if share_of(facts, LEAVES, made_for).is_some() {
        return Ok(Answer::whole(Moves::Bush, facts, Reason::Leaves));
    }
    let leaves = leaves(facts).ok_or(Reason::NoSign)?;
    let bodies = facts.bodies.as_ref().ok_or(Reason::NoSign)?;
    if bodies.iter().any(|body| body.hard) {
        return Err(Reason::HardCards);
    }
    if Faces::of(leaves.iter().map(|part| &facts.parts[*part])).are_one() {
        return Err(Reason::OneCard);
    }
    Ok(Answer::whole(Moves::Bush, facts, Reason::Cards))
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
    Some(Answer::new(word.moves, parts, reason))
}
